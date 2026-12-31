#!/usr/bin/env bash
# Usage: release-build.sh <cargo build arguments> — names no home folder.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
home=${CARGO_HOME:-$HOME/.cargo}
case $(uname) in
  MINGW* | MSYS*) root=$(cygpath -w "$root") home=$(cygpath -w "$home") ;;
esac
# --config adds to the configured flags; RUSTFLAGS would replace them.
exec cargo --config "target.'cfg(all())'.rustflags = ['--remap-path-prefix=$home=cargo', '--remap-path-prefix=$root=ely']" \
  build --manifest-path "$root/Cargo.toml" --release "$@"
