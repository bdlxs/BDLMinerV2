//! scrypt (RFC 7914) for the Litecoin family of chains (Litecoin, Dogecoin):
//! N = 1024, r = 1, p = 1, with the 80-byte block header as password and salt.
//!
//! Nothing here allocates: the caller lends the 128 KiB work area
//! ([`SCRATCH_WORDS`] words), so a device decides where it lives (internal
//! SRAM on an ESP32, a static on a small microcontroller). Only integer
//! additions, rotations and XORs are used, which every core handles well, and
//! SHA-256 comes from [`crate::sha256`].

use crate::sha256::Sha256;

/// Log2 of the cost parameter N of the Litecoin chains.
pub const LOG_N: u32 = 10;
/// Words (u32) of work area needed for N = 1024 and r = 1: 128 KiB.
pub const SCRATCH_WORDS: usize = 32 << LOG_N;

const BLOCK_WORDS: usize = 32;

/// Reusable HMAC-SHA-256 states for one password.
struct HmacSha256 {
    inner: Sha256,
    outer: Sha256,
}

impl HmacSha256 {
    fn new(key: &[u8]) -> Self {
        let mut block = [0u8; 64];

        if key.len() > 64 {
            block[..32].copy_from_slice(
                &crate::sha256::sha256(key)
            );
        } else {
            block[..key.len()].copy_from_slice(key);
        }

        let mut inner = Sha256::new();
        inner.update(&block.map(|b| b ^ 0x36));

        let mut outer = Sha256::new();
        outer.update(&block.map(|b| b ^ 0x5c));

        Self { inner, outer }
    }

    fn pbkdf2_one(&self, salt: &[u8], out: &mut [u8]) {
        let mut salted = self.inner.clone();
        salted.update(salt);

        for (index, chunk) in out.chunks_mut(32).enumerate() {
            let counter = (index as u32 + 1).to_be_bytes();

            let mut inner = salted.clone();
            inner.update(&counter);

            let mut outer = self.outer.clone();
            outer.update(&inner.finish());

            let digest = outer.finish();
            chunk.copy_from_slice(&digest[..chunk.len()]);
        }
    }
}

/// Compatibility helper for the PBKDF2 test vectors.
#[cfg(test)]
fn pbkdf2_one(password: &[u8], salt: &[u8], out: &mut [u8]) {
    HmacSha256::new(password).pbkdf2_one(salt, out);
}


// Native Xtensa rotation, portable fallback on other CPUs.
#[inline(always)]
fn scrypt_rotate<const N: u32>(value: u32) -> u32 {
    #[cfg(target_arch = "xtensa")]
    {
        let result: u32;

        // SAFETY: only general registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai {shift}",
                "src {result}, {value}, {value}",
                shift = const (32 - N),
                value = in(reg) value,
                result = lateout(reg) result,
                out("sar") _,
                options(nomem, nostack)
            );
        }

        result
    }

    #[cfg(not(target_arch = "xtensa"))]
    {
        value.rotate_left(N)
    }
}


#[cfg(target_arch = "xtensa")]
core::arch::global_asm!(
    include_str!("salsa8_xtensa.S"),
    options(raw)
);

#[cfg(target_arch = "xtensa")]
extern "C" {
    fn bdl_salsa8_xtensa(block: *mut u32);
    fn bdl_blockmix_xtensa(block: *mut u32);
    fn bdl_romix_fill_xtensa(
        block: *mut u32,
        destination: *mut u32,
    );
    fn bdl_romix_random_xtensa(
        block: *mut u32,
        source: *const u32,
    );
}

#[cfg(target_arch = "xtensa")]
#[inline]
fn salsa8(block: &mut [u32; 16]) {
    // SAFETY: block contains 16 aligned writable u32 words.
    // The Xtensa kernel uses its own stack for temporary state.
    unsafe {
        bdl_salsa8_xtensa(block.as_mut_ptr());
    }
}

