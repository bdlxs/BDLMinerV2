# BDLMinerV2 Flash Guide (English)

## Prerequisites

- **Compatible ESP32 board** (see compatibility table below)
- **USB data cable** (not charge-only)
- **Python 3.8+** with `esptool` or **PlatformIO Core**
- **Firmware `.bin`** matching your board

---

## 1. Identify Your Board & Correct Firmware

| Board | Firmware | Partition | OTA Size |
|-------|----------|-----------|----------|
| M5StickC Plus2 | `BDLMinerV2_m5stickc-plus2_v2.6.8.bin` | `default_8MB.csv` (2×3.19 MB) | ✅ OTA |
| ESP32-2432S028R ST7789 | `BDLMinerV2_esp32-2432s028r-st7789_v2.6.8.bin` | `min_spiffs.csv` (2×1.88 MB) | ✅ OTA |
| ESP32 headless | `BDLMinerV2_esp32-headless_v2.6.8.bin` | `min_spiffs.csv` (2×1.88 MB) | ✅ OTA |
| LilyGO T-Display | `BDLMinerV2_lilygo-t-display_v2.6.8.bin` | `min_spiffs.csv` (2×1.88 MB) | ✅ OTA |
| M5Stack CoreS3 | `BDLMinerV2_m5stack-s3_v2.6.8.bin` | `default_8MB.csv` (2×3.19 MB) | ✅ OTA |
| ESP32-S3 headless | `BDLMinerV2_esp32s3-headless_v2.6.8.bin` | `min_spiffs.csv` (2×1.88 MB) | ✅ OTA |
| ESP32-C3 headless | `BDLMinerV2_esp32c3-headless_v2.6.8.bin` | `min_spiffs.csv` (2×1.88 MB) | ✅ OTA |
| **Rust ESP32 4MB headless** | `BDLMinerV2_esp32-rust_v3.0.0-beta.1.bin` | `rust_4MB_ota.csv` (2×1.94 MB) | ✅ OTA |
| **Rust ESP32 4MB + display** (CYD, T-Display) | `BDLMinerV2_esp32-rust_v3.0.0-beta.1.bin` | `rust_4MB.csv` (1 slot 3.88 MB) | ❌ USB only |

> ⚠️ **Rust 4 MB + display** (CYD, T-Display): single app slot (3.88 MB), no OTA. Update via USB only.

---

## 2. Verify Integrity (SHA-256)

```bash
sha256sum BDLMinerV2_<your-board>_v2.6.8.bin
# Compare with checksums/SHA256SUMS.txt
```

---

## 3. Flash Methods

### Option A: BDLMiner Web UI (Recommended if already flashed)

1. Open `http://<miner-ip>/update`
2. Select the `.bin` file
3. Click **Update** → wait for validation → auto reboot

### Option B: esptool.py (Standard)

```bash
# Install esptool
pip install esptool

# Identify serial port
ls /dev/ttyUSB*  # Linux
ls /dev/tty.*    # macOS
# COM3, COM4...  Windows

# Flash (example ESP32 4MB)
esptool.py --chip esp32 --port /dev/ttyUSB0 --baud 921600 \
  --before default_reset --after hard_reset write_flash \
  -z --flash_mode dio --flash_freq 40m --flash_size 4MB \
  0x1000 bootloader.bin \
  0x8000 partitions.bin \
  0xe000 boot_app0.bin \
  0x10000 BDLMinerV2_your-board_v2.6.8.bin
```

**Offsets by board:**
| Board | Flash | Bootloader | Partitions | boot_app0 | Firmware |
|-------|-------|------------|------------|-----------|----------|
| ESP32 4MB | 4MB | 0x1000 | 0x8000 | 0xe000 | 0x10000 |
| ESP32-S3 4MB | 4MB | 0x0 | 0x8000 | 0xe000 | 0x10000 |
| ESP32-C3 4MB | 4MB | 0x0 | 0x8000 | 0xe000 | 0x10000 |

> ⚠️ **ESP32-S3/C3**: firmware offset = `0x10000` (not 0x10000 like classic ESP32)

### Option C: PlatformIO (Recommended for developers)

```bash
# Build and flash
pio run -e m5stickc-plus2 -t upload
pio run -e esp32-2432s028r-st7789 -t upload
pio run -e lilygo-t-display -t upload
pio run -e m5stack-s3 -t upload
pio run -e esp32-headless -t upload
pio run -e esp32s3-headless -t upload
pio run -e esp32c3-headless -t upload

# Rust (requires espup toolchain)
cd firmware-rs/esp
cargo build --release --target xtensa-esp32-espidf
cargo run --release --target xtensa-esp32-espidf
```

---

## 4. Initial Configuration

### 1. First Boot
- Power the board (USB 5V ≥ 2A recommended)
- Screen shows: `BDLMiner V2 2.6.8` → `WiFi: Connecting...`
- If no WiFi saved → **Config Portal** opens

### 2. Config Portal (AP Mode)
1. Connect to WiFi `BDLMiner-XXXX` (password shown on screen)
2. Open `http://192.168.4.1`
3. Select your WiFi, enter password
4. Configure: Pool, Payout Address, Worker
5. Save → Auto reboot → Pool connection

