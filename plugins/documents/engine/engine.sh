#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
here=$PWD
work=$here/target/reading
tesseract=5.5.1
leptonica=1.85.0
compiler=27
state=$work/built

mkdir -p ../surface/assets
cp ../../pdf/surface/assets/view.js ../../pdf/surface/assets/view.wasm ../surface/assets/

sum() { if command -v sha256sum > /dev/null; then sha256sum "$@"; else shasum -a 256 "$@"; fi; }

wanted() { sum engine.sh sources.sha256 compilers.sha256 $(find reading -type f | LC_ALL=C sort); }

if [ -f "$state" ] && [ "$(cat "$state")" = "$(wanted)" ]; then exit; fi

machine=$(uname -m | sed 's/aarch64/arm64/')
system=$(uname -s | sed 's/Darwin/macos/;s/Linux/linux/')
sdk=wasi-sdk-$compiler.0-$machine-$system
mkdir -p "$work"
cd "$work"

fetch() { [ -f "$1" ] || { curl -fsSL -o "$1.part" "$2" && mv "$1.part" "$1"; }; }

fetch tesseract.tar.gz "https://github.com/tesseract-ocr/tesseract/archive/refs/tags/$tesseract.tar.gz"
fetch leptonica.tar.gz "https://github.com/DanBloomberg/leptonica/releases/download/$leptonica/leptonica-$leptonica.tar.gz"
fetch deu.traineddata https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/4.1.0/deu.traineddata
fetch "$sdk.tar.gz" "https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-$compiler/$sdk.tar.gz"
sum -c "$here/sources.sha256" > /dev/null
grep " $sdk.tar.gz\$" "$here/compilers.sha256" | sum -c - > /dev/null

rm -rf "tesseract-$tesseract" "leptonica-$leptonica" shim
tar xzf tesseract.tar.gz
tar xzf leptonica.tar.gz
[ -d "$sdk" ] || tar xzf "$sdk.tar.gz"

export T=$work/tesseract-$tesseract L=$work/leptonica-$leptonica
mkdir -p shim/tesseract
sed -e "s/@GENERIC_MAJOR_VERSION@/5/;s/@GENERIC_MINOR_VERSION@/5/;s/@GENERIC_MICRO_VERSION@/1/;s/@PACKAGE_VERSION@/$tesseract/" "$T/include/tesseract/version.h.in" > shim/tesseract/version.h
sed -i.before 's/HAVE_FMEMOPEN    1/HAVE_FMEMOPEN    0/' "$L/src/environ.h"
sed -i.before 's/fd = mkstemp(pattern);/fd = -1;/' "$L/src/utils2.c"

parts() {
  find "$L/src" -name '*.c' | grep -vE '/(libversions|leptwin)\.c$'
  find "$T/src" -name '*.cpp' | grep -vFf "$here/reading/without.txt" |
    grep -vE '/training/|/viewer/|/src/(tesseract|svpaint)\.cpp$|/(dotproduct|intsimdmatrix)(avx|avx2|avx512|sse|fma|neon|rvv)\.cpp$'
  echo "$here/reading/glue.cpp"
  echo "$here/reading/quick.cpp"
}

say="-DDISABLED_LEGACY_ENGINE -DGRAPHICS_DISABLED -DFAST_FLOAT -DTESSERACT_IMAGEDATA_AS_PIX -DTESS_EXPORTS= -DNO_CONSOLE_IO -DNDEBUG -D_GNU_SOURCE"
for library in JPEG TIFF PNG Z GIF UNGIF WEBP WEBP_ANIM JP2K; do say="$say -DHAVE_LIB$library=0"; done
look="-I$work/shim -I$here/reading/shim/all -I$T/include -I$L/src"
for folder in api arch ccmain ccstruct ccutil classify cutil dict lstm textord viewer wordrec; do look="$look -I$T/src/$folder"; done
export COMMON="$say $look -w -ffunction-sections -fdata-sections -ffile-prefix-map=$here=reading"

one() {
  local to speed
  case $1 in
    */src/lstm/* | */src/arch/* | */reading/quick.cpp) speed=-O3 ;;
    *) speed=-Os ;;
  esac
  to=$OUT/$(echo "$1" | cksum | cut -d' ' -f1)-$(basename "$1").o
  case $1 in
    *.c) $CC $COMMON $speed $ALSO -std=gnu17 -c "$1" -o "$to" ;;
    *) $CXX $COMMON $speed $ALSO -std=gnu++20 -fno-exceptions -c "$1" -o "$to" ;;
  esac || { echo "$1 does not compile" >&2; return 255; }
}
export -f one

compile() {
  rm -rf "$OUT"
  mkdir -p "$OUT"
  parts | xargs -P "$(getconf _NPROCESSORS_ONLN)" -I{} bash -c 'one "$1"' _ {}
}

tools=$work/$sdk/bin
root=$work/$sdk/share/wasi-sysroot/lib/wasm32-wasip1
export CC="$tools/clang" CXX="$tools/clang++" OUT=$work/server
export ALSO="--target=wasm32-wasip1 -msimd128 -I$here/reading/shim/wasm -D_WASI_EMULATED_SIGNAL -D_WASI_EMULATED_PROCESS_CLOCKS"
compile
"$CC" --target=wasm32-wasip1 -O2 -c "$here/reading/alone.c" -o "$OUT/alone.o"
rm -f libreading-server.a
{
  echo "create libreading-server.a"
  for object in "$OUT"/*.o; do echo "addmod $object"; done
  for library in c++ c++abi c wasi-emulated-signal wasi-emulated-process-clocks; do echo "addlib $root/lib$library.a"; done
  echo save
  echo end
} | "$tools/llvm-ar" -M

export CC=${HOST_CC:-cc} CXX=${HOST_CXX:-c++} OUT=$work/tests ALSO=-fPIC
compile
rm -f libreading-tests.a
ar rcs libreading-tests.a "$OUT"/*.o

(cd "$here" && wanted) > "$state"
ls -l libreading-server.a libreading-tests.a
