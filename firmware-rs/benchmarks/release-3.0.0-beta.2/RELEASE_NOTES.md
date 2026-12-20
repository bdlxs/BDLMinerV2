# BDLMiner V3 — 3.0.0-beta.2 (M5StickC Plus2, Rust)

**Statut : préparée, non publiée.** Commits locaux `1b471a1`, `4724f91`, `db35021` (non poussés).

## Nouveautés
- **Minage Scrypt (Litecoin, Dogecoin)** sur l'ESP32, avec un noyau Salsa20/8 en assembleur Xtensa et deux moteurs :
  scrypt0 en SRAM interne avec lookup gap 8 sur le Core 1, scrypt1 en PSRAM sur le Core 0.
  - **≈ 55,5 H/s avec HTTPS actif** (56,7 H/s sans HTTPS), contre 46,3 H/s en V16.2.
  - Paramètres Scrypt inchangés (N=1024, r=1, p=1) ; autotests RFC 7914 et PoW du bloc genesis Litecoin à
    chaque démarrage, pour chaque moteur.
  - Garde-fou mémoire : la zone SRAM n'est prise que s'il reste ≥ 64 KiB de RAM interne en fonctionnement
    (tâche HTTPS comprise) ; sinon, retour automatique en PSRAM.
- **Nouvelle interface web** (disposition type AxeOS, angles droits) : barre latérale, indicateurs, historique,
  cartes Pool / Moteurs / Température et puissance / Système, sections repliées chargées à la demande,
  réglages par groupe avec recherche. Le tableau de bord pèse ~63 Ko au lieu de ~145 Ko.
- LTC et DOGE dans la liste des cryptos (l'ancienne page affichait « 8 »).
- Services HTTPS (notifications, statistiques, mises à jour) actifs aussi en Scrypt.
- 8 tampons WiFi TX statiques au lieu de 16 : ~13 Ko de RAM interne libérés.

## Validé sur la carte
- Mesures sur 1 800 s (Δtotal_hashes/Δtemps monotone) : 55,53 H/s avec HTTPS ; 0 intervalle sous 40 H/s.
- Mise à jour OTA par le navigateur, sauvegarde/restauration, enregistrement d'un réglage.
- Protection thermique (pause puis reprise), économie de batterie (50 % sur batterie),
  alternance et retour automatique vers le pool principal.
- Stabilité : 12,6 h sans redémarrage (voir plus bas).

## Limites connues
- Le serveur des statistiques anonymes répond HTTP 400 aux rapports de hashrate (côté serveur, à examiner).
- Sur batterie pleine, l'économie de batterie ne s'active qu'après ~3 min (pas de puce de mesure : seuil de 4,05 V).
- `/api/diagnostics` : `tls.*` et `task_failures` sont des valeurs fixes, pas des mesures.

## Fichiers
- `bdlminer-esp` : ELF (flash USB : `espflash flash … --partition-table partitions/rust_8MB_ota.csv`).
- `bdlminer-m5stickc-plus2-3.0.0-beta.2.bin` : image pour la mise à jour par le navigateur (Maintenance → Mise à jour).
- Build : `ESP_IDF_SDKCONFIG_DEFAULTS="sdkconfig.defaults;sdkconfig.psram" BDL_SCRYPT_SRAM_GAP_CORE1=8
  cargo build --release --features m5stickc-plus2`.

## Stabilité
Run de 24 h **arrêté à ~12,6 h** à la demande de l'utilisateur : **55,77 H/s** de moyenne, aucun redémarrage,
pool connecté 99,6 % du temps, mémoire interne au plus bas 63 079 o (un peu sous l'objectif de 64 KiB du garde-fou).
0 share sur ce pool DOGE (difficulté imposée 1024, environ 13 jours de moyenne par share à ce débit).
Détails : `../v17.3-https-ram/stability-24h/RESULTS.md`.

**Avant publication :** à la fin, le serveur web de la carte a cessé de répondre juste après un enregistrement
de réglage (USB débranché du PC, pas de journal série ; cause non établie). Après un redémarrage manuel, tout est revenu (réglage bien enregistré, aucun rapport de plantage). Non reproduit ensuite (voir benchmarks/web-hang/RESULTS.md : 19 h 47 d'endurance sans panne, USB débranché/rebranché sans effet) ; cause probable : incident Wi-Fi ponctuel. Le minimum de mémoire interne descend lentement (60 015 o après 19 h) : à surveiller. La marge mémoire de ~1,5 Ko sous l'objectif mérite aussi d'être revue.
