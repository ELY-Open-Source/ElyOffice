#!/usr/bin/env bash
# apply-lo-patches.sh --check: pinned commit, whole series, nothing applied.
set -euo pipefail

# Each case runs under C and a UTF-8 locale.
if [ -z "${LO_SERIES_LOCALE:-}" ]; then
  LO_SERIES_LOCALE=C bash "$0"
  if [ "$(printf 'Z.txt\na.txt\n' | LC_ALL=en_US.UTF-8 sort | head -1)" = a.txt ]; then
    LO_SERIES_LOCALE=en_US.UTF-8 bash "$0"
  else
    echo "lo-series: en_US.UTF-8 sorts as C here; ran C only"
  fi
  exit 0
fi
export LC_ALL=$LO_SERIES_LOCALE
root=$(cd "$(dirname "$0")/../.." && pwd)
fail() {
  echo "FAIL: $*" >&2
  exit 1
}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# Three patches; the third also touches Z.txt, first under C.
fake=$work/root
mkdir -p "$fake/scripts" "$fake/patches/libreoffice"
cp "$root/scripts/apply-lo-patches.sh" "$fake/scripts/"
tree() { # name; the same pinned commit each time
  mkdir -p "$work/$1"
  git -C "$work/$1" init -q
  git -C "$work/$1" config core.autocrlf false
  printf 'one\ntwo\nthree\n' >"$work/$1/a.txt"
  echo other >"$work/$1/b.txt"
  echo zed >"$work/$1/Z.txt"
  git -C "$work/$1" add a.txt b.txt Z.txt
  GIT_AUTHOR_DATE="2000-01-01T00:00:00 +0000" GIT_COMMITTER_DATE="2000-01-01T00:00:00 +0000" git -C "$work/$1" -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -qm pin
}
tree pattern
pin=$(git -C "$work/pattern" rev-parse HEAD)
echo "fetch libreoffice-core https://example.invalid/core.git $pin \\" >"$fake/scripts/fetch-references.sh"
for i in 1 2 3; do
  word=$(sed -n "${i}p" "$work/pattern/a.txt")
  sed -i "${i}s/.*/$word-patched/" "$work/pattern/a.txt"
  if [ "$i" -eq 3 ]; then echo patched >>"$work/pattern/Z.txt"; fi
  git -C "$work/pattern" diff --src-prefix=a/ --dst-prefix=b/ >"$fake/patches/libreoffice/000$i-p$i.patch"
  # Paths carry timestamps, as in 0009–0013.
  p=$fake/patches/libreoffice/000$i-p$i.patch
  awk '/^(\+\+\+ b|--- a)\/(a|Z)\.txt$/ { $0 = $0 "\t2026-10-04 15:04:20" } 1' "$p" >"$p.t"
  mv "$p.t" "$p"
  git -C "$work/pattern" -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -qam "p$i"
done
check() { # tree; sets status and out
  status=0
  out=$("$fake/scripts/apply-lo-patches.sh" --check "$work/$1" 2>&1) || status=$?
}
upto() { # name, count; the pinned tree with the first count applied
  tree "$1"
  for ((i = 1; i <= $2; i++)); do git -C "$work/$1" apply "$fake/patches/libreoffice/000$i-p$i.patch"; done
}

upto whole 3
check whole
[ "$status" -eq 0 ] || fail "the whole series was refused: $out"
grep -q "holds all 3 patches" <<<"$out" || fail "the whole series is not named: $out"

upto lagging 1
before=$(cat "$work/lagging/a.txt")
check lagging
[ "$status" -ne 0 ] || fail "a tree lacking two patches passed"
grep -q "lacks 2: 0002-p2.patch 0003-p3.patch" <<<"$out" || fail "the missing patches are not named: $out"
if grep -q touches <<<"$out"; then fail "a lagging tree was called stray: $out"; fi
[ "$(cat "$work/lagging/a.txt")" = "$before" ] || fail "--check applied patches"

upto moved 3
git -C "$work/moved" -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -qam moved
check moved
[ "$status" -ne 0 ] || fail "a tree off the pinned commit passed"
grep -q "not the pinned $pin" <<<"$out" || fail "the moved base is not named: $out"

upto edited 3
echo extra >>"$work/edited/a.txt"
check edited
[ "$status" -ne 0 ] || fail "an edited tree passed"
grep -q "matches no prefix" <<<"$out" || fail "the edited tree is not named: $out"

