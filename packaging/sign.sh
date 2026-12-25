#!/usr/bin/env bash
# sign.sh <manifest>...: writes each one's .sig with ELY_UPDATE_KEY.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
seed=${ELY_UPDATE_KEY:?the seed of the release key, base64}
# Builds run other crates' code; only the program gets it.
unset ELY_UPDATE_KEY
cargo build --quiet --locked --manifest-path "$root/Cargo.toml" --bin sign-manifest
bins=$(cargo metadata --no-deps --format-version 1 --manifest-path "$root/Cargo.toml" |
  python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])' | tr -d '\r')/debug
ELY_UPDATE_KEY=$seed "$bins/sign-manifest" "$@"
