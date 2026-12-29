#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
built=$1
into=$2
work=$built/linked
mkdir -p "$work" "$into"

flags=(-O3 -sMODULARIZE -sEXPORT_ES6 -sENVIRONMENT=worker,node -sALLOW_MEMORY_GROWTH -sMAXIMUM_MEMORY=2GB
  -sINVOKE_RUN=0 -sEXIT_RUNTIME=1 -sFORCE_FILESYSTEM -sSTACK_SIZE=8MB -sEXPORTED_RUNTIME_METHODS=FS,ENV,callMain)
search=$built/texk/kpathsea/.libs/libkpathsea.a

linked() {
  local name=$1
  shift
  em++ "${flags[@]}" "$@" -o "$into/$name.mjs"
}

pdftex() {
  cd "$built/texk/web2c"
  linked pdftex pdftexdir/pdftex-*.o synctexdir/pdftex-*.o pdftex-*.o libpdftex.a "$built/libs/libpng/libpng.a" \
    "$built/libs/xpdf/libxpdf.a" libmd5.a lib/lib.a "$search" -sUSE_ZLIB=1
}

xetex() {
  emcc -O3 -c "$here/fontconfig.c" -o "$work/fontconfig.o"
  emcc -O3 -sUSE_ICU=1 -c "$here/letters.c" -o "$work/letters.o"
  cd "$built/texk/web2c"
  linked xetex "$work/fontconfig.o" "$work/letters.o" xetexdir/xetex-*.o synctexdir/xetex-*.o xetex-*.o libxetex.a \
    "$built/libs/harfbuzz/libharfbuzz.a" "$built/libs/graphite2/libgraphite2.a" "$built"/libs/teckit/libTECkit*.a \
    "$built/libs/pplib/libpplib.a" libmd5.a lib/lib.a "$search" \
    -sUSE_FREETYPE=1 -sUSE_ICU=1 -sUSE_LIBPNG=1 -sUSE_ZLIB=1 -sINITIAL_MEMORY=64MB
}

xdvipdfmx() {
  emcc -O3 -c "$here/paper.c" -o "$work/paper.o"
  cd "$built/texk/dvipdfm-x"
  linked xdvipdfmx "$work/paper.o" $(ls ./*.o | grep -v callexe) "$search" -sUSE_FREETYPE=1 -sUSE_LIBPNG=1 -sUSE_ZLIB=1
}

bibtex() {
  cd "$built/texk/bibtex-x"
  linked bibtex8 bibtex8-*.o "$search"
}

makeindex() {
  cd "$built/texk/makeindexk"
  linked makeindex ./*.o "$search"
}

synctex() {
  cd "$built/texk/web2c"
  linked synctex synctexdir/synctex-*.o synctexdir/libsynctex_la-*.o "$search" -sUSE_ZLIB=1
}

shift 2
for name in "$@"; do
  "$name"
done