### 3. Dashboard Access
- `http://<miner-ip>/` or `http://bdlminer-XXXX.local/`
- Login: `admin` / password (if set)

---

## 4. Main Configuration

### Primary Pool
- **Host**: `stratum+tcp://pool.example.com:3333` or `stratum2+tcp://pool.example.com:3334` (SV2)
- **Port**: 3333 (V1) / 3334 (V2)
- **Address**: Your payout address (ex: `bc1q...` BTC, `bitcoincash:q...` BCH, `litecoincash:q...` LCC)
- **Worker**: `address.worker` (optional)
- **Password**: Usually `x` or empty

### Backup Pool
- Same Host / Port / Protocol
- Activates if primary fails

### Protocol
- `0` = Stratum V1 (default, compatible with any pool)
- `1` = Stratum V2 Noise (requires SV2-compatible pool)

### Cryptocurrency (Coin Profile)
| Coin | Profile | Payout Address |
|------|---------|----------------|
| BTC | Bitcoin | `bc1q...` or `1...` / `3...` |
| BCH | Bitcoin Cash | `bitcoincash:q...` / `q...` |
| BSV | Bitcoin SV | `bitcoincash:q...` / `1...` |
| XEC | eCash | `ecash:q...` |
| DGB | DigiByte | `dgb1...` / `D...` |
| LCC | Litecoin Cash | `litecoincash:q...` |
| PPC | Peercoin | `pc1...` / `P...` |
| **AUTO** | Universal SHA-256d | Pool decides the chain |

> **AUTO Mode**: Firmware does not pre-select chain. Pool provides jobs (BTC, BCH, BSV, XEC, DGB, PPC, LCC). Ideal for multi-coin pools or auto-switching.

---

## 5. OTA Update (Firmware 2.6.6+)

### Via Web UI
1. `http://<ip>/update`
2. Select `.bin` file (not `.factory.bin`)
3. Click **Update** → Validation → Reboot

### Via Command Line
```bash
curl -F "firmware=@BDLMinerV2_v2.6.8.bin" http://<ip>/update
```

### Automatic Rollback (if enabled)
- **Trial**: 3 min (connected + mining) → auto confirm
- **Rollback**: 20 min (connected) / 40 min (offline) → revert to previous
- **Power cuts**: Up to 3 tolerated during trial

---

## 6. Advanced Configuration

### Thermal Limit (`maxTemp`)
| Board | Sensor | Default | Note |
|-------|--------|---------|------|
| M5StickC Plus2 | IMU (MPU6886) | 65°C | Near battery |
| M5Stack Core/2/S3 | IMU | 65°C | Near battery |
| ESP32-S2/S3/C3 | Chip sensor | 75°C | If sensor OK |
| ESP32 original | None | **0 (disabled)** | No reliable sensor |
| Bitaxe Gamma 601 | ASIC diode | 75°C | Hard stop 80°C |
| NerdNOS | NTC | 75°C | Hard stop 80°C |

> **0 = disabled**: No thermal protection (dangerous without sensor)

### Mining Power (`miningPower`)
- `100%` = Full speed
- `50%` = Half speed (power saving)
- `0%` = Mining stopped (dashboard only)

### Battery Saver (`batterySaver`)
- Screen off + mining max 50% on battery

---

## 7. Troubleshooting

| Issue | Likely Cause | Solution |
|-------|--------------|----------|
| Black / inverted screen | CYD ST7789 variant | Use `esp32-2432s028r-st7789` firmware |
| WiFi won't connect | SSID/password | Config portal (hold button 5s at boot) |
| OTA fails | Margin < 10% | USB flash (`esptool.py`) |
| Temperature `--` | Sensor missing | `maxTemp=0` or external sensor |
| Hashrate 0 | Pool / power | Check pool + USB 5V/2A cable |
| OTA fails (margin < 10%) | Firmware too large | USB flash required |

---

## 8. USB Recovery Flash

```bash
# Bootloader mode: GPIO0 (BOOT) held + Reset
esptool.py --chip esp32 --port /dev/ttyUSB0 --baud 921600 \
  --before default_reset --after hard_reset write_flash \
  -z --flash_mode dio --flash_freq 40m --flash_size 4MB \
  0x1000 bootloader.bin \
  0x8000 partitions.bin \
  0xe000 boot_app0.bin \
  0x10000 BDLMinerV2_v2.6.8.bin
```

> ⚠️ Erases WiFi/pool config. Backup first via `/api/backup`.

---

## 9. Rust OTA (Rust Firmware)

```bash
# Build
cd firmware-rs/esp
cargo build --release --target xtensa-esp32-espidf

# Flash
espflash flash --port /dev/ttyUSB0 --partition-table partitions/rust_4MB_ota.csv
```

> Rust 4MB headless: OTA supported (2 slots 1.94 MB)
> Rust 4MB + display: **No OTA** (single 3.88 MB slot) → USB only

---

## 10. Support

- **Issues**: https://commons.fjord.host/chauvecrane2/BDLMinerV2/issues
- **Documentation**: https://github.com/bdlglua/BDLMinerV2/docs
- **Releases**: https://commons.fjord.host/chauvecrane2/BDLMinerV2/releases
- **Remote dashboard**: https://miner.bdl-pool.com/remote.html

---

*BDLMinerV2 v2.6.8 — Flash Guide v1.0*