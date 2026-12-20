# Scrypt V17.0 — mode C — deux workers (configuration normale)

**Statut : flashé et mesuré le 2026-12-18 (boot aaffb4f3).** 4 autotests PASS au démarrage.

- Base : noyau V16.2 (`scrypt.rs`, `salsa8_xtensa.S` identiques à `scrypt-46.30-v16.2`, plus
  `scrypt_pow_phases` / `cycle_counter`) et instrumentation V17.0 (2 lectures CCOUNT par batch de
  16, phases mesurées sur le 1er hash de chaque batch, exposées dans `/api/diagnostics`).
- Build : `BDL_SCRYPT_CORES=non défini (dual)`, `ESP_IDF_SDKCONFIG_DEFAULTS="sdkconfig.defaults;sdkconfig.psram"`,
  `cargo rustc --release --features m5stickc-plus2 --bin bdlminer-esp -- -D warnings`.
- Mesure : `tools/benchmark_scrypt.py`, 600 s, intervalle 10 s, à partir de 229 s d'uptime ;
  moyenne = Δtotal_hashes / Δtime.monotonic(). Fichiers : `benchmark.json`, `benchmark.md`,
  `benchmark.console.log`, `boot.log`.

## Résultats (600 s)

- **Moyenne : 45.52 H/s** (27312 hashes en 600.04 s)
- Intervalles de 10 s : médiane 46.37, min 36.85, max 48.27 H/s
- Température : moyenne 45.5 °C, max 46 °C
- Pool : 0/61 relevés déconnectés, sessions +1, jobs +14, 0 share
- Mémoire (minimum observé) : SRAM interne libre 102431 o (plus grand bloc 86016 o,
  minimum historique 98875 o), PSRAM libre 1732980 o
- Redémarrages : aucun (boot_id constant). Log série : aucun panic, watchdog ni abort.
- `task_failures` : non mesuré (codé en dur à 0).

| Worker | H/s | cycles/hash | fill moy. (min) | random moy. (min) | PBKDF2 moy. | part du temps dans `batch()` |
|---|---:|---:|---:|---:|---:|---:|
| scrypt0 | 27.70 | 8.62 M | 4.31 M (3.63) | 4.09 M (3.27) | 0.23 M | 99.5 % |
| scrypt1 | 17.84 | 13.40 M | 6.47 M (5.27) | 5.94 M (4.59) | 1.02 M | 99.6 % |

Cycles = CCOUNT mural du cœur du worker (interruptions et préemptions comprises).

## Lecture

- **45,52 H/s, soit −1,7 % face à V16.2 (46,30 H/s)**, sur une seule mesure faite juste après le
  boot. L'écart est du même ordre que la variabilité observée entre mesures (V16.3 : 45,15 puis
  45,70 H/s). Il n'est pas attribuable à l'instrumentation sans mesure A/B : son coût calculé
  (≈ 6 lectures de compteur pour ~10^8 cycles par batch) est négligeable.
- Une reconnexion au pool (sessions +1) a laissé les deux workers ≈ 2 s sans travail
  (`waiting_ms` +2000 / +1900) : intervalle à 36,85 H/s vers 390 s. Corrigée de ces 2 s, la moyenne
  serait ≈ 45,7 H/s (estimation, non retenue comme résultat).
- Les autres intervalles « lents » (≈ 41,6 H/s) relèvent de la quantification par batch de 16.
- Après les mesures A et B, le firmware dual a été reflashé : 4 autotests PASS, minage repris
  (`reflash/boot.log`).

## Décision

Firmware de référence instrumenté pour la suite des V17 (aucun gain revendiqué).

## Limites

- Une seule mesure de 600 s par mode, juste après le boot.
- Les noyaux sont à des adresses Flash légèrement différentes selon le build (≈ 0x1c4 octets).
- Synthèse des trois modes : `../scrypt-v17.0/AUDIT.md`, § « Résultats V17.0 ».

## Restauration

Firmware normal : `../scrypt-v17.0-dual/bdlminer-esp` (actuellement flashé), ou build sans
`BDL_SCRYPT_CORES`. V16.2 : `../scrypt-46.30-v16.2/`. V16.4 : `../scrypt-45.90-v16.4/`.
