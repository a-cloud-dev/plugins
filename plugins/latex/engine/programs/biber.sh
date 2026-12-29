#!/usr/bin/env bash
set -euo pipefail
apt-get update -qq
apt-get install -y -qq --no-install-recommends build-essential curl xz-utils autoconf automake libtool pkg-config \
  biber git patch ca-certificates
export BUILD=/build PATH=$PATH:/emsdk/upstream/bin
emperl=327812babf4e9be6332919295097573852889fb1

sources() {
  local sum name address file
  mkdir -p "$BUILD/got" "$BUILD/src"
  while read -r sum name address; do
    file=$BUILD/got/$name.tar
    [ -f "$file" ] || curl -fsSL --retry 4 -o "$file" "$address"
    echo "$sum  $file" | sha256sum -c -
    [ -d "$BUILD/src/$name" ] && continue
    mkdir -p "$BUILD/src/$name"
    tar -xf "$file" -C "$BUILD/src/$name" --strip-components=1
  done < /programs/perl-sources.txt
  if [ ! -d "$BUILD/src/emperl" ]; then
    git init -q "$BUILD/src/emperl"
    git -C "$BUILD/src/emperl" fetch -q --depth 1 https://github.com/haukex/emperl5.git "$emperl"
    git -C "$BUILD/src/emperl" checkout -q FETCH_HEAD
  fi
}

sources
mkdir -p /opt/perl-wasm
bash /recipe/build_biber.sh
cd /build/src/perl
rm -f perl slim.js slim.wasm
make perl EMPERL_OUTPUT=slim.js \
  EMPERL_LINK_FLAGS="-O2 -sMODULARIZE=1 -sEXPORT_ES6=1 -sEXPORT_NAME=biber -sENVIRONMENT=worker,node --pre-js /recipe/browser_prerun.js"
cp slim.js slim.wasm /build/
