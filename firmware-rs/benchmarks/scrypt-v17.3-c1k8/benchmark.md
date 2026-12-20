# Scrypt benchmark v17.3-c1k8

- Status: **complete** — V17.3 c1k8 : scrypt0 Core 1 en SRAM k=8 (16 Kio), scrypt1 Core 0 en PSRAM
- Firmware: 3.0.0-beta.1, boot ee99a3fe, uptime at start 120 s
- Duration: 600.05 s, interval 10 s, 34032 hashes
- **Average: 56.72 H/s** ((final total_hashes - initial total_hashes) / (final - initial time.monotonic()))
- Intervals: median 57.57, min 43.19, max 59.26 H/s (60 intervals, 0 below 40 H/s)
- Temperature: mean 47.8 °C, max 48 °C
- Pool: 1/61 readings disconnected, sessions +1, failovers +0, jobs +16, shares {'accepted': 0, 'rejected': 0}
- Memory (minimum seen): {"internal_free": 86199, "internal_largest": 69632, "internal_min_free": 82459, "psram_free": 1864232, "psram_largest": 1835008}, total heap 1927964
- task_failures: [0] (hard-coded to 0 in app/src/web.rs: not a measurement)
- HTTP errors: 0

| Worker | H/s | cycles/hash | batch duty | fill avg | fill min | random avg | random min | PBKDF2 avg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| scrypt0 | 25.65 | 9303781 | 0.994 | 1620277 | 1613159 | 7436004 | 7038902 | 213490 |
| scrypt1 | 31.06 | 7682297 | 0.994 | 4039627 | 3679600 | 3180996 | 2837513 | 463792 |

Cycles are CCOUNT wall cycles of the worker's core: interrupts and preemption included.
Note: total_hashes moves by 16-hash batches and is updated once a second on the device.
