# Scrypt V17.0 — mode B — un seul worker, scrypt1 sur Core 0

**Statut : flashé et mesuré le 2026-12-18 (boot 33b43b4c).** 4 autotests PASS au démarrage.

- Base : noyau V16.2 (`scrypt.rs`, `salsa8_xtensa.S` identiques à `scrypt-46.30-v16.2`, plus
  `scrypt_pow_phases` / `cycle_counter`) et instrumentation V17.0 (2 lectures CCOUNT par batch de
  16, phases mesurées sur le 1er hash de chaque batch, exposées dans `/api/diagnostics`).
- Build : `BDL_SCRYPT_CORES=0`, `ESP_IDF_SDKCONFIG_DEFAULTS="sdkconfig.defaults;sdkconfig.psram"`,
  `cargo rustc --release --features m5stickc-plus2 --bin bdlminer-esp -- -D warnings`.
- Mesure : `tools/benchmark_scrypt.py`, 600 s, intervalle 10 s, à partir de 122 s d'uptime ;
  moyenne = Δtotal_hashes / Δtime.monotonic(). Fichiers : `benchmark.json`, `benchmark.md`,
  `benchmark.console.log`, `boot.log`.

## Résultats (600 s)

- **Moyenne : 31.52 H/s** (18912 hashes en 600.05 s)
- Intervalles de 10 s : médiane 31.99, min 25.53, max 33.62 H/s
- Température : moyenne 44.3 °C, max 45 °C
- Pool : 0/61 relevés déconnectés, sessions +1, jobs +16, 0 share
- Mémoire (minimum observé) : SRAM interne libre 108367 o (plus grand bloc 94208 o,
  minimum historique 104423 o), PSRAM libre 1861308 o
- Redémarrages : aucun (boot_id constant). Log série : aucun panic, watchdog ni abort.
- `task_failures` : non mesuré (codé en dur à 0).

| Worker | H/s | cycles/hash | fill moy. (min) | random moy. (min) | PBKDF2 moy. | part du temps dans `batch()` |
|---|---:|---:|---:|---:|---:|---:|
| scrypt1 | 31.49 | 7.59 M | 3.95 M (3.67) | 3.13 M (2.82) | 0.47 M | 99.5 % |

Cycles = CCOUNT mural du cœur du worker (interruptions et préemptions comprises).

## Lecture

- −10,6 % face au Core 1 seul (31,52 contre 35,25 H/s ; +0,81 M cycles par hash).
- Les phases ROMix ne prennent que +7 à +9 %, alors que **PBKDF2 prend +135 %** (0,47 contre 0,20 M).
  Une préemption par les tâches système toucherait toutes les phases à peu près proportionnellement ;
  le surcoût propre à PBKDF2 (code Flash exécuté une fois par hash, après 2 048 BlockMix de trafic
  scratchpad) désigne plutôt des défauts de cache d'instructions sur le Core 0.

## Décision

Mode de diagnostic uniquement. Ne pas déployer.

## Limites

- Une seule mesure de 600 s par mode, juste après le boot.
- Les noyaux sont à des adresses Flash légèrement différentes selon le build (≈ 0x1c4 octets).
- Synthèse des trois modes : `../scrypt-v17.0/AUDIT.md`, § « Résultats V17.0 ».

## Restauration

Firmware normal : `../scrypt-v17.0-dual/bdlminer-esp` (actuellement flashé), ou build sans
`BDL_SCRYPT_CORES`. V16.2 : `../scrypt-46.30-v16.2/`. V16.4 : `../scrypt-45.90-v16.4/`.
