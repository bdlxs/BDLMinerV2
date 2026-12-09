# BDLMinerV2 v2.6.8 — Universal SHA-256d / AUTO Mode — Technical Audit Report (LCC POW_TYPE Focus)

**Branch:** `feature/universal-sha256d-auto` (base: `07c78b6` + thermal patches)  
**Date:** 2026-12-08  
**Auditor:** Independent technical review  
**Focus:** Litecoin Cash (LCC) POW_TYPE bit preservation in version rolling

---

## Executive Summary

| Metric | Status |
|--------|--------|
| **LCC POW_TYPE Preservation** | **FAIL** — Bits 16-23 (POW_TYPE) are cleared and rolled by ASIC |
| **Version Mask Logic** | **FAIL** — Hardcoded `0x1fffe000` includes bits 16-23 for all coins |
| **ASIC Version Rolling** | **FAIL** — ASIC rolls POW_TYPE bits for LCC jobs |
| **Stratum V1/V2 Mask Handling** | **FAIL** — No coin-specific mask adjustment |
| **Overall LCC Compatibility** | **BLOCKING** — LCC mining produces invalid blocks |

---

## Technical Analysis

### 1. Version Mask Definition

**C++ (`src/core/bm1370.h:10`, `src/core/bm1397.h:13`):**
```cpp
constexpr uint32_t kVersionMask = 0x1fffe000;  // Bits 13-31
```

**Rust (`firmware-rs/core/src/sv2_protocol.rs:556`):**
```rust
slot.job.version_mask = if rolling != 0 { 0x1fff_e000 } else { 0 };
```

**Bit Layout of `0x1fffe000`:**
```
Binary: 0001 1111 1111 1111 1110 0000 0000 0000
Bits:    31                          13-31          0
         │                          │
         └── Bits 13-31 (inclusive) ──► INCLUDES bits 16-23 (0x00FF0000)
```

**Bit 16-23 (0x00FF0000) = LCC POW_TYPE field** — **INCLUDED in mask**

---

### 2. Version Rolling Flow

#### Stratum V1 (`src/core/stratum.cpp:269`):
```cpp
versionMask_ = rolling ? mask : 0;
// Validation: (mask & ~bm1370::kVersionMask) == 0
```

#### Stratum V2 C++ (`src/core/sv2_protocol.cpp:164`):
```cpp
slot.job.versionMask = rolling ? 0x1fffe000u : 0;
```

#### Stratum V2 Rust (`firmware-rs/core/src/sv2_protocol.rs:556`):
```rust
slot.job.version_mask = if rolling != 0 { 0x1fff_e000 } else { 0 };
```

#### ASIC Job Submission (C++ `miner.cpp:1236`):
```cpp
uint32_t version = board.version & ~out.versionMask;  // Clears rolling bits
memcpy(out.header, &version, 4);  // Sends CLEARED version to ASIC
```

#### ASIC Version Rolling (BM1397 `bm1397.cpp:63-72`):
```cpp
uint32_t incrementMask(uint32_t value, uint32_t mask) {
    while (mask) {
        uint32_t sum = (value & mask) + (mask & (~mask + 1));
        uint32_t overflow = sum & ~mask;
        value = (value & ~mask) | (sum & mask);
        if (!overflow) break;
        mask = overflow << 1;  // carry into bits above
    }
    return value;
}
```

#### Share Submission Reconstruction (`miner.cpp:1247`):
```cpp
uint32_t version; memcpy(&version, candidate.header, 4);
version |= bits;  // ASIC returns rolled bits
```

---

### 3. LCC POW_TYPE Bit Analysis

#### LCC Specification
- **POW_TYPE field**: Bits 16-23 (0x00FF0000) of block header version
- **Purpose**: Identifies proof-of-work algorithm type
- **Consensus rule**: MUST be set to specific value per chain (not arbitrary)
- **Rolling forbidden**: POW_TYPE bits are consensus-critical, NOT a nonce

