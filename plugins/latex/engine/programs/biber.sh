#!/usr/bin/env bash
set -euo pipefail
apt-get update -qq
apt-get install -y -qq --no-install-recommends build-essential curl xz-utils autoconf automake libtool pkg-config \
  biber git patch ca-certificates
export BUILD=/build
mkdir -p /opt/perl-wasm
bash /recipe/build_biber.sh
cd /build/src/perl
rm -f perl slim.js slim.wasm
make perl EMPERL_OUTPUT=slim.js \
  EMPERL_LINK_FLAGS="-O2 -sMODULARIZE=1 -sEXPORT_ES6=1 -sEXPORT_NAME=biber -sENVIRONMENT=worker,node --pre-js /recipe/browser_prerun.js"
cp slim.js slim.wasm /build/
