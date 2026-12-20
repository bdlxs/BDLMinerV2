# Diagnostics : vrais compteurs TLS et `task_failures` (2026-12-20)

- `/api/diagnostics` → `tls` : nombre de connexions HTTPS (poignées de main), échecs, temps cumulé et dernier
  temps (TCP + TLS + en-têtes, mesurés autour de `initiate_request`), au lieu de zéros écrits en dur.
- `/api/stats` → `task_failures` : un bit par tâche qui n'a pas pu démarrer (mêmes valeurs que le firmware C++ :
  mineur 1, réseau 2, marché 4, MQTT 8, notifications 16, web 32), au lieu de 0. L'interface affichait déjà
  « A service could not start » quand ce champ est non nul.
- Vérifié : 100 tests hôte, clippy hôte et ESP sans avertissement, build release `-D warnings`
  (`BDL_SCRYPT_SRAM_GAP_CORE1=8`).
- **Non testé sur la carte** (tests matériels arrêtés à la demande de l'utilisateur), non flashé, non commité.
