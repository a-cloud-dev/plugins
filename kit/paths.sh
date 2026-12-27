kit=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)

without_own_paths() {
  local cargo rustup sysroot flags
  cargo=${CARGO_HOME:-$HOME/.cargo}
  rustup=${RUSTUP_HOME:-$HOME/.rustup}
  sysroot=$(rustc --print sysroot)
  flags=("$@" "--remap-path-prefix=$HOME=/home" "--remap-path-prefix=$rustup=/rustup" "--remap-path-prefix=$sysroot=/rust" "--remap-path-prefix=$cargo=/cargo" "--remap-path-prefix=$(dirname "$kit")=/apps")
  (IFS=$'\x1f'; printf '%s' "${flags[*]}")
}

refuse_own_paths() {
  local user found names
  user=$(id -un)
  names=(-e "$HOME")
  [ "$user" = root ] || names+=(-e "$user")
  found=$(LC_ALL=C grep -r -a -l -F "${names[@]}" "$@" || true)
  [ -z "$found" ] && return
  printf 'These files name the folder or the account of whoever built them:\n%s\n' "$found" >&2
  return 1
}
