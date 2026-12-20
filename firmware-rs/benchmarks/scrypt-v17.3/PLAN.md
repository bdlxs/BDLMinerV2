# V17.3 — Scratchpad Scrypt en SRAM interne avec lookup gap

## Hypothèse

V17.0 a montré que la contention autour de la PSRAM est le premier facteur limitant : efficacité du
double cœur de 68 % ; avec l'autre worker actif, +77 % de cycles par hash sur le Core 0 et +27 % sur
le Core 1. Retirer un worker (ou les deux) de la PSRAM devrait supprimer cette contention.

## Technique (résultat Scrypt strictement identique)

128 Kio ne tiennent pas en SRAM interne (~103 Kio libres en fonctionnement). Le worker ne garde donc
qu'un bloc ROMix sur k (« lookup gap ») :

- remplissage : les 1 024 BlockMix restent identiques ; seul un bloc sur k est écrit ;
- lecture aléatoire de V[j] : on part du bloc gardé V[j − j mod k] et on refait j mod k BlockMix
  sur une copie de travail, soit (k−1)/2 BlockMix de plus en moyenne par lecture ;
- les noyaux assembleur V16.2 (`bdl_romix_fill_xtensa`, `bdl_romix_random_xtensa`,
  `bdl_blockmix_xtensa`) sont réutilisés sans modification ; k=1 (PSRAM complète) suit
  exactement le chemin V17.0.

Validation : tests natifs (vecteur RFC 7914 N=16 pour k = 1 à 16, 3 en-têtes N=1024 contre
`scrypt_pow`, autotest pour chaque k, moteur SRAM simulé contre moteur complet). Sur la carte,
chaque worker exécute l'autotest complet (dont le bloc genesis Litecoin N=1024) **par son propre
chemin**, avant de miner.

## Coût estimé [E]

À partir des mesures V17.0 : BlockMix = 1 570 cycles en SRAM ; PBKDF2 ≈ 0,20 M sur le Core 1.

| k | SRAM par worker | BlockMix par hash | cycles par hash | H/s par cœur (×0,994 de temps actif) |
|---|---:|---:|---:|---:|
| 1 (PSRAM, mesuré) | — | 2 048 | 6,78 M seul, 8,62 M en double | 35,2 seul / 27,7 en double |
| 2 | 64 Kio | 2 560 | ~4,2 M | ~57 |
| 4 | 32 Kio | 3 584 | ~5,9 M | ~40 |
| 8 | 16 Kio | 5 632 | ~9,1 M | ~26 |

## Variantes compilées

| Variante | Core 1 | Core 0 | SRAM prise | Plafond estimé | SRAM libre en fonctionnement (est.) |
|---|---|---|---:|---:|---:|
| `c1k4` | SRAM k=4 | PSRAM | 32 Kio | ~70 H/s | ~56-58 Kio → **refusé par la garde** (essai du 2026-12-18) |
| `c1k8` | SRAM k=8 | PSRAM | 16 Kio | ~58 H/s | ~72-74 Kio |
| `k8k8` | SRAM k=8 | SRAM k=8 | 32 Kio | ~50 H/s | ~56-58 Kio → refusé pour le 2e worker (attendu) |
| `default` | PSRAM | PSRAM | 0 | = V17.0 dual | ~90 Kio (8 bits) / 103 Kio (total interne) |

Correction (2026-12-18) : la mémoire libre ci-dessus est comptée en SRAM accessible octet par
octet (`MALLOC_CAP_8BIT`), celle que mesure la garde. Les ~103 Kio de V17.0 comptent aussi ~13 Kio
d'IRAM accessible seulement en 32 bits. Les premières estimations (71 / 87 Kio) étaient fausses
d'environ 13 Kio.

