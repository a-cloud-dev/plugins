#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
fonts=public/engine-fonts
mkdir -p "$fonts"
for f in crosextra/Carlito-Regular crosextra/Carlito-Bold crosextra/Carlito-Italic crosextra/Carlito-BoldItalic \
  liberation/LiberationSerif-Regular liberation/LiberationSerif-Bold liberation/LiberationSerif-Italic liberation/LiberationSerif-BoldItalic \
  liberation/LiberationSans-Regular liberation/LiberationSans-Bold liberation/LiberationSans-Italic liberation/LiberationSans-BoldItalic; do
  cp "/usr/share/fonts/truetype/$f.ttf" "$fonts/"
done
sh ../crates/editor/wasm/build.sh "$(pwd)/resources/js/generated/editor"
