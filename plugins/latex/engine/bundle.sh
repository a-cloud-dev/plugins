#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
. ../../kit/paths.sh
esbuild=${ESBUILD:-node_modules/@a-cloud/ui/node_modules/.bin/esbuild}
assets=surface/assets
mkdir -p "$assets"
"$esbuild" engine/worker/main.ts --bundle --format=iife --minify --target=es2023 --external:node:* \
  --define:import.meta.url='"blob:"' --log-override:direct-eval=silent --log-level=warning --outfile="$assets/tex.js"
"$esbuild" node_modules/pdfjs-dist/build/pdf.worker.mjs --bundle --format=iife --minify --target=es2023 \
  --log-override:empty-import-meta=silent --log-level=warning --outfile="$assets/pdf.js"
"$esbuild" surface/foreign/worker.ts --bundle --format=iife --minify --target=es2023 --alias:jszip=./surface/foreign/zip.ts \
  --alias:xmlbuilder=./surface/foreign/nothing.ts --log-level=warning --outfile="$assets/word.js"
mkdir -p "$assets/katex"
rm -f "$assets"/katex/*
sed -E 's#,url\(fonts/[^)]*\.(woff|ttf)\) format\("[a-z]+"\)##g; s#url\(fonts/#url(#g' node_modules/katex/dist/katex.min.css > "$assets/katex/katex.css"
cp node_modules/katex/dist/fonts/*.woff2 "$assets/katex/"
cp assets/icon.svg "$assets/logo.svg"
refuse_own_paths "$assets"
ls -l "$assets"
