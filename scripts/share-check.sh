#!/usr/bin/env bash
# Usage: share-check.sh [lo-src]: the kernel tree is whole.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
src=${1:-$root/engines/lo-src}
fail() {
  echo "share-check.sh: $src $*; run scripts/build-libreoffice.sh" >&2
  exit 1
}
[ -d "$src/.git" ] || fail "has no .git"
[ -f "$src/config_host.mk" ] || fail "is not configured"
[ -d "$src/workdir" ] || fail "has no workdir"
case $(uname) in
  Darwin) id=$src/instdir/LibreOffice.app/Contents/Resources/ely-kernel-id version=versionrc ;;
  Linux) id=$src/instdir/program/ely-kernel-id version=versionrc ;;
  *) id=$src/instdir/program/ely-kernel-id version=version.ini ;;
esac
[ -s "$id" ] || fail "has no built kernel ($id)"
# Unset, configure ships the builder's account name.
vendor=$(sed -n 's/^  --with-vendor=//p' "$root/scripts/build-libreoffice.sh")
named=$(tr -d '\r' <"$(dirname "$id")/$version" | grep '^Vendor=') || fail "names no vendor"
[ -n "$vendor" ] && [ "$named" = "Vendor=$vendor" ] || fail "does not name only $vendor as its vendor"
"$root/scripts/lo-configured.sh" "$src"
"$root/scripts/apply-lo-patches.sh" --check "$src"
echo "share-check.sh: $src is whole, kernel $(cat "$id")"