Pourquoi `c1k4` est la candidate principale : le Core 1 garde son code dans son propre cache et ses
données en SRAM, il ne touche donc presque plus le bus SPI ; le Core 0 se retrouve dans les
conditions du mode B (31,5 H/s mesurés, seul sur la PSRAM). Mettre aussi le Core 0 en SRAM k=8
coûterait plus de calcul qu'il ne ferait gagner de contention (estimation ~24 H/s contre 31,5).

Non compilées : k=2 sur un cœur (64 Kio → ~37 Kio libres en fonctionnement, refusé par la garde) et
k=4 sur les deux cœurs (64 Kio, même raison). Elles demanderaient de libérer de la SRAM ailleurs, par
exemple en plaçant les buffers Wi-Fi/lwIP en PSRAM (`CONFIG_SPIRAM_TRY_ALLOCATE_WIFI_LWIP`) : c'est un
changement de configuration à décider séparément.

## Garde mémoire (au démarrage, par worker)

SRAM libre estimée en fonctionnement = libre maintenant − zone − 56 Kio (tâches lancées après les
workers, mesuré en V17.0) − 13 Kio par pile de worker restant à créer. Si l'estimation passe sous
64 Kio (rafale de buffers RX Wi-Fi : jusqu'à 32 × 1,6 Kio) ou si aucun bloc assez grand n'existe, la
zone est refusée et le worker utilise la PSRAM complète. Tout est journalisé. Aucune réserve ESP-IDF
n'est modifiée.

## Protocole proposé

1. Flasher `c1k4` : vérifier les autotests (deux workers), la ligne « SRAM taken », la mémoire libre ;
   benchmark de 600 s.
2. Si gain hors bruit (> 2-3 %) : confirmation de 1 800 s, puis A/B alterné avec V17.0 dual.
3. Selon le résultat, `c1k8` et `k8k8` pour situer le compromis mémoire/débit.
4. Surveiller en particulier `internal_free` / `internal_min_free` dans `/api/diagnostics`, les
   reconnexions pool et les erreurs Wi-Fi. Un test avec les services HTTPS réactivés reste
   nécessaire avant toute intégration (étape « Intégration » de la feuille de route).

## Risques et limites

- Moins de SRAM libre (~71 Kio contre ~103) : risque pour les rafales Wi-Fi et pour TLS une fois
  HTTPS réactivé (les buffers mbedTLS sont en PSRAM : `MBEDTLS_EXTERNAL_MEM_ALLOC=y`).
- Les estimations ignorent une éventuelle contention sur la SRAM interne entre les deux cœurs.
- Noyaux décalés en Flash d'environ 0xac4-0xf54 octets par rapport à l'ELF V17.0 dual.
- Le profil de démarrage n'est plus exécuté quand le premier worker est en SRAM ; les phases
  restent mesurées en continu (`/api/diagnostics`).

## Résultats (2026-12-18)

| Variante | Statut | Total | scrypt0 (Core 1) | scrypt1 (Core 0) | Mémoire interne min. |
|---|---|---:|---:|---:|---:|
| V17.0 dual (référence) | mesuré 600 s | 45,52 H/s | 27,70 (PSRAM) | 17,84 (PSRAM) | 102 431 o |
| `c1k4` | SRAM refusée par la garde → PSRAM | — | — | — | — |
| **`c1k8`** | **mesuré 600 s** | **56,72 H/s** | 25,65 (SRAM k=8) | 31,06 (PSRAM) | 86 199 o |

`c1k8` : +24,6 % face à V17.0 dual, +22,5 % face à V16.2. Le Core 0 retrouve son débit du mode B
(31,5 H/s, Core 0 seul) : la contention PSRAM est supprimée. Détails : `../scrypt-v17.3-c1k8/RESULTS.md`.

Prochaines étapes proposées : confirmation de 1 800 s de `c1k8`, A/B alterné avec V17.0 dual, puis
stabilité 1 h / 24 h. Ouvrir k=4 sur le Core 1 (plafond estimé ~70 H/s) demanderait de libérer
~10 Kio de SRAM 8 bits ou d'abaisser le plancher de la garde : décision séparée.
