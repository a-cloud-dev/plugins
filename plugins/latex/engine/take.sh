#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
app=$(dirname "$here")
most=50000000
read -r sum name < "$here/release.txt"
taken=$here/built/taken
got=$here/built/got

is_there() {
  [ -f "$taken" ] && [ "$(head -n 1 "$taken")" = "$sum" ] && (cd "$app" && sha256sum --status -c <(tail -n +2 "$taken")) 2>/dev/null
}

refuse() {
  echo "$1" >&2
  rm -f "$got/$name"
  exit 1
}

fetch() {
  local from=${LATEX_ENGINE_FROM:-}
  if [ -z "$from" ]; then
    echo "Set LATEX_ENGINE_FROM to the https address of $name. How it is made: engine/engine.sh." >&2
    exit 1
  fi
  mkdir -p "$got"
  echo "$sum  $got/$name" | sha256sum --status -c - 2>/dev/null && return
  rm -f "$got/$name"
  (ulimit -f "$((most / 1024))" && exec curl -fsSL --proto '=https' --proto-redir '=https' --retry 4 --max-filesize "$most" -o "$got/$name" "$from") || refuse "What lies at $from could not be fetched, or is larger than 50 MB."
  echo "$sum  $got/$name" | sha256sum --status -c - || refuse "What lies at $from is not the engine this app was tried with."
}

unpack() {
  local new=$here/built/new
  rm -rf "$new"
  mkdir -p "$new" "$app/surface/assets"
  tar -xJf "$got/$name" --no-same-owner -C "$new" tex programs
  rm -rf "$app/surface/assets/tex" "$here/built/programs"
  mv "$new/tex" "$app/surface/assets/tex"
  mv "$new/programs" "$here/built/programs"
  rmdir "$new"
  { echo "$sum"; (cd "$app" && sha256sum surface/assets/tex/* engine/built/programs/*); } > "$taken"
}

if ! is_there; then
  fetch
  unpack
fi
"$here/bundle.sh"