/// Salsa20/8 core on one 64-byte block (16 little-endian words).
#[cfg(not(target_arch = "xtensa"))]
#[inline]
fn salsa8(block: &mut [u32; 16]) {
    let mut x0 = block[0];
    let mut x1 = block[1];
    let mut x2 = block[2];
    let mut x3 = block[3];
    let mut x4 = block[4];
    let mut x5 = block[5];
    let mut x6 = block[6];
    let mut x7 = block[7];
    let mut x8 = block[8];
    let mut x9 = block[9];
    let mut x10 = block[10];
    let mut x11 = block[11];
    let mut x12 = block[12];
    let mut x13 = block[13];
    let mut x14 = block[14];
    let mut x15 = block[15];

    #[cfg(target_arch = "xtensa")]
    for _ in 0..4 {
        let mut r0 = x0.wrapping_add(x12);
        let mut r1 = x5.wrapping_add(x1);
        // SAFETY: only operand registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai 25",
                "src {r0}, {r0}, {r0}",
                "src {r1}, {r1}, {r1}",
                r0 = inout(reg) r0,
                r1 = inout(reg) r1,
                out("sar") _,
                options(nomem, nostack)
            );
        }
        x4 ^= r0;
        x9 ^= r1;

        let mut r0 = x4.wrapping_add(x0);
        let mut r1 = x9.wrapping_add(x5);
        // SAFETY: only operand registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai 23",
                "src {r0}, {r0}, {r0}",
                "src {r1}, {r1}, {r1}",
                r0 = inout(reg) r0,
                r1 = inout(reg) r1,
                out("sar") _,
                options(nomem, nostack)
            );
        }
        x8 ^= r0;
        x13 ^= r1;

        let mut r0 = x8.wrapping_add(x4);
        let mut r1 = x13.wrapping_add(x9);
        // SAFETY: only operand registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai 19",
                "src {r0}, {r0}, {r0}",
                "src {r1}, {r1}, {r1}",
                r0 = inout(reg) r0,
                r1 = inout(reg) r1,
                out("sar") _,
                options(nomem, nostack)
            );
        }
        x12 ^= r0;
        x1 ^= r1;

        let mut r0 = x12.wrapping_add(x8);
        let mut r1 = x1.wrapping_add(x13);
        // SAFETY: only operand registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai 14",
                "src {r0}, {r0}, {r0}",
                "src {r1}, {r1}, {r1}",
                r0 = inout(reg) r0,
                r1 = inout(reg) r1,
                out("sar") _,
                options(nomem, nostack)
            );
        }
        x0 ^= r0;
        x5 ^= r1;

        let mut r0 = x10.wrapping_add(x6);
        let mut r1 = x15.wrapping_add(x11);
        // SAFETY: only operand registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai 25",
                "src {r0}, {r0}, {r0}",
                "src {r1}, {r1}, {r1}",
                r0 = inout(reg) r0,
                r1 = inout(reg) r1,
                out("sar") _,
                options(nomem, nostack)
            );
        }
        x14 ^= r0;
        x3 ^= r1;

        let mut r0 = x14.wrapping_add(x10);
        let mut r1 = x3.wrapping_add(x15);
        // SAFETY: only operand registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai 23",
                "src {r0}, {r0}, {r0}",
                "src {r1}, {r1}, {r1}",
                r0 = inout(reg) r0,
                r1 = inout(reg) r1,
                out("sar") _,
                options(nomem, nostack)
            );
        }
        x2 ^= r0;
        x7 ^= r1;

        let mut r0 = x2.wrapping_add(x14);
        let mut r1 = x7.wrapping_add(x3);
        // SAFETY: only operand registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai 19",
                "src {r0}, {r0}, {r0}",
                "src {r1}, {r1}, {r1}",
                r0 = inout(reg) r0,
                r1 = inout(reg) r1,
                out("sar") _,
                options(nomem, nostack)
            );
        }
        x6 ^= r0;
        x11 ^= r1;

        let mut r0 = x6.wrapping_add(x2);
        let mut r1 = x11.wrapping_add(x7);
        // SAFETY: only operand registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai 14",
                "src {r0}, {r0}, {r0}",
                "src {r1}, {r1}, {r1}",
                r0 = inout(reg) r0,
                r1 = inout(reg) r1,
                out("sar") _,
                options(nomem, nostack)
            );
        }
        x10 ^= r0;
        x15 ^= r1;

        let mut r0 = x0.wrapping_add(x3);
        let mut r1 = x5.wrapping_add(x4);
        // SAFETY: only operand registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai 25",
                "src {r0}, {r0}, {r0}",
                "src {r1}, {r1}, {r1}",
                r0 = inout(reg) r0,
                r1 = inout(reg) r1,
                out("sar") _,
                options(nomem, nostack)
            );
        }
        x1 ^= r0;
        x6 ^= r1;

        let mut r0 = x1.wrapping_add(x0);
        let mut r1 = x6.wrapping_add(x5);
        // SAFETY: only operand registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai 23",
                "src {r0}, {r0}, {r0}",
                "src {r1}, {r1}, {r1}",
                r0 = inout(reg) r0,
                r1 = inout(reg) r1,
                out("sar") _,
                options(nomem, nostack)
            );
        }
        x2 ^= r0;
        x7 ^= r1;

        let mut r0 = x2.wrapping_add(x1);
        let mut r1 = x7.wrapping_add(x6);
        // SAFETY: only operand registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai 19",
                "src {r0}, {r0}, {r0}",
                "src {r1}, {r1}, {r1}",
                r0 = inout(reg) r0,
                r1 = inout(reg) r1,
                out("sar") _,
                options(nomem, nostack)
            );
        }
        x3 ^= r0;
        x4 ^= r1;

        let mut r0 = x3.wrapping_add(x2);
        let mut r1 = x4.wrapping_add(x7);
        // SAFETY: only operand registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai 14",
                "src {r0}, {r0}, {r0}",
                "src {r1}, {r1}, {r1}",
                r0 = inout(reg) r0,
                r1 = inout(reg) r1,
                out("sar") _,
                options(nomem, nostack)
            );
        }
        x0 ^= r0;
        x5 ^= r1;

        let mut r0 = x10.wrapping_add(x9);
        let mut r1 = x15.wrapping_add(x14);
        // SAFETY: only operand registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai 25",
                "src {r0}, {r0}, {r0}",
                "src {r1}, {r1}, {r1}",
                r0 = inout(reg) r0,
                r1 = inout(reg) r1,
                out("sar") _,
                options(nomem, nostack)
            );
        }
        x11 ^= r0;
        x12 ^= r1;

        let mut r0 = x11.wrapping_add(x10);
        let mut r1 = x12.wrapping_add(x15);
        // SAFETY: only operand registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai 23",
                "src {r0}, {r0}, {r0}",
                "src {r1}, {r1}, {r1}",
                r0 = inout(reg) r0,
                r1 = inout(reg) r1,
                out("sar") _,
                options(nomem, nostack)
            );
        }
        x8 ^= r0;
        x13 ^= r1;

        let mut r0 = x8.wrapping_add(x11);
        let mut r1 = x13.wrapping_add(x12);
        // SAFETY: only operand registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai 19",
                "src {r0}, {r0}, {r0}",
                "src {r1}, {r1}, {r1}",
                r0 = inout(reg) r0,
                r1 = inout(reg) r1,
                out("sar") _,
                options(nomem, nostack)
            );
        }
        x9 ^= r0;
        x14 ^= r1;

        let mut r0 = x9.wrapping_add(x8);
        let mut r1 = x14.wrapping_add(x13);
        // SAFETY: only operand registers and SAR are modified.
        unsafe {
            core::arch::asm!(
                "ssai 14",
                "src {r0}, {r0}, {r0}",
                "src {r1}, {r1}, {r1}",
                r0 = inout(reg) r0,
                r1 = inout(reg) r1,
                out("sar") _,
                options(nomem, nostack)
            );
        }
        x10 ^= r0;
        x15 ^= r1;

    }

    #[cfg(not(target_arch = "xtensa"))]
    for _ in 0..4 {
        x4 ^= scrypt_rotate::<7>(x0.wrapping_add(x12));
        x8 ^= scrypt_rotate::<9>(x4.wrapping_add(x0));
        x12 ^= scrypt_rotate::<13>(x8.wrapping_add(x4));
        x0 ^= scrypt_rotate::<18>(x12.wrapping_add(x8));

        x9 ^= scrypt_rotate::<7>(x5.wrapping_add(x1));
        x13 ^= scrypt_rotate::<9>(x9.wrapping_add(x5));
        x1 ^= scrypt_rotate::<13>(x13.wrapping_add(x9));
        x5 ^= scrypt_rotate::<18>(x1.wrapping_add(x13));

        x14 ^= scrypt_rotate::<7>(x10.wrapping_add(x6));
        x2 ^= scrypt_rotate::<9>(x14.wrapping_add(x10));
        x6 ^= scrypt_rotate::<13>(x2.wrapping_add(x14));
        x10 ^= scrypt_rotate::<18>(x6.wrapping_add(x2));

        x3 ^= scrypt_rotate::<7>(x15.wrapping_add(x11));
        x7 ^= scrypt_rotate::<9>(x3.wrapping_add(x15));
        x11 ^= scrypt_rotate::<13>(x7.wrapping_add(x3));
        x15 ^= scrypt_rotate::<18>(x11.wrapping_add(x7));

        x1 ^= scrypt_rotate::<7>(x0.wrapping_add(x3));
        x2 ^= scrypt_rotate::<9>(x1.wrapping_add(x0));
        x3 ^= scrypt_rotate::<13>(x2.wrapping_add(x1));
        x0 ^= scrypt_rotate::<18>(x3.wrapping_add(x2));

        x6 ^= scrypt_rotate::<7>(x5.wrapping_add(x4));
        x7 ^= scrypt_rotate::<9>(x6.wrapping_add(x5));
        x4 ^= scrypt_rotate::<13>(x7.wrapping_add(x6));
        x5 ^= scrypt_rotate::<18>(x4.wrapping_add(x7));

        x11 ^= scrypt_rotate::<7>(x10.wrapping_add(x9));
        x8 ^= scrypt_rotate::<9>(x11.wrapping_add(x10));
        x9 ^= scrypt_rotate::<13>(x8.wrapping_add(x11));
        x10 ^= scrypt_rotate::<18>(x9.wrapping_add(x8));

        x12 ^= scrypt_rotate::<7>(x15.wrapping_add(x14));
        x13 ^= scrypt_rotate::<9>(x12.wrapping_add(x15));
        x14 ^= scrypt_rotate::<13>(x13.wrapping_add(x12));
        x15 ^= scrypt_rotate::<18>(x14.wrapping_add(x13));

    }

    block[0] = block[0].wrapping_add(x0);
    block[1] = block[1].wrapping_add(x1);
    block[2] = block[2].wrapping_add(x2);
    block[3] = block[3].wrapping_add(x3);
    block[4] = block[4].wrapping_add(x4);
    block[5] = block[5].wrapping_add(x5);
    block[6] = block[6].wrapping_add(x6);
    block[7] = block[7].wrapping_add(x7);
    block[8] = block[8].wrapping_add(x8);
    block[9] = block[9].wrapping_add(x9);
    block[10] = block[10].wrapping_add(x10);
    block[11] = block[11].wrapping_add(x11);
    block[12] = block[12].wrapping_add(x12);
    block[13] = block[13].wrapping_add(x13);
    block[14] = block[14].wrapping_add(x14);
    block[15] = block[15].wrapping_add(x15);
}

