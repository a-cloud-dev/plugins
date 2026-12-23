#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
assets=../../plugins/office/surface/assets
esbuild=${ESBUILD:-../../plugins/office/node_modules/@a-cloud/ui/node_modules/.bin/esbuild}
engines=("$@")
[ "$#" -gt 0 ] || engines=(word grid deck)
packages=()
for engine in "${engines[@]}"; do packages+=(-p "office-$engine"); done
RUSTFLAGS="-C target-feature=+simd128" cargo build --locked --release --target wasm32-unknown-unknown "${packages[@]}"
mkdir -p "$assets" target/glue
"$esbuild" worker/worker.ts --minify --target=es2023 --outfile=target/glue/worker.js --log-level=warning
for engine in "${engines[@]}"; do
  wasm-bindgen --target no-modules --no-typescript --remove-name-section --remove-producers-section \
    --out-dir target/glue --out-name "$engine" "target/wasm32-unknown-unknown/release/office_$engine.wasm"
  if [ -n "${QUICK:-}" ]; then cp "target/glue/${engine}_bg.wasm" "$assets/$engine.wasm"; else wasm-opt -Os --enable-bulk-memory --enable-mutable-globals --enable-nontrapping-float-to-int --enable-sign-ext \
    --enable-reference-types --enable-multivalue --enable-simd -o "$assets/$engine.wasm" "target/glue/${engine}_bg.wasm" & fi
  "$esbuild" "target/glue/$engine.js" --minify --target=es2023 --log-level=warning > "target/glue/$engine.min.js"
  cat "target/glue/$engine.min.js" target/glue/worker.js > "$assets/$engine.js"
done
wait
ls -l "$assets"
