#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
assets=../../plugins/pdf/surface/assets
esbuild=${ESBUILD:-../../plugins/pdf/node_modules/@a-cloud/ui/node_modules/.bin/esbuild}
core=https://registry.npmjs.org/tesseract.js-core/-/tesseract.js-core-6.1.2.tgz
models=https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/4.1.0
work=target/reader
languages=(deu eng fra ita nld pol por spa tur)
mkdir -p "$work" "$assets"
[ -f "$work/core.tgz" ] || curl -fsSL -o "$work/core.tgz" "$core"
for language in "${languages[@]}"; do
  [ -f "$work/$language.traineddata" ] || curl -fsSL -o "$work/$language.traineddata" "$models/$language.traineddata"
done
(cd "$work" && sha256sum --check --quiet ../../reader.sha256)
tar xzf "$work/core.tgz" -C "$work" package/tesseract-core-simd-lstm.js package/tesseract-core-simd-lstm.wasm
"$esbuild" worker/reader.ts --bundle --minify --target=es2023 --outfile="$work/reader.js" --log-level=warning
"$esbuild" "$work/package/tesseract-core-simd-lstm.js" --minify --target=es2023 --log-level=warning > "$work/core.js"
cat "$work/core.js" "$work/reader.js" > "$assets/reader.js"
install -m 644 "$work/package/tesseract-core-simd-lstm.wasm" "$assets/reader.wasm"
for language in "${languages[@]}"; do cp "$work/$language.traineddata" "$assets/$language.bin"; done
ls -l "$assets"
