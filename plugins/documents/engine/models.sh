#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
here=$PWD
source=https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/4.1.0

sum() { if command -v sha256sum > /dev/null; then sha256sum "$@"; else shasum -a 256 "$@"; fi; }

mkdir -p ../models
cd ../models
if sum -c "$here/models.sha256" > /dev/null 2>&1; then exit; fi
while read -r _ model; do
  curl -fsSL -o "$model.part" "$source/$model"
  mv "$model.part" "$model"
done < "$here/models.sha256"
sum -c "$here/models.sha256" > /dev/null
