#!/usr/bin/env bash
set -euo pipefail
echo "deb [check-valid-until=no] https://snapshot.ubuntu.com/ubuntu/$TOOLS noble main universe
deb [check-valid-until=no] https://snapshot.ubuntu.com/ubuntu/$TOOLS noble-updates main universe
deb [check-valid-until=no] https://snapshot.ubuntu.com/ubuntu/$TOOLS noble-security main universe" > /etc/apt/sources.list
rm -rf /etc/apt/sources.list.d/*
apt-get update -qq
apt-get install -y -qq --no-install-recommends --allow-downgrades build-essential curl xz-utils autoconf automake libtool pkg-config \
  biber git patch ca-certificates
export SOURCE_DATE_EPOCH=1772323200
export BUILD=/build PATH=$PATH:/emsdk/upstream/bin
find "$BUILD" -mindepth 1 -maxdepth 1 ! -name got -exec rm -rf {} +
emperl=327812babf4e9be6332919295097573852889fb1

sources() {
  local sum name address file
  mkdir -p "$BUILD/got" "$BUILD/src"
  while read -r sum name address; do
    file=$BUILD/got/$name.tar
    [ -f "$file" ] || curl -fsSL --retry 4 -o "$file" "$address"
    echo "$sum  $file" | sha256sum -c -
    mkdir -p "$BUILD/src/$name"
    tar -xf "$file" -C "$BUILD/src/$name" --strip-components=1
  done < /programs/perl-sources.txt
  git init -q "$BUILD/src/emperl"
  git -C "$BUILD/src/emperl" fetch -q --depth 1 https://github.com/haukex/emperl5.git "$emperl"
  git -C "$BUILD/src/emperl" checkout -q FETCH_HEAD
}

sources
mkdir -p /opt/perl-wasm
bash /recipe/build_biber.sh
cd /build/src/perl
rm -f perl slim.js slim.wasm
make perl EMPERL_OUTPUT=slim.js \
  EMPERL_LINK_FLAGS="-O2 -sMODULARIZE=1 -sEXPORT_ES6=1 -sEXPORT_NAME=biber -sENVIRONMENT=worker,node --pre-js /recipe/browser_prerun.js"
cp slim.js slim.wasm /build/
chmod -R a+rX /build
