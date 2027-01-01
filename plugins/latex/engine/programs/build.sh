#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source_=/place/texlive-20260301-source
native=/place/native
wasm=/place/wasm
bin=/place/bin
mkdir -p "$native" "$wasm" "$bin" /place/out /place/icu

chosen=(--disable-all-pkgs --enable-web2c --enable-pdftex --enable-xetex --enable-synctex --enable-bibtex-x
  --enable-makeindexk --enable-dvipdfm-x --disable-luatex --disable-luahbtex --disable-luajittex --disable-luajithbtex
  --disable-mfluajit --disable-mfluatex --disable-mflua --disable-mf --disable-mp --disable-pmp --disable-upmp
  --disable-ptex --disable-eptex --disable-uptex --disable-euptex --disable-aleph --disable-hitex --disable-web-progs
  --disable-tex --without-x --disable-shared --disable-multiplatform --disable-native-texlive-build)

without_pplib() {
  local here_=$source_/texk/web2c/xetexdir
  cp "$here/pdfimage.cpp" "$here_/pdfimage.cpp"
  sed -i -e 's#^\#include <ppapi.h>#\#define pplib_version "none"#' "$here_/XeTeX_ext.c"
}

for_this_computer() {
  [ -f "$native/done" ] && return
  cd "$native"
  "$source_/configure" "${chosen[@]}" --disable-fontconfig > conf.log 2>&1
  make -k -j"$JOBS" MAKEINFO=true > make.log 2>&1 || true
  local tool
  for tool in tie ctangle ctangleboot tangle tangleboot otangle web2c/web2c web2c/fixwrites web2c/splitup web2c/makecpool; do
    [ -x "texk/web2c/$tool" ] || { echo "$tool was not built, see $native/make.log" >&2; exit 1; }
  done
  touch done
}

stand_ins() {
  embuilder build icu freetype zlib libpng > /place/ports.log 2>&1
  root=$(em-config CACHE)/sysroot
  mkdir -p "$root/include/fontconfig"
  cp "$here/fontconfig.h" "$root/include/fontconfig/fontconfig.h"
  emcc -O3 -c "$here/fontconfig.c" -o /place/fontconfig.o
  emar rcs "$root/lib/libfontconfig.a" /place/fontconfig.o
  cat > "$bin/icu-config" <<EOF
#!/bin/sh
for a in "\$@"; do case "\$a" in
  --version) echo 68.2; exit;; --prefix) echo $root; exit;;
  --cppflags*) o="\$o -I$root/include";; --ldflags*) o="\$o -sUSE_ICU=1";;
esac; done
echo \$o
EOF
  cat > "$bin/freetype-config" <<EOF
#!/bin/sh
for a in "\$@"; do case "\$a" in
  --ftversion|--version) echo 2.6.0;; --cflags) echo "-I$root/include/freetype2";;
  --libs) echo "-sUSE_FREETYPE=1";; --prefix|--exec-prefix) echo $root;;
esac; done
EOF
  chmod +x "$bin"/*
  export PATH=$bin:$PATH
}

for_the_browser() {
  local n=$native/texk/web2c w=$wasm/texk/web2c script name
  cd "$wasm"
  emconfigure "$source_/configure" "${chosen[@]}" --with-system-icu --with-system-freetype2 \
    CFLAGS="-O3 -fno-exceptions" CXXFLAGS="-O3" \
    CPPFLAGS="-sUSE_FREETYPE=1 -sUSE_ICU=1 -sUSE_LIBPNG=1 -sUSE_ZLIB=1" > conf.log 2>&1
  sed -i -E '/^(MAKE_SUBDIRS|CONF_SUBDIRS)/ s/\<(mpfr|mpfi|cairo|pixman|potrace|gmp|freetype2|icu)\>//g' libs/Makefile
  local calls=(emmake make "MAKEINFO=true" CC_FOR_BUILD=gcc BUILD_CC=gcc -j"$JOBS")
  "${calls[@]}" -C libs > libs.log 2>&1
  {
    "${calls[@]}" recurse
    "${calls[@]}" -C texk/kpathsea
    "${calls[@]}" -C texk AM_MAKEFLAGS=--version recurse
    for name in bibtex-x dvipdfm-x makeindexk; do
      "${calls[@]}" -k -C "texk/$name" || true
    done
  } > top.log 2>&1
  sed -i -e "s#\./web2c/\(web2c\|fixwrites\|splitup\)#$n/web2c/\1#g" "$source_/texk/web2c/web2c/convert"
  for script in ctangleboot tangle web2c tangleboot; do
    [ -f "$w/$script-sh" ] || continue
    sed -i -e "s# \./\(ctangleboot\|tangleboot\|otangle\|ctangle\|tangle\)# $n/\1#g; s#\./web2c/web2c#$n/web2c/web2c#g" "$w/$script-sh"
  done
  for name in pdftex xetex synctex; do
    "${calls[@]}" -k TIE="$n/tie" CTANGLE="$n/ctangle" CTANGLEBOOT="$n/ctangleboot" TANGLE="$n/tangle" \
      TANGLEBOOT="$n/tangleboot" OTANGLE="$n/otangle" WEB2C="$n/web2c/web2c" makecpool="$n/web2c/makecpool" \
      -C "$w" "$name" > "/place/$name.log" 2>&1 || true
  done
}

letters() {
  local tools=$native/libs/icu/icu-build/bin all=/place/icu/all
  local data; data=$(em-config CACHE)/ports/icu/icu/source/data/in/icudt68l.dat
  mkdir -p "$all"
  "$tools/icupkg" -tl -d "$all" -x "$here/icu.txt" "$data"
  printf '\xef\xbb\xbf\xe4\xb8\x80\t1\n' > /place/icu/words.txt
  "$tools/gendict" --uchars /place/icu/words.txt "$all/brkitr/cjdict.dict"
  "$tools/icupkg" -tl -a "$here/icu.txt" -s "$all" new /place/icu/icudt68l.dat
}

without_pplib
for_this_computer
stand_ins
for_the_browser
letters
bash "$here/link.sh" "$wasm" /place/out pdftex xetex xdvipdfmx bibtex makeindex synctex
