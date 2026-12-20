# Baisse lente de la mémoire interne : mesure et première réduction (2026-12-20)

Contexte : `../web-hang/RESULTS.md` (≈ 450 o/h de mémoire interne perdus, cause non attribuée).
Ces modifications complètent `../diag-tls/` (compteurs TLS et `task_failures`), dans le même build.

## Modifications
1. **Mesure par service** (`app/src/runtime.rs`, `track_service`) : la tâche HTTPS (`esp/src/main.rs`) mesure la
   mémoire interne libre avant et après chaque passage de chaque service (notify, share, update, market, remote,
   block_status) ; seuls les passages qui ont fait une requête HTTPS (une poignée de main comptée) sont retenus.
   Le cumul est dans `/api/diagnostics` → `services_memory` (`requests`, `net_bytes`) et dans le tableau de bord
   (Diagnostics → « Memory kept by HTTPS » / « Mémoire retenue par HTTPS »). D'autres tâches allouent en même
   temps : une lecture isolée ne veut rien dire ; un cumul qui baisse sur des heures désigne le service fautif.
2. **Moins de requêtes inutiles** (`app/src/share.rs`) : quand le collecteur de statistiques refuse le rapport
   (HTTP 4xx, aujourd'hui 400 à chaque fois), le suivant attend 1 h au lieu de 5 min : 288 → 24 poignées de main
   TLS par jour pour ce service. Succès, erreur réseau et 5xx : toujours toutes les 5 min.

## Vérifications
- 102 tests hôte (dont 3 nouveaux), clippy hôte et ESP sans avertissement, build release `-D warnings`
  (`BDL_SCRYPT_SRAM_GAP_CORE1=8`), traductions FR vérifiées (`node i18n.mjs --check`).
- **Non testé sur la carte** (tests matériels arrêtés à la demande de l'utilisateur), non flashé, non commité.
- Pas de correction de la fuite elle-même : il faut d'abord la mesure du point 1 sur une longue durée.

## Pour le prochain essai sur la carte
Flasher ce build, laisser tourner > 12 h, puis lire `services_memory` : le service dont `net_bytes` baisse
régulièrement est la source ; si aucun ne baisse, la fuite est ailleurs (reconnexions pool, NVS, serveur web).
