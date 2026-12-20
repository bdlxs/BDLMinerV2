# Scrypt benchmark v17.0-dual

- Status: **complete** — V17.0 dual, noyau V16.2 + instrumentation, premier boot après flash
- Firmware: 3.0.0-beta.1, boot aaffb4f3, uptime at start 229 s
- Duration: 600.04 s, interval 10 s, 27312 hashes
- **Average: 45.52 H/s** ((final total_hashes - initial total_hashes) / (final - initial time.monotonic()))
- Intervals: median 46.37, min 36.85, max 48.27 H/s (60 intervals, 1 below 40 H/s)
- Temperature: mean 45.5 °C, max 46 °C
- Pool: 0/61 readings disconnected, sessions +1, failovers +0, jobs +14, shares {'accepted': 0, 'rejected': 0}
- Memory (minimum seen): {"internal_free": 102431, "internal_largest": 86016, "internal_min_free": 98875, "psram_free": 1732980, "psram_largest": 1703936}, total heap 1812620
- task_failures: [0] (hard-coded to 0 in app/src/web.rs: not a measurement)
- HTTP errors: 0

| Worker | H/s | cycles/hash | batch duty | fill avg | fill min | random avg | random min | PBKDF2 avg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| scrypt0 | 27.70 | 8622117 | 0.995 | 4310296 | 3625555 | 4094431 | 3273454 | 228683 |
| scrypt1 | 17.84 | 13401154 | 0.996 | 6473691 | 5269764 | 5935888 | 4592514 | 1015881 |

Cycles are CCOUNT wall cycles of the worker's core: interrupts and preemption included.
Note: total_hashes moves by 16-hash batches and is updated once a second on the device.
