# Audit technique Scrypt — préalable à la V17 (2026-12-18)

Légende : **[F]** fait vérifié dans le code, la config effective ou la source ESP-IDF v5.3.2
du dépôt ; **[M]** mesure existante ; **[E]** estimation calculée ; **[H]** hypothèse à tester.

## 0. État du dépôt

- [F] Sources de travail = V16.4 avant intervention : `salsa8_xtensa.S` propre à V16.4 ;
  `scrypt.rs`, `lib.rs`, `miner.rs`, `main.rs`, `sdkconfig.*` identiques à V16.3.
- [F] Sauvegarde V16.2 : 10/10 sommes SHA256 valides.
- [F] Sauvegarde V16.4 créée : `benchmarks/scrypt-45.90-v16.4/` (sans JSON : `/tmp/bdlminer-v16.4-benchmark.json` n'existe plus).
- [F] V16.4 = V16.2 + deux boucles (`bdl_romix_*_loop_xtensa`) ajoutées en fin de fichier ; la base
  V16.2 a été restaurée pour la V17.0 (`scrypt.rs`, `salsa8_xtensa.S`), copies avant restauration dans
  `benchmarks/scrypt-v17.0/pre-change/`.
- [M] Firmware en marche (V16.4) lu le 2026-12-18 : 41,9 h sans redémarrage, 46,02 H/s moyen
  (total_hashes / uptime), 246 sessions pool (≈ 1 reconnexion / 10 min).

## 1-5. Mémoire

| Objet | Où | Allocation | Région |
|---|---|---|---|
| Scratchpad scrypt0 (Core 1) | `ScryptEngine::try_new` (app/src/miner.rs) appelé dans `main` (Core 0) | `Vec<u32>` de 32 768 + 7 mots via l'allocateur global → `malloc` | [F] PSRAM : `SPIRAM_USE_MALLOC=y`, `SPIRAM_MALLOC_ALWAYSINTERNAL=256` ; 128 Kio > plus grand bloc interne (84-88 Kio) |
| Scratchpad scrypt1 (Core 0) | idem, allouée juste après | idem | [F] PSRAM ; probablement contiguë à la première (allocateur TLSF) [H] |
| Bloc X (128 o), `bytes`, états HMAC/SHA | pile de la tâche worker (12 Kio) | pile | [F] SRAM interne (piles toujours internes) |
| Code Salsa/BlockMix/ROMix (~2,2 Kio) | `.flash.text` | — | [F] Flash, exécuté via le cache |

- [F] Capacités demandées : aucune explicite (malloc par défaut). L'alignement 32 o est obtenu
  par décalage manuel (`scratch_offset`, 7 mots de marge) ; le malloc ESP-IDF garantit 4 o (8 o TLSF).
- [F] Aucune allocation dynamique dans la boucle de hash (`batch()` : header copié sur la pile).
  Par batch, hors hash : deux prises de mutex (`add_hashes` est atomique, `miner.profile()` verrouille),
  `fetch_work` à chaque nouveau job, `on_candidate` (rare) qui peut allouer.
- [F] Le log `[mem]` après allocation, et l'adresse du scratchpad, sont désormais journalisés (V17.0).

## 6-9. Tâches, priorités, réveils

| Tâche | Cœur | Prio | Réveil |
|---|---|---|---|
| scrypt0 | 1 | 1 | `sleep(1 ms)` après chaque batch de 16 (≈ 0,57 s) |
| scrypt1 | 0 | 1 | idem (≈ 0,87 s) |
| main (boucle `renew_safety`, tick 1 s, log 30 s) | 0 | 1 | toutes les 20 ms |
| stratum | 0 | 3 | poll TCP 20 ms (50 réveils/s) |
| ui (écran) | 0 | 2 | 20 ms (50 Hz) |
| mqtt (si broker) | 0 | 1 | poll 200 ms |
| notify (HTTPS) | — | — | **suspendu en Scrypt** |
| httpd (esp_http_server) | aucune affinité | 5 (défaut IDF) [F partiel : pas de `core_id` dans http.rs] | requêtes |
| push_events (SSE) | aucune affinité | 5 (pthread défaut) | — |
| Wi-Fi | 0 | 23 | IRQ / trafic |
| lwIP tcpip | **aucune affinité** | 18 | trafic |
| esp_timer | 0 | 22 | timers |
| Timer Svc FreeRTOS | aucune affinité | 1 | — |
| mDNS | 0 | 1 | — |
| IDLE0 / IDLE1 | 0 / 1 | 0 | TWDT surveille IDLE0 seulement |

- [F] Tick FreeRTOS 1000 Hz sur chaque cœur ; ISR esp_timer sur CPU0.
- [F] TWDT 10 s, IDLE1 non surveillé, IDLE0 surveillé ; INT_WDT 800 ms sur les deux cœurs.
- [F] Les deux workers étant à prio 1, ils partagent le cœur 0 en round-robin avec `main` et mDNS.
- [F] Les écritures Flash (NVS : stats toutes les ≤ 10 min, historique toutes les 30 min ; OTA)
  désactivent les caches et suspendent l'autre cœur : les deux workers s'arrêtent pendant ce temps.

## 10-12. PSRAM et caches — constat principal

- [F] `components/esp_psram/esp32/esp_psram_impl_quad.c` : en double cœur, `PSRAM_MODE =
  PSRAM_VADDR_MODE_LOWHIGH` (« pro CPU has low 2M, app CPU has high 2M »), bits `DPORT_*_DRAM_HL`.
- [F] `esp_psram.c` mappe les 2 Mio physiques sur les 2 Mio **bas** de l'espace virtuel dans les deux MMU.
- [F→H] Conséquence (selon le commentaire ESP-IDF et le TRM, à confirmer par mesure) : **tous les accès
  PSRAM des deux cœurs passent par le cache du PRO CPU (Core 0)**, 32 Kio, qui sert aussi les
  instructions Flash du Core 0. Le cache APP (Core 1) ne sert que le code du Core 1.
- [F] Flash (DIO 80 MHz) et PSRAM (QIO 80 MHz) partagent le bus SPI0.

[E] Trafic mémoire par hash (lignes de 32 o) : remplissage 128 Kio → ~4 096 écritures (+ lectures si
write-allocate), lecture aléatoire 1 024 × 128 o → 4 096 lignes, soit 8 000 à 13 000 transferts de
ligne de ~1 µs chacun sur le bus SPI. Coût mémoire déduit du profil de démarrage [M] :
ROMix fill 3,61 M cycles contre 1 024 × 1 570 ≈ 1,61 M de calcul BlockMix → ~2,0 M de mémoire ;
ROMix random 2,92 M contre 1,61 M → ~1,3 M. **Environ 48 % du temps d'un hash isolé est mémoire.**
À 46 H/s, le bus SPI serait occupé ~50-60 % par les seuls scratchpads [E].

## 13. Comptabilisation du hashrate

- [F] Compteur atomique par worker incrémenté de 16 après chaque batch ; agrégation une fois par
  seconde (`Miner::tick`) dans `total_hashes` → quantification de 16 hashes et de 1 s.
- [F] `hashrate` = fenêtre glissante ; `hashrate_live` = fenêtre courte. Le benchmark doit utiliser
  Δtotal_hashes / Δmonotonic (fait par `tools/benchmark_scrypt.py`).
- [F] **`task_failures` est codé en dur à 0** dans `/api/stats` (app/src/web.rs) ; `tls` aussi dans
  `/api/diagnostics`. Les « 0 défaillance de tâche » passés ne sont pas des mesures.
- [F] `hashing_ms` (≈ 99,4 % du temps) est un temps mural : il inclut préemptions et interruptions.

## 14. Déséquilibre Core 0 / Core 1 (≈ 18,4 vs 27,9 H/s)

[M] cycles muraux par hash : Core 1 ≈ 8,6 M, Core 0 ≈ 13,0 M ; hash isolé au démarrage ≈ 6,9 M
(mesuré sur Core 0 dans `main`, un seul scratchpad actif, Wi-Fi connecté mais avant le
lancement de stratum, ui et httpd).

Causes candidates, par ordre de plausibilité :

1. [H1] **Cache PRO partagé (mode LOWHIGH)** : les 256 Kio des deux scratchpads évincent le code
   Flash du Core 0 (Salsa/BlockMix inclus) ; chaque défaut d'instruction coûte un accès SPI Flash
   partagé avec la PSRAM. Le Core 1 garde son code dans son propre cache.
2. [H2] Charge système sur Core 0 : Wi-Fi (23), esp_timer (22), stratum 50 Hz, ui 50 Hz, main 50 Hz,
   lwIP, httpd, NVS. Chaque réveil vide aussi les fenêtres de registres du worker.
3. [H3] Contention du bus SPI0 entre les deux workers (touche les deux cœurs, mais le Core 0 cumule
   en plus ses défauts d'instructions).
4. [H4] Suspension des deux cœurs pendant les écritures Flash (faible en moyenne, ponctuel).

Les modes V17.0 discriminent : B (Core 0 seul) ≪ A (Core 1 seul) → H1/H2 indépendamment de la
contention ; A+B vs C → contention ; `fill_min`/`random_min` proches entre cœurs mais moyennes
différentes → interférence (préemption ou cache) plutôt que coût intrinsèque. Pour séparer H1 de H2,
une étape de profilage FreeRTOS (`CONFIG_FREERTOS_GENERATE_RUN_TIME_STATS`, temps CPU par tâche) est
proposée dans un build de profilage distinct, non utilisé pour le benchmark principal.

## Piste à plus fort potentiel (V17.3, à valider avant implémentation)

[E] Scratchpad **en SRAM interne avec compromis temps/mémoire (« lookup gap » k)** : ne stocker
qu'un bloc V sur k et recalculer les autres à la demande (résultat Scrypt strictement identique,
technique standard des mineurs GPU). Coût moyen : (k−1)/2 BlockMix supplémentaires par lecture
aléatoire ; plus aucun accès PSRAM ni éviction du code Core 0.

| k | SRAM / worker | BlockMix / hash | cycles / hash [E] | H/s / cœur [E] |
|---|---:|---:|---:|---:|
| 1 (actuel, PSRAM) | 128 Kio | 2 048 | ~6,9 M mesuré, 8,6-13 M en double | 28 / 18 [M] |
| 4 | 32 Kio | 3 584 | ~6,0 M | ~40 |
| 8 | 16 Kio | 5 632 | ~9,2 M | ~26 |

Ces chiffres supposent l'absence de contention SRAM et ignorent la charge système du Core 0 :
ce sont des plafonds, pas des promesses. Contraintes : 2 × 32 Kio = 64 Kio sur ~102 Kio libres
(réserve interne 32 Kio, buffers RX Wi-Fi dynamiques internes) est risqué ; 2 × 16 Kio est plus sûr.
Variante : k=4 sur un seul worker, PSRAM pour l'autre. À décider après les mesures V17.0.

## Anomalies secondaires (non corrigées, hors benchmarks moteur)

- Estimation « 55,2 MH/s » : `share_based_hashrate = accepted_work × 2^32/65536 / seconds`
  (core/src/pool_diagnostics.rs) exige ≥ 3 shares acceptées. À ~46 H/s et une difficulté ~724,
  une share Scrypt demande ~10^6 s en moyenne : l'estimation ne peut pas venir des seules shares
  Scrypt de la fenêtre. Origine à rechercher (statistiques d'une session SHA-256d conservées,
  unité de difficulté du pool…) [H].
- Libellé Litecoin Scrypt accompagné d'une mention SHA-256d, avertissement de format d'adresse :
  non investigués ici.
- `task_failures` et `tls` codés en dur (voir § 13).

## Résultats V17.0 (mesurés le 2026-12-18, 600 s par mode, une mesure chacun)

| Mode | Total H/s | Worker | H/s | cycles/hash | fill moy. | random moy. | PBKDF2 moy. |
|---|---:|---|---:|---:|---:|---:|---:|
| A — Core 1 seul | 35,25 | scrypt0 | 35,22 | 6,78 M | 3,64 M | 2,93 M | 0,20 M |
| B — Core 0 seul | 31,52 | scrypt1 | 31,49 | 7,59 M | 3,95 M | 3,13 M | 0,47 M |
| C — dual | **45,52** | scrypt0 (Core 1) | 27,70 | 8,62 M | 4,31 M | 4,09 M | 0,23 M |
| | | scrypt1 (Core 0) | 17,84 | 13,40 M | 6,47 M | 5,94 M | 1,02 M |

Écarts (cycles par hash) :

| Comparaison | Total | fill | random | PBKDF2 |
|---|---:|---:|---:|---:|
| B face à A (Core 0 seul / Core 1 seul) | +0,81 M (+12 %) | +9 % | +7 % | **+135 %** |
| Core 1 : C face à A (effet de l'autre worker) | +1,85 M (+27 %) | +19 % | **+40 %** | +14 % |
| Core 0 : C face à B (effet de l'autre worker) | **+5,82 M (+77 %)** | +64 % | +90 % | **+115 %** |

- Efficacité du double cœur : 45,52 / (35,25 + 31,52) = **68 %**. La contention coûte ~21 H/s.
- Dans les trois modes, les workers passent 99,4-99,6 % du temps mural dans `batch()`, et chaque run a
  connu une reconnexion pool (≈ 2 s sans travail).

### Verdict sur les hypothèses

- **H2 (charge système sur Core 0) : effet réel mais secondaire.** Elle borne B à −10,6 % face à A ;
  les phases ROMix n'y prennent que +7 à +9 %.
- **H3 (contention mémoire entre workers) : confirmée, c'est le premier facteur.** Elle frappe aussi
  le Core 1 (lectures aléatoires +40 %), dont le code a pourtant son propre cache.
- **H1 (cache PRO partagé) : fortement étayée, pas prouvée.** Le code Flash exécuté rarement
  (PBKDF2/SHA-256, une fois par hash) est 2,35 fois plus lent sur le Core 0 seul que sur le Core 1
  seul, puis encore 2,15 fois plus lent quand l'autre worker tourne. Sur le Core 1, il ne bouge
  presque pas (+14 %). C'est la signature attendue d'un cache d'instructions du Core 0 évincé par le
  trafic PSRAM des deux scratchpads ; une préemption toucherait toutes les phases proportionnellement.
  Le profil de démarrage, exécuté sur le Core 0, affiche aussi un PBKDF2 ≈ 0,40 M.
- Le déséquilibre 28/18 vient donc surtout de la présence simultanée des deux scratchpads (+77 % sur
  le Core 0 contre +27 % sur le Core 1), pas du Wi-Fi ni des tâches système.

### Conséquences pour la feuille de route

1. **V17.1 (décalage de démarrage) : faible intérêt attendu.** Les périodes mesurées (35,9 ms sur le
   Core 1, 55,8 ms sur le Core 0) font dériver les phases de ~20 ms par hash ; la contention est
   permanente, pas liée à un alignement de phases. Voir `../scrypt-v17.1/PLAN.md`.
2. **V17.3 (SRAM + lookup gap) devient la piste principale** : elle supprime à la fois le trafic
   PSRAM (H3) et l'éviction du code du Core 0 (H1). Plafond indicatif : A mesure ~6,8 M cycles par
   hash en PSRAM sur un cœur sans contention ; l'estimation k=4 en SRAM reste ~6,0 M cycles.
3. Pistes V17.2 secondaires, moins coûteuses à tester :
   - code Flash du chemin chaud du Core 0 (PBKDF2/SHA-256, noyaux) en IRAM : gain maximal estimé à
     ~0,8 M cycles par hash sur le Core 0, soit ≈ +1 H/s au total. La V10 (Salsa seul en IRAM) avait
     régressé : à mesurer, pas à supposer ;
   - faire passer le scratchpad du Core 1 par le cache APP via l'alias des 2 Mio hauts (MMU) :
     potentiel élevé mais manipulation bas niveau risquée (cohérence de cache, allocateur).
     À étudier sur papier avant tout essai.
