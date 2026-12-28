#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
engine=$PWD/.engine
commit=$(cat engine.commit)
origin=${ENGINE_SOURCE:-https://github.com/storytold/wordcraft.git}
state=$engine/.git/changed-by-us

wanted() {
  echo "$commit"
  for change in patches/*.patch; do
    echo "$change $(git hash-object --no-filters "$change")"
  done
}

fetch() {
  [ -d "$engine/.git" ] || git init -q "$engine"
  git -C "$engine" config core.autocrlf false
  git -C "$engine" config gc.auto 0
  git -C "$engine" cat-file -e "$commit^{commit}" 2>/dev/null || git -C "$engine" fetch -q --depth 1 "$origin" "$commit"
  git -C "$engine" checkout -q --detach --force "$commit"
  git -C "$engine" clean -fdq
}

change() {
  local change
  for change in "$PWD"/patches/*.patch; do
    if ! git -C "$engine" apply --index --whitespace=nowarn "$change"; then
      echo "The change $(basename "$change") no longer fits the engine at $commit. Bring it up to date in kit/office/patches." >&2
      exit 1
    fi
  done
}

is_edited() {
  [ -f "$state" ] && { ! git -C "$engine" diff --quiet || [ -n "$(git -C "$engine" ls-files --others --exclude-standard)" ]; }
}

if is_edited; then
  echo "There are edits in kit/office/.engine that are not in kit/office/patches yet. Save them there as a patch, or undo them." >&2
  exit 1
fi
[ -f "$state" ] && [ "$(cat "$state")" = "$(wanted)" ] && [ "$(git -C "$engine" rev-parse HEAD)" = "$commit" ] && exit
rm -f "$state"
fetch
change
wanted > "$state"