/// scryptBlockMix for r = 1: two 64-byte halves.
#[inline]
#[cfg(target_arch = "xtensa")]
fn block_mix(b: &mut [u32; BLOCK_WORDS]) {
    // SAFETY: b contains 32 aligned writable u32 words.
    unsafe {
        bdl_blockmix_xtensa(b.as_mut_ptr());
    }
}

#[inline]
#[cfg(not(target_arch = "xtensa"))]
fn block_mix(b: &mut [u32; BLOCK_WORDS]) {
    let (lo, hi) = b.split_at_mut(16);

    let lo: &mut [u32; 16] = lo.try_into().unwrap();
    let hi: &mut [u32; 16] = hi.try_into().unwrap();

    for i in 0..16 {
        lo[i] ^= hi[i];
    }

    salsa8(lo);

    for i in 0..16 {
        hi[i] ^= lo[i];
    }

    salsa8(hi);
}




/// Save the current ROMix block, then apply BlockMix.
#[inline]
fn romix_fill(
    x: &mut [u32; BLOCK_WORDS],
    slot: &mut [u32],
) {
    assert_eq!(slot.len(), BLOCK_WORDS);

    #[cfg(target_arch = "xtensa")]
    {
        // SAFETY: both buffers contain 32 aligned words.
        // The two mutable buffers do not overlap.
        unsafe {
            bdl_romix_fill_xtensa(
                x.as_mut_ptr(),
                slot.as_mut_ptr(),
            );
        }
    }

    #[cfg(not(target_arch = "xtensa"))]
    {
        slot.copy_from_slice(x);
        block_mix(x);
    }
}

/// XOR a ROMix scratchpad block, then apply BlockMix.
#[inline]
fn romix_random(
    x: &mut [u32; BLOCK_WORDS],
    v: &[u32; BLOCK_WORDS],
) {
    #[cfg(target_arch = "xtensa")]
    {
        // SAFETY: both arrays contain 32 aligned words.
        // The mutable destination and source do not overlap.
        unsafe {
            bdl_romix_random_xtensa(
                x.as_mut_ptr(),
                v.as_ptr(),
            );
        }
    }

    #[cfg(not(target_arch = "xtensa"))]
    {
        for i in 0..BLOCK_WORDS {
            x[i] ^= v[i];
        }

        block_mix(x);
    }
}

/// scrypt with r = 1 and p = 1 for any power-of-two cost `1 << log_n`.
/// `scratch` must hold at least `32 << log_n` words.
pub fn scrypt(password: &[u8], salt: &[u8], log_n: u32, scratch: &mut [u32], out: &mut [u8]) {
    let n = 1usize << log_n;
    assert!(scratch.len() >= BLOCK_WORDS * n, "scrypt work area too small");
    let mut bytes = [0u8; 128];
    let hmac = HmacSha256::new(password);
    hmac.pbkdf2_one(salt, &mut bytes);
    let mut x = [0u32; BLOCK_WORDS];
    for (word, chunk) in x.iter_mut().zip(bytes.chunks_exact(4)) {
        *word = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
    }
    let scratch = &mut scratch[..n * BLOCK_WORDS];

    // ROMix: sequential fill.
    romix_fill_blocks(&mut x, scratch);

    // ROMix: pseudorandom reads.
    romix_random_blocks(&mut x, scratch, n);

    for (chunk, word) in bytes.chunks_exact_mut(4).zip(x) {
        chunk.copy_from_slice(&word.to_le_bytes());
    }
    hmac.pbkdf2_one(&bytes, out);
}

/// ROMix sequential fill, one native fill call per block (V16.2 layout).
#[inline(always)]
fn romix_fill_blocks(x: &mut [u32; BLOCK_WORDS], scratch: &mut [u32]) {
    for slot in scratch.chunks_exact_mut(BLOCK_WORDS) {
        romix_fill(x, slot);
    }
}

/// ROMix pseudorandom reads, one native XOR + BlockMix call per block.
#[inline(always)]
fn romix_random_blocks(x: &mut [u32; BLOCK_WORDS], scratch: &[u32], n: usize) {
    let mask = n - 1;

    for _ in 0..n {
        let j = (x[16] as usize) & mask;
        let offset = j * BLOCK_WORDS;

        let v: &[u32; BLOCK_WORDS] =
            scratch[offset..offset + BLOCK_WORDS]
                .try_into()
                .unwrap();

        romix_random(x, v);
    }
}

/// Proof-of-work hash of a Litecoin-family block header: scrypt(1024, 1, 1)
/// with the header as password and salt. Returned like a SHA-256d hash: the
/// 32 bytes are the little-endian 256-bit number compared with the target.
pub fn scrypt_pow(header: &[u8; 80], scratch: &mut [u32]) -> [u8; 32] {
    let mut out = [0u8; 32];
    scrypt(header, header, LOG_N, scratch, &mut out);
    out
}

/// Cycles of the phases of one hash, read from this core's CCOUNT: a wall
/// clock of the core, so interrupts and preemption during a phase count too.
/// All zero off Xtensa.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhaseCycles {
    /// HMAC set-up, initial PBKDF2 and final PBKDF2.
    pub pbkdf2: u32,
    /// ROMix sequential fill (1024 BlockMix, 128 KiB written).
    pub fill: u32,
    /// ROMix pseudorandom reads (1024 BlockMix, 1024 random 128-byte reads).
    pub random: u32,
}

/// V17.0 diagnostics: [`scrypt_pow`] with the cycles of each phase. Same
/// kernels and memory traffic; four counter reads more per hash.
pub fn scrypt_pow_phases(header: &[u8; 80], scratch: &mut [u32]) -> ([u8; 32], PhaseCycles) {
    let n = 1usize << LOG_N;
    assert!(scratch.len() >= BLOCK_WORDS * n, "scrypt work area too small");

    let t0 = cycle_counter();
    let mut bytes = [0u8; 128];
    let hmac = HmacSha256::new(header);
    hmac.pbkdf2_one(header, &mut bytes);
    let mut x = [0u32; BLOCK_WORDS];
    for (word, chunk) in x.iter_mut().zip(bytes.chunks_exact(4)) {
        *word = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
    }
    let scratch = &mut scratch[..n * BLOCK_WORDS];

    let t1 = cycle_counter();
    romix_fill_blocks(&mut x, scratch);
    let t2 = cycle_counter();
    romix_random_blocks(&mut x, scratch, n);
    let t3 = cycle_counter();

    for (chunk, word) in bytes.chunks_exact_mut(4).zip(x) {
        chunk.copy_from_slice(&word.to_le_bytes());
    }
    let mut out = [0u8; 32];
    hmac.pbkdf2_one(&bytes, &mut out);
    let t4 = cycle_counter();

    let phases = PhaseCycles {
        pbkdf2: t1.wrapping_sub(t0).wrapping_add(t4.wrapping_sub(t3)),
        fill: t2.wrapping_sub(t1),
        random: t3.wrapping_sub(t2),
    };
    (out, phases)
}

/// Largest supported log2 of the lookup gap: k = 16, 8 KiB of work area.
pub const MAX_GAP_LOG2: u32 = 4;

