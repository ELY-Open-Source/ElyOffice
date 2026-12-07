#!/usr/bin/env bash
# ci.sh uploads: Linux alone sends source; uploaded files never change.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
fail() {
  echo "FAIL: $*" >&2
  exit 1
}
command -v python3 >/dev/null || {
  echo "SKIP: no python3"
  exit 0
}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
version=$(awk -F'"' '/^version = / { print $2; exit }' "$root/Cargo.toml")
mkdir -p "$work/share/engines/openssl/lib/pkgconfig" "$work/share/reference" "$work/bin"
# Intel Macs check for the pinned OpenSSL.
: >"$work/share/engines/openssl/lib/pkgconfig/libcrypto.pc"
export STATE=$work/uploads
: >"$STATE"

# Fake release API: $STATE holds "id name os digest state".
cat >"$work/bin/curl" <<'EOF'
#!/usr/bin/env bash
url=${!#}
case "$* " in *" -X DELETE "*) method=DELETE ;; *" -d "*) method=POST ;; *) method=GET ;; esac
echo "$method $url" >>"$STATE.log"
case $method:$url in
  GET:*/actions/workflows/pr.yml/runs\?head_sha=*\&status=success) echo "{\"total_count\": ${PR_PASSED:-1}}" ;;
  GET:*/git/ref/tags/v*)
    echo $(($(cat "$STATE.asked" 2>/dev/null || echo 0) + 1)) >"$STATE.asked"
    echo '{"object": {"type": "tag", "sha": "a1a1"}}' ;;
  GET:*/git/tags/a1a1)
    at=$(git rev-parse HEAD)
    [ "$(cat "$STATE.asked")" -le "${TAG_MOVES_AFTER:-99}" ] && [ ! -e "$STATE.moved" ] || at=0123456789abcdef0123456789abcdef01234567
    echo "{\"object\": {\"type\": \"commit\", \"sha\": \"$at\"}}" ;;
  GET:*/releases/tags/*) [ -s "$STATE.made" ] || exit 22; echo '{"id": 1}' ;;
  POST:*/releases)
    for arg; do [ "${prev:-}" != -d ] || echo "$arg" >>"$STATE.made"; prev=$arg; done ;;
  GET:*/releases/1/assets\?per_page=100\&page=1)
    python3 -c 'import json, sys; print(json.dumps([{"id": int(f[0]), "name": f[1], "digest": None if f[3] == "-" else "sha256:" + f[3], "state": f[4]} for f in (l.split() for l in open(sys.argv[1])) if f]))' "$STATE"
    [ -z "${TAG_MOVES_ON_LIST:-}" ] || : >"$STATE.moved"
    # $FINISHES ends that upload after this listing.
    [ -z "${FINISHES:-}" ] || { awk -v n="$FINISHES" '$2 == n { $5 = "uploaded" } 1' "$STATE" >"$STATE.new" && mv "$STATE.new" "$STATE"; } ;;
  GET:*/releases/assets/*)
    python3 -c 'import json, sys; print(json.dumps([{"id": int(f[0]), "state": f[4]} for f in (l.split() for l in open(sys.argv[1])) if f and f[0] == sys.argv[2]][0]))' "$STATE" "${url##*/}" ;;
  GET:*/releases/1/assets\?per_page=100\&page=*) echo '[]' ;;
  DELETE:*/releases/assets/*)
    id=${url##*/}
    grep -q "^$id " "$STATE" || { echo "curl stub: no asset $id" >&2; exit 22; }
    grep -v "^$id " "$STATE" >"$STATE.new" || true
    mv "$STATE.new" "$STATE" ;;
  GET:https://uploads.github.com/*/releases/1/assets\?name=*)
    sum=$(python3 -c 'import hashlib, sys; print(hashlib.sha256(open(sys.argv[1], "rb").read()).hexdigest())' "${url##*name=}")
    echo "$(($(wc -l <"$STATE") + RANDOM * 100)) ${url##*name=} $CI_OS $sum uploaded" >>"$STATE" ;;
  *) echo "curl stub: unexpected $method $url" >&2; exit 22 ;;
