# Scrypt benchmark ab-run2-v17.3-c1k8

- Status: **complete** — A/B run 2 : V17.3 c1k8, reflash 15:35
- Firmware: 3.0.0-beta.1, boot b67e90d4, uptime at start 121 s
- Duration: 1800.05 s, interval 10 s, 102080 hashes
- **Average: 56.71 H/s** ((final total_hashes - initial total_hashes) / (final - initial time.monotonic()))
- Intervals: median 57.57, min 44.83, max 59.57 H/s (180 intervals, 0 below 40 H/s)
- Temperature: mean 48.0 °C, max 49 °C
- Pool: 1/181 readings disconnected, sessions +3, failovers +0, jobs +46, shares {'accepted': 0, 'rejected': 0}
- Memory (minimum seen): {"internal_free": 85779, "internal_largest": 69632, "internal_min_free": 82091, "psram_free": 1863208, "psram_largest": 1835008}, total heap 1925992
- task_failures: [0] (hard-coded to 0 in app/src/web.rs: not a measurement)
- HTTP errors: 0

| Worker | H/s | cycles/hash | batch duty | fill avg | fill min | random avg | random min | PBKDF2 avg |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| scrypt0 | 25.53 | 9354598 | 0.995 | 1627397 | 1611160 | 7483720 | 7074448 | 217401 |
| scrypt1 | 31.20 | 7655946 | 0.995 | 3973611 | 3670108 | 3178724 | 2828290 | 453720 |

Cycles are CCOUNT wall cycles of the worker's core: interrupts and preemption included.
Note: total_hashes moves by 16-hash batches and is updated once a second on the device.