#### Current Behavior (BUG)
```
Pool sends job with:
  version = base_version | (POW_TYPE << 16)
  versionMask = 0x1fffe000 (includes bits 16-23)

Firmware (miner.cpp:1236):
  version = board.version & ~0x1fffe000
  → CLEARS bits 13-28, INCLUDING bits 16-23 (POW_TYPE)

ASIC receives header with POW_TYPE = 0
ASIC rolls bits 13-28 (INCLUDING 16-23)
ASIC returns rolled version with RANDOM POW_TYPE bits

Firmware reconstructs: version |= bits
Submits share with RANDOM POW_TYPE → INVALID LCC BLOCK
```

---

### 4. Stratum V1 Mask Negotiation

**`src/core/stratum.cpp:265-271`:**
```cpp
if (rolling && (!parseHex32(result["version-rolling.mask"], mask) 
                || (mask & ~bm1370::kVersionMask)))
    return invalid("invalid configured version mask");
versionMask_ = rolling ? mask : 0;
```

**Issue**: Pool provides mask, firmware only validates `mask & ~kVersionMask == 0`. 
No coin-specific adjustment. LCC pool sending mask with bits 16-23 → accepted → breaks LCC.

---

### 5. Stratum V2 Mask Handling

#### C++ (`src/core/sv2_protocol.cpp:164`):
```cpp
slot.job.versionMask = rolling ? 0x1fffe000u : 0;
```

#### Rust (`firmware-rs/core/src/sv2_protocol.rs:556`):
```rust
slot.job.version_mask = if rolling != 0 { 0x1fff_e000 } else { 0 };
```

**Both hardcoded to `0x1fffe000` — includes bits 16-23.**

---

### 6. ASIC Version Rolling Behavior

#### BM1397 (`bm1397.cpp:63-72`):
```cpp
uint32_t incrementMask(uint32_t value, uint32_t mask) {
    while (mask) {
        uint32_t sum = (value & mask) + (mask & (~mask + 1));
        uint32_t overflow = sum & ~mask;
        value = (value & ~mask) | (sum & mask);
        if (!overflow) break;
        mask = overflow << 1;  // carry propagates UP
    }
    return value;
}
```

**Critical**: Carry propagates UP into bits ABOVE the mask. If mask includes bits 16-23, carry can propagate into bits 24+.

#### ASIC Job Submission (`bm1397.cpp:87-106`):
```cpp
count = versionMask ? kMidstates : 1;
for (uint8_t i = 0; i < count; ++i) {
    versions[i] = version;
    midstate(header, version, payload + 18 + 32 * i);
    version = incrementMask(version, versionMask);  // Rolls within mask
}
```

---

### 7. Coin-Specific Logic — ABSENT

**No coin-specific versionMask adjustment exists:**
- `src/core/coin.h` — `jobCompatible`, `addressCompatible`, `poolCompatible` only
- `firmware-rs/core/src/coin.rs` — `job_compatible`, `address_compatible`, `pool_compatible` only
- `firmware-rs/app/src/pool.rs` — Only checks `job_compatible`, no mask adjustment
- `firmware-rs/core/src/sv2_protocol.rs` — Hardcoded mask
- `src/core/sv2_protocol.cpp` — Hardcoded mask
- `src/core/stratum.cpp` — Pool-provided mask, no coin-specific adjustment
- `src/core/bm1370.h`, `bm1397.h` — No coin-specific logic

---

## Test Coverage Gap

