# Scrypt V17.0 — mode A — un seul worker, scrypt0 sur Core 1

**Statut : flashé et mesuré le 2026-12-18 (boot 81a669dd).** 4 autotests PASS au démarrage.

- Base : noyau V16.2 (`scrypt.rs`, `salsa8_xtensa.S` identiques à `scrypt-46.30-v16.2`, plus
  `scrypt_pow_phases` / `cycle_counter`) et instrumentation V17.0 (2 lectures CCOUNT par batch de
  16, phases mesurées sur le 1er hash de chaque batch, exposées dans `/api/diagnostics`).
- Build : `BDL_SCRYPT_CORES=1`, `ESP_IDF_SDKCONFIG_DEFAULTS="sdkconfig.defaults;sdkconfig.psram"`,
  `cargo rustc --release --features m5stickc-plus2 --bin bdlminer-esp -- -D warnings`.
- Mesure : `tools/benchmark_scrypt.py`, 600 s, intervalle 10 s, à partir de 123 s d'uptime ;
  moyenne = Δtotal_hashes / Δtime.monotonic(). Fichiers : `benchmark.json`, `benchmark.md`,
  `benchmark.console.log`, `boot.log`.

## Résultats (600 s)

- **Moyenne : 35.25 H/s** (21152 hashes en 600.04 s)
- Intervalles de 10 s : médiane 35.21, min 28.80, max 36.83 H/s
- Température : moyenne 44.8 °C, max 45 °C
- Pool : 0/61 relevés déconnectés, sessions +1, jobs +13, 0 share
- Mémoire (minimum observé) : SRAM interne libre 116143 o (plus grand bloc 98304 o,
  minimum historique 112103 o), PSRAM libre 1865516 o
- Redémarrages : aucun (boot_id constant). Log série : aucun panic, watchdog ni abort.
- `task_failures` : non mesuré (codé en dur à 0).

| Worker | H/s | cycles/hash | fill moy. (min) | random moy. (min) | PBKDF2 moy. | part du temps dans `batch()` |
|---|---:|---:|---:|---:|---:|---:|
| scrypt0 | 35.22 | 6.78 M | 3.64 M (3.49) | 2.93 M (2.72) | 0.20 M | 99.4 % |

Cycles = CCOUNT mural du cœur du worker (interruptions et préemptions comprises).

## Lecture

- Coût par hash (6,78 M cycles) ≈ hash isolé du profil de démarrage (6,97 M) : le Core 1 seul
  ne subit presque aucune interférence (99,4 % du temps dans `batch()`).
- PBKDF2 : 0,20 M cycles, deux fois moins que dans le profil de démarrage, qui tourne sur le Core 0.

## Décision

Mode de diagnostic uniquement (débit total inférieur au mode dual). Ne pas déployer.

## Limites

- Une seule mesure de 600 s par mode, juste après le boot.
- Les noyaux sont à des adresses Flash légèrement différentes selon le build (≈ 0x1c4 octets).
- Synthèse des trois modes : `../scrypt-v17.0/AUDIT.md`, § « Résultats V17.0 ».

## Restauration

Firmware normal : `../scrypt-v17.0-dual/bdlminer-esp` (actuellement flashé), ou build sans
`BDL_SCRYPT_CORES`. V16.2 : `../scrypt-46.30-v16.2/`. V16.4 : `../scrypt-45.90-v16.4/`.
