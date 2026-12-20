# V17.3 c1k8 + HTTPS : libérer de la RAM interne (2026-12-18)

Contexte : avec HTTPS réactivé, le garde-fou (plancher de 64 KiB, pile notify comptée) refusait la zone SRAM de
scrypt0 → 45,6 H/s (voir `../v17.3-https/RESULTS.md`). Décision utilisateur : libérer de la RAM, un facteur à la fois,
en gardant le plancher de 64 KiB.

## Exp 1 — 8 tampons WiFi TX statiques au lieu de 16 (`exp1-tx8/`) : **retenue**
Avec la PSRAM en malloc, ESP-IDF met les tampons d'émission WiFi en statique et en RAM interne (16 × 1,6 KiB).
Ajout de `CONFIG_ESP_WIFI_STATIC_TX_BUFFER_NUM=8` dans `esp/sdkconfig.psram` (sauvegarde : `exp1-tx8/pre-change/`).

- Démarrage : SRAM acceptée (« scrypt0 started on Core1 (16 KiB SRAM, lookup gap 8) »), 8 autotests PASS,
  85 Ko libres une fois tout démarré, HTTPS compris. 0 panic.
- Mesure de 1 800 s : **55,53 H/s** (médiane 56,01 ; min 43,11 ; 0 intervalle sous 40), 48,8 °C de moyenne et 49 °C au maximum.
- Mémoire interne au plus bas : **68 127 o** (> 64 KiB), plus grand bloc 57 Ko.
- HTTPS actif : un rapport de statistiques toutes les 5 minutes ; vérification de mise à jour au démarrage.
- Écart avec c1k8 sans HTTPS (56,71) : −2,1 %, dû à la tâche HTTPS sur Core 0 (TLS) et aux reconnexions du pool.

### Remarques séparées (pas des régressions du moteur)
- `[share] hashrate not shared: HTTP 400` : le serveur des statistiques anonymes refuse le rapport. TLS
  fonctionne (la réponse HTTP arrive), à examiner à part (format ou crypto LTC non acceptés côté serveur ?).
- `/api/diagnostics` `tls.handshakes` est codé en dur à 0 (`app/src/web.rs:515`), comme `task_failures` :
  ce n'est pas une mesure.
- Le pool se déconnecte environ toutes les 10 min (3 sessions en plus en 30 min), avec une reconnexion en 2 s ;
  c'était déjà le cas lors des runs précédents.

## Tests de l'interface et de non-régression (2026-12-18, firmware 3.0.0-beta.2 = exp1)

| Test | Résultat |
|---|---|
| Enregistrer un réglage depuis l'UI (`update` 2 → 1) | OK : « Saved and applied », relu à 1, sans redémarrage |
| Sauvegarde puis restauration du même fichier depuis l'UI | OK : redémarrage logiciel, 0 différence de réglages avant/après |
| Mise à jour OTA par le navigateur (beta.1 → beta.2, .bin de 2,15 Mo) | OK : progression puis « Validating firmware » ; redémarrage en 3.0.0-beta.2, 8 autotests PASS, c1k8 actif |
| Protection thermique (`maxtemp` 65 → 45 avec 47 °C mesurés) | OK : minage en pause (`hot`, puissance 0, en direct 0), bannière rouge « Temperature protection has paused mining », état « Cooling down ». Remis à 65 → minage repris (55,6 H/s) |
| Économie de batterie (`saver` activé temporairement, USB débranché) | OK : bascule `half` / 50 % environ 3 min après le débranchement (la batterie pleine reste au-dessus du seuil de 4,05 V, sans puce de mesure) ; hashrate en baisse (36,5 H/s en moyenne 1 min, toujours en train de descendre). USB rebranché → `full` 100 %. `saver` remis à désactivé |
| Bascule de pool (`pool2` tokenxpool.online:4006 + `rotateh=1`, temporaire) | OK côté mineur : chaque heure, passage au secours (`backup=True`, `failovers` 1) ; le secours refuse l'autorisation (`code 24 Authorization failed` : adresse ou crypto non acceptées sur ce port) → retour automatique au pool principal en 4 à 5 s, minage repris. Le minage sur le secours n'a pas pu être observé. Valeurs d'origine remises (`pool2` vide, 3333, `rotateh` 0). Journal : `failover/watch.log` |

Défaut d'ergonomie corrigé pendant les tests : après un redémarrage (restauration, OTA, réglage avec redémarrage,
bouton Redémarrer), la page Réglages restait bloquée jusqu'à un rechargement manuel. Elle se recharge maintenant
seule dès que le mineur répond avec un temps de fonctionnement frais (`reloadWhenBack`, `web/settings.js`),
inclus dans le build 3.0.0-beta.2.

Constat : la luminosité est passée de 100 à 60 pendant la manipulation de la carte (bouton de luminosité,
probablement). L'économie de batterie ne fait que plafonner le rétroéclairage, sans modifier le réglage. Laissée telle quelle.

Pendant le test de bascule, l'utilisateur a changé le pool principal (22:20 : `theminershaven.org:3041`, DOGE,
adresse DOGE) ; ce changement est conservé. Le run de 24 h tourne sur ce pool.