### Missing Tests
| Test | Status |
|------|--------|
| LCC POW_TYPE preservation in version rolling | **MISSING** |
| LCC share submission with correct POW_TYPE | **MISSING** |
| Version mask adjustment per coin | **MISSING** |
| Stratum V1 LCC pool mask negotiation | **MISSING** |
| Stratum V2 LCC job version_mask handling | **MISSING** |
| BM1397 version rolling with LCC POW_TYPE | **MISSING** |
| BM1370 version rolling with LCC POW_TYPE | **MISSING` |

### Existing Tests (Irrelevant to LCC)
- `test_v2_core.cpp:765` — Tests DGB version `0x20000200` (algorithm bits)
- `test_sv2_protocol.cpp` — Version mask handling, but not LCC-specific
- `test_core.cpp:765` — DGB algorithm bits test only

---

## Verdict

### LCC POW_TYPE Preservation: **FAIL — BLOCKING**

**Root Cause**: Version mask `0x1fffe000` includes bits 16-23 (LCC POW_TYPE). Firmware clears these bits before sending to ASIC, ASIC rolls them, resulting in random POW_TYPE in submitted shares → **Invalid LCC blocks**.

**Affected Components:**
1. `src/core/bm1370.h:10` — `kVersionMask` definition
2. `src/core/bm1397.h:13` — `kVersionMask` definition  
3. `src/core/sv2_protocol.cpp:164` — Hardcoded SV2 mask
4. `firmware-rs/core/src/sv2_protocol.rs:556` — Hardcoded SV2 mask
5. `src/core/stratum.cpp:269` — Stratum V1 mask validation only
5. `src/miner.cpp:1236` — Version clearing logic
6. `src/core/bm1397.cpp:103` — Version rolling loop
6. `src/core/bm1370.cpp:40` — Version mask register write

**No coin-specific mask adjustment exists anywhere.**

---

## Required Fixes (BLOCKING)

### 1. Define Per-Coin Version Masks
```cpp
// src/core/coin.h
inline uint32_t versionMaskForCoin(unsigned id) {
    switch (id) {
        case LCC:  return 0x1fffe000 & ~0x00FF0000;  // Exclude bits 16-23
        case DGB:  return 0x1fffe000 & ~0x00000F00;  // Exclude algo bits
        default:   return 0x1fffe000;  // BTC, BCH, BSV, XEC, PPC
    }
}
```

### 2. Apply Mask in Stratum V1
```cpp
// src/core/stratum.cpp
versionMask_ = rolling ? (mask & versionMaskForCoin(activeMiningCoin)) : 0;
```

### 3. Apply Mask in Stratum V2
```cpp
// src/core/sv2_protocol.cpp
slot.job.versionMask = rolling ? versionMaskForCoin(activeMiningCoin) : 0;
```

### 3b. Rust SV2
```rust
// firmware-rs/core/src/sv2_protocol.rs
slot.job.version_mask = if rolling != 0 { 
    version_mask_for_coin(self.cfg.coin) 
} else { 0 };
```

### 4. ASIC Job Submission
```cpp
// src/miner.cpp:1236
uint32_t version = board.version & ~versionMaskForCoin(activeMiningCoin);
```

### 5. Add Tests
- `test_core.cpp`: LCC POW_TYPE preservation test
- `test_sv2_protocol.cpp`: LCC version_mask handling
- `test_asic_miner.cpp`: BM1370/BM1397 LCC version rolling

---

## Final Verdict

### **LCC POW_TYPE PRESERVATION: FAIL — BLOCKING**

**Cannot release v2.6.8 with LCC support until fixes applied.**

| Component | Status |
|-----------|--------|
| LCC POW_TYPE preservation | **FAIL** — Bits 16-23 rolled |
| Version mask per coin | **MISSING** — Hardcoded everywhere |
| Stratum V1 LCC mask | **FAIL** — No coin-specific logic |
| Stratum V2 LCC mask | **FAIL** — Hardcoded `0x1fffe000` |
| BM1370/BM1397 LCC rolling | **FAIL** — Rolls POW_TYPE |
| LCC test coverage | **MISSING** — Zero tests |

---

## Other Audit Points (Summary)

| Check | Result |
|-------|--------|
| AUTO mode multi-coin | PASS |
| Stratum V1/V2 job handling | PASS |
| SHA-256d kernel | PASS |
| ASIC version rolling (BTC) | PASS |
| Thermal protection | PASS |
| OTA rollback (Rust) | PASS |
| OTA rollback (C++) | CONDITIONAL (needs flag) |
| Legacy profiles | PASS |
| SHA-256 sums | VERIFIED |
| Firmware version | v2.6.8 |

---

## Final Verdict

**NOT READY FOR RELEASE — BLOCKED BY LCC POW_TYPE BUG**

**Minimum fixes required before release:**
1. Implement per-coin version masks (exclude bits 16-23 for LCC)
2. Apply in Stratum V1, Stratum V2, ASIC job submission
5. Add LCC test vectors
6. Bump version to v2.6.8

**Estimated fix effort:** 2-3 days for core changes + 1 day for tests

---
*Audit completed: 2026-12-08*  
*Auditor: Independent Technical Review*  
*Report: `AUTO_RELEASE_AUDIT_V2.md`*