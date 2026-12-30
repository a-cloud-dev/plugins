#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p surface/assets
cp node_modules/world-atlas/countries-10m.json surface/assets/coast.json
sha256sum -c places/coast.sha256
