#!/usr/bin/env bash
# Usage: lo-resources.sh <lo-src> — rebuilds outdated Windows resources.
set -euo pipefail
src=${1:?usage: lo-resources.sh <lo-src>}
rc=$src/include/default.rc
[ -f "$rc" ] || {
  echo "lo-resources.sh: no $rc" >&2
  exit 1
}
[ ! "$rc" -nt "$src/config_host.mk" ] || exit 0
# make tracks the .rc, not the vendor name.
touch "$rc"
echo "lo-resources.sh: configured since default.rc changed; make rebuilds the Windows resources"
