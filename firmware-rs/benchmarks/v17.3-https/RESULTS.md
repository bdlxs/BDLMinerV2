# V17.3 c1k8 + HTTPS réactivé (2026-12-18)

Changement : la tâche HTTPS `notify` (notifications, statistiques, mises à jour) démarre aussi en Scrypt
(`esp/src/main.rs`, l'ancienne pause « HTTPS services paused for Scrypt benchmark » est supprimée) et sa pile de
14 KiB est comptée dans `SRAM_LATER_TASKS`, qui passe de 56 à 70 KiB. Le garde-fou devient donc plus strict ;
rien n'est désactivé. Mode de mise à jour passé de 2 à 1 depuis l'interface avant le flash (réglage appliqué
sans redémarrage, relu à 1).

## Résultat du flash (19:56)
- `POWERON_RESET`, 8 autotests PASS, 0 panic.
- **SRAM refusée pour scrypt0** : « internal 170 KiB free, ~58 KiB would stay free in operation, 64 KiB needed ».
  Les deux moteurs repassent en PSRAM (mode V17.0) : **45,6 H/s** (scrypt0 28,1, scrypt1 17,6).
- Mémoire avec HTTPS actif et sans zone SRAM : 89 Ko libres une fois tout démarré, **72,4 Ko au plus bas**
  après une requête HTTPS (vérification de mise à jour à 41 s : « no Rust release »).
- Estimation pour c1k8 avec HTTPS : 72,4 − 16 ≈ **56 Ko au plus bas**, sous le plancher de 64 KiB.

**Point d'arrêt du plan : décision demandée à l'utilisateur.**
