#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "$0")" && pwd)
apps=(calendar chat contacts documents forms latex mail office orgchart pdf photos projects whiteboard wiki)
coming=()
sdk=$root/.sdk
source_of_sdk=https://github.com/a-cloud-dev/sdk.git

usage() {
  echo "usage: ./build.sh <app>|all        makes the package of an app" >&2
  echo "       ./build.sh test <app>|all   runs its tests and checks" >&2
  echo "       ./build.sh lock <app>|all   brings its Cargo.lock up to date" >&2
  echo "apps: ${apps[*]} ${coming[*]-}" >&2
  exit 2
}

fetch_sources() {
  local commit
  commit=$(cat "$root/sdk.commit")
  [ -d "$sdk/.git" ] || git init -q "$sdk"
  if [ "$(git -C "$sdk" rev-parse -q --verify HEAD || true)" != "$commit" ]; then
    git -C "$sdk" fetch -q --depth 1 "$source_of_sdk" "$commit"
    git -C "$sdk" checkout -q --detach FETCH_HEAD
  fi
}

fetch_sdk() {
  fetch_sources
  (cd "$sdk/ui" && npm install --no-package-lock --no-audit --no-fund)
  CARGO_TARGET_DIR="$sdk/target" CARGO_PROFILE_DEV_DEBUG=0 \
    cargo build -q --locked --manifest-path "$sdk/Cargo.toml" -p acloud-cli
  cli=$sdk/target/debug/acloud-plugin
}

page_packages() {
  if [ -f package-lock.json ]; then
    npm ci --no-audit --no-fund
  else
    npm install --no-package-lock --no-audit --no-fund
  fi
}

engine_of_app() {
  if [ "$app" = office ]; then "$root/kit/office/engine.sh"; fi
  if [ "$app" = latex ]; then "$root/plugins/latex/engine/take.sh"; fi
  if [ "$app" = documents ]; then "$root/plugins/documents/engine/engine.sh"; fi
  if [ "$app" = photos ]; then
    "$root/plugins/photos/models/models.sh"
    "$root/plugins/photos/places/coast.sh"
  fi
}

keys_of_app() {
  if [ "$app" = chat ]; then sealed/build.sh --check; fi
}

keys_to_test() {
  local platform sources
  unrecorded=
  [ "$app" = chat ] || return 0
  platform=$(rustc -vV | sed -n 's/^host: //p')
  if grep -q "  $platform/" sealed/built.sha256; then
    sealed/build.sh --check
    return
  fi
  sources=$(head -n 1 sealed/built.sha256)
  sealed/build.sh
  if [ "$sources" != "$(head -n 1 sealed/built.sha256)" ]; then
    echo "The sources of the keys have changed. Run sealed/build.sh on your computer and commit sealed/built.sha256." >&2
    return 1
  fi
  unrecorded=$platform
}

keys_are_recorded() {
  [ -n "$unrecorded" ] || return 0
  echo "The tests ran, but plugins/chat/sealed/built.sha256 had no lines for $unrecorded. Add these and commit them:" >&2
  grep "  $unrecorded/" sealed/built.sha256 >&2
  return 1
}

test_keys() {
  if [ "$app" = chat ]; then (cd sealed && cargo test --locked && cargo clippy --locked --all-targets -- -D warnings); fi
}

build_app() {
  page_packages
  engine_of_app
  keys_of_app
  "$cli" package
}

test_app() {
  page_packages
  engine_of_app
  keys_to_test
  test_keys
  npm test
  cargo fmt --check
  cargo test --locked --no-fail-fast
  cargo clippy --locked --all-targets -- -D warnings
  "$cli" check
  keys_are_recorded
}

lock_app() {
  cargo update --workspace
}

action=build_app
prepare=fetch_sdk
if [ "${1:-}" = lock ]; then
  action=lock_app
  prepare=fetch_sources
  shift
fi
if [ "${1:-}" = test ]; then
  action=test_app
  shift
fi
[ "$#" -eq 1 ] || usage
if [ "$action" = test_app ] && [ -z "${DATABASE_URL:-}" ]; then
  echo "The tests need a PostgreSQL database: set DATABASE_URL to its address." >&2
  exit 2
fi
if [ "$1" = all ]; then
  chosen=("${apps[@]}")
  [ "$action" = build_app ] || chosen+=(${coming[@]+"${coming[@]}"})
elif [[ " ${apps[*]} ${coming[*]-} " == *" $1 "* ]]; then
  chosen=("$1")
else
  usage
fi

"$prepare"
for app in "${chosen[@]}"; do
  echo "== $app"
  cd "$root/plugins/$app"
  "$action"
done
