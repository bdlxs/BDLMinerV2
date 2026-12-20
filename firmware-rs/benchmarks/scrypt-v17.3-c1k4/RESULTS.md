# Scrypt V17.3 — c1k4

**Statut : flashé le 2026-12-18 — zone SRAM REFUSÉE par la garde, repli PSRAM ; non mesuré.**

Journal de démarrage (`boot.log`) :

    [scrypt] scrypt0: 32 KiB of SRAM refused (internal 170 KiB free, block 108 KiB,
             ~56 KiB would stay free in operation, 64 KiB needed): PSRAM instead

Les deux workers ont démarré en PSRAM complète, avec 4 autotests PASS chacun : configuration
équivalente à V17.0 dual. Aucun benchmark lancé, car il n'aurait pas testé la V17.3.

Cause : la garde mesure la SRAM interne utilisable octet par octet (`MALLOC_CAP_INTERNAL |
MALLOC_CAP_8BIT`, 170 Kio à ce moment), alors que ses constantes et l'estimation « ~71 Kio »
avaient été tirées des journaux `[mem]` (`MALLOC_CAP_INTERNAL`, 183 Kio), qui comptent aussi
~13 Kio d'IRAM accessible seulement en 32 bits. Estimation corrigée pour c1k4 : ~56-58 Kio
libres (8 bits) en fonctionnement, sous le plancher de 64 Kio.

- Configuration : scrypt0 (Core 1) en SRAM interne, k=4 (32 Kio) ; scrypt1 (Core 0) en PSRAM complète.
- Build : `BDL_SCRYPT_SRAM_GAP_CORE1=4 (Core 0 : PSRAM)`, `ESP_IDF_SDKCONFIG_DEFAULTS="sdkconfig.defaults;sdkconfig.psram"`,
  sans `BDL_SCRYPT_CORES` ni `BDL_SCRYPT_STAGGER_MS`,
  `cargo rustc --release --features m5stickc-plus2 --bin bdlminer-esp -- -D warnings`.
- Base : V17.0 (noyau assembleur V16.2 inchangé, instrumentation V17.0, sélection V17.1 inactive).
- Estimation [E] (plafond, pas une promesse) : Core 1 ≈ 5,9 M cycles/hash → ~40 H/s ; Core 0 ≈ conditions du mode B (31,5 H/s mesurés) → plafond ~70 H/s au total.
- SRAM interne libre attendue en fonctionnement : ≈ 71 Kio. Garde au démarrage : une zone SRAM est
  refusée (repli PSRAM, journalisé) si l'estimation descend sous 64 Kio.
- Plan, calculs et risques : `../scrypt-v17.3/PLAN.md`.

## Vérifications au démarrage

Chaque worker exécute son propre autotest (4 lignes PASS par worker). Le journal indique la zone
utilisée (« 32 KiB SRAM, lookup gap 4 at 0x3ff… » ou « 128 KiB PSRAM at 0x3f8… ») et l'estimation
de mémoire libre. Le profil de démarrage n'est fait que si le premier worker utilise la PSRAM.

## Résultats

(à compléter après mesure)

## Restauration

Flasher `../scrypt-v17.0-dual/bdlminer-esp`, ou compiler sans les variables V17.3.
