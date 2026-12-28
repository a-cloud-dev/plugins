#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
. ../paths.sh
./engine.sh
assets=../../plugins/office/surface/assets
esbuild=${ESBUILD:-../../plugins/office/node_modules/@a-cloud/ui/node_modules/.bin/esbuild}
engines=("$@")
[ "$#" -gt 0 ] || engines=(word grid deck)
packages=()
running=()
for engine in "${engines[@]}"; do packages+=(-p "office-$engine"); done
CARGO_ENCODED_RUSTFLAGS=$(without_own_paths -C target-feature=+simd128) cargo build --locked --release --target wasm32-unknown-unknown "${packages[@]}"
mkdir -p "$assets" target/glue
"$esbuild" worker/worker.ts --bundle --minify --target=es2023 --outfile=target/glue/worker.js --log-level=warning
CHANCE="equivalent_key|make_hasher"
features=(--enable-bulk-memory --enable-mutable-globals --enable-nontrapping-float-to-int --enable-sign-ext --enable-reference-types --enable-multivalue --enable-simd)

parted() {
  local whole="target/glue/$1.wasm"
  if [ -n "${QUICK:-}" ]; then cp "target/glue/${1}_bg.wasm" "$whole"; else wasm-opt -Os -g "${features[@]}" -o "$whole" "target/glue/${1}_bg.wasm"; fi
  wasm-split "${features[@]}" --instrument "$whole" -o "target/glue/$1.watched.wasm"
  node split/profile.mjs "$1" "target/glue/$1.js" "target/glue/$1.watched.wasm" "target/glue/$1.profile"
  wasm-split "${features[@]}" "$whole" --print-profile="target/glue/$1.profile" | grep -E "^- .*($CHANCE)" | cut -c3- > "target/glue/$1.keep"
  wasm-split "${features[@]}" "$whole" --profile="target/glue/$1.profile" --keep-funcs="@target/glue/$1.keep" --strip-debug --export-prefix=% -o1 "$assets/$1.wasm" -o2 "$assets/$1.rest.wasm"
}

for engine in "${engines[@]}"; do
  wasm-bindgen --target no-modules --no-typescript --remove-producers-section \
    --out-dir target/glue --out-name "$engine" "target/wasm32-unknown-unknown/release/office_$engine.wasm"
  "$esbuild" "target/glue/$engine.js" --minify --target=es2023 --log-level=warning > "target/glue/$engine.min.js"
  cat "target/glue/$engine.min.js" target/glue/worker.js > "$assets/$engine.js"
  parted "$engine" &
  running+=($!)
done
for one in "${running[@]}"; do wait "$one"; done
refuse_own_paths "$assets"
ls -l "$assets"
