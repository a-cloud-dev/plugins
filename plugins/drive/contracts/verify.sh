#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 1 ]]; then
    echo "usage: $0 PATH_TO_WASI_IO_0_2_8_WIT" >&2
    exit 2
fi
root="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/wit/deps/io"
cp "$root/"{drive,consumers}.wit "$stage/wit/"
for source in error poll streams; do
    cp "$1/$source.wit" "$stage/wit/deps/io/"
done
tool="${WASM_TOOLS:-wasm-tools}"
"$tool" component wit "$stage/wit" --wasm -o "$stage/drive-types.wasm"
"$tool" validate "$stage/drive-types.wasm"
"$tool" component wit "$stage/drive-types.wasm" > "$stage/resolved.wit"
# Verify both independent worlds survive binary encoding with only the intended interface.
awk '
  /^world metadata-consumer/ { world=1; next }
  /^world byte-consumer/ { world=2; next }
  /^}/ { world=0 }
  world && /import / {
    if (/import types;/) next
    if (world == 2 && /import wasi:io\/(error|poll|streams)@0\.2\.8;/) next
    if (world == 1 && /import browse;/) browse++
    else if (world == 2 && /import read;/) byte++
    else exit 1
  }
  END { if (browse != 1 || byte != 1) exit 1 }
' "$stage/resolved.wit"
