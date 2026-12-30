#!/usr/bin/env bash
# vendor's crates run their own tests.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root/vendor"
# The apps' versions; only dev-dependencies resolve afresh.
cp "$root/Cargo.lock" Cargo.lock
# Absent: arboard (a desktop clipboard).
ran=()
mkdir -p target
# Each crate, then what its tests need.
while read -r crate args; do
  log=target/vendor-tests-$crate.log
  # shellcheck disable=SC2086
  cargo test --quiet -p "$crate" $args </dev/null 2>&1 | tee "$log" || { echo "FAIL: vendor/$crate's tests"; exit 1; }
  ran+=("$crate")
done <<'PLAN'
accesskit_atspi_common
mail-parser --all-features
pulldown-cmark
xim-ctext
PLAN
echo "vendor-tests: ${ran[*]} pass"
