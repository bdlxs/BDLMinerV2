# Blocage du serveur web — enquête (2026-12-19)

## Incident d'origine
13:15 : juste après `POST /api/settings {"update":2}` (fin du run de 12,6 h), le serveur web ne répond plus
(port 80 puis refus), ping OK, USB non relié au PC → pas de journal série. Redémarrage manuel à 13:33 :
tout revient, `update=2` bien enregistré, aucun rapport de plantage.

## Tests de reproduction (carte reliée en USB, journal série `serial.log`)
| Test | Résultat |
|---|---|
| `update` 1 → 2 puis 2 → 1 | 200 en 0,08–0,13 s, aucun blocage |
| Flux en direct (SSE) qui ne lit plus (fenêtre TCP pleine) | 2ᵉ flux refusé (503, `MAX_STREAMS = 1`) ; le flux bloqué est abandonné par la carte après ~1 min 45 (`httpd_sock_err … 104`) ; 134/134 `/api/stats` OK pendant 5 min (`stress1.log`) |
| 20 connexions TCP inactives simultanées | `/api/stats` toujours OK en 0,2–0,3 s (`exhaust1.log`) |
| Endurance avec onglet SSE + sondage 30 s (`soak.log`) | aucune panne web ; mémoire interne 75–76 Ko, mini 67–69 Ko |
| Débranchement USB 17:34:14 → rebranchement 17:39:42 (sonde 1 s, `unplug.log`) | ping et web OK en continu, pas de redémarrage |

## Observations
- Deux coupures USB courtes spontanées (15:53, puis 17:33:18 → retour en ~6 s), sans redémarrage de la carte.
  À 15:53, le client SSE a perdu la carte ~20 s sur le réseau (`timed out`, `No route to host`).
- L'ouverture du port série redémarre la carte (lignes DTR/RTS) malgré `dtr=False, rts=False`.
- 17:15–17:40 : le hashrate passe de 56 à ~28 H/s : **protection thermique normale** (`limitation_reason: thermal`,
  `power_percent: 50`) car la température atteint 55–56 °C = `max_temp` (65) − 10 (`app/src/watch.rs:153`).

## Conclusion provisoire
Non reproduit. Écartés : le réglage `update`, un flux SSE bloqué, l'épuisement des sockets, le débranchement USB.
Restent : un effet de longue durée (> 12 h) ou un événement réseau (Wi-Fi/routeur) au moment de la requête.
Endurance + journal série en cours.

Note sonde : 17:40:37–42 web/ping KO = redémarrage provoqué par l'ouverture du port série (journal relancé
à 17:40) ; 17:40:21 un seul ping perdu (Wi-Fi à −80 dBm), web OK.

## Suite (19:14–22:22)
- 3ᵉ coupure USB spontanée à 19:14:22 (port revenu ensuite, carte non redémarrée). Le journal série n'est pas
  rouvert : l'ouverture du port redémarre la carte et remettrait l'endurance à zéro.
- 22:18 : 4 h 38 sans redémarrage ni panne web, 53,8–54,9 H/s, mémoire interne 73–75 Ko, mini 66 475 o
  (en baisse lente depuis 69 235 o à 17:00).

## Fin de l'endurance (2026-12-20)
- 13:27:36 : la carte disparaît du réseau — **débranchement par l'utilisateur**, pas un blocage.
- Bilan : **19 h 47 sans redémarrage ni panne du serveur web** (17:40 → 13:27), 54–56 H/s hors bridage thermique
  (28 H/s de 13:02 à 13:22, température ≥ 55 °C), 24 sessions pool, client SSE connecté en continu.
- Mémoire interne : libre 66–76 Ko ; **minimum en baisse lente** 69 235 → 66 475 → 65 987 → 61 175 → 60 015 o
  (plus grand bloc 51–59 Ko). Pas de panne, mais le minimum passe sous l'objectif de 64 Ko : à surveiller
  (pics ponctuels, peut-être TLS/reconnexions, ou fuite lente).

## Conclusion
Le blocage du 19/12 13:15 n'est pas reproduit : ni par le réglage `update`, ni par SSE, ni par l'épuisement des
sockets, ni par le débranchement USB, ni par la durée (19 h 47 > 12,6 h). Hypothèse la plus probable : incident
Wi-Fi/réseau ponctuel (signal −80 dBm). Point ouvert : la baisse lente du minimum de mémoire interne.

## Analyse mémoire (hors carte, 2026-12-20)
Relevés horaires de `soak.log` (boot 17:40) :

| Durée | Libre | Mini | Plus grand bloc | Sessions pool |
|---:|---:|---:|---:|---:|
| 0,6 h | 76 215 | 68 463 | 59 392 | 1 |
| 4,6 h | 73 483 | 66 475 | 59 392 | 7 |
| 9,6 h | 72 535 | 65 535 | 57 344 | 13 |
| 14,6 h | 70 079 | 62 359 | 55 296 | 18 |
| 19,6 h | 67 411 | 60 015 | 51 200 | 24 |

- Le **libre courant** baisse aussi (≈ 8,8 Ko en 19 h, ≈ 450 o/h, régulier, à partir d'~1,5 h après le boot) et le
  plus grand bloc rétrécit : fuite lente ou fragmentation, pas seulement un pic (le « mini » est un plancher
  historique qui ne remonte jamais).
- Les tampons applicatifs sont préalloués (journal, historique 288 points, file des shares) : ils ne grossissent pas.
- Tâches périodiques en HTTPS (allocations internes à chaque poignée de main) : stats anonymes toutes les 5 min
  (toujours HTTP 400), remote 5 min, marché 10 min, stats pool 30 min, mise à jour ; plus les reconnexions pool
  (~1/h) et l'enregistrement NVS de l'historique.
- Extrapolation : sous le seuil TLS (54 Ko libres) vers ~45 h de fonctionnement — les services HTTPS se mettent
  alors en pause d'eux-mêmes (garde `TLS_MIN_FREE`) ; épuisement complet de l'ordre de 6 jours si la pente reste
  identique.
- **Non corrigé** : impossible d'attribuer la fuite sans mesure sur la carte (tests matériels arrêtés à la
  demande de l'utilisateur). Piste pour plus tard : build de diagnostic qui journalise `internal_free` avant/après
  chaque requête HTTPS et chaque reconnexion pool, ou désactivation tour à tour de `sharehr`/marché.
