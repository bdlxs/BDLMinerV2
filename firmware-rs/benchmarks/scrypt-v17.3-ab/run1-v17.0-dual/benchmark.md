# Scrypt benchmark ab-run1-v17.0-dual

- Status: **complete** — A/B run 1 : V17.0 dual (référence), reflash 15:01
- Firmware: 3.0.0-beta.1, boot c97e4a8a, uptime at start 123 s
- Duration: 1800.05 s, interval 10 s, 82224 hashes
- **Average: 45.68 H/s** ((final total_hashes - initial total_hashes) / (final - initial time.monotonic()))
- Intervals: median 46.35, min 34.93, max 48.97 H/s (180 intervals, 2 below 40 H/s)
- Temperature: mean 46.6 °C, max 47 °C
- Pool: 0/181 readings disconnected, sessions +1, failovers +0, jobs +44, shares {'accepted': 2, 'rejected': 0}
- Memory (minimum seen): {"internal_free": 102027, "internal_largest": 81920, "internal_min_free": 97903, "psram_free": 1731204, "psram_largest": 1703936}, total heap 1809492
- task_failures: [0] (hard-coded to 0 in app/src/web.rs: not a measurement)
- HTTP errors: 0

| Worker | H/s | cycles/hash | batch duty | fill avg | fill min | random avg | random min | PBKDF2 avg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| scrypt0 | 27.76 | 8619907 | 0.997 | 4306071 | 3635428 | 4073352 | 3272578 | 231746 |
| scrypt1 | 17.90 | 13375466 | 0.998 | 6562112 | 3926035 | 5905637 | 3024143 | 1015092 |

Cycles are CCOUNT wall cycles of the worker's core: interrupts and preemption included.
Note: total_hashes moves by 16-hash batches and is updated once a second on the device.
