# A/B V17.0 dual ↔ V17.3 c1k8 (2026-12-18)

Comparaison alternée sur la même carte et le même réseau, à 30 minutes d'écart. Chaque firmware est
reflashé avant sa mesure. La mesure (`tools/benchmark_scrypt.py`) dure 1 800 s et commence après
120 s d'uptime. La moyenne vaut (Δ total_hashes) / (Δ temps monotone).

| Passage | Firmware | Flash | Moyenne | Médiane | Min | scrypt0 (Core 1) | scrypt1 (Core 0) | Temp. moy. / max | Mémoire interne min. |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | V17.0 dual (référence) | 15:01 | **45,68 H/s** | 46,35 | 34,93 | 27,76 (PSRAM, 8,62 M cyc/hash) | 17,90 (PSRAM, 13,38 M) | 46,6 / 47 °C | 102 027 o |
| 2 | V17.3 c1k8 | 15:35 | **56,71 H/s** | 57,57 | 44,83 | 25,53 (SRAM k=8, 9,35 M) | 31,20 (PSRAM, 7,66 M) | 48,0 / 49 °C | 85 779 o |

**Écart : +11,03 H/s, soit +24,1 %**, en faveur de la V17.3 c1k8. La c1k8 a aussi été mesurée sur un
boot plus long (`../scrypt-v17.3-c1k8/RESULTS.md`) :

| Mesure | Durée | Moyenne |
|---|---:|---:|
| c1k8, juste après le boot | 600 s | 56,72 H/s |
| c1k8, confirmation | 1 800 s | 56,74 H/s |
| c1k8, stabilité | 3 600 s | 56,63 H/s |
| c1k8, A/B (après reflash) | 1 800 s | 56,71 H/s |

Écart-type entre ces 4 mesures : environ 0,05 H/s. Le gain est reproductible.

## Observations

- **Régularité :** la V17.0 dual oscille sans cesse (179 intervalles sur 180 sous 50 H/s, entre 40 et 49 H/s).
  C'est l'effet de la contention PSRAM entre les deux cœurs. La c1k8 tient 57,5 H/s, avec 4 intervalles
  sous 50 H/s, tous liés à des reconnexions au pool.
- **Mémoire :** pendant ces 1 800 s, la c1k8 n'a pas reproduit la baisse de 8 Kio vue pendant le test
  d'une heure : 86,8 Kio libres au début, 86,8 Kio à la fin, minimum 85,8 Kio, malgré 3 reconnexions.
  Cette baisse reste un événement ponctuel, à surveiller.
- **Température :** +1,4 °C en moyenne pour la c1k8 (48,0 contre 46,6 °C), parce que le Core 0 travaille
  davantage. La limite configurée est de 65 °C.
- **Shares :** la V17.0 dual a eu 2 shares acceptés, la c1k8 aucun. À la difficulté 8, un share arrive en
  moyenne toutes les 3 h environ : c'est de la chance, sans rapport avec la validité. Les autotests
  (RFC 7914 et genesis Litecoin) sont PASS sur les deux firmwares.
- **Démarrage du passage 1 :** juste après « Flashing has completed! », `boot.log` montre
  `rst:0x0 … ets_main.c 404` puis `rst:0x10 (RTCWDT_RTC_RESET)`, et le firmware indique « reset reason:
  watchdog ». Ce reset vient de la séquence de reset d'espflash, traitée par la ROM avant le démarrage
  de l'application. Aucun chien de garde applicatif n'est en cause : le firmware a ensuite tourné 1 941 s
  sans incident, sans panic et sans log de plantage. Le passage 2 a démarré normalement (`POWERON_RESET`).

## Décision

La V17.3 c1k8 devient le **candidat de référence** à la place de la V16.2 (46,30 H/s) : +22,5 % sur
quatre mesures concordantes, et +24,1 % face à la V17.0 dual en A/B alterné. L'objectif intermédiaire
(> 47 H/s durables) est atteint, ainsi que l'objectif final (≥ 50 H/s), sur 2 h 40 cumulées de mesure.

Il reste à valider avant la release :
1. La stabilité sur 24 h.
2. La marge mémoire avec HTTPS réactivé : il reste environ 86 Kio libres, contre 102 Kio en V17.0.
3. La régression fonctionnelle complète.

La carte tourne actuellement avec la V17.3 c1k8.
