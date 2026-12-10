# Guide de Flash BDLMinerV2 (Français)

## Prérequis

- **Carte ESP32 compatible** (voir tableau de compatibilité ci-dessous)
- **Câble USB data** (pas charge seule)
- **Python 3.8+** avec `esptool` ou **PlatformIO Core**
- **Firmware `.bin`** correspondant à votre carte

---

## 1. Identifier votre carte et le bon firmware

| Carte | Firmware | Partition | Taille OTA |
|-------|----------|-----------|------------|
| M5StickC Plus2 | `BDLMinerV2_m5stickc-plus2_v2.6.8.bin` | `default_8MB.csv` (2×3,19 MB) | ✅ OTA |
| ESP32-2432S028R ST7789 | `BDLMinerV2_esp32-2432s028r-st7789_v2.6.8.bin` | `min_spiffs.csv` (2×1,88 MB) | ✅ OTA |
| ESP32 headless | `BDLMinerV2_esp32-headless_v2.6.8.bin` | `min_spiffs.csv` (2×1,88 MB) | ✅ OTA |
| LilyGO T-Display | `BDLMinerV2_lilygo-t-display_v2.6.8.bin` | `min_spiffs.csv` (2×1,88 MB) | ✅ OTA |
| M5Stack CoreS3 | `BDLMinerV2_m5stack-s3_v2.6.8.bin` | `default_8MB.csv` (2×3,19 MB) | ✅ OTA |
| ESP32-S3 headless | `BDLMinerV2_esp32s3-headless_v2.6.8.bin` | `min_spiffs.csv` (2×1,88 MB) | ✅ OTA |
| ESP32-C3 headless | `BDLMinerV2_esp32c3-headless_v2.6.8.bin` | `min_spiffs.csv` (2×1,88 MB) | ✅ OTA |
| **Rust ESP32 4MB sans écran** | `BDLMinerV2_esp32-rust_v3.0.0-beta.1.bin` | `rust_4MB_ota.csv` (2×1,94 MB) | ✅ OTA |
| **Rust ESP32 4MB avec écran** (CYD, T-Display) | `BDLMinerV2_esp32-rust_v3.0.0-beta.1.bin` | `rust_4MB.csv` (1 slot 3,88 MB) | ❌ USB uniquement |

> ⚠️ **Rust 4 Mo + écran** (CYD, T-Display) : un seul slot applicatif (3,88 Mo), pas d'OTA possible. Mise à jour uniquement par USB.

---

## 2. Vérifier l'intégrité (SHA-256)

```bash
sha256sum BDLMinerV2_<votre-carte>_v2.6.8.bin
# Comparez avec le fichier checksums/SHA256SUMS.txt
```

---

## 3. Méthodes de Flash

### Option A : Interface Web BDLMiner (Recommandée si déjà flashé)

1. Ouvrez `http://<ip-du-miner>/update`
2. Sélectionnez le fichier `.bin`
3. Cliquez **Update** → attendez validation → redémarrage auto

### Option B : esptool.py (Standard)

```bash
# Installer esptool
pip install esptool

# Identifier le port série
ls /dev/ttyUSB*  # Linux
ls /dev/tty.*    # macOS
# COM3, COM4...  Windows

# Flasher (exemple ESP32 4MB)
esptool.py --chip esp32 --port /dev/ttyUSB0 --baud 921600 \
  --before default_reset --after hard_reset write_flash \
  -z --flash_mode dio --flash_freq 40m --flash_size 4MB \
  0x1000 bootloader.bin \
  0x8000 partitions.bin \
  0xe000 boot_app0.bin \
  0x10000 BDLMinerV2_votre-carte_v2.6.8.bin
```

**Offsets selon la carte :**
| Carte | Flash | Offset bootloader | Offset partitions | Offset boot_app0 | Offset firmware |
|-------|-------|-------------------|-------------------|------------------|-----------------|
| ESP32 4MB | 4MB | 0x1000 | 0x8000 | 0xe000 | 0x10000 |
| ESP32-S3 4MB | 4MB | 0x0 | 0x8000 | 0xe000 | 0x10000 |
| ESP32-C3 4MB | 4MB | 0x0 | 0x8000 | 0xe000 | 0x10000 |

> ⚠️ **ESP32-S3/C3** : offset firmware = `0x10000` (pas 0x10000 pour ESP32 classique)

### Option C : PlatformIO (Recommandé pour développeurs)

```bash
# Compiler et flasher
pio run -e m5stickc-plus2 -t upload
pio run -e esp32-2432s028r-st7789 -t upload
pio run -e lilygo-t-display -t upload
pio run -e m5stack-s3 -t upload
pio run -e esp32-headless -t upload
pio run -e esp32s3-headless -t upload
pio run -e esp32c3-headless -t upload

# Rust (nécessite toolchain espup)
cd firmware-rs/esp
cargo build --release --target xtensa-esp32-espidf
cargo run --release --target xtensa-esp32-espidf
```

---

## 4. Configuration Initiale

### 1. Premier Démarrage
- Alimentez la carte (USB 5V ≥ 2A recommandé)
- L'écran affiche : `BDLMiner V2 2.6.8` → `WiFi: Connecting...`
- Si aucun WiFi sauvegardé → **Portail de configuration** s'ouvre