/// Words of work area for N = 1024 when only one ROMix block in
/// `1 << gap_log2` is kept (0: the full 128 KiB).
pub const fn scratch_words_for_gap(gap_log2: u32) -> usize {
    SCRATCH_WORDS >> gap_log2
}

/// V17.3 lookup gap, fill: keeps block i only when i is a multiple of k.
/// The chain of BlockMix calls is the one of plain ROMix.
#[inline(always)]
fn romix_fill_gap(x: &mut [u32; BLOCK_WORDS], scratch: &mut [u32], gap_log2: u32) {
    let k = 1usize << gap_log2;
    for slot in scratch.chunks_exact_mut(BLOCK_WORDS) {
        // Saves V[i], then X = BlockMix(X): block i + 1.
        romix_fill(x, slot);
        // Blocks i + 1 .. i + k - 1 are not kept.
        for _ in 1..k {
            block_mix(x);
        }
    }
}

/// V17.3 lookup gap, pseudorandom reads: V[j] is rebuilt from the kept
/// block V[j - j mod k] with j mod k BlockMix calls.
#[inline(always)]
fn romix_random_gap(x: &mut [u32; BLOCK_WORDS], scratch: &[u32], n: usize, gap_log2: u32) {
    let mask = n - 1;
    let below = (1usize << gap_log2) - 1;
    let mut rebuilt = [0u32; BLOCK_WORDS];

    for _ in 0..n {
        let j = (x[16] as usize) & mask;
        let offset = (j >> gap_log2) * BLOCK_WORDS;

        let kept: &[u32; BLOCK_WORDS] =
            scratch[offset..offset + BLOCK_WORDS]
                .try_into()
                .unwrap();

        let steps = j & below;
        if steps == 0 {
            romix_random(x, kept);
        } else {
            rebuilt.copy_from_slice(kept);
            for _ in 0..steps {
                block_mix(&mut rebuilt);
            }
            romix_random(x, &rebuilt);
        }
    }
}

/// scrypt with r = 1 and p = 1 keeping one ROMix block in `1 << gap_log2`
/// (time-memory trade-off; the output is exactly [`scrypt`]'s). `scratch`
/// must hold at least `(32 << log_n) >> gap_log2` words; gap 0 is [`scrypt`].
pub fn scrypt_gap(
    password: &[u8],
    salt: &[u8],
    log_n: u32,
    gap_log2: u32,
    scratch: &mut [u32],
    out: &mut [u8],
) {
    if gap_log2 == 0 {
        scrypt(password, salt, log_n, scratch, out);
        return;
    }
    assert!(gap_log2 <= log_n && gap_log2 <= MAX_GAP_LOG2, "scrypt lookup gap out of range");
    let n = 1usize << log_n;
    let words = (BLOCK_WORDS * n) >> gap_log2;
    assert!(scratch.len() >= words, "scrypt work area too small");
    let mut bytes = [0u8; 128];
    let hmac = HmacSha256::new(password);
    hmac.pbkdf2_one(salt, &mut bytes);
    let mut x = [0u32; BLOCK_WORDS];
    for (word, chunk) in x.iter_mut().zip(bytes.chunks_exact(4)) {
        *word = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
    }
    let scratch = &mut scratch[..words];

    romix_fill_gap(&mut x, scratch, gap_log2);
    romix_random_gap(&mut x, scratch, n, gap_log2);

    for (chunk, word) in bytes.chunks_exact_mut(4).zip(x) {
        chunk.copy_from_slice(&word.to_le_bytes());
    }
    hmac.pbkdf2_one(&bytes, out);
}

/// [`scrypt_pow`] keeping one ROMix block in `1 << gap_log2` (0: plain).
pub fn scrypt_pow_gap(header: &[u8; 80], scratch: &mut [u32], gap_log2: u32) -> [u8; 32] {
    let mut out = [0u8; 32];
    scrypt_gap(header, header, LOG_N, gap_log2, scratch, &mut out);
    out
}

/// [`scrypt_pow_phases`] with a lookup gap (0: plain ROMix).
pub fn scrypt_pow_phases_gap(
    header: &[u8; 80],
    scratch: &mut [u32],
    gap_log2: u32,
) -> ([u8; 32], PhaseCycles) {
    if gap_log2 == 0 {
        return scrypt_pow_phases(header, scratch);
    }
    assert!(gap_log2 <= MAX_GAP_LOG2, "scrypt lookup gap out of range");
    let n = 1usize << LOG_N;
    let words = scratch_words_for_gap(gap_log2);
    assert!(scratch.len() >= words, "scrypt work area too small");

    let t0 = cycle_counter();
    let mut bytes = [0u8; 128];
    let hmac = HmacSha256::new(header);
    hmac.pbkdf2_one(header, &mut bytes);
    let mut x = [0u32; BLOCK_WORDS];
    for (word, chunk) in x.iter_mut().zip(bytes.chunks_exact(4)) {
        *word = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
    }
    let scratch = &mut scratch[..words];

    let t1 = cycle_counter();
    romix_fill_gap(&mut x, scratch, gap_log2);
    let t2 = cycle_counter();
    romix_random_gap(&mut x, scratch, n, gap_log2);
    let t3 = cycle_counter();

    for (chunk, word) in bytes.chunks_exact_mut(4).zip(x) {
        chunk.copy_from_slice(&word.to_le_bytes());
    }
    let mut out = [0u8; 32];
    hmac.pbkdf2_one(&bytes, &mut out);
    let t4 = cycle_counter();

    let phases = PhaseCycles {
        pbkdf2: t1.wrapping_sub(t0).wrapping_add(t4.wrapping_sub(t3)),
        fill: t2.wrapping_sub(t1),
        random: t3.wrapping_sub(t2),
    };
    (out, phases)
}

