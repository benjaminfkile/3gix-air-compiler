#!/bin/sh
# Builds the modules and publishes one to a hub (client-compute.md
# section 2.1): uploads the module bytes (PUT /module), then puts its layer
# of a space with the module's hash (PUT /space/{id}/layer/{layer}).
#
# Usage: sh scripts/publish.sh [air | ozone]
#
# The module is the air module (layer `air`) when not named; `ozone` is
# the ozone module, layer `air-ozone`.
#
# Reads everything that names a hub from the environment; nothing of it is
# in this repository:
#
#   GX_HUB_URL    hub base URL, without a trailing slash
#   GX_API_KEY    an API key with the admin capability (X-API-Key)
#   GX_SPACE_ID   the space to put the layer in
#   GX_FRAME_ID   the frame the layer fills (default 4, the frame the
#                 water compiler fills too)
#
# The layer config (client-compute.md section 2.2): a sheet layer
# attached to frame GX_FRAME_ID, not exclusive and not an overlay (a sheet
# layer may be neither), usesOrigin false and spanSeconds 0 (the gas never
# changes), no source manifest, no inputs. The hub requires a max depth
# for every attached frame; 21, as the water compiler's layers, though the
# module answers every cell key with an empty section and every surface
# key below level 0 with the empty gas tile flagged ENDS. The module
# answers whichever frame the layer is attached to alike.
set -eu

cd "$(dirname "$0")/.."

module=air
if [ "$#" -eq 1 ]; then
    module=$1
    shift
fi
if [ "$#" -ne 0 ]; then
    echo "usage: sh scripts/publish.sh [air | ozone]" >&2
    exit 2
fi
case "$module" in
    air) layer=air ;;
    ozone) layer=air-ozone ;;
    *) echo "the module is air or ozone" >&2; exit 2 ;;
esac

: "${GX_HUB_URL:?set GX_HUB_URL}"
: "${GX_API_KEY:?set GX_API_KEY}"
: "${GX_SPACE_ID:?set GX_SPACE_ID}"
frame=${GX_FRAME_ID:-4}
case "$frame" in
    ""|*[!0-9]*) echo "GX_FRAME_ID must be a frame id (digits)" >&2; exit 2 ;;
esac

sh scripts/build-module.sh
wasm=target/module/$module.wasm
hash=$(sha256sum "$wasm" | cut -d ' ' -f 1)

echo "== PUT /module"
reply=$(curl -sS --fail-with-body -X PUT \
    -H "X-API-Key: $GX_API_KEY" \
    -H "Content-Type: application/wasm" \
    --data-binary "@$wasm" \
    "$GX_HUB_URL/module")
echo "$reply"
case "$reply" in
    *"$hash"*) ;;
    *) echo "the hub returned a hash other than $hash" >&2; exit 1 ;;
esac

config=$(printf '{"module":"%s","sourceManifest":null,"attachment":[%s],"sheet":true,"exclusive":false,"maxDepth":{"%s":21},"spanSeconds":0,"usesOrigin":false,"inputs":[]}' \
    "$hash" "$frame" "$frame")

echo "== PUT /space/{id}/layer/$layer"
echo "$config"
curl -sS --fail-with-body -X PUT \
    -H "X-API-Key: $GX_API_KEY" \
    -H "Content-Type: application/json" \
    --data-binary "$config" \
    "$GX_HUB_URL/space/$GX_SPACE_ID/layer/$layer"
echo
