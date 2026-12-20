# Scrypt benchmark v17.3-c1k8-stability-1h

- Status: **complete** — V17.3 c1k8, stabilité 1 h sans reflash (boot ee99a3fe)
- Firmware: 3.0.0-beta.1, boot ee99a3fe, uptime at start 5288 s
- Duration: 3600.04 s, interval 10 s, 203856 hashes
- **Average: 56.63 H/s** ((final total_hashes - initial total_hashes) / (final - initial time.monotonic()))
- Intervals: median 57.55, min 27.17, max 61.14 H/s (360 intervals, 2 below 40 H/s)
- Temperature: mean 47.8 °C, max 48 °C
- Pool: 1/361 readings disconnected, sessions +6, failovers +0, jobs +93, shares {'accepted': 0, 'rejected': 0}
- Memory (minimum seen): {"internal_free": 77383, "internal_largest": 61440, "internal_min_free": 73451, "psram_free": 1858488, "psram_largest": 1835008}, total heap 1912980
- task_failures: [0] (hard-coded to 0 in app/src/web.rs: not a measurement)
- HTTP errors: 0

| Worker | H/s | cycles/hash | batch duty | fill avg | fill min | random avg | random min | PBKDF2 avg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| scrypt0 | 25.61 | 9306686 | 0.993 | 1617488 | 1607149 | 7435610 | 6966786 | 214044 |
| scrypt1 | 31.03 | 7680814 | 0.993 | 4000281 | 3670705 | 3188094 | 2820880 | 460444 |

Cycles are CCOUNT wall cycles of the worker's core: interrupts and preemption included.
Note: total_hashes moves by 16-hash batches and is updated once a second on the device.
