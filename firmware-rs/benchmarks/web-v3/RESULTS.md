# Interface web V3 : refonte (2026-12-18)

**Statut : compilée et testée localement (aperçu), NON flashée.** Config de build : V17.3 c1k8
(`BDL_SCRYPT_SRAM_GAP_CORE1=8`).

## Ce qui change

- La V3 a désormais sa propre interface dans `firmware-rs/web/`, intégrée par `app/src/web.rs`. Le
  dossier `web/` de la racine reste celui du firmware V2 Arduino (`tools/make_web.py`) : il n'est pas modifié.
- **Tableau de bord.** Écran principal : hashrate (moyenne 1 min, en direct, répartition par moteur),
  4 indicateurs (shares, meilleure difficulté, température, temps de fonctionnement), historique et pool.
  Le reste est replié : shares, réseau et blocs, appareil, mises à jour, diagnostics (vérification de la
  pool, moteurs, mesure de 10 min), autres miners. Une section repliée n'est ni rendue ni interrogée.
- **Réglages.** Un onglet par groupe, avec recherche, et une barre d'enregistrement qui n'apparaît
  qu'en cas de modification. Les fonctions sont les mêmes : schéma fourni par le firmware, découpage des
  URL stratum, préréglages de puissance, test de notification, écrans, sauvegarde et restauration,
  mise à jour OTA, redémarrage.
- **Journal.** Mêmes filtres. Il n'est redessiné que si le texte a changé, et le rendu passe par un
  DocumentFragment.
- **Corrigé :** les cryptos 8 (LTC) et 9 (DOGE) manquaient dans la liste ; l'ancienne page affichait « 8 ».
- **Retiré du V3 :** carte « Rust migration », qui n'existe que sur la V2, et lecture de l'API de
  public-pool par le navigateur, qui contournait une limite TLS de la V2.

## Performance

| | V2 (web/) | V3 (firmware-rs/web/) |
|---|---:|---:|
| Tableau de bord (HTML + CSS + JS) | ≈ 145 Ko | ≈ 60 Ko |
| Total des sources servies | ≈ 186 Ko | ≈ 115 Ko |
| Image firmware c1k8 | 2 219 200 o | 2 146 976 o (−72 Ko) |

- Chaque page ne charge que ses propres traductions. Elles sont générées par `web/i18n.mjs` à partir
  de l'ancienne interface et de `web/i18n-fr.json`.
- À chaque événement en direct (toutes les 2 s), seuls les textes modifiés sont réécrits : il n'y a
  plus de reconstruction des ~25 tuiles.
- Le graphique n'est redessiné que si l'historique, la période ou la largeur change. Le survol déplace
  un curseur, sans redessin.
- L'historique est téléchargé seulement quand `history_revision` change (toutes les 5 min), au lieu
  d'être vérifié toutes les 3 s.

## Validation

- `cargo test -p bdlminer-core -p bdlminer-app` : 98 tests réussis. Clippy natif et clippy ESP propres,
  `cargo rustc --release … -D warnings` OK.
- Aperçu local (`web/dev/preview.py`, avec des relevés réels anonymisés), en FR, sur ordinateur
  (1 280 px) et sur mobile (390 px, sans défilement horizontal) : 0 erreur console. Testés : saisie →
  barre d'enregistrement, recherche « mqtt » → 4 champs, onglet Maintenance, 10 cryptos.
- Captures : `dashboard-desktop.png`, `dashboard-open.png` (avant correctifs), `dashboard-mobile.png`,
  `settings-desktop.png`, `log-desktop.png`.
- **Pas encore testé sur la carte.** À vérifier après le flash : flux en direct `/api/events`,
  enregistrement réel d'un réglage, OTA, sauvegarde.

Sauvegarde d'avant le changement : `pre-change/web.rs` et `pre-change/web-v2/`.

## Révision 2 : disposition type AxeOS, angles droits (2026-12-18)

Demandée par l'utilisateur : « je veux pas que les coins soient arrondis et je veux que ça soit organisé comme AxeOS ».

- Plus aucun coin arrondi (`border-radius:0` partout, sauf les pastilles d'état rondes).
- Barre latérale : Tableau de bord ; Réglages → Pool, Affichage, Notifications, Sécurité, Réseau,
  Maintenance (ancres `/settings#pool`…) ; Système → Journal. Sur mobile, elle devient une barre
  d'icônes horizontale en haut.
- Barre du haut : titre de la page et état EN LIGNE.
- Tableau de bord : 4 indicateurs (hashrate, shares, meilleure difficulté, température), historique en
  pleine largeur, puis 4 cartes : Pool, Moteurs (répartition scrypt0/scrypt1), Température et puissance,
  Système (fonctionnement, dernier redémarrage, firmware, WiFi, mémoire). Les sections repliées sont
  conservées et toujours chargées seulement à l'ouverture.
- Réglages : un groupe par entrée de la barre latérale ; la recherche porte sur tous les groupes.
- Validation : 98 tests, clippy natif et ESP propres, build release OK. Image firmware : 2 150 064 o.
  Tableau de bord ≈ 63 Ko. Aperçu sans erreur console, ordinateur et mobile (390 px, pas de défilement
  horizontal). Captures : `axeos-*.png`. **Pas flashé.**

## Flash et vérification sur la carte (2026-12-18, 19:36)

Après accord explicite de l'utilisateur (« oui »). ELF `bdlminer-esp` (V17.3 c1k8 et interface V3 révision 2),
SHA256 `0dd91af2…17c2c9`. Journal : `boot.log` (adresse et SSID masqués).

- Démarrage `POWERON_RESET`. **Les 8 autotests réussissent** : 4 par moteur, scrypt0 en SRAM avec lookup gap 8 et scrypt1 en PSRAM. Aucun panic ni watchdog.
- Minage à 56,6 H/s environ (scrypt0 25,7, scrypt1 31,2), 48 °C ; mémoire interne de 78 Ko au plus bas.
- Interface sur la carte : page complète en 0,67 s. Ressources réellement transférées : CSS 13,6 Ko, common 7,7 Ko,
  dashboard 34,8 Ko, stats 3,3 Ko, historique 4,8 Ko. Flux en direct `/api/events` ouvert (SSE).
  Section Diagnostics chargée à l'ouverture. `/settings#safety` affiche le seul groupe Sécurité, avec
  10 cryptos dans la liste ; `/log` répond 200. 0 erreur console.
- Pas testé (cela modifierait la configuration ou le firmware) : enregistrement d'un réglage, mise à jour OTA par le navigateur,
  restauration d'une sauvegarde.
