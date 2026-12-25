#!/usr/bin/env bash
# share-check.sh refuses a kernel tree that lost a part.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
fail() {
  echo "FAIL: $*" >&2
  exit 1
}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/clone/scripts"
cp "$root/scripts/share-check.sh" "$work/clone/scripts/"
printf '#!/usr/bin/env bash\necho "configured check $*"\n[ ! -e "%s/elsewhere" ]\n' "$work" >"$work/clone/scripts/lo-configured.sh"
printf '#!/usr/bin/env bash\necho "series check $*"\n[ ! -e "%s/series-lags" ]\n' "$work" >"$work/clone/scripts/apply-lo-patches.sh"
printf 'options=(\n  --with-vendor=Some One\n)\n' >"$work/clone/scripts/build-libreoffice.sh"
chmod +x "$work/clone/scripts/"*.sh
case $(uname) in
  Darwin) id=instdir/LibreOffice.app/Contents/Resources/ely-kernel-id version=versionrc ;;
  Linux) id=instdir/program/ely-kernel-id version=versionrc ;;
  *) id=instdir/program/ely-kernel-id version=version.ini ;;
esac
whole() {
  rm -rf "$work/src" "$work/series-lags" "$work/elsewhere"
  mkdir -p "$work/src/.git" "$work/src/workdir" "$work/src/$(dirname "$id")"
  : >"$work/src/config_host.mk"
  echo abc123 >"$work/src/$id"
  printf '[Version]\r\nVendor=Some One\r\n' >"$work/src/$(dirname "$id")/$version"
}
check() { "$work/clone/scripts/share-check.sh" "$work/src" >"$work/out" 2>&1; }
whole
check || fail "a whole tree was refused: $(cat "$work/out")"
grep -q 'is whole, kernel abc123' "$work/out" || fail "no kernel named: $(cat "$work/out")"
grep -q "series check --check $work/src" "$work/out" || fail "the series was not checked: $(cat "$work/out")"
grep -q "configured check $work/src" "$work/out" || fail "where it was configured was not checked: $(cat "$work/out")"
for part in .git config_host.mk workdir "$id" "$(dirname "$id")/$version"; do
  whole
  rm -rf "${work:?}/src/$part"
  ! check || fail "a tree without $part passed"
  grep -q 'run scripts/build-libreoffice.sh' "$work/out" || fail "no way out named without $part: $(cat "$work/out")"
done
whole
: >"$work/src/$id"
! check || fail "an empty kernel id passed"
whole
echo 'Vendor=builder' >"$work/src/$(dirname "$id")/$version"
! check || fail "a kernel naming its builder's account passed"
grep -q 'run scripts/build-libreoffice.sh' "$work/out" || fail "no way out named for the vendor: $(cat "$work/out")"
! grep -q builder "$work/out" || fail "the account name was printed"
for other in 'Vendor=builder' 'Vendor='; do
  whole
  echo "$other" >>"$work/src/$(dirname "$id")/$version"
  ! check || fail "a kernel with a second vendor line, $other, passed"
done
whole
: >"$work/elsewhere"
! check || fail "a tree configured elsewhere passed"
whole
: >"$work/series-lags"
! check || fail "a tree behind the series passed"
echo "PASS: share-check.sh passes a whole tree and refuses one without .git, configuration, workdir, kernel id, version file, with another or a second vendor, configured elsewhere, or behind the series"