esac
EOF
chmod +x "$work/bin/curl"
# Fake cargo: logs each call; $CARGO_FAILS names the failing one.
export CARGO_LOG=$work/cargo.log CARGO_BUILT=$work/built
cat >"$work/bin/cargo" <<'EOF'
#!/usr/bin/env bash
[ "$1" != metadata ] || { echo "{\"target_directory\": \"$CARGO_BUILT\"}"; exit 0; }
[ "$1" != --version ] || { echo "cargo 1.101.0 (${CARGO_IS:-huacnlee/cargo 0.102.0-9})"; exit 0; }
echo "$* | engines=${ELY_REQUIRE_ENGINES:-} incremental=${CARGO_INCREMENTAL:-} workers=${ELY_LOK_WORKER:-},${ELY_PDF_WORKER:-}" >>"$CARGO_LOG"
[ "$1" != "${CARGO_FAILS:-}" ] || { echo "cargo $1 failed"; exit 101; }
EOF
chmod +x "$work/bin/cargo"
# The runner may have no session bus tool.
printf '#!/usr/bin/env bash\nexec "$@"\n' >"$work/bin/dbus-run-session"
chmod +x "$work/bin/dbus-run-session"

# A clone writing one package and the three source files.
clone() { # os
  local at=$work/$1 source='d=$1; touch "$d/ElyOffice-V-c0ffee-source.tar.gz" "$d/ElyOffice-V-c0ffee-upstream-source.tar.gz" "$d/ElyOffice-V-c0ffee-libreoffice-external-source.tar"'
  mkdir -p "$at/scripts" "$at/packaging/macos" "$at/packaging/linux"
  cp "$root/scripts/ci.sh" "$root/scripts/release-tests.sh" "$at/scripts/"
  # The gates' own rules are release-gate.sh's to test.
  mkdir -p "$at/tests/perf"
  printf 'import os, sys\nsys.exit(1 if os.environ.get("GATE_FAILS") == sys.argv[0].rsplit("/", 1)[1] else 0)\n' |
    tee "$at/scripts/compatibility.py" "$at/scripts/release-gate.py" >"$at/tests/perf/baseline.py"
  git -C "$at" init -q && git -C "$at" -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -q --allow-empty -m t
  cp "$root/Cargo.toml" "$root/rust-toolchain.toml" "$at/"
  cp "$root/packaging/apps.tsv" "$at/packaging/"
  write() { printf '#!/usr/bin/env bash\n%s\n' "$2" >"$at/$1" && chmod +x "$at/$1"; }
  write packaging/source.sh "$source"
  mkdir -p "$at/tests/scripts"
  write tests/scripts/engine-arch.sh :
  write tests/scripts/vendor-tests.sh 'echo vendor-tests >>"$CARGO_LOG"'
  write tests/scripts/linux-glibc.sh '[ -z "${GLIBC_FAILS:-}" ]'
  write scripts/mac-ready.sh '[ -z "${MAC_NOT_READY:-}" ]'
  # lo-series.sh tests the series check.
  write scripts/apply-lo-patches.sh :
  write packaging/sign.sh 'for f; do echo signed >"$f.sig"; done'
  write packaging/macos/release.sh "mkdir -p dist; touch dist/App-$1.pkg dist/app-$1.json; packaging/source.sh dist"
  # The container's Cargo may differ from the host's.
  write packaging/linux/container.sh 'CARGO_IS=${INSIDE_IS:-${CARGO_IS:-}} exec "$@"'
  write packaging/linux/package.sh :
  write packaging/linux/bundle.sh "mkdir -p dist; touch dist/ely-office-$1.deb dist/ElyOffice-$1.AppImage dist/ely-office-$1.json dist/ely-doc-$1.json"' && [ -z "${BUILT_AS:-}" ] || echo "$BUILT_AS" >dist/ely-office-linux.deb'
}
go() { # os; every write and the success follow a tag check
  local status=0
  rm -f "$STATE.asked" "$STATE.moved"
  : >"$STATE.log"
  CI_OS=$1 PATH=$work/bin:$PATH ELY_SHARE=$work/share ELY_RELEASE_TOKEN=unused \
    ELY_MICROSOFT_CLIENT_ID=unused ELY_UPDATE_KEY=unused \
    ELY_SIGN_IDENTITY=unused ELY_NOTARY_PROFILE=unused ELY_INSTALLER_IDENTITY=unused \
    "$work/$1/scripts/ci.sh" "$1" "v$version" >"$work/$1.out" 2>&1 || status=$?
  python3 - "$STATE.log" "$status" <<'P' || fail "$1: $(cat "$STATE.log")"
import sys
lines = open(sys.argv[1]).read().splitlines()
checked = lambda i: i > 0 and "/git/tags/" in lines[i - 1]
for i, line in enumerate(lines):
    if line.startswith(("POST ", "DELETE ")) or "uploads.github.com" in line:
        if not checked(i):
            sys.exit(f"no tag check just before: {line}")
if sys.argv[2] == "0" and not checked(len(lines)):
    sys.exit("success without a tag check last")
P
  return "$status"
}
run() { # os
  clone "$1"
  go "$1" || fail "$1: $(cat "$work/$1.out")"
}
uploads() { # name pattern, os
  awk -v n="$1" -v o="$2" '$2 ~ n && $3 == o' "$STATE" | wc -l
}

