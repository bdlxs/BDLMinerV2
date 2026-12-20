# V17.1 — Désynchronisation des workers : plan et prédiction

## Hypothèse testée

Les phases ROMix des deux workers coïncident parfois (remplissage PSRAM simultané, par exemple) et
augmentent la contention ; décaler le démarrage de scrypt1 réduirait ces coïncidences.

## Implémentation (un seul facteur)

`BDL_SCRYPT_STAGGER_MS` (compilation, 0-1000, non défini = 0) : après le premier job, scrypt1 attend
N ms de plus que scrypt0 avant son premier batch. Les deux workers attendent ce job sur une même
boucle de 1 ms, sinon le décalage serait noyé dans l'attente de 100 ms de `run_worker`. Rien d'autre
ne change : ni pause permanente, ni verrou autour de ROMix.

ELF : `scrypt-v17.1-stagger-{5,10,15,20,30}ms/`. Référence 0 ms = `scrypt-v17.0-dual/bdlminer-esp`
(déjà mesurée). `scrypt-v17.1-stagger-0ms/` n'est que le build par défaut archivé, pas une variante
de test.

## Prédiction (à vérifier, pas un résultat)

[M] Benchmark V17.0 dual (600 s) : un hash coûte 8,62 M cycles (35,9 ms) sur le Core 1 et
13,40 M cycles (55,8 ms) sur le Core 0. Les deux workers n'ont donc pas la même période : leur
décalage relatif dérive d'environ 20 ms à chaque hash, et un décalage initial de 5 à 30 ms est
effacé dès le premier ou le deuxième hash. Chaque reconnexion au pool (≈ toutes les 10 min en
V16.4) redémarre en outre les workers à un instant aléatoire (attente de 100 ms).

**Je prédis donc l'absence d'effet durable.** Un écart de débit entre variantes viendrait plus
probablement du placement du code en Flash (noyaux décalés de 0x11c octets) que du décalage.

## Protocole proposé

1. Ne mesurer d'abord que deux variantes extrêmes, 10 ms et 30 ms (600 s chacune), en alternant
   avec la référence V17.0 dual : dual, 10 ms, dual, 30 ms. Écart attendu < 1 %, donc A/B nécessaire.
2. Examiner les intervalles de 10 s au cours du temps : un gain seulement dans les premières
   dizaines de secondes, puis une convergence, confirmerait la resynchronisation naturelle.
3. Ne mesurer 5, 15 et 20 ms que si 10 ou 30 ms montre un gain hors bruit et reproductible.

## Critère de décision

Rejet si aucune variante ne dépasse la référence de plus que l'écart observé entre deux mesures
dual. Dans ce cas, retirer `SCRYPT_STAGGER_MS` du firmware final et passer à V17.2 / V17.3.

## Ce qui serait pertinent à la place

Si les mesures A/B/C de V17.0 confirment H1 (cache PRO partagé), la contention ne vient pas d'un
alignement de phases mais du partage permanent d'un cache de 32 Kio par 256 Kio de scratchpads.
Les leviers sont alors le placement mémoire (V17.2) et la SRAM avec lookup gap (V17.3).
