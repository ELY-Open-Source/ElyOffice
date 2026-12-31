#!/usr/bin/env bash
# Usage: release-build.sh <cargo build arguments> — names no home folder.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
home=${CARGO_HOME:-$HOME/.cargo}
# Cargo reads .cargo/config.toml from where it runs.
cd "$root"
case $(uname) in
  MINGW* | MSYS*) root=$(cygpath -w "$root") home=$(cygpath -w "$home") ;;
esac
# JSON strings are TOML's too, whatever the path holds.
flags=$(python3 -c 'import json, sys; print(json.dumps([f"--remap-path-prefix={at}={to}" for at, to in zip(sys.argv[1::2], sys.argv[2::2])]))' \
  "$root" ely "$home" cargo)
# --config adds to the configured flags; RUSTFLAGS would replace them.
exec cargo --config "target.'cfg(all())'.rustflags = $flags" build --release "$@"