# The gate: both workers, then every test with them named.
workers=$CARGO_BUILT/debug/ely-lok-worker,$CARGO_BUILT/debug/ely-pdf-worker
gate="build -p ely-lok --bins -p ely-pdf-worker | engines=1 incremental=0 workers=,
test --workspace | engines=1 incremental=0 workers=$workers
vendor-tests"
# A failed build or test uploads nothing.
for os in macos linux; do
  for step in build test; do
    clone "$os"
    : >"$CARGO_LOG"
    ! CARGO_FAILS=$step go "$os" || fail "$os released past a failing $step"
    grep -q "cargo $step failed" "$work/$os.out" || fail "$os did not run cargo $step: $(cat "$work/$os.out")"
    [ "$step" = test ] || ! grep -q "^test " "$CARGO_LOG" || fail "$os tested past a failed build"
    [ ! -s "$STATE" ] || fail "$os uploaded past a failing $step: $(cat "$STATE")"
    rm -rf "${work:?}/$os"
  done
done
# A failed gate, or pr.yml not passed, builds nothing.
for check in compatibility.py release-gate.py baseline.py pr; do
  clone linux
  : >"$CARGO_LOG"
  case $check in
    pr) ! PR_PASSED=0 go linux || fail "linux released a commit pr.yml did not pass" ;;
    *) ! GATE_FAILS=$check go linux || fail "linux released past a failing $check" ;;
  esac
  [ ! -s "$CARGO_LOG" ] || fail "linux built past a failing $check: $(cat "$CARGO_LOG")"
  [ ! -s "$STATE" ] || fail "linux uploaded past a failing $check: $(cat "$STATE")"
  rm -rf "${work:?}/linux"
