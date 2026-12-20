# Algorithme, extranonce et coinbase décodée : plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Firmware V2 2.7.0 : choix de l'algorithme (SHA-256d / Scrypt) avec crypto déduite de l'adresse, `mining.extranonce.subscribe` optionnel, carte « Travail en cours » avec la coinbase décodée.

**Architecture:** Tout le code de protocole, de détection et de décodage est portable dans `src/core/` (testé sur PC par `test/host/run.sh`). `settings.miningCoin` reste la variable « crypto effective » lue par les ~30 appels existants, mais elle est désormais calculée par `coin::detect()` au chargement et à l'application des réglages. Le moteur Scrypt est une tâche logicielle unique dans `miner.cpp`, hors builds ASIC.

**Tech Stack:** C++17 Arduino-ESP32 / PlatformIO, ArduinoJson 7, tests hôte g++ + Python, tests web Node (`test/web/test_pages.cjs`).

**Spec:** `docs/superpowers/specs/2026-12-19-algorithm-extranonce-coinbase-design.md`

## Global Constraints

- Dépôt `/home/bdlxs/BDLMinerV2-site`, branche `feature/algorithm-extranonce-coinbase`. Ne pas toucher `firmware-rs/`.
- Un mineur BTC existant (coin 0, adresse BTC) garde exactement le même comportement : pool, Stratum V2, masque de version, hashrate.
- Les réglages restent lisibles par la 2.6.x : la valeur persistée de `coin` est toujours ≤ 7 (`coin::legacyId()`), les nouvelles clés (`algo`, `xnsub`) sont ignorées par l'ancien firmware.
- Scrypt : N=1024, r=1, p=1, sortie 32 octets, entête de 80 octets en mot de passe et en sel. Difficulté Scrypt = difficulté SHA-256d du même hash / 65536.
- Scrypt interdit sur `BOARD_ASIC` (Gamma 601, NerdNOS) et avec Stratum V2.
- `xnsub` désactivé par défaut. Coinbase : au plus 20 sorties détaillées.
- Commits terminés par `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Pas de push sans accord.
- Vérification complète après chaque tâche : `./test/host/run.sh` (exit 0) et `cd test/web && npm test` (toutes les vérifications OK).

## Review Focus

1. Adresse « 1… / 3… » sur un pool BCH/BSV connu (`bsv.solopool.org`) : la crypto déduite est celle du pool, pas BTC (test dans la tâche 3).
2. Nom de compte de pool sans adresse (`monCompte.worker`) : crypto « AUTO », aucune erreur de validation, minage SHA-256d normal (test dans la tâche 3).
3. Coinbase tronquée ou malformée (varint trop long, nombre de sorties > octets restants) : `decode()` renvoie `false` sans lire hors du tampon (test sous ASan dans la tâche 2).
4. Pool qui répond par une erreur à `mining.extranonce.subscribe` : la session continue, l'erreur n'est comptée ni comme part rejetée ni comme échec d'authentification (test dans la tâche 1).
5. Scrypt sans mémoire (allocation de 128 Kio refusée) : statut lisible, pas de plantage, l'API répond toujours (test hôte de `scrypt::Engine::begin()` avec un allocateur qui échoue, dans la tâche 4).

---

### Task 1: Extranonce subscribe et affichage

**Files:**
- Modify: `src/core/stratum.h`, `src/core/stratum.cpp`, `src/settings.h`, `src/settings.cpp`, `src/net.cpp`, `src/web.cpp`, `src/miner.h`, `src/miner.cpp`, `web/dashboard.js`, `web/common.js`, `web/settings.js`
- Test: `test/host/test_bm1370.cpp` (bloc BIP310 existant), `test/web/test_pages.cjs`

**Interfaces:**
- Produces: `std::string stratum::Protocol::extranonceSubscribe();` (id `kIdExtranonce = 5`) ; `bool minerCurrentJob(work::Job &out);` (copie de `board` sous `jobMutex`, `false` si `!boardValid`) ; champ `bool Settings::extranonceSubscribe = false;` clé `"xnsub"` (Bool, groupe "Pool", libellé "Send mining.extranonce.subscribe") ; `/api/stats` gagne `"extranonce1"` (hex) et `"extranonce2_size"`.

- [ ] **Step 1: Test hôte qui échoue**

Dans `test_bm1370.cpp`, après le bloc LCC/AUTO :
```cpp
proto.reset();auto xn=proto.extranonceSubscribe();
assert(!deserializeJson(json,xn)&&json["id"]==5&&json["method"]=="mining.extranonce.subscribe"&&json["params"].size()==0);
assert(proto.handleLine(R"({"id":5,"result":null,"error":[20,"Method not found",null]})")==stratum::Event::None);
assert(proto.handleLine(R"({"id":5,"result":true,"error":null})")==stratum::Event::None);
assert(proto.handleLine(R"({"method":"mining.set_extranonce","params":["aabbccdd",4]})")==stratum::Event::None);
```
- [ ] **Step 2:** `./test/host/run.sh` → échec de compilation (`extranonceSubscribe` absent).
- [ ] **Step 3:** Implémenter `extranonceSubscribe()` et le traitement de la réponse id 5 dans `handleLine` (retour `Event::None` dans tous les cas, `lastError_` inchangé). Ajouter le réglage `xnsub` (après `"pass"` dans `kSettings`). Dans `net.cpp`, cas `Subscribed` : après `authorize()`, si `settings.extranonceSubscribe`, envoyer `proto.extranonceSubscribe()`. Ajouter `minerCurrentJob()` et les deux champs de `/api/stats` (lus via `minerCurrentJob`).
- [ ] **Step 4: Test web** dans `test_pages.cjs` : `check('dashboard shows the extranonce', …)` avec `stats:{extranonce1:'aabbccdd',extranonce2_size:4}` ; attendre le texte `aabbccdd` et `4` dans la carte « Pool & wallet ». FR : « Extranonce 1 », « Taille extranonce 2 ».
- [ ] **Step 5:** Afficher les deux valeurs dans la grille « Pool & wallet » de `dashboard.js` (masquées si absentes). `settings.js` affiche `xnsub` comme case à cocher du groupe Pool (FR « Envoyer mining.extranonce.subscribe »).
- [ ] **Step 6:** `./test/host/run.sh` exit 0 et `npm test` OK.
- [ ] **Step 7: Commit** `Stratum: optional mining.extranonce.subscribe, extranonce on the dashboard`.

### Task 2: Coinbase décodée

**Files:**
- Create: `src/core/coinbase.h`, `src/core/coinbase.cpp`
- Modify: `src/core/coin.h`, `src/core/address.h`, `src/core/address.cpp`, `src/web.cpp`, `web/dashboard.html`, `web/dashboard.js`, `web/common.js`, `test/host/run.sh` (ajouter `src/core/coinbase.cpp` à `CORE`)
- Test: `test/host/test_coinbase.cpp` (nouveau, ajouté à `run.sh`), `test/web/test_pages.cjs`

**Interfaces:**
- Consumes: `minerCurrentJob(work::Job&)` (tâche 1), `work::Job::blockHeight(unsigned)`.
- Produces:
```cpp
namespace coin { struct Params { uint8_t p2pkh, p2sh; const char *hrp; };
                 Params params(unsigned id); }            // mainnet ; BCH/BSV/XEC/AUTO = BTC
