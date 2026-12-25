#!/usr/bin/env bash
# Usage: lo-resources.sh <lo-src> — rebuilds outdated Windows resources.
set -euo pipefail
src=${1:?usage: lo-resources.sh <lo-src>}
built=$src/workdir/WinResTarget
[ -d "$built" ] || exit 0
stale=$(find "$built" -name default.res ! -newer "$src/config_host.mk" | wc -l)
[ "$stale" -gt 0 ] || exit 0
# make tracks the .rc, not the vendor name.
touch "$src/include/default.rc"
echo "lo-resources.sh: $stale resources predate the configuration; make rebuilds them"