# A filter adding the same line must not hide it.
upto filtered 3
sed -i '1i extra' "$work/filtered/a.txt"
echo 'a.txt filter=extra' >"$work/filtered/.git/info/attributes"
git -C "$work/filtered" config filter.extra.smudge "sed '1i extra'"
check filtered
[ "$status" -ne 0 ] || fail "a line its own checkout filter adds passed"

# The caller's hash choice changes nothing.
GIT_DEFAULT_HASH=sha256 check whole
[ "$status" -eq 0 ] || fail "a whole tree was refused under SHA-256: $out"

# A git that fails midway stops it before it applies.
upto halfread 0
rm "$work/halfread/Z.txt"
mkdir -p "$work/bin"
real=$(command -v git)
printf '#!/usr/bin/env bash\ncase " $* " in *" ls-tree "*) "%s" "$@" | grep -v Z.txt; exit 1 ;; esac\nexec "%s" "$@"\n' "$real" "$real" >"$work/bin/git"
chmod +x "$work/bin/git"
before=$(cat "$work/halfread/a.txt")
status=0
out=$(PATH=$work/bin:$PATH "$fake/scripts/apply-lo-patches.sh" "$work/halfread" 2>&1) || status=$?
[ "$status" -ne 0 ] || fail "a half-read tree passed: $out"
[ "$(cat "$work/halfread/a.txt")" = "$before" ] || fail "a half-read tree was patched"

# A removed patch leaves a file outside the series changed.
upto stray 3
echo left >>"$work/stray/b.txt"
check stray
[ "$status" -ne 0 ] || fail "a tree with a stray change passed"
grep -q "no patch in the series touches: b.txt" <<<"$out" || fail "the stray file is not named: $out"
upto stray-apply 1
echo left >>"$work/stray-apply/b.txt"
before=$(cat "$work/stray-apply/a.txt")
status=0
out=$("$fake/scripts/apply-lo-patches.sh" "$work/stray-apply" 2>&1) || status=$?
[ "$status" -ne 0 ] || fail "applying over a stray change passed"
grep -q "touches: b.txt" <<<"$out" || fail "applying did not name the stray file: $out"
[ "$(cat "$work/stray-apply/a.txt")" = "$before" ] || fail "applying changed the tree before refusing"

# A rename names the file it left.
upto renamed 3
git -C "$work/renamed" mv b.txt c.txt
check renamed
[ "$status" -ne 0 ] || fail "a tree with a renamed stray file passed"
grep -q "touches: b.txt" <<<"$out" || fail "the file renamed away is not named: $out"

# Applying over a commit that changed a stray file.
upto committed 1
echo left >>"$work/committed/b.txt"
git -C "$work/committed" -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -qam left
status=0
out=$("$fake/scripts/apply-lo-patches.sh" "$work/committed" 2>&1) || status=$?
[ "$status" -ne 0 ] || fail "applying over a committed stray change passed"
grep -q "touches: b.txt" <<<"$out" || fail "the committed stray file is not named: $out"

# A commit inside the series' own files is refused too.
tree inside
echo note >>"$work/inside/Z.txt"
git -C "$work/inside" -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -qam inside
status=0
out=$("$fake/scripts/apply-lo-patches.sh" "$work/inside" 2>&1) || status=$?
[ "$status" -ne 0 ] || fail "applying over another commit passed"
grep -q "not the pinned $pin" <<<"$out" || fail "the other commit is not named: $out"

# A patch's trailing space stays, whatever the user's setting.
cp -r "$fake" "$work/spaced"
printf -- '--- a/b.txt\n+++ b/b.txt\n@@ -1 +1,2 @@\n other\n+ \n' >"$work/spaced/patches/libreoffice/0004-p4.patch"
for setting in fix error; do
  upto "space-$setting" 3
  git -C "$work/space-$setting" config apply.whitespace "$setting"
  "$work/spaced/scripts/apply-lo-patches.sh" "$work/space-$setting" >/dev/null || fail "a trailing space stopped it under $setting"
  "$work/spaced/scripts/apply-lo-patches.sh" --check "$work/space-$setting" >/dev/null || fail "a trailing space was lost under $setting"
done

# Without --check it still applies the rest.
"$fake/scripts/apply-lo-patches.sh" "$work/lagging" >/dev/null
check lagging
[ "$status" -eq 0 ] || fail "applying did not complete the series: $out"
echo "lo-series ($LC_ALL): the whole series passes; a lagging, moved, edited, filtered, half-read or stray tree is refused"
