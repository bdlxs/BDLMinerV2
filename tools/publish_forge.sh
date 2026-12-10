#!/usr/bin/env bash
# usage : tools/publish_forge.sh X.Y.Z   (token dans FORGE_TOKEN)
set -euo pipefail
: "${FORGE_TOKEN:?définir FORGE_TOKEN}"
V="${1:?usage: publish_forge.sh X.Y.Z}"
R=chauvecrane2/BDLMinerV2
API=https://commons.fjord.host/api/v1/repos/$R
DIR="release/$V"

[ -d "$DIR" ] || { echo "Dossier $DIR introuvable : lancer make_release.py d'abord"; exit 1; }
[ -f "$DIR/update.json" ] || { echo "$DIR/update.json manquant"; exit 1; }

code=$(curl -s -o /tmp/rel.json -w '%{http_code}' "$API/releases/tags/v$V")
[ "$code" = 200 ] || { echo "Release v$V introuvable sur le forge (HTTP $code) : la créer d'abord"; exit 1; }
ID=$(python3 -c 'import json;print(json.load(open("/tmp/rel.json"))["id"])')

for f in "$DIR"/*; do
  [ -f "$f" ] || continue
  n=$(basename "$f")
  curl -fsS -H "Authorization: token $FORGE_TOKEN" -F "attachment=@$f" \
    "$API/releases/$ID/assets?name=$n" >/dev/null && echo "ok  $n"
done

curl -fsS -o /dev/null "https://commons.fjord.host/$R/releases/download/v$V/update.json" \
  && echo "update.json présent sur v$V"
