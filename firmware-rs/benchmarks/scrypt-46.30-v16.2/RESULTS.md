# BDLMiner V3 - Scrypt V16.2

Date: 2026-12-16
Firmware: 3.0.0-beta.1
Device: M5StickC Plus2
Language: Rust + Xtensa assembly

## Hardware

- CPU: ESP32 dual-core 240 MHz
- Flash: 8 MB / 80 MHz
- PSRAM: 2 MB / 80 MHz
- Scratchpad: 128 KiB per worker
- Scrypt batch: 16

## Benchmark

- Duration: 300 seconds
- Average hashrate: 46.30 H/s
- Peak hashrate: 47.69 H/s
- Initial hashrate: 18.99 H/s
- Improvement: +143.80%
- Temperature: 47-49 C
- Task failures: 0

## Pool validation

- Pool: eu.altpool.eu:3433
- Pool difficulty: 8
- Accepted shares: 1
- Rejected shares: 0
- Best share difficulty: 724
- Acceptance rate: 100%

## CPU profiling

- Salsa20/8: 703 cycles
- BlockMix: 1568 cycles
- PBKDF2 initial: 150716 cycles
- ROMix fill: 3639243 cycles
- ROMix random: 2924333 cycles
- PBKDF2 final: 235905 cycles
- Scrypt total: 6943997 cycles

## Validation

- 94 Rust tests passed
- Host Clippy passed
- ESP32 Clippy passed
- Native rotations: PASS
- Salsa20/8 RFC7914: PASS
- Scrypt RFC7914: PASS
- Litecoin genesis PoW: PASS
- Real pool share: ACCEPTED

## Pending

- 24-hour stability test
- Reward credit verification
- Scrypt dashboard statistics corrections
- Target: 50 H/s
