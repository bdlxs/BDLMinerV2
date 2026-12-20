# Scrypt benchmark v17.0-core0

- Status: **complete** — V17.0 mode B, scrypt1 seul sur Core 0
- Firmware: 3.0.0-beta.1, boot 33b43b4c, uptime at start 122 s
- Duration: 600.05 s, interval 10 s, 18912 hashes
- **Average: 31.52 H/s** ((final total_hashes - initial total_hashes) / (final - initial time.monotonic()))
- Intervals: median 31.99, min 25.53, max 33.62 H/s (60 intervals, 0 below 20 H/s)
- Temperature: mean 44.3 °C, max 45 °C
- Pool: 0/61 readings disconnected, sessions +1, failovers +0, jobs +16, shares {'accepted': 0, 'rejected': 0}
- Memory (minimum seen): {"internal_free": 108367, "internal_largest": 94208, "internal_min_free": 104423, "psram_free": 1861308, "psram_largest": 1835008}, total heap 1946088
- task_failures: [0] (hard-coded to 0 in app/src/web.rs: not a measurement)
- HTTP errors: 0

| Worker | H/s | cycles/hash | batch duty | fill avg | fill min | random avg | random min | PBKDF2 avg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| scrypt1 | 31.49 | 7586106 | 0.995 | 3951066 | 3667362 | 3128707 | 2821931 | 473333 |

Cycles are CCOUNT wall cycles of the worker's core: interrupts and preemption included.
Note: total_hashes moves by 16-hash batches and is updated once a second on the device.