done
# Standard Cargo, on a host or inside, builds nothing.
while read -r os host inside where; do
  clone "$os"
  : >"$CARGO_LOG"
  ! CARGO_IS=${host#-} INSIDE_IS=${inside#-} go "$os" || fail "$os released with standard Cargo in $where"
  grep -q "${where//-/ } has cargo .*, not huacnlee/cargo" "$work/$os.out" || fail "$os did not name $where: $(cat "$work/$os.out")"
  [ ! -s "$CARGO_LOG" ] || fail "$os built with standard Cargo in $where: $(cat "$CARGO_LOG")"
  [ ! -s "$STATE" ] || fail "$os uploaded with standard Cargo in $where: $(cat "$STATE")"
  rm -rf "${work:?}/$os"
done <<'EOF'
macos rust-lang - this-host
linux rust-lang - this-host
linux - rust-lang packaging/linux/container.sh
EOF
# Linux packages past the glibc ceiling upload nothing.
clone linux
! GLIBC_FAILS=1 go linux || fail "linux released past the glibc check"
[ ! -s "$STATE" ] || fail "linux uploaded past the glibc check: $(cat "$STATE")"
rm -rf "${work:?}/linux"
# A Mac not ready (audio, keychain) builds and uploads nothing.
: >"$CARGO_LOG"
clone macos
! MAC_NOT_READY=1 go macos || fail "macOS released on a Mac not ready"
[ ! -s "$CARGO_LOG" ] || fail "macOS built on a Mac not ready: $(cat "$CARGO_LOG")"
[ ! -s "$STATE" ] || fail "macOS uploaded on a Mac not ready: $(cat "$STATE")"
rm -rf "${work:?}/macos"
: >"$CARGO_LOG"
# macOS first: it builds the source and uploads none.
run macos
[ "$(cat "$CARGO_LOG")" = "$gate" ] || fail "macOS gate ran: $(cat "$CARGO_LOG")"
[ "$(uploads 'source' macos)" -eq 0 ] || fail "macOS uploaded source: $(cat "$STATE")"
[ "$(uploads 'App-macos.pkg' macos)" -eq 1 ] || fail "macOS skipped its pkg"
[ "$(uploads 'app-macos.json.sig' macos)" -eq 1 ] || fail "macOS left its manifest unsigned: $(cat "$STATE")"
# Made once, as a pre-release.
[ "$(wc -l <"$STATE.made")" -eq 1 ] || fail "releases made: $(cat "$STATE.made")"
python3 -c 'import json, sys; assert json.load(open(sys.argv[1]))["prerelease"] is True' "$STATE.made" ||
  fail "a public release from one platform: $(cat "$STATE.made")"
# A tag deleted meanwhile is made on this commit.
python3 -c 'import json, sys; assert json.load(open(sys.argv[1]))["target_commitish"] == sys.argv[2]' "$STATE.made" "$(git -C "$work/macos" rev-parse HEAD)" ||
  fail "the release is not bound to the commit: $(cat "$STATE.made")"
: >"$CARGO_LOG"
run linux
[ "$(cat "$CARGO_LOG")" = "$gate" ] || fail "Linux gate ran: $(cat "$CARGO_LOG")"
[ "$(uploads '-source.tar' linux)" -eq 3 ] || fail "Linux did not upload the source: $(cat "$STATE")"
[ "$(uploads 'ely-doc-linux.json.sig' linux)" -eq 1 ] || fail "Linux left a manifest unsigned: $(cat "$STATE")"
[ "$(uploads 'ely-office-linux.deb' linux)" -eq 1 ] || fail "Linux uploaded no suite package: $(cat "$STATE")"
[ "$(uploads 'ElyOffice-linux.AppImage' linux)" -eq 1 ] || fail "Linux uploaded no AppImage: $(cat "$STATE")"
[ "$(uploads 'ely-office-linux.json.sig' linux)" -eq 1 ] || fail "Linux left its manifest unsigned: $(cat "$STATE")"
# Rerunning the same files changes no upload.
before=$(cat "$STATE")
rm -rf "$work/linux"
run linux
grep -q "ElyOffice-V-c0ffee-source.tar.gz is already uploaded" "$work/linux.out" || fail "rerun: $(cat "$work/linux.out")"
[ "$(cat "$STATE")" = "$before" ] || fail "a rerun of the same files changed the release: $(cat "$STATE")"
# Only a starter left by a failed upload is replaced.
unfinished() { awk -v s="$1" '$2 == "ely-office-linux.deb" { $4 = "-"; $5 = s } 1' "$STATE" >"$STATE.new" && mv "$STATE.new" "$STATE"; }
unfinished starter
kept=$(grep -v ' ely-office-linux.deb ' "$STATE")
rm -rf "$work/linux"
run linux
grep -q "replacing the unfinished ely-office-linux.deb" "$work/linux.out" || fail "unfinished: $(cat "$work/linux.out")"
[ "$(grep -v ' ely-office-linux.deb ' "$STATE")" = "$kept" ] || fail "the retry touched finished files: $(cat "$STATE")"
[ "$(grep -c ' ely-office-linux.deb linux [0-9a-f]* uploaded$' "$STATE")" -eq 1 ] || fail "the unfinished file stayed: $(cat "$STATE")"
names() { awk '{ print $1, $2 }' "$STATE"; }
# A starter finished before its delete stays; nothing uploads.
unfinished starter
before=$(names)
rm -rf "$work/linux"
clone linux
! FINISHES=ely-office-linux.deb go linux || fail "a finished upload was replaced"
grep -q "ely-office-linux.deb is uploaded now; rerun to compare it" "$work/linux.out" || fail "finished meanwhile: $(cat "$work/linux.out")"
[ "$(names)" = "$before" ] || fail "an upload finished meanwhile was replaced: $(cat "$STATE")"
# Another platform's upload in progress: nothing uploads.
unfinished open
before=$(cat "$STATE")
rm -rf "$work/linux"
clone linux
! go linux || fail "an open upload was replaced"
grep -q "ely-office-linux.deb is open on the release" "$work/linux.out" || fail "open: $(cat "$work/linux.out")"
[ "$(cat "$STATE")" = "$before" ] || fail "an open upload changed the release: $(cat "$STATE")"
awk '$2 == "ely-office-linux.deb" { $4 = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"; $5 = "uploaded" } 1' "$STATE" >"$STATE.new" && mv "$STATE.new" "$STATE"
# A rebuilt file under an uploaded name fails, uploading none.
grep -v ' ElyOffice-linux.AppImage ' "$STATE" >"$STATE.new" && mv "$STATE.new" "$STATE"
before=$(cat "$STATE")
rm -rf "$work/linux"
clone linux
! BUILT_AS=rebuilt go linux || fail "a changed ely-office-linux.deb replaced the uploaded one"
new=$(printf 'rebuilt\n' | python3 -c 'import hashlib, sys; print(hashlib.sha256(sys.stdin.buffer.read()).hexdigest())')
old=$(python3 -c 'import hashlib; print(hashlib.sha256(b"").hexdigest())')
grep -q "ely-office-linux.deb is uploaded as sha256:$old; this build is sha256:$new" "$work/linux.out" ||
  fail "the refusal says: $(cat "$work/linux.out")"
[ "$(cat "$STATE")" = "$before" ] || fail "a refused rerun changed the release: $(cat "$STATE")"
# The tag leaves during the listing: no delete, no success.
mv "$STATE.made" "$STATE.kept"
rm -rf "$work/linux"
run linux
full=$(cat "$STATE")
rm -rf "$work/linux"
clone linux
! TAG_MOVES_ON_LIST=1 go linux || fail "nothing to upload, the tag moved, and success"
! grep -q "uploaded to" "$work/linux.out" || fail "success after the tag left: $(cat "$work/linux.out")"
[ "$(cat "$STATE")" = "$full" ] || fail "the release changed after the tag left: $(cat "$STATE")"
unfinished starter
base=$(cat "$STATE")
rm -rf "$work/linux"
clone linux
! TAG_MOVES_ON_LIST=1 go linux || fail "a tag moved during the listing still shipped"
! grep -q '^DELETE ' "$STATE.log" || fail "a starter was deleted after the tag left: $(cat "$STATE.log")"
[ "$(cat "$STATE")" = "$base" ] || fail "the release changed after the tag left: $(cat "$STATE")"
rm -rf "$work/linux" "$STATE.made"
run linux
checks=$(grep -c '/git/tags/' "$STATE.log")
# The tag leaves after any check: that run stops there.
for ((after = 0; after < checks; after++)); do
  printf '%s\n' "$base" >"$STATE"
  rm -rf "$work/linux" "$STATE.made"
  clone linux
  : >"$CARGO_LOG"
  ! TAG_MOVES_AFTER=$after go linux || fail "linux released a commit the tag left after check $after"
  grep -q "tag v$version is at 0123456789abcdef0123456789abcdef01234567, not $(git -C "$work/linux" rev-parse HEAD)" "$work/linux.out" ||
    fail "the tag refusal after check $after says: $(cat "$work/linux.out")"
  [ "$(grep -c '/git/tags/' "$STATE.log")" -eq $((after + 1)) ] || fail "linux went on after the tag left at check $after"
  [ "$after" != 0 ] || [ ! -s "$CARGO_LOG" ] || fail "linux built a commit the tag left: $(cat "$CARGO_LOG")"
done
printf '%s\n' "$full" >"$STATE"
mv "$STATE.kept" "$STATE.made"
echo "ci-upload: strict gate first; x86_64 Linux alone uploads source; uploaded files never change; the tag's commit only"