namespace address {
  std::string encode(const uint8_t *script, size_t length, unsigned coin); // "" si non standard
  bool scriptPubKey(const std::string &user, unsigned coin, std::vector<uint8_t> &out);
}
namespace coinbase {
  struct Output { uint64_t value; std::string address; std::string kind; bool mine; };
  struct Decoded { uint32_t height = 0; std::string tag; std::vector<Output> outputs;
                   size_t outputCount = 0; uint64_t total = 0; bool paysMe = false; };
  bool decode(const work::Job &job, unsigned coin, const std::string &user,
              Decoded &out, size_t maxOutputs = 20);
}
```
  `kind` ∈ `"P2PKH" "P2SH" "P2WPKH" "P2WSH" "P2TR" "OP_RETURN" "other"`. Paramètres : BTC (0, 5, "bc"), DGB (30, 63, "dgb"), PPC (55, 117, "pc"), LCC (28, 50, "lcc"). Les cryptos Cash s'affichent en Base58 legacy (choix assumé). Route `GET /api/job` (pas de mot de passe, `Cache-Control: no-store`) → `{"height","tag","extranonce1","extranonce2_size","outputs":[{"value","address","kind","mine"}],"output_count","total","payout":"solo"|"pool"|"unknown"}`, `404` sans travail.

- [ ] **Step 1: Tests hôte qui échouent** (`test_coinbase.cpp`) :
  - `encode` : script P2WPKH `0014751e76e8199196d454941c45d1b3a323f1433bd6` → `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` ; P2PKH `76a91462e907b15cbf27d5425399ebf6f0fb50ebb88f1888ac` → `1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa`.
  - `scriptPubKey("bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4.rig1", BTC, s)` → les 22 octets ci-dessus.
  - `decode` sur une coinbase de test assemblée dans le test (version 1, une entrée avec scriptSig `03 a0860100` + `"/BDL test/"`, deux sorties : 312500000 sat vers le P2WPKH ci-dessus, 0 sat OP_RETURN `6a24aa21a9ed…`) avec `user` = cette adresse : `height==100000`, `tag=="/BDL test/"`, `outputCount==2`, `outputs[0].mine && paysMe`, `outputs[1].kind=="OP_RETURN"`, `total==312500000`.
  - Robustesse (Review Focus 3) : la même coinbase tronquée à chaque longueur de 0 à N-1 → `decode` renvoie `false` ; nombre de sorties `0xfd ffff` → `false`. Compiler ce test aussi avec `-fsanitize=address,undefined` dans `run.sh`.
- [ ] **Step 2:** `./test/host/run.sh` → échec (fichiers absents).
- [ ] **Step 3:** Implémenter `coin::params`, `address::encode` / `scriptPubKey` (réutiliser `kBase58`, `kBech32`, `polymod` de `address.cpp` ; bech32m pour la version 1), puis `coinbase::decode` : coinbase = `coinb1 + extranonce1 + extranonce2Size zéros + coinb2` ; ignorer un marqueur segwit `00 01` ; exiger exactement une entrée ; `tag` = suites ASCII imprimables de ≥ 3 caractères du scriptSig après le push de hauteur, jointes par une espace, coupées à 64 caractères.
- [ ] **Step 4:** `./test/host/run.sh` exit 0.
- [ ] **Step 5: Test web** : `check('current job card decodes the coinbase', …)` ; le fixture répond à `/api/job` avec deux sorties (une `mine:true`) et `payout:'solo'` ; la carte « Travail en cours » montre la hauteur, la signature, les adresses, les montants en BTC (8 décimales) et « Ton adresse est payée directement ». Avec `payout:'pool'` : « Le pool encaisse les récompenses ». Avec 404 : carte masquée.
- [ ] **Step 6:** Route `/api/job` dans `web.cpp` ; carte `<section class="panel" id="job-panel">` après « Pool & wallet » dans `dashboard.html` ; `dashboard.js` la rafraîchit à chaque changement de `block_height` dans les stats et toutes les 60 s au plus ; textes FR dans `common.js`.
- [ ] **Step 7:** `./test/host/run.sh` exit 0 et `npm test` OK.
- [ ] **Step 8: Commit** `Dashboard: decoded coinbase of the current job`.

### Task 3: Réglage « Algorithme » et crypto déduite

**Files:**
- Create: `src/core/coin_detect.h`
- Modify: `src/core/coin.h`, `src/core/address.cpp`, `src/settings.h`, `src/settings.cpp`, `src/settings_store.h`, `src/settings_apply.h`, `src/web.cpp`, `web/settings.js`, `web/common.js`, `docs/mining-coins.md`
- Test: `test/host/test_coin_detect.cpp` (nouveau, dans `run.sh`), `test/host/test_settings_persistence.py`, `test/web/test_pages.cjs`

**Interfaces:**
- Consumes: `address::parse(user, coin)`, `coin::poolCompatible`.
- Produces:
```cpp
namespace coin {
  enum Id : uint8_t { BTC=0, BCH, BSV, XEC, DGB, PPC, AUTO, LCC, LTC, DOGE, Count };
  enum Algo : uint8_t { SHA256D = 0, SCRYPT = 1 };
  inline Algo algoOf(unsigned id);         // LTC, DOGE → SCRYPT
  inline uint8_t legacyId(unsigned id);    // LTC, DOGE → AUTO ; autres inchangés
  uint8_t detect(const char *user, const char *poolHost, uint8_t algo); // coin_detect.h
}
```
  `Settings::miningAlgo` (uint8, clé `"algo"`, groupe "Pool", libellé "Mining algorithm", défaut 0). `void settingsDeriveCoin(Settings &)` dans `settings.cpp` : `miningCoin = coin::detect(btcAddress, poolHost, miningAlgo)`. LTC : Base58 48 / 50 (et 5), hrp `ltc` ; DOGE : Base58 30 / 22, pas de bech32.

- [ ] **Step 1: Tests hôte qui échouent** (`test_coin_detect.cpp`), `detect(user, host, algo)` :
  - `("bc1q…", "public-pool.io", SHA256D)` → BTC ; `("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa", "pool.example", SHA256D)` → BTC.
  - `("1A1zP…", "bsv.solopool.org", SHA256D)` → BSV ; `("bitcoincash:q…", "x", SHA256D)` → BCH ; `("dgb1…", …)` → DGB ; `("D…" DGB Base58, …, SHA256D)` → DGB.
  - `("D…" même chaîne, …, SCRYPT)` → DOGE ; `("ltc1q…", …, SCRYPT)` → LTC ; `("L…", …, SCRYPT)` → LTC.
  - `("monCompte.worker", "pool.example", SHA256D)` → AUTO (Review Focus 2) ; même chose sous SCRYPT → LTC.
  - `legacyId(LTC)==AUTO`, `legacyId(DOGE)==AUTO`, `legacyId(DGB)==DGB`.
- [ ] **Step 2:** `./test/host/run.sh` → échec.
- [ ] **Step 3:** Implémenter `detect` : pools connus de `poolCompatible` d'abord, puis préfixes CashAddr / bech32, puis l'octet de version Base58 selon l'algorithme ; sinon AUTO (SHA-256d) ou LTC (Scrypt). Étendre `parseBase58` / `parseSegwit` à LTC et DOGE.
- [ ] **Step 4: Persistance** (`test_settings_persistence.py`) : un enregistrement avec `miningCoin = LTC` est encodé avec `"coin": 6` et `"algo": 1`, se relit avec le magic attendu, et l'ancien décodeur (clé `algo` ignorée, `coin` ≤ 7) l'accepte. Implémenter : `encode` écrit `legacyId(miningCoin)` et choisit le magic sur cette valeur ; après `load` et après chaque application de réglages, appeler `settingsDeriveCoin`.
- [ ] **Step 5: Validation** (`settings_apply.h`) : remplacer le contrôle « adresse pour la crypto sélectionnée » par : `algo` ≤ 1 ; `algo == 1` refusé sur `BOARD_ASIC` (« Scrypt is not supported by this board's ASIC ») et avec un protocole Stratum V2 (« Scrypt requires Stratum V1 ») ; `poolError` appelé avec la crypto déduite. `"algo"` n'est pas dans `settingIsLive` (redémarrage).
- [ ] **Step 6: Interface** : `/api/settings` (GET) renvoie `capabilities.scrypt` (`false` sur ASIC) et `detected_coin` (ticker + nom). `settings.js` remplace le menu `coin` par `algo` (`[[0,'SHA-256d'],[1,'Scrypt']]`, Scrypt désactivé si `!capabilities.scrypt`), masque `coin`, affiche « Crypto détectée : <nom> » sous l'adresse, désactive Stratum V2 si `algo==1`. Test web : `check('settings choose an algorithm instead of a coin', …)` couvre ces quatre points. Mettre à jour `docs/mining-coins.md` (EN) avec le nouveau principe.
- [ ] **Step 7:** `./test/host/run.sh` exit 0 et `npm test` OK.
- [ ] **Step 8: Commit** `Settings: choose the algorithm, coin detected from the payout address`.

### Task 4: Moteur Scrypt

**Files:**
- Create: `src/core/scrypt.h`, `src/core/scrypt.cpp`, `test/host/test_scrypt_oracle.py`
- Modify: `src/miner.cpp`, `src/miner.h`, `src/main.cpp`, `test/host/run.sh`
- Test: `test/host/test_scrypt_oracle.py`, `test/host/test_core.cpp`

**Interfaces:**
- Consumes: `coin::Algo`, `Settings::miningAlgo` (tâche 3), `work::build`, `onCandidate` de `miner.cpp`.
- Produces:
```cpp
namespace scrypt {
  constexpr size_t kScratchBytes = 128 * 1024;
  void hash(const uint8_t header[80], uint8_t out[32], uint8_t *scratch); // scratch = kScratchBytes
  double difficulty(const uint8_t hash[32]);  // work::hashDifficulty(hash) / 65536.0
  struct Engine { bool begin(void *(*alloc)(size_t)); void end(); uint8_t *scratch = nullptr; };
}
void minerStart(unsigned selectedCoin, uint8_t algo);  // remplace minerStart(unsigned)
```

- [ ] **Step 1: Oracle qui échoue** : `test_scrypt_oracle.py` compile un petit pilote C++ qui lit des entêtes hex sur stdin et imprime `scrypt::hash` ; compare 64 entêtes aléatoires (graine fixe) à `hashlib.scrypt(h, salt=h, n=1024, r=1, p=1, dklen=32)`. Ajouter dans `test_core.cpp` : `scrypt::difficulty` d'un hash dont `work::hashDifficulty` vaut 65536 → 1.0 ; `Engine::begin` avec un allocateur renvoyant `nullptr` → `false`, `scratch == nullptr` (Review Focus 5).
- [ ] **Step 2:** `./test/host/run.sh` → échec.
- [ ] **Step 3:** Implémenter PBKDF2-HMAC-SHA256 (1 itération, avec `sha::sha256`), BlockMix Salsa20/8 et ROMix N=1024 dans `scrypt.cpp`, sans allocation (tout dans `scratch` + pile ≤ 512 octets).
- [ ] **Step 4:** `./test/host/run.sh` exit 0.
- [ ] **Step 5: Intégration** (`miner.cpp`, `#ifndef BOARD_ASIC`) :
  - `minerStart(coin, algo)` : avec `algo == SCRYPT`, pas d'autotest SHA matériel, une seule tâche `scryptTask` (pile 6144, priorité 1, dernier cœur) ; `stats.engine[0] = "scrypt"` ; zone de travail via `heap_caps_malloc(kScratchBytes, MALLOC_CAP_SPIRAM)` puis `MALLOC_CAP_8BIT` ; en cas d'échec, `stats.minerCount = 0` et log/statut « Scrypt: not enough memory ».
  - `scryptTask` reprend la boucle de `minerTask` (pauses, puissance, `boardSeq`, comptage des hashes) avec des lots de 64 nonces, le nonce écrit en little-endian dans `header[76..79]`.
  - `onCandidate` reçoit la difficulté calculée par l'appelant (`work::hashDifficulty` en SHA-256d, `scrypt::difficulty` en Scrypt) ; le test de bloc reste `work::meetsTarget(hash, w.networkTarget)` ; le log d'un candidat Scrypt affiche l'identifiant `sha256d(header)`.
  - `main.cpp` appelle `minerStart(settings.miningCoin, settings.miningAlgo)`.
