#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
. ../paths.sh
command -v wasm-bindgen wasm-opt >/dev/null || { echo 'wasm-bindgen 0.2.130 and wasm-opt are needed' >&2; exit 1; }
assets=../../plugins/pdf/surface/assets
esbuild=${ESBUILD:-../../plugins/pdf/node_modules/@a-cloud/ui/node_modules/.bin/esbuild}
engines=("$@")
[ "$#" -gt 0 ] || engines=(view editor)
packages=()
optimisers=()
for engine in "${engines[@]}"; do packages+=(-p "pdf-$engine"); done
CARGO_ENCODED_RUSTFLAGS=$(without_own_paths -C target-feature=+simd128) cargo build --locked --release --target wasm32-unknown-unknown "${packages[@]}"
mkdir -p "$assets" target/glue
"$esbuild" worker/worker.ts --minify --target=es2023 --outfile=target/glue/worker.js --log-level=warning
for engine in "${engines[@]}"; do
  wasm-bindgen --target no-modules --no-typescript --remove-name-section --remove-producers-section \
    --out-dir target/glue --out-name "$engine" "target/wasm32-unknown-unknown/release/pdf_$engine.wasm"
  wasm-opt "${LEVEL:--O3}" --enable-bulk-memory --enable-mutable-globals --enable-nontrapping-float-to-int --enable-sign-ext \
    --enable-reference-types --enable-multivalue --enable-simd -o "$assets/$engine.wasm" "target/glue/${engine}_bg.wasm" &
  optimisers+=("$!")
  "$esbuild" "target/glue/$engine.js" --minify --target=es2023 --log-level=warning > "target/glue/$engine.min.js"
  cat "target/glue/$engine.min.js" target/glue/worker.js > "$assets/$engine.js"
done
for optimiser in "${optimisers[@]}"; do wait "$optimiser"; done
python3 licences.py pdf-view,pdf-editor "$assets/licences.txt" ../../plugins/pdf/node_modules
refuse_own_paths "$assets"
ls -l "$assets"
