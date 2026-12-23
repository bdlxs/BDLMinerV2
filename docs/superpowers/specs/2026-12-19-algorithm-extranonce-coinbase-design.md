# Algorithme au lieu de crypto, extranonce, coinbase décodée (firmware V2, 2.7.0)

Validé avec l'utilisateur le 2026-12-19. Portée : firmware C++ de BDLMiner V2
(`src/`, `web/`, tests `test/host` et `test/web`). La V3 (`firmware-rs/`) n'est
pas touchée (en test dans une autre session).

## Intention

Simplifier le réglage : l'utilisateur choisit **comment** il mine (l'algorithme)
et le pool décide de la chaîne. Donner plus de visibilité sur le travail reçu
(extranonce, transaction coinbase décodée) et ouvrir le minage Scrypt sur les
cartes ESP32 sans ASIC.

## Objectifs

1. **Algorithme** : le réglage « Cryptomonnaie » est remplacé par « Algorithme »
   avec deux choix, SHA-256d et Scrypt.
   - La crypto est **déduite** de l'adresse de paiement (préfixes bech32 /
     CashAddr, octet de version Base58), puis des pools connus (table
     `coin::poolCompatible`), sinon « autre / inconnue ».
   - Adresse Base58 « 1… / 3… » sans autre indice : Bitcoin.
   - Sous Scrypt, « D… » = Dogecoin, « ltc1 / L / M » = Litecoin ; sous SHA-256d,
     « D… » = DigiByte.
   - Les fonctions propres à BTC (prix, halving, Stratum V2, stats de pool)
     restent actives quand la crypto déduite est BTC.
   - Les protections actuelles (bits d'algo DGB, bits POW_TYPE LCC, masque de
     version) s'appliquent à la crypto déduite.
   - Scrypt est grisé/refusé sur Bitaxe Gamma 601 et NerdNOS (ASIC SHA-256
     uniquement). Scrypt impose Stratum V1.
2. **Moteur Scrypt** : scrypt(N=1024, r=1, p=1) logiciel, entête 80 octets en
   mot de passe et sel. Une seule tâche de minage Scrypt ; zone de travail
   de 128 Ko en PSRAM si présente, sinon tas interne ; échec d'allocation =
   statut clair (« Scrypt : mémoire insuffisante »), pas de plantage.
   - Cible de part Scrypt : convention Stratum Scrypt, difficulté 1 =
     `0x0000ffff · 2^208` (65 536 fois plus facile que SHA-256d diff 1).
   - Cible réseau depuis `nbits` comme aujourd'hui ; identifiant de bloc toujours
     SHA-256d de l'entête.
   - Les statistiques (best diff, hashrate, parts) restent cohérentes avec la
     convention de difficulté Scrypt.
3. **Extranonce** :
   - Envoi optionnel de `mining.extranonce.subscribe` après la souscription
     (réglage « Extranonce subscribe », **désactivé par défaut** comme AxeOS,
     car certains pools coupent sur une méthode inconnue). Une erreur du pool
     sur cette requête est ignorée.
   - `mining.set_extranonce` (déjà géré) s'applique au prochain `notify`.
   - Le tableau de bord et `/api/stats` affichent extranonce1 (hex) et la taille
     d'extranonce2.
4. **Coinbase décodée** : carte « Travail en cours » du tableau de bord.
   - Hauteur de bloc (BIP34), signature du pool (texte imprimable du scriptSig),
     chaque sortie avec adresse et montant, sorties OP_RETURN nommées
     (engagement witness, etc.).
   - Indicateur : « ton adresse est payée directement » (solo) ou « le pool
     encaisse » (pool classique), par comparaison avec le script de l'adresse
     configurée.
   - Au plus 20 sorties listées, plus le total.

## Non-objectifs

- Pas de Scrypt sur ASIC, pas d'autres algorithmes (X11, etc.).
- Pas de choix manuel de la crypto (l'éventuel « forcer la crypto » viendra
  plus tard si un cas réel l'exige).
- Pas de changement de la V3 ni du site public au-delà de la doc et des
  traductions nécessaires.

## Anti-objectifs (échec même si « ça marche »)

- Un mineur BTC existant qui change de comportement après la mise à jour
  (pool, adresse, Stratum V2, hashrate).
- Des réglages illisibles par le firmware précédent en cas de retour arrière.
- Une baisse du hashrate SHA-256d (le chemin Scrypt ne doit rien coûter
  au chemin SHA-256d).
- Une coinbase décodée qui ralentit le minage ou fragmente le tas (décodage à la
  demande, pas à chaque job).

## Contraintes

- Les enregistrements de réglages (`cfgA/cfgB`, magic lié à `miningCoin`)
  restent lisibles par la 2.6.x : le champ `coin` continue d'être écrit avec la
  crypto déduite ; le nouveau champ `algo` est ajouté de façon compatible.
- Migration : un `coin` existant donne `algo = SHA-256d` ; la crypto est
  ensuite déduite de l'adresse.
- ESP32 classique : 320 Ko de DRAM partagés avec Wi-Fi et TLS.
- Tests hôte pour tout le code portable (`src/core`), tests web pour le
  tableau de bord.

## Approches considérées

- **Décodage de la coinbase** : (A) dans le firmware, code portable
  `src/core/coinbase.cpp` testé sur PC, JSON prêt à afficher ; (B) dans le
  navigateur à partir de l'hexa brut. B demande un SHA-256 JavaScript (pas de
  `crypto.subtle` sur une page http du réseau local) et duplique l'encodage
  d'adresses. **Choix : A**, le firmware a déjà SHA-256 et les décodeurs
  Base58/bech32 ; on ajoute les encodeurs.
- **Choix de la crypto** : (A) déduite de l'adresse ; (B) garder un menu caché
  ; (C) tout traiter comme « SHA-256d inconnu ». **Choix : A** (validé par
  l'utilisateur), C perdrait le prix, le halving et Stratum V2 pour BTC.
- **Scrypt** : logiciel seul, une tâche, PSRAM si possible. Plusieurs tâches
  Scrypt saturent la DRAM de l'ESP32 classique.

## Ordre de livraison

1. Correctif masque de version LCC/AUTO (fait sur la branche, testé).
2. Extranonce (petit).
3. Coinbase décodée (moyen).
4. Algorithme + Scrypt (gros).
5. Version 2.7.0, ESP32-CAM dans le formulaire de bug, docs.

## Laissé au constructeur

Noms internes, découpage des fichiers, emplacement exact de la carte dans le
tableau de bord, textes FR/EN, valeur exacte de la limite de sorties si 20
pose un problème de mémoire.
