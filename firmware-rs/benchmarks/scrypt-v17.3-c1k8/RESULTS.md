# Scrypt V17.3 — c1k8

**Statut : flashé et mesuré le 2026-12-18 (boot ee99a3fe).** 8 autotests PASS (4 par worker, chacun par son propre chemin).

- Configuration : scrypt0 (Core 1) en SRAM interne, k=8 (16 Kio) ; scrypt1 (Core 0) en PSRAM complète.
- Build : `BDL_SCRYPT_SRAM_GAP_CORE1=8 (Core 0 : PSRAM)`, `ESP_IDF_SDKCONFIG_DEFAULTS="sdkconfig.defaults;sdkconfig.psram"`,
  sans `BDL_SCRYPT_CORES` ni `BDL_SCRYPT_STAGGER_MS`,
  `cargo rustc --release --features m5stickc-plus2 --bin bdlminer-esp -- -D warnings`.
- Base : V17.0 (noyau assembleur V16.2 inchangé, instrumentation V17.0, sélection V17.1 inactive).
- Estimation [E] (plafond, pas une promesse) : Core 1 ≈ 9,1 M cycles/hash → ~26 H/s ; Core 0 ≈ mode B (31,5) → plafond ~58 H/s.
- SRAM interne libre attendue en fonctionnement : ≈ 87 Kio. Garde au démarrage : une zone SRAM est
  refusée (repli PSRAM, journalisé) si l'estimation descend sous 64 Kio.
- Plan, calculs et risques : `../scrypt-v17.3/PLAN.md`.

## Démarrage (`boot.log`)

    [scrypt] scrypt0: 16 KiB of SRAM taken, ~73 KiB expected free in operation
    [scrypt] Running cryptographic self-test (scrypt0, 16 KiB SRAM, lookup gap 8)   → 4 × PASS
    [miner] scrypt0 started on Core1 (16 KiB SRAM, lookup gap 8 at 0x3ffc0d20)
    [scrypt] Running cryptographic self-test (scrypt1, 128 KiB PSRAM)               → 4 × PASS
    [miner] scrypt1 started on Core0 (128 KiB PSRAM at 0x3f817440)
    [mem] all tasks started: internal 87 KB free (block 72 KB)

## Résultats (600 s, `tools/benchmark_scrypt.py`, à partir de 120 s d'uptime)

- **Moyenne : 56.72 H/s** (34032 hashes en 600.05 s)
  - +24,6 % face à V17.0 dual (45,52 H/s), +22,5 % face à V16.2 (46,30 H/s)
- Intervalles de 10 s : médiane 57.57, min 43.19 (reconnexion pool à 500 s,
  ≈ 2,2 s sans travail), max 59.26 H/s ; aucun sous 40 H/s
- Température : moyenne 47.8 °C, max 48 °C (+2,3 °C face à V17.0 dual)
- Pool : 1/61 relevé déconnecté, sessions +1, jobs +16, 0 share
- Mémoire interne (minimum observé, `MALLOC_CAP_INTERNAL`) : 86199 o libres, plus grand bloc
  69632 o, minimum historique 82459 o (V17.0 dual : 102 431 / 86 016 / 98 875)
- Redémarrages : aucun (boot_id constant). Log série : aucun panic, watchdog ni abort.

| Worker | Mémoire | H/s | cycles/hash | fill moy. (min) | random moy. (min) | PBKDF2 moy. |
|---|---|---:|---:|---:|---:|---:|
| scrypt0 (Core 1) | SRAM, k=8 | 25.65 | 9.30 M | 1.62 M (1.61) | 7.44 M (7.04) | 0.21 M |
| scrypt1 (Core 0) | PSRAM | 31.06 | 7.68 M | 4.04 M (3.68) | 3.18 M (2.84) | 0.46 M |

## Lecture

- Estimations vérifiées : Core 1 en SRAM k=8 à 9,30 M cycles par hash (estimé ~9,1 M) ; Core 0 à
  7,68 M, quasi identique au mode B (7,59 M, Core 0 seul). La contention a disparu : le Core 0 se
  comporte comme s'il était seul sur la carte.
