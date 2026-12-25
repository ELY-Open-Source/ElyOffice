#!/usr/bin/env bash
# A new kernel configuration rebuilds the Windows resources once.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
script=${1:-$root/scripts/lo-resources.sh}
fail() {
  echo "FAIL: $*" >&2
  exit 1
}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
src=$work/lo-src res=$work/lo-src/workdir/WinResTarget
rc=$src/include/default.rc
mkdir -p "$src/include" "$res/sal3" "$res/updchk"
touch -t 202601010000 "$rc"
touch -t 202601020000 "$res/sal3/default.res" "$res/updchk/default.res"
touch -t 202601030000 "$src/config_host.mk"
"$script" "$src" >"$work/out" || fail "a reconfigured tree was refused"
[ "$rc" -nt "$res/sal3/default.res" ] || fail "a resource older than the configuration stays"
grep -q 'make rebuilds' "$work/out" || fail "the rebuild is not named: $(cat "$work/out")"
# Rebuilt since; updchk is a target no longer built.
touch -t 202601040000 "$rc"
touch -t 202601050000 "$res/sal3/default.res"
"$script" "$src" >"$work/out" || fail "a current tree was refused"
[ "$res/sal3/default.res" -nt "$rc" ] || fail "a dropped target's old resource rebuilds the rest"
[ ! -s "$work/out" ] || fail "a rebuild is named for a current tree: $(cat "$work/out")"
rm "$rc"
! "$script" "$src" 2>/dev/null || fail "a tree without default.rc passed"
echo "PASS: a new configuration rebuilds the resources once"
