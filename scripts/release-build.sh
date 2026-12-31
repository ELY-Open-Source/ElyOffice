#!/usr/bin/env bash
# Usage: release-build.sh <cargo build arguments> — names no home folder.
set -euo pipefail

# Cargo reads .cargo/config.toml from where it runs.
cd "$(dirname "$0")/.."
flags=$(python3 scripts/no-home.py --flags)
# --config adds to the configured flags; RUSTFLAGS would replace them.
exec cargo --config "target.'cfg(all())'.rustflags = $flags" build --release "$@"
