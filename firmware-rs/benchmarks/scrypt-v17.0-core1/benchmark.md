# Scrypt benchmark v17.0-core1

- Status: **complete** — V17.0 mode A, scrypt0 seul sur Core 1
- Firmware: 3.0.0-beta.1, boot 81a669dd, uptime at start 123 s
- Duration: 600.04 s, interval 10 s, 21152 hashes
- **Average: 35.25 H/s** ((final total_hashes - initial total_hashes) / (final - initial time.monotonic()))
- Intervals: median 35.21, min 28.80, max 36.83 H/s (60 intervals, 0 below 20 H/s)
- Temperature: mean 44.8 °C, max 45 °C
- Pool: 0/61 readings disconnected, sessions +1, failovers +0, jobs +13, shares {'accepted': 0, 'rejected': 0}
- Memory (minimum seen): {"internal_free": 116143, "internal_largest": 98304, "internal_min_free": 112103, "psram_free": 1865516, "psram_largest": 1835008}, total heap 1958060
- task_failures: [0] (hard-coded to 0 in app/src/web.rs: not a measurement)
- HTTP errors: 0

| Worker | H/s | cycles/hash | batch duty | fill avg | fill min | random avg | random min | PBKDF2 avg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| scrypt0 | 35.22 | 6775405 | 0.994 | 3636146 | 3492427 | 2927203 | 2721057 | 201392 |

Cycles are CCOUNT wall cycles of the worker's core: interrupts and preemption included.
Note: total_hashes moves by 16-hash batches and is updated once a second on the device.
