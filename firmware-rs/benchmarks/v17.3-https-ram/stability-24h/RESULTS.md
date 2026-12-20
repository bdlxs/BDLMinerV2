# Stabilité c1k8 + HTTPS (3.0.0-beta.2) — run arrêté à ~12,6 h (2026-12-19)

Lancé le 2026-12-19 vers 00:36 pour 24 h (`benchmark.console.log`) ; **arrêté à la demande de l'utilisateur
vers 13:14**, après ~12,6 h. Le script, interrompu (Ctrl-C), n'a pas écrit son JSON : les chiffres ci-dessous
viennent du journal console et d'une lecture de `/api/stats` et `/api/diagnostics` à 13:14.

- Pas de redémarrage pendant le run : uptime 45 599 s à 13:14 (démarrage vers 00:34, dû au retrait des réglages de
  test de bascule).
- **Moyenne : 55,77 H/s** = (2 542 608 − 6 288) hashes / (45 599 − 120) s (horloge de la carte, total_hashes).
  Intervalles de 30 s du journal : entre ~54 et ~57 H/s ; température 51–52 °C.
- Pool : 14 sessions, connecté 99,6 % du temps. **0 share** : ce pool DOGE impose une difficulté de 1024 ;
  meilleures difficultés 551,8 et 501,7, sous 1024. À 55,8 H/s, l'attente moyenne est d'environ 13 jours par share.
  Ce n'est pas un défaut du mineur.
- Mémoire interne : 70 Ko libres à 13:14, **minimum 63 079 o** (61,6 KiB). Légèrement sous l'objectif de 64 KiB du
  garde-fou (qui est une estimation au démarrage), sans erreur constatée jusque-là.
- HTTPS : `[share] hashrate not shared: HTTP 400` toutes les 5 min (côté serveur, déjà signalé).

## Incident à la fin (13:15)
Juste après l'arrêt, `POST /api/settings {"update":2}` (remise du mode de mise à jour d'origine) n'a jamais
reçu de réponse. Ensuite, le serveur web de la carte ne répondait plus (port 80 en timeout puis refusé),
alors que la carte répondait au ping. Au même moment, le câble USB n'était plus branché sur le PC (`/dev/ttyACM0`
absent) : pas de journal série disponible.
**Cause non établie** (débranchement ou passage sur batterie, blocage du serveur web, redémarrage en cours ?).
On ne sait pas si `update=2` a été enregistré. À vérifier sur la carte : écran, redémarrage, puis valeur
du mode de mise à jour.

### Après le redémarrage manuel par l'utilisateur (13:33)
La carte répond de nouveau. 3.0.0-beta.2, démarrage `power on`, 8 autotests PASS, c1k8 actif (SRAM, lookup gap 8),
pool DOGE connecté, 85 Ko de RAM interne libres une fois tout démarré. **`update=2` avait bien été enregistré**
(mode lu à 2). Aucun rapport de plantage (`crash` vide) : rien n'indique un panic, mais la cause du blocage du
serveur web reste inconnue.
