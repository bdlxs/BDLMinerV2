# Scrypt V17.3 — k8k8

**Statut : compilé, NON flashé, NON mesuré.**

- Configuration : les deux workers en SRAM interne, k=8 (2 × 16 Kio), plus aucun accès PSRAM pour Scrypt.
- Build : `BDL_SCRYPT_SRAM_GAP_CORE1=8 BDL_SCRYPT_SRAM_GAP_CORE0=8`, `ESP_IDF_SDKCONFIG_DEFAULTS="sdkconfig.defaults;sdkconfig.psram"`,
  sans `BDL_SCRYPT_CORES` ni `BDL_SCRYPT_STAGGER_MS`,
  `cargo rustc --release --features m5stickc-plus2 --bin bdlminer-esp -- -D warnings`.
- Base : V17.0 (noyau assembleur V16.2 inchangé, instrumentation V17.0, sélection V17.1 inactive).
- Estimation [E] (plafond, pas une promesse) : Core 1 ~26 H/s ; Core 0 ~24 H/s (charge système ≈ +10 %) → plafond ~50 H/s.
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
