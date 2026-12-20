# Scrypt V17.1 — décalage de démarrage de scrypt1 : 20 ms

**Statut : compilé, NON flashé, NON mesuré.**

- Base : V17.0 dual (noyau V16.2 + instrumentation), plus `SCRYPT_STAGGER_MS` dans `esp/src/main.rs`.
- Build : `BDL_SCRYPT_STAGGER_MS=20` (0 = variable non définie), sans `BDL_SCRYPT_CORES`,
  `ESP_IDF_SDKCONFIG_DEFAULTS="sdkconfig.defaults;sdkconfig.psram"`.
- Facteur testé : scrypt1 (Core 0) attend 20 ms après le premier job avant son premier batch.
  Les deux workers attendent ce job sur la même boucle de 1 ms.
- Limite : les noyaux sont décalés en Flash par rapport à l'ELF V17.0 dual (0x10 pour 0 ms,
  0x11c pour 5-30 ms) : placement de cache du code différent. La référence mesurée pour 0 ms
  est `../scrypt-v17.0-dual/bdlminer-esp`.
- Plan et prédiction : `../scrypt-v17.1/PLAN.md`.

## Résultats

(à compléter après mesure)

## Restauration

Flasher `../scrypt-v17.0-dual/bdlminer-esp`, ou compiler sans `BDL_SCRYPT_STAGGER_MS`.
