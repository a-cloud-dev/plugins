#!/bin/sh
set -eu

cd "$(dirname "$0")"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
export ACLOUD_PROJECTS_PROOF_FIXTURE="$PWD/fixtures/issues.tsv"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$work/target}"
wasm_tools="${WASM_TOOLS:-wasm-tools}"
wasmtime="${WASMTIME:-wasmtime}"

cargo build --locked --release --target wasm32-unknown-unknown
"$wasm_tools" component new \
  "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/acloud_projects_provider_proof.wasm" \
  -o "$work/provider.wasm"
"$wasm_tools" validate "$work/provider.wasm"
"$wasm_tools" component wit "$work/provider.wasm" > "$work/exports.wit"
grep -q 'export acloud:projects-read/lookup@0.2.0;' "$work/exports.wit"
grep -q 'read-issue: func(key: string) -> result<issue-summary, read-error>;' "$work/exports.wit"
if grep -Eq '^[[:space:]]*import ' "$work/exports.wit"; then
  cat "$work/exports.wit" >&2
  exit 1
fi

call() {
  "$wasmtime" run -C cache=n -S cli=n --invoke "$1" "$work/provider.wasm"
}
test "$(call 'acloud:projects-read/lookup.read-issue@0.2.0("demo-1")')" = \
  'ok({key: "DEMO-1", summary: "Synthetic readable issue", resolved: false})'
test "$(call 'acloud:projects-read/lookup.read-issue@0.2.0("DEMO-999")')" = 'err(not-found)'
printf '%s\n' 'Projects fixture exports 0.2.0 without imports; found and missing cases passed.'