- [ ] **Step 6: Build** : `pio run -e esp32-headless` et `pio run -e bitaxe-gamma-601` réussissent (le second sans code Scrypt lié : `nm` ne montre pas `scrypt::hash`).
- [ ] **Step 7:** `./test/host/run.sh` exit 0, `npm test` OK.
- [ ] **Step 8: Commit** `Miner: software Scrypt engine for boards without an ASIC`.

### Task 5: Préparation de la 2.7.0

**Files:**
- Modify: `platformio.ini` (`FW_VERSION` → `"2.7.0"`), `.github/ISSUE_TEMPLATE/bug_report.yml` (ajouter `ESP32-CAM (esp32cam)` après `esp32-headless`), `installer/content.json` (entrée `"2.7.0"` en/fr), `README.md` (liens v2.7.0 une fois la release publiée : laisser 2.6.10 tant qu'elle n'existe pas)
- Create: `docs/releases/v2.7.0.md`, `docs/releases/v2.7.0.fr.md`

- [ ] **Step 1:** Notes de version : algorithme SHA-256d / Scrypt (crypto détectée), extranonce subscribe, coinbase décodée, correctif version rolling LCC/AUTO, carte ESP32-CAM, nouveau site.
- [ ] **Step 2:** `cargo run --locked --release --manifest-path site/Cargo.toml -- --check` (régénérer `installer/site` si besoin), `./test/host/run.sh` exit 0, `npm test` OK.
- [ ] **Step 3: Commit** `Release 2.7.0: version, notes, ESP32-CAM in the bug form`.
