#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
app=$(dirname "$here")
place=${LATEX_ENGINE:-$here/built}
mirror=${TEXLIVE_MIRROR:-https://ftp.math.utah.edu/pub/tex/historic/systems/texlive/2026}
emsdk_image=emscripten/emsdk@sha256:ef91f658e0104636cf40a702c99169273969cf04d939f4f08e5d0223965d5788
recipe_commit=d45c17bf9e9cff60b1092024730561b51777d453
recipe_source=https://github.com/TeXlyre/texlyre-busytex-build.git
jobs=${JOBS:-$(nproc)}

fetched() {
  local sum name
  mkdir -p "$place/got"
  while read -r sum name; do
    local folder=$place/${name%.tar.xz}
    [ -d "$folder" ] && continue
    [ -f "$place/got/$name" ] || curl -fL --retry 4 -C - -o "$place/got/$name" "$mirror/$name"
    echo "$sum  $place/got/$name" | sha256sum -c -
    tar -xJf "$place/got/$name" -C "$place"
  done < "$here/pins.txt"
}

programs() {
  docker run --rm -u "$(id -u):$(id -g)" -e HOME=/tmp -e JOBS="$jobs" -e EM_CACHE=/place/cache ${DOCKER_MORE:-} \
    -v "$place:/place" -v "$here/programs:/programs:ro" "$emsdk_image" bash /programs/build.sh
}

helper() {
  local recipe=$place/recipe
  if [ ! -d "$recipe" ]; then
    git init -q "$recipe"
    git -C "$recipe" fetch -q --depth 1 "$recipe_source" "$recipe_commit"
    git -C "$recipe" checkout -q FETCH_HEAD
  fi
  mkdir -p "$place/biber"
  docker run --rm ${DOCKER_MORE:-} -v "$place/biber:/build" -v "$recipe/biber:/recipe:ro" -v "$here/programs:/programs:ro" \
    "$emsdk_image" bash /programs/biber.sh
  cp "$place/biber/slim.js" "$place/out/biber.mjs"
  cp "$place/biber/slim.wasm" "$place/out/biber.wasm"
}

shelves() {
  local bundle=$place/bundle
  mkdir -p "$bundle" "$here/built/programs"
  cp "$place"/out/*.mjs "$place"/out/*.wasm "$here/built/programs/"
  node "$here/shelves/build.mjs" "$place/texlive-20260301-texmf/texmf-dist" \
    "$place/texlive-20260301-extra/tlpkg/texlive.tlpdb" "$place/out" "$place/icu/icudt68l.dat" "$bundle"
  node "$here/shelves/biber.mjs" "$place/biber/prefix-stage" "$bundle/perl.bin"
  node "$here/assets.mjs" "$place/out" "$bundle" "$app/surface/assets/tex"
}

steps=("$@")
[ $# -gt 0 ] || steps=(fetched programs helper shelves)
for step in "${steps[@]}"; do
  echo "$step"
  "$step"
done
"$here/bundle.sh"