- Remplissage en SRAM : 1,62 M cycles, soit 1 024 BlockMix sans attente mémoire. Les lectures
  aléatoires (7,44 M) portent le surcoût du lookup gap (3,5 BlockMix de plus en moyenne).
- Confirme H3 (contention autour de la PSRAM) comme facteur limitant de la V16/V17.0.

## Décision (provisoire)

Meilleur résultat mesuré à ce jour. **À confirmer** (1 800 s, puis A/B alterné avec V17.0 dual et
stabilité prolongée) avant de remplacer la référence V16.2. Points restant à valider : marge mémoire
avec HTTPS réactivé, stabilité Wi-Fi sur plusieurs heures.

## Limites

- Une seule mesure de 600 s, juste après le boot.
- Le profil de démarrage n'est pas exécuté (premier worker en SRAM).
- Noyaux décalés de ~0xf44 octets en Flash par rapport à l'ELF V17.0 dual.

## Vérifications au démarrage

Chaque worker exécute son propre autotest (4 lignes PASS par worker). Le journal indique la zone
utilisée (« 32 KiB SRAM, lookup gap 4 at 0x3ff… » ou « 128 KiB PSRAM at 0x3f8… ») et l'estimation
de mémoire libre. Le profil de démarrage n'est fait que si le premier worker utilise la PSRAM.

## Résultats

(à compléter après mesure)

## Restauration

Flasher `../scrypt-v17.0-dual/bdlminer-esp`, ou compiler sans les variables V17.3.

## Confirmation 1 800 s (2026-12-18, même boot ee99a3fe, sans reflash)

- **Moyenne : 56,74 H/s** (102 128 hashes en 1 800,05 s, à partir de 1 929 s d'uptime) : identique aux 600 s (56,72)
- Intervalles : médiane 57,58, min 44,77 (reconnexion pool), max 61,58 ; aucun sous 40 H/s
- Température : moyenne 45,9 °C, max 47 °C. Pool : sessions +3, 1/181 relevé déconnecté. Pas de redémarrage.
- Mémoire interne min. : 85 783 o libres, plus grand bloc 69 632 o, minimum historique 81 883 o (stable)
- scrypt0 25,65 H/s (9,31 M cycles/hash), scrypt1 31,09 H/s (7,68 M)
- Détail : `confirm-1800s.json`, `confirm-1800s.md`, `confirm-1800s.console.log`

Gain confirmé sur 40 min cumulées. Reste à faire : A/B alterné avec V17.0 dual, stabilité 1 h / 24 h, marge mémoire avec HTTPS réactivé.

## Stabilité 1 h (2026-12-18, même boot ee99a3fe, de 5 288 s à 8 888 s d'uptime)

- **Moyenne : 56,63 H/s** (203 856 hashes en 3 600,04 s) ; médiane 57,55, max 61,14
- 2 intervalles sous 40 H/s : 27,17 (1 390 s) et 38,24 (1 400 s), lors d'une reconnexion au pool (session 11 → 12)
- Pool : 6 reconnexions (sessions 9 → 15), 1/361 relevé déconnecté, 0 failover. Température : moyenne 47,8 °C, max 48 °C
- **Mémoire interne : marche de −8 Kio à 785 s**, juste après la reconnexion n° 11 : de 86,4 à 78,1 Kio libres (plus grand bloc de 68 à 62 Kio).
  Ensuite c'est stable : entre 77,7 et 79,2 Kio jusqu'à la fin, et les reconnexions 12 à 15 n'ajoutent rien. Le minimum historique est de 73 451 o.
  C'est une allocation unique ou une fragmentation, pas une fuite continue. Point à surveiller : il réduit la marge disponible pour HTTPS.
- Pas de redémarrage. Cumul sur le même boot : 2 h 28 d'uptime, avec 40 min + 60 min mesurées à 56,6–56,7 H/s.
