#!/bin/sh
set -eu
cd "$(dirname "$0")"
out="${1:-../../../server/resources/js/generated/editor}"
kind="${KIND:-document}"
cargo build --release --locked --target wasm32-unknown-unknown -p acloud-editor-wasm --no-default-features --features "$kind"
wasm-bindgen --target web --remove-name-section --remove-producers-section --out-dir "$out/$kind" "${CARGO_TARGET_DIR:-../target}/wasm32-unknown-unknown/release/acloud_editor_wasm.wasm"
opt_version=$(wasm-opt --version 2>/dev/null | sed -n 's/^wasm-opt version \([0-9]*\).*/\1/p')
if [ "${opt_version:-0}" -ge 120 ]; then
  wasm-opt -Oz --enable-bulk-memory --enable-mutable-globals --enable-nontrapping-float-to-int --enable-sign-ext --enable-reference-types --enable-multivalue "$out/$kind/acloud_editor_wasm_bg.wasm" -o "$out/$kind/acloud_editor_wasm_bg.wasm"
elif [ -n "$opt_version" ]; then
  echo "wasm-opt $opt_version is older than 120 and writes modules browsers refuse; the module stays unoptimised" >&2
fi
cp worker.js worker-handler.js worker-handler.d.ts "$out/$kind/"