### 2. Portail de Configuration (AP Mode)
1. Connectez-vous au WiFi `BDLMiner-XXXX` (mot de passe affiché à l'écran)
2. Ouvrez `http://192.168.4.1`
3. Sélectionnez votre WiFi, entrez le mot de passe
3. Configurez : Pool, Adresse de paiement, Worker
4. Sauvegardez → Redémarrage auto → Connexion pool

### 3. Accès Dashboard
- `http://<ip-du-miner>/` ou `http://bdlminer-XXXX.local/`
- Login : `admin` / mot de passe (si défini)

---

## 4. Configuration Principale

### Pool Principal
- **Hôte** : `stratum+tcp://pool.example.com:3333` ou `stratum2+tcp://pool.example.com:3334` (SV2)
- **Port** : 3333 (V1) / 3334 (V2)
- **Adresse** : Votre adresse de paiement (ex: `bc1q...` BTC, `bitcoincash:q...` BCH, `litecoincash:q...` LCC)
- **Worker** : `adresse.worker` (optionnel)
- **Mot de passe** : Généralement `x` ou vide

### Pool de Secours
- Hôte / Port / Protocole identiques
- S'active si pool principal échoue

### Protocole
- `0` = Stratum V1 (défaut, compatible tout pool)
- `1` = Stratum V2 Noise (requiert pool compatible SV2)

### Cryptomonnaie (Coin Profile)
| Coin | Profil | Adresse de paiement |
|------|--------|---------------------|
| BTC | Bitcoin | `bc1q...` ou `1...` / `3...` |
| BCH | Bitcoin Cash | `bitcoincash:q...` / `q...` |
| BSV | Bitcoin SV | `bitcoincash:q...` / `1...` |
| XEC | eCash | `ecash:q...` |
| DGB | DigiByte | `dgb1...` / `D...` |
| LCC | Litecoin Cash | `litecoincash:q...` |
| PPC | Peercoin | `pc1...` / `P...` |
| **AUTO** | Universal SHA-256d | La pool décide de la chaîne |

> **Mode AUTO** : Le firmware ne présélectionne pas la chaîne. La pool fournit les jobs (BTC, BCH, BSV, XEC, DGB, PPC, LCC). Idéal pour les pools multi-coin ou commutation automatique.

---

## 5. Mise à Jour OTA (Firmware 2.6.6+)

### Via Interface Web
1. `http://<ip>/update`
2. Sélectionnez le fichier `.bin` (pas `.factory.bin`)
3. Cliquez **Update** → Validation → Redémarrage

### Via Ligne de Commande
```bash
curl -F "firmware=@BDLMinerV2_v2.6.8.bin" http://<ip>/update
```

### Rollback Automatique (si activé)
- **Essai** : 3 min (connecté + minage) → confirmation auto
- **Rollback** : 20 min (connecté) / 40 min (hors ligne) → retour version précédente
- **Coupure secteur** : 3 coupures tolérées pendant l'essai

---

## 6. Configuration Avancée

### Limite Thermique (`maxTemp`)
| Carte | Capteur | Défaut | Note |
|-------|---------|--------|------|
| M5StickC Plus2 | IMU (MPU6886) | 65°C | À côté batterie |
| M5Stack Core/2/S3 | IMU | 65°C | À côté batterie |
| ESP32-S2/S3/C3 | Capteur puce | 75°C | Si capteur OK |
| ESP32 original | Aucun | **0 (désactivé)** | Pas de capteur fiable |
| Bitaxe Gamma 601 | Diode ASIC | 75°C | Arrêt dur 80°C |
| NerdNOS | NTC | 75°C | Arrêt dur 80°C |

> **0 = désactivé** : Aucune protection thermique (dangereux sans capteur)

### Puissance de Minage (`miningPower`)
- `100%` = Pleine vitesse
- `50%` = Demi-vitesse (économie énergie)
- `0%` = Arrêt minage (dashboard seulement)

### Mode Économie Batterie (`batterySaver`)
- Écran éteint + minage 50% max sur batterie

---

## 5. Dépannage

| Problème | Cause Probable | Solution |
|----------|----------------|----------|
| Écran noir / inversé | Variante CYD ST7789 | Utiliser firmware `esp32-2432s028r-st7789` |
| WiFi ne connecte pas | SSID/mot de passe | Portail config (bouton 5s au boot) |
| OTA échoue | Marge < 10% | Flash USB (`esptool.py`) |
| Température `--` | Capteur absent | `maxTemp=0` ou capteur externe |
| Hashrate 0 | Pool / alimentation | Vérifiez pool + câble USB 5V/2A |
| OTA échoue (marge < 10%) | Firmware trop gros | Flash USB obligatoire |

---

## 6. Mise à Jour USB (Récupération)

```bash
# Mode bootloader : GPIO0 (BOOT) appuyé + Reset
esptool.py --chip esp32 --port /dev/ttyUSB0 --baud 921600 \
  --before default_reset --after hard_reset write_flash \
  -z --flash_mode dio --flash_freq 40m --flash_size 4MB \
  0x1000 bootloader.bin \
  0x8000 partitions.bin \
  0xe000 boot_app0.bin \
  0x10000 BDLMinerV2_v2.6.8.bin
```

> ⚠️ Efface la config WiFi/pool. Sauvegardez d'abord via `/api/backup`.

---

## 7. OTA Rust (Firmware Rust)

```bash
# Compilation
cd firmware-rs/esp
cargo build --release --target xtensa-esp32-espidf

# Flash
espflash flash --port /dev/ttyUSB0 --partition-table partitions/rust_4MB_ota.csv
```

> Rust 4MB sans écran : OTA supporté (2 slots 1,94 MB)
Rust 4MB + écran : **Pas d'OTA** (1 seul slot 3,88 MB) → USB seulement

---

## 9. Support

- **Issues** : https://commons.fjord.host/chauvecrane2/BDLMinerV2/issues
- **Documentation** : https://github.com/bdlglua/BDLMinerV2/docs
- **Releases** : https://commons.fjord.host/chauvecrane2/BDLMinerV2/releases
- **Dashboard remote** : https://miner.bdl-pool.com/remote.html

---

*BDLMinerV2 v2.6.8 — Guide de Flash v1.0*