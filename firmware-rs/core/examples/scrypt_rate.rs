//! Measures the scrypt (N = 1024) rate of this machine: `cargo run --release --example scrypt_rate`.
use bdlminer_core::scrypt::{scrypt_pow, SCRATCH_WORDS};
use std::time::Instant;

fn main() {
    let mut scratch = vec![0u32; SCRATCH_WORDS];
    let mut header = [0u8; 80];
    let start = Instant::now();
    let mut count = 0u32;
    while start.elapsed().as_secs_f64() < 2.0 {
        header[76..80].copy_from_slice(&count.to_le_bytes());
        std::hint::black_box(scrypt_pow(&header, &mut scratch));
        count += 1;
    }
    println!("{:.0} H/s", f64::from(count) / start.elapsed().as_secs_f64());
}
