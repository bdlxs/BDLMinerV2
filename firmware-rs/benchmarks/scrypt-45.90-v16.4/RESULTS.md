# Scrypt V16.4 — 45.90 H/s (sauvegarde a posteriori)

Sauvegarde créée le 2026-12-18, à partir de l'arbre de travail.

## Correspondance des sources

- `salsa8_xtensa.S` : V16.4 (différent de V16.2 et V16.3 ; identique à aucun `.bak`).
- `scrypt.rs`, `lib.rs`, `miner.rs`, `main.rs`, `sdkconfig.*` : identiques octet pour octet à V16.3.
- `bdlminer-esp` : ELF de `esp/target/.../release`, compilé le 2026-12-16 17:21:22,
  soit après la dernière modification de `salsa8_xtensa.S` (17:20:45). Correspondance
  déduite des dates, non prouvée par une recompilation reproductible.

## Benchmark

Le fichier `/tmp/bdlminer-v16.4-benchmark.json` **n'existe plus** (`/tmp` vidé, probablement
au redémarrage). Aucune donnée brute n'est disponible. Chiffres rapportés par l'utilisateur
(non revérifiables) :

- durée 604,04 s ; moyenne 45,90 H/s ; médiane 46,10 ; pic 10 s 47,73 ; min 41,34
- température moyenne 46,2 °C, max 47 °C
- scrypt0 (Core 1) ≈ 28 H/s ; scrypt1 (Core 0) ≈ 18,25 H/s
- image applicative 2 210 928 octets (53,55 % de la partition)

Attention : `task_failures` de `/api/stats` est codé en dur à 0 (app/src/web.rs) ; le
« 0 défaillance de tâche » n'est donc pas une mesure.

## Décision

Non retenue comme référence (−0,85 % face à V16.2 = 46,30 H/s, écart inférieur au bruit
d'une mesure unique).

## Restauration

    cp benchmarks/scrypt-45.90-v16.4/salsa8_xtensa.S core/src/salsa8_xtensa.S
    # les autres fichiers sont ceux de V16.3

## Observation longue durée (lecture API du 2026-12-18, firmware en marche = V16.4)

Une seule lecture de `/api/stats?history=0` et `/api/diagnostics` (pas un benchmark
time.monotonic ; le démarrage, ~2 min sans minage, est inclus dans l'uptime) :

- boot_id 94c58104, uptime 150 833 s (41,9 h), aucun redémarrage depuis le flash
- total_hashes 6 941 088 → **46,02 H/s** en moyenne sur 41,9 h
- débit fenêtré affiché : 46,32 H/s (scrypt0 27,90 ; scrypt1 18,42)
- pool : 246 sessions (≈ 1 reconnexion / 10 min), connecté 99,6 %, 0 failover
- waiting_ms (sans travail) : 724 s (scrypt0), 718 s (scrypt1), soit ≈ 0,48 %
- hashing_ms : 149 878 s / 149 971 s (≈ 99,4 % du temps dans `batch()`)
- température 46 °C à la lecture
