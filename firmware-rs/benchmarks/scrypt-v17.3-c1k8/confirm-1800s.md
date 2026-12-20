# Scrypt benchmark v17.3-c1k8-confirm

- Status: **complete** — V17.3 c1k8, confirmation 1800 s sans reflash (boot ee99a3fe)
- Firmware: 3.0.0-beta.1, boot ee99a3fe, uptime at start 1929 s
- Duration: 1800.05 s, interval 10 s, 102128 hashes
- **Average: 56.74 H/s** ((final total_hashes - initial total_hashes) / (final - initial time.monotonic()))
- Intervals: median 57.58, min 44.77, max 61.58 H/s (180 intervals, 0 below 40 H/s)
- Temperature: mean 45.9 °C, max 47 °C
- Pool: 1/181 readings disconnected, sessions +3, failovers +0, jobs +44, shares {'accepted': 0, 'rejected': 0}
- Memory (minimum seen): {"internal_free": 85783, "internal_largest": 69632, "internal_min_free": 81883, "psram_free": 1862696, "psram_largest": 1835008}, total heap 1925540
- task_failures: [0] (hard-coded to 0 in app/src/web.rs: not a measurement)
- HTTP errors: 0

| Worker | H/s | cycles/hash | batch duty | fill avg | fill min | random avg | random min | PBKDF2 avg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| scrypt0 | 25.65 | 9307289 | 0.995 | 1617228 | 1610302 | 7439284 | 7020679 | 214016 |
| scrypt1 | 31.09 | 7677859 | 0.995 | 3971038 | 3674997 | 3179901 | 2832154 | 455268 |

Cycles are CCOUNT wall cycles of the worker's core: interrupts and preemption included.
Note: total_hashes moves by 16-hash batches and is updated once a second on the device.
