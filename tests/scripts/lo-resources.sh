#!/usr/bin/env bash
# Resources older than the kernel's configuration are rebuilt.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
fail() {
  echo "FAIL: $*" >&2
  exit 1
}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
src=$work/lo-src res=$work/lo-src/workdir/WinResTarget
mkdir -p "$src/include"
touch -t 202601010000 "$src/include/default.rc"
touch -t 202601030000 "$src/config_host.mk"
newer() { [ "$src/include/default.rc" -nt "$1" ]; }
"$root/scripts/lo-resources.sh" "$src" || fail "a tree not built yet was refused"
mkdir -p "$res/sal3" "$res/soffice"
touch -t 202601040000 "$res/sal3/default.res"
touch -t 202601020000 "$res/soffice/launcher.res"
"$root/scripts/lo-resources.sh" "$src" || fail "a current tree was refused"
! newer "$res/sal3/default.res" || fail "current resources are rebuilt"
touch -t 202601020000 "$res/soffice/default.res"
"$root/scripts/lo-resources.sh" "$src" >"$work/out" || fail "a stale tree was refused"
newer "$res/soffice/default.res" || fail "a stale resource stays"
grep -q '1 resources predate' "$work/out" || fail "the rebuild is not named: $(cat "$work/out")"
echo "PASS: resources older than the configuration are rebuilt"