/// This core's cycle counter (CCOUNT, wraps every ~17.9 s at 240 MHz).
/// Always 0 off Xtensa.
#[inline(always)]
pub fn cycle_counter() -> u32 {
    #[cfg(target_arch = "xtensa")]
    {
        read_ccount()
    }

    #[cfg(not(target_arch = "xtensa"))]
    {
        0
    }
}



// Xtensa V9: startup-only performance profiling.
#[cfg(target_arch = "xtensa")]
#[inline(always)]
fn read_ccount() -> u32 {
    let cycles: u32;

    // SAFETY: reads the Xtensa CPU cycle counter.
    unsafe {
        core::arch::asm!(
            "rsr.ccount {cycles}",
            cycles = out(reg) cycles,
            options(nostack)
        );
    }

    cycles
}

#[cfg(target_arch = "xtensa")]
pub fn profile_cycles(scratch: &mut [u32]) -> [u32; 7] {
    use core::hint::black_box;

    assert!(scratch.len() >= SCRATCH_WORDS);

    const RUNS: u32 = 128;

    let mut salsa_block = [0x12345678u32; 16];
    let mut mix_block = [0x87654321u32; BLOCK_WORDS];

    // Warm up the instruction cache.
    salsa8(&mut salsa_block);
    block_mix(&mut mix_block);

    let t0 = read_ccount();

    for _ in 0..RUNS {
        salsa8(black_box(&mut salsa_block));
    }

    let salsa_cycles = read_ccount()
        .wrapping_sub(t0) / RUNS;

    let t0 = read_ccount();

    for _ in 0..RUNS {
        block_mix(black_box(&mut mix_block));
    }

    let blockmix_cycles = read_ccount()
        .wrapping_sub(t0) / RUNS;

    let header = black_box([0x42u8; 80]);
    let mut bytes = [0u8; 128];
    let mut out = [0u8; 32];

    let t0 = read_ccount();

    let hmac = HmacSha256::new(&header);
    hmac.pbkdf2_one(&header, &mut bytes);

    let initial_cycles = read_ccount()
        .wrapping_sub(t0);

    let mut x = [0u32; BLOCK_WORDS];

    for (word, chunk) in x.iter_mut()
        .zip(bytes.chunks_exact(4))
    {
        *word = u32::from_le_bytes(
            chunk.try_into().unwrap()
        );
    }

    let scratch = &mut scratch[..SCRATCH_WORDS];

    let t0 = read_ccount();

    for slot in scratch.chunks_exact_mut(BLOCK_WORDS) {
        romix_fill(&mut x, slot);
    }

    let fill_cycles = read_ccount()
        .wrapping_sub(t0);

    let n = 1usize << LOG_N;
    let mask = n - 1;

    let t0 = read_ccount();

    for _ in 0..n {
        let j = (x[16] as usize) & mask;
        let offset = j * BLOCK_WORDS;

        let v: &[u32; BLOCK_WORDS] =
            scratch[offset..offset + BLOCK_WORDS]
                .try_into()
                .unwrap();

        romix_random(&mut x, v);
    }

    let random_cycles = read_ccount()
        .wrapping_sub(t0);

    let t0 = read_ccount();

    for (chunk, word) in bytes.chunks_exact_mut(4)
        .zip(x)
    {
        chunk.copy_from_slice(&word.to_le_bytes());
    }

    hmac.pbkdf2_one(&bytes, &mut out);

    black_box(out);

    let final_cycles = read_ccount()
        .wrapping_sub(t0);

    let t0 = read_ccount();

    let hash = scrypt_pow(&header, scratch);
    black_box(hash);

    let total_cycles = read_ccount()
        .wrapping_sub(t0);

    [
        salsa_cycles,
        blockmix_cycles,
        initial_cycles,
        fill_cycles,
        random_cycles,
        final_cycles,
        total_cycles,
    ]
}

/// Runtime cryptographic validation before starting Scrypt mining.
pub fn self_test(scratch: &mut [u32]) -> Result<(), &'static str> {
    self_test_gap(scratch, 0)
}

