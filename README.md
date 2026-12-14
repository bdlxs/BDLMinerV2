# BDLMiner V2

[![Install BDLMinerV2](https://img.shields.io/badge/INSTALL-BDLMinerV2-f7931a?style=for-the-badge&logo=espressif&logoColor=white)](https://miner.bdl-pool.com/flash.html)

[![Stable v2.6.10](https://img.shields.io/badge/STABLE-v2.6.10-2ea44f?style=for-the-badge)](https://commons.fjord.host/chauvecrane2/BDLMinerV2/releases/tag/v2.6.10)

**[Install it from your browser (Chrome / Edge)](https://miner.bdl-pool.com/flash.html)** · **[Stable v2.6.10 release](https://commons.fjord.host/chauvecrane2/BDLMinerV2/releases/tag/v2.6.10)** · [Installation guide](docs/guide.md#install-a-release-no-build-tools)

BDLMiner V2 is solo SHA-256d mining firmware for ESP32 boards, plus some experimental ASIC boards. It comes with a local dashboard and a fleet hub you can run on Linux or a Raspberry Pi.

**[Flasher](https://miner.bdl-pool.com/flash.html)** ·
[Website](https://miner.bdl-pool.com/) ·
[Interactive demos](https://miner.bdl-pool.com/demo.html) ·
[Statistics](https://miner.bdl-pool.com/stats.html) ·
**[Stable v2.6.10](https://commons.fjord.host/chauvecrane2/BDLMinerV2/releases/tag/v2.6.10)**

You can mine **BTC, BCH, BSV, eCash (XEC), DigiByte SHA-256d (DGB) or Peercoin (PPC, PoW)**. Just pick a pool and a payout address (or pool account) that match the coin. BTC works with Stratum V1 and native Stratum V2; every other coin uses Stratum V1. Make sure your primary and backup pools are both on the right chain. DGB needs a SHA-256d endpoint, and PPC only supports proof-of-work mining. Details are in [Coin and pool setup](docs/mining-coins.md).

![BDLMiner V2 local dashboard with mining statistics and hashrate, temperature and power charts](docs/images/dashboard-v2.png)

*Dashboard preview, with demo data.*

<details>
<summary>See the on-device screens (demo data)</summary>

| Mining | Clock |
| :---: | :---: |
| ![Mining screen](installer/assets/screen-mining.png) | ![Clock screen](installer/assets/screen-clock.png) |
| **Bitcoin network** | **Hashrate history** |
| ![Bitcoin network screen](installer/assets/screen-global.png) | ![Hashrate chart](installer/assets/screen-graph.png) |

</details>

## BDLMinerV2 vs NerdMiner

Both projects make solo Bitcoin mining easy to try on small ESP32 devices. Pick the one that fits the features and hardware you want. We're not going to throw an unverified hashrate number at you.

| | BDLMinerV2 | NerdMiner |
|---|---|---|
| Main use | ESP32 solo mining with a local dashboard, fleet tools and extra coin profiles | ESP32 Bitcoin "lottery" mining, mostly for learning |
| Installation | Browser flasher and board-specific firmware | Follow the install instructions for your NerdMiner version |
| Monitoring | Local web dashboard, optional fleet hub, MQTT and Prometheus | Depends on the NerdMiner firmware/version |
| Protocols | BTC on Stratum V1 and native Stratum V2; other coins on V1 | Check what your NerdMiner release supports |
| Hardware | Many ESP32/M5Stack boards; experimental Gamma 601 and NerdNOS | Supported boards depend on the NerdMiner version |
| Hashrate | Depends on the board; only compare published physical measurements | No directly comparable measurement here |

**We don't claim a winner.** Results depend on your board, clock, firmware, pool settings and how you measure. See [BDLMiner hardware validation](docs/v2/hardware-validation.md) for what we've actually tested. And to be honest with you: neither project turns ESP32 solo mining into a reliable income.

## Features

- A live dashboard with charts, settings, backups, pool diagnostics and a multi-miner hub.
- Eight on-device screens, English and French, themes, rotation and a night mode.
- Signed stable and beta updates, with a trial boot and automatic rollback if something goes wrong.
- Notifications, Home Assistant/MQTT, a JSON API and Prometheus metrics.
- Optional, read-only [remote monitoring](docs/remote-access.md). It's off by default and separate from public statistics. Your miners report under their payout address roughly every five minutes over verified HTTPS, with seven days of history and no local hub needed. You can also use a private key instead.
- Outbound HTTPS checks the server certificate chain and hostname. Signed GitHub updates have a limited transport exception. More in [Security](SECURITY.md).

## Install and update

**Recommended: [install BDLMinerV2 stable v2.6.10 with the Web Flasher](https://miner.bdl-pool.com/flash.html).** Please don't use the old v1.x releases for a new V2 install.

1. Open the **[Flasher](https://miner.bdl-pool.com/flash.html)** in Chrome or Edge on a computer. Plug in your board with a data USB cable and hit **Flash**. **The first installation erases the board**, and if you have an ASIC board, read its guide first.
2. Join the **`BDLMinerV2-XXXX`** Wi-Fi network (password **`MineYourCoins`**) and open **http://192.168.4.1**. Set up your Wi-Fi, the coin you want to mine, a matching pool and your payout address or pool account.
3. Open the local dashboard at the IP shown on the screen or serial monitor, or at **http://bdlminer-xxxx.local/**.

Already installed? Use the automatic signed updates, or upload the matching `<board>-firmware.bin` from the local dashboard. Full steps are in the [installation and update guide](docs/guide.md#install-a-release-no-build-tools).

## Supported boards

| Family | Boards |
|---|---|
| M5Stack ESP32 | M5StickC Plus2, StickC/Plus, Core/Core2, Tough, Atom, Stamp Pico |
| M5Stack ESP32-S3 | Cardputer/ADV, StickS3, CoreS3, AtomS3, Dial, DinMeter, StampS3 |
| LilyGO | T-Display, T-Display-S3 |
| Other ESP32 | Cheap Yellow Display; headless ESP32, S2, S3 and C3 |
| ASIC (experimental) | [Bitaxe Gamma 601 (BM1370)](docs/hardware/bitaxe-gamma-601.md), [NerdNOS (BM1397)](docs/hardware/nerdnos.md) |

[Full board/environment list](docs/hardware/supported-boards.md) ·
[Measured comparison](https://miner.bdl-pool.com/boards.html) ·
[Hardware validation and limits](docs/v2/hardware-validation.md)

**What we've physically measured with BDLMinerV2:** the M5StickC Plus2 and the Bitaxe Gamma 601, both in owner-operated tests. We still haven't measured V2 on the S2/S3/C3 or NerdNOS, and we haven't tested the BSV, XEC, DGB and PPC pools yet. Hashrate depends on the board, so don't read "1 MH/s" as a rating for every ESP32. Solo mining is educational: you only get paid if you find a valid block.

## Documentation

- [User guide](docs/guide.md) · [V2 hub and setup](docs/v2/README.md)
- [My miners remotely](https://miner.bdl-pool.com/remote.html) · [Setup](docs/remote-access.md) / [Français](docs/remote-access.fr.md)
- [Troubleshooting FAQ](https://miner.bdl-pool.com/faq.html) · [Shares explained](docs/guide.md#pool-shares-and-local-records)
- [Coin and pool setup](docs/mining-coins.md)
- [Stable v2.6.10 release notes](docs/releases/v2.6.10.md) / [Français](docs/releases/v2.6.10.fr.md) · [All releases](https://commons.fjord.host/chauvecrane2/BDLMinerV2/releases)
- [Build from source](docs/development.md) · [Contribute](CONTRIBUTING.md) · [Security](SECURITY.md)

### Pools for ESP32

For BTC, start with a low-difficulty pool. You'll find [endpoints, protocols and user agents](docs/pools.md) on the pools page. For other coins, follow the [coin-specific requirements](docs/mining-coins.md).

## Privacy

### Anonymous usage count

It's on by default. You can turn it off with **Anonymous usage count** in Network settings. [What is counted](docs/anonymous-statistics.md#anonymous-usage-count).

### Anonymous hashrate sharing

Hashrate sharing and public pool-group sharing are on by default. You can turn both off in Network settings, and your choice is kept. Reports include the board, version and coin, but never your payout address, worker name, private hostname or any miner identifier. [Data, controls and retention](docs/anonymous-statistics.md#anonymous-hashrate-sharing).

### Private miner monitoring (My miners)

**My miners** is optional and has nothing to do with the anonymous public statistics. Since firmware v2.6.5, it sends private telemetry straight to a dedicated Supabase Edge Function over HTTPS. You can use address-based access or a 64-character private key, and the raw address or key is never stored. Private readings and history are kept for seven days.

Firmware v2.6.3 already sends public anonymous statistics to Supabase, but it still talks to the retired private-monitoring endpoint. Anything older than v2.6.3 also uses the retired public-statistics endpoint. There's no legacy relay, so update to **v2.6.5** or later to use both current statistics services. Your Bitcoin pool and Stratum connections are separate and aren't affected by this migration.

## Community and license

[Discord](https://discord.gg/S8kSgD6Xe9) ·
[Report a bug](https://commons.fjord.host/chauvecrane2/BDLMinerV2/issues/new) ·
[Support BDLMiner](https://github.com/sponsors/bdlglua)

Free software under the **[GNU GPL v3.0](LICENSE)**.
[Credits and upstream projects](docs/credits.md).