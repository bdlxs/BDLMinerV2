# Scrypt benchmark v17.3-c1k8-https-tx8

- Status: **complete** — c1k8 + HTTPS + 8 static WiFi TX buffers
- Firmware: 3.0.0-beta.1, boot 5c9f401d, uptime at start 122 s
- Duration: 1800.05 s, interval 10 s, 99952 hashes
- **Average: 55.53 H/s** ((final total_hashes - initial total_hashes) / (final - initial time.monotonic()))
- Intervals: median 56.01, min 43.11, max 59.86 H/s (180 intervals, 0 below 40 H/s)
- Temperature: mean 48.8 °C, max 49 °C
- Pool: 1/181 readings disconnected, sessions +3, failovers +0, jobs +42, shares {'accepted': 0, 'rejected': 0}
- Memory (minimum seen): {"internal_free": 72519, "internal_largest": 57344, "internal_min_free": 68127, "psram_free": 1839892, "psram_largest": 1835008}, total heap 1889096
- task_failures: [0] (hard-coded to 0 in app/src/web.rs: not a measurement)
- HTTP errors: 0

| Worker | H/s | cycles/hash | batch duty | fill avg | fill min | random avg | random min | PBKDF2 avg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| scrypt0 | 25.29 | 9439416 | 0.995 | 1641119 | 1606656 | 7548681 | 7087607 | 208184 |
| scrypt1 | 30.24 | 7894046 | 0.995 | 4118183 | 3703359 | 3282600 | 2852136 | 475767 |

Cycles are CCOUNT wall cycles of the worker's core: interrupts and preemption included.
Note: total_hashes moves by 16-hash batches and is updated once a second on the device.