/// [`self_test`] of the engine that keeps one ROMix block in
/// `1 << gap_log2`: the scrypt checks run through that very code path.
pub fn self_test_gap(scratch: &mut [u32], gap_log2: u32) -> Result<(), &'static str> {
    if gap_log2 > MAX_GAP_LOG2 {
        return Err("lookup gap out of range");
    }
    if scratch.len() < scratch_words_for_gap(gap_log2) {
        return Err("scratch too small");
    }

    // Test every rotation used by Salsa20/8.
    let mut value = 0x12345678u32;

    for _ in 0..256 {
        let x = core::hint::black_box(value);

        if scrypt_rotate::<7>(x) != x.rotate_left(7)
            || scrypt_rotate::<9>(x) != x.rotate_left(9)
            || scrypt_rotate::<13>(x) != x.rotate_left(13)
            || scrypt_rotate::<18>(x) != x.rotate_left(18)
        {
            return Err("native rotations");
        }

        value = value.wrapping_mul(1664525)
            .wrapping_add(1013904223);
    }

    // Salsa20/8 RFC7914.
    let input: [u8; 64] = [0x7e, 0x87, 0x9a, 0x21, 0x4f, 0x3e, 0xc9, 0x86, 0x7c, 0xa9, 0x40, 0xe6, 0x41, 0x71, 0x8f, 0x26, 0xba, 0xee, 0x55, 0x5b, 0x8c, 0x61, 0xc1, 0xb5, 0x0d, 0xf8, 0x46, 0x11, 0x6d, 0xcd, 0x3b, 0x1d, 0xee, 0x24, 0xf3, 0x19, 0xdf, 0x9b, 0x3d, 0x85, 0x14, 0x12, 0x1e, 0x4b, 0x5a, 0xc5, 0xaa, 0x32, 0x76, 0x02, 0x1d, 0x29, 0x09, 0xc7, 0x48, 0x29, 0xed, 0xeb, 0xc6, 0x8d, 0xb8, 0xb8, 0xc2, 0x5e];
    let expected: [u8; 64] = [0xa4, 0x1f, 0x85, 0x9c, 0x66, 0x08, 0xcc, 0x99, 0x3b, 0x81, 0xca, 0xcb, 0x02, 0x0c, 0xef, 0x05, 0x04, 0x4b, 0x21, 0x81, 0xa2, 0xfd, 0x33, 0x7d, 0xfd, 0x7b, 0x1c, 0x63, 0x96, 0x68, 0x2f, 0x29, 0xb4, 0x39, 0x31, 0x68, 0xe3, 0xc9, 0xe6, 0xbc, 0xfe, 0x6b, 0xc5, 0xb7, 0xa0, 0x6d, 0x96, 0xba, 0xe4, 0x24, 0xcc, 0x10, 0x2c, 0x91, 0x74, 0x5c, 0x24, 0xad, 0x67, 0x3d, 0xc7, 0x61, 0x8f, 0x81];

    let mut block = [0u32; 16];

    for (word, chunk) in block.iter_mut()
        .zip(input.chunks_exact(4))
    {
        *word = u32::from_le_bytes(
            chunk.try_into().unwrap()
        );
    }

    salsa8(&mut block);

    for (word, chunk) in block.iter()
        .zip(expected.chunks_exact(4))
    {
        if word.to_le_bytes() != chunk {
            return Err("Salsa20/8 RFC7914");
        }
    }

    // Scrypt RFC7914, N=16, r=1, p=1.
    let mut out = [0u8; 64];

    scrypt_gap(b"", b"", 4, gap_log2, scratch, &mut out);

    if out != [0x77, 0xd6, 0x57, 0x62, 0x38, 0x65, 0x7b, 0x20, 0x3b, 0x19, 0xca, 0x42, 0xc1, 0x8a, 0x04, 0x97, 0xf1, 0x6b, 0x48, 0x44, 0xe3, 0x07, 0x4a, 0xe8, 0xdf, 0xdf, 0xfa, 0x3f, 0xed, 0xe2, 0x14, 0x42, 0xfc, 0xd0, 0x06, 0x9d, 0xed, 0x09, 0x48, 0xf8, 0x32, 0x6a, 0x75, 0x3a, 0x0f, 0xc8, 0x1f, 0x17, 0xe8, 0xd3, 0xe0, 0xfb, 0x2e, 0x0d, 0x36, 0x28, 0xcf, 0x35, 0xe2, 0x0c, 0x38, 0xd1, 0x89, 0x06] {
        return Err("Scrypt RFC7914");
    }

    // Litecoin genesis, full N=1024.
    let mut header = [0u8; 80];
    let mut merkle: [u8; 32] = [0x97, 0xdd, 0xfb, 0xba, 0xe6, 0xbe, 0x97, 0xfd, 0x6c, 0xdf, 0x3e, 0x7c, 0xa1, 0x32, 0x32, 0xa3, 0xaf, 0xff, 0x23, 0x53, 0xe2, 0x9b, 0xad, 0xfa, 0xb7, 0xf7, 0x30, 0x11, 0xed, 0xd4, 0xce, 0xd9];
    merkle.reverse();

    header[..4].copy_from_slice(&1u32.to_le_bytes());
    header[36..68].copy_from_slice(&merkle);
    header[68..72].copy_from_slice(
        &1317972665u32.to_le_bytes()
    );
    header[72..76].copy_from_slice(
        &0x1e0ffff0u32.to_le_bytes()
    );
    header[76..80].copy_from_slice(
        &2084524493u32.to_le_bytes()
    );

    let mut hash = scrypt_pow_gap(&header, scratch, gap_log2);
    hash.reverse();

    if hash != [0x00, 0x00, 0x05, 0x0c, 0x34, 0xa6, 0x4b, 0x41, 0x5b, 0x6b, 0x15, 0xb3, 0x7f, 0x22, 0x16, 0x63, 0x4b, 0x5b, 0x16, 0x69, 0xcb, 0x9a, 0x2e, 0x38, 0xd7, 0x6f, 0x72, 0x13, 0xb0, 0x67, 0x1e, 0x00] {
        return Err("Litecoin genesis PoW");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_variant_matches_scrypt_pow() {
        let mut scratch = vec![0u32; SCRATCH_WORDS];
        let mut header = [0u8; 80];
        for (i, b) in header.iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(37).wrapping_add(11);
        }
        let plain = scrypt_pow(&header, &mut scratch);
        let (timed, phases) = scrypt_pow_phases(&header, &mut scratch);
        assert_eq!(plain, timed);
        assert_eq!(phases, PhaseCycles::default());
    }

    #[test]
    fn lookup_gap_matches_plain_scrypt() {
        // RFC 7914 vector (N = 16) through every gap, down to one kept block.
        for gap in 0..=MAX_GAP_LOG2 {
            let mut scratch = vec![0u32; (32 << 4) >> gap];
            let mut out = [0u8; 64];
            scrypt_gap(b"", b"", 4, gap, &mut scratch, &mut out);
            assert_eq!(
                hex(&out),
                "77d6576238657b203b19ca42c18a0497f16b4844e3074ae8dfdffa3fede21442\
                 fcd0069ded0948f8326a753a0fc81f17e8d3e0fb2e0d3628cf35e20c38d18906",
                "gap {gap}"
            );
        }
        // N = 1024 headers: same hash and phases variant as plain scrypt_pow.
        let mut full = vec![0u32; SCRATCH_WORDS];
        for seed in 0..3u8 {
            let mut header = [0u8; 80];
            for (i, b) in header.iter_mut().enumerate() {
                *b = (i as u8).wrapping_mul(29).wrapping_add(seed.wrapping_mul(71));
            }
            let plain = scrypt_pow(&header, &mut full);
            for gap in 1..=MAX_GAP_LOG2 {
                let mut small = vec![0u32; scratch_words_for_gap(gap)];
                assert_eq!(scrypt_pow_gap(&header, &mut small, gap), plain, "gap {gap}");
                assert_eq!(scrypt_pow_phases_gap(&header, &mut small, gap).0, plain, "gap {gap}");
            }
        }
    }

    #[test]
    fn self_test_covers_every_gap() {
        for gap in 0..=MAX_GAP_LOG2 {
            let mut scratch = vec![0u32; scratch_words_for_gap(gap)];
            assert_eq!(self_test_gap(&mut scratch, gap), Ok(()), "gap {gap}");
        }
        let mut short = vec![0u32; scratch_words_for_gap(3) - 1];
        assert_eq!(self_test_gap(&mut short, 3), Err("scratch too small"));
        assert_eq!(self_test_gap(&mut short, MAX_GAP_LOG2 + 1), Err("lookup gap out of range"));
    }

    #[test]
    fn runtime_self_test() {
        let mut scratch = vec![0u32; SCRATCH_WORDS];
        assert_eq!(self_test(&mut scratch), Ok(()));
    }


    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn pbkdf2_rfc7914_vector() {
        let mut out = [0u8; 64];
        pbkdf2_one(b"passwd", b"salt", &mut out);
        assert_eq!(
            hex(&out),
            "55ac046e56e3089fec1691c22544b605f94185216dde0465e68b9d57c20dacbc\
             49ca9cccf179b645991664b39d77ef317c71b845b1e30bd509112041d3a19783"
        );
    }

    #[test]
    fn salsa8_rfc7914_vector() {
        let input = "7e879a214f3ec9867ca940e641718f26baee555b8c61c1b50df846116dcd3b1d\
                     ee24f319df9b3d8514121e4b5ac5aa3276021d2909c74829edebc68db8b8c25e";
        let mut block = [0u32; 16];
        for (i, word) in block.iter_mut().enumerate() {
            let byte = |k: usize| u8::from_str_radix(&input[2 * (4 * i + k)..2 * (4 * i + k) + 2], 16).unwrap();
            *word = u32::from_le_bytes([byte(0), byte(1), byte(2), byte(3)]);
        }
        salsa8(&mut block);
        let out: Vec<u8> = block.iter().flat_map(|w| w.to_le_bytes()).collect();
        assert_eq!(
            hex(&out),
            "a41f859c6608cc993b81cacb020cef05044b2181a2fd337dfd7b1c6396682f29\
             b4393168e3c9e6bcfe6bc5b7a06d96bae424cc102c91745c24ad673dc7618f81"
        );
    }

    #[test]
    fn scrypt_rfc7914_vector_with_r1() {
        let mut scratch = vec![0u32; 32 << 4];
        let mut out = [0u8; 64];
        scrypt(b"", b"", 4, &mut scratch, &mut out);
        assert_eq!(
            hex(&out),
            "77d6576238657b203b19ca42c18a0497f16b4844e3074ae8dfdffa3fede21442\
             fcd0069ded0948f8326a753a0fc81f17e8d3e0fb2e0d3628cf35e20c38d18906"
        );
    }

    /// Litecoin's genesis block. Its identifier is the SHA-256d of the header, its
    /// proof of work the scrypt hash, which must fall under the target of `bits`.
    #[test]
    fn litecoin_genesis_proof_of_work() {
        let mut header = [0u8; 80];
        header[..4].copy_from_slice(&1u32.to_le_bytes());
        let mut merkle = [0u8; 32];
        for (i, byte) in merkle.iter_mut().enumerate() {
            let shown = "97ddfbbae6be97fd6cdf3e7ca13232a3afff2353e29badfab7f73011edd4ced9";
            *byte = u8::from_str_radix(&shown[2 * (31 - i)..2 * (31 - i) + 2], 16).unwrap();
        }
        header[36..68].copy_from_slice(&merkle);
        header[68..72].copy_from_slice(&1317972665u32.to_le_bytes());
        header[72..76].copy_from_slice(&0x1e0ffff0u32.to_le_bytes());
        header[76..80].copy_from_slice(&2084524493u32.to_le_bytes());
        let mut id = crate::sha256::sha256d(&header);
        id.reverse();
        assert_eq!(hex(&id), "12a765e31ffd4059bada1e25190f6e98c99d9714d334efa41a195a7e7e04bfe2");
        let mut scratch = vec![0u32; SCRATCH_WORDS];
        let mut hash = scrypt_pow(&header, &mut scratch);
        hash.reverse();
        assert_eq!(hex(&hash), "0000050c34a64b415b6b15b37f2216634b5b1669cb9a2e38d76f7213b0671e00");
        // bits 0x1e0ffff0: the target is 0x0ffff0 followed by 27 zero bytes, so the
        // 32-byte hash starts with two zero bytes and a third one under 0x0f.
        assert!(hash[..2] == [0, 0] && hash[2] < 0x0f);
        // In pool units the genesis network difficulty is 16 (0.000244 in Core's).
        hash.reverse();
        let network = crate::work::difficulty_from_bits_for(crate::work::Algo::Scrypt, 0x1e0ffff0);
        assert!((network - 16.0).abs() < 0.01, "{network}");
        assert!(crate::work::hash_difficulty_for(crate::work::Algo::Scrypt, &hash) > network);
    }
}
