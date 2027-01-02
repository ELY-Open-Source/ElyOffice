#!/usr/bin/env bash
# ci.sh uploads: Linux sends source; published files stay unreplaced.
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
# The caller's settings must not reach these builds.
for name in $(compgen -e | grep -E '^(ELY_|CARGO_|RUSTFLAGS$|RUSTUP_TOOLCHAIN$|GH_TOKEN$|GITHUB_TOKEN$)'); do unset "$name"; done
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
version=$(awk -F'"' '/^version = / { print $2; exit }' "$root/Cargo.toml")
mkdir -p "$work/share/engines/openssl/lib/pkgconfig" "$work/share/reference" "$work/bin"
# Intel Macs check for the pinned OpenSSL.
: >"$work/share/engines/openssl/lib/pkgconfig/libcrypto.pc"
# Linux's OpenSSL record matches the container's glibc.
echo "glibc 2.28" >"$work/share/engines/openssl/glibc"
printf '#!/usr/bin/env bash\necho "glibc 2.28"\n' >"$work/bin/getconf"
chmod +x "$work/bin/getconf"
export STATE=$work/uploads
: >"$STATE" && : >"$STATE.made"

# Fake release API; $TAG_MOVES (listed, uploaded) moves the tag.
cat >"$work/bin/curl" <<'EOF'
#!/usr/bin/env bash
url=${!#}
case "$* " in *" -X DELETE "*) method=DELETE ;; *" -d "*) method=POST ;; *) method=GET ;; esac
case $method:$url in
  GET:*/actions/workflows/pr.yml/runs\?head_sha=*)
    sha=${url##*head_sha=}
    printf '{"total_count": 1, "workflow_runs": [{"id": 7, "event": "push", "status": "completed", "conclusion": "success", "head_branch": "main", "head_sha": "%s", "display_title": "push"}]}\n' "${sha%%&*}" ;;
  GET:*/actions/runs/7/jobs\?*)
    [ "${PR_PASSED:-1}" = 1 ] && end=success || end=failure
    printf '{"total_count": 4, "jobs": ['
    for name in checks "verify (ubuntu-24.04)" "verify (windows-2025)"; do printf '{"name": "%s", "run_attempt": 1, "conclusion": "success"}, ' "$name"; done
    printf '{"name": "verify (macos-15)", "run_attempt": 1, "conclusion": "%s"}]}\n' "$end" ;;
  GET:*/commits/refs/tags/*) if [ -e "$STATE.moved" ]; then echo '{"sha": "moved"}'; else echo "{\"sha\": \"$TAG_AT\"}"; fi ;;
  # As GitHub does, no draft is read by its tag.
  GET:*/releases/tags/*) exit 22 ;;
  GET:*/releases\?per_page=100\&page=1)
    [ "${LIST_FAILS:-}" != 1 ] || exit 22
    [ -z "${LIST_SAYS:-}" ] || { echo "$LIST_SAYS"; exit 0; }
    python3 -c 'import json, sys; print(json.dumps([dict(json.loads(l), id=n, **({"draft": False} if sys.argv[2] else {})) for n, l in enumerate(open(sys.argv[1]), 1) if l.strip()]))' "$STATE.made" "${PUBLIC:-}" ;;
  GET:*/releases\?per_page=100\&page=*)
    [ "${LIST_FAILS:-}" != 2 ] || exit 22
    if [ -n "${LIST_SAYS:-}" ] && [ "${url##*=}" = 2 ]; then LIST_SAYS='' exec "$0" "${url%2}1"; fi
    echo '[]' ;;
  GET:*/releases/1)
    python3 -c 'import json, sys; print(json.dumps(dict(json.loads(open(sys.argv[1]).readline()), id=1, **({"draft": False} if sys.argv[2] else {}))))' "$STATE.made" "${PUBLISHED:-}" ;;
  POST:*/releases)
    for arg; do [ "${prev:-}" != -d ] || echo "$arg" >>"$STATE.made"; prev=$arg; done
    echo "{\"id\": ${MADE_ID:-1}}" ;;
  GET:*/releases/1/assets\?per_page=100\&page=1)
    python3 -c 'import json, sys; print(json.dumps([dict(zip(("id", "name", "os", "state", "digest"), l.split())) for l in open(sys.argv[1]) if l.strip()]))' "$STATE" ;;
  GET:*/releases/1/assets\?per_page=100\&page=*)
    [ "${TAG_MOVES:-}" != listed ] || : >"$STATE.moved"
    echo '[]' ;;
  GET:https://uploads.github.com/*/releases/1/assets\?name=*)
    for arg; do case $arg in @*) file=${arg#@} ;; esac; done
    digest=$(python3 -c 'import hashlib, sys; print(hashlib.sha256(open(sys.argv[1], "rb").read()).hexdigest())' "$file")
    echo "$(($(wc -l <"$STATE") + RANDOM * 100)) ${url##*name=} $CI_OS uploaded sha256:$digest" >>"$STATE"
    [ "${TAG_MOVES:-}" != uploaded ] || : >"$STATE.moved" ;;
  *) echo "curl stub: unexpected $method $url" >&2; exit 22 ;;
esac
EOF
chmod +x "$work/bin/curl"
# Notes a caller that can read any secret.
: >"$STATE.leaks"
printf '#!/usr/bin/env bash\n[ -z "${ELY_UPDATE_KEY:-}${ELY_RELEASE_TOKEN:-}${GH_TOKEN:-}${GITHUB_TOKEN:-}" ] || echo "$*" >>"$STATE.leaks"\n' >"$work/bin/leak"
chmod +x "$work/bin/leak"
# Fake cargo: logs each call; $STEP_FAILS names the failing one.
export RAN_LOG=$work/cargo.log BUILT_AT=$work/built
cat >"$work/bin/cargo" <<'EOF'
#!/usr/bin/env bash
leak "cargo $1"
[ "$1" != metadata ] || { echo "{\"target_directory\": \"$BUILT_AT\"}"; exit 0; }
[ "$1" != --version ] || { echo "cargo 1.101.0 (${FORK_IS:-huacnlee/cargo 0.102.0-9})"; exit 0; }
echo "$* | engines=${ELY_REQUIRE_ENGINES:-} incremental=${CARGO_INCREMENTAL:-} workers=${ELY_LOK_WORKER:-},${ELY_PDF_WORKER:-}" >>"$RAN_LOG"
[ "$1" != "${STEP_FAILS:-}" ] || { echo "cargo $1 failed"; exit 101; }
EOF
chmod +x "$work/bin/cargo"
# A manifest; $MANIFEST_VERSION, _TAG and _PLATFORM override its parts.
cat >"$work/bin/fake-manifest" <<'EOF'
#!/usr/bin/env bash
platform=$CI_OS-x86_64
[ "$CI_OS" != macos ] || platform=macos-$(uname -m | sed s/arm64/aarch64/)
echo "{\"version\": \"${MANIFEST_VERSION:-$V}\", \"assets\": {\"${MANIFEST_PLATFORM:-$platform}\": {\"url\": \"https://github.com/ELY-Open-Source/ElyOffice/releases/download/${MANIFEST_TAG:-v$V}/x\", \"sha256\": \"0\"}}}" >"$1"
EOF
chmod +x "$work/bin/fake-manifest"
# The runner may have no session bus tool.
printf '#!/usr/bin/env bash\nexec "$@"\n' >"$work/bin/dbus-run-session"
chmod +x "$work/bin/dbus-run-session"

# A clone writing one package and the three source files.
clone() { # os
  local at=$work/$1 source='leak source.sh; d=$1; touch "$d/ElyOffice-V-c0ffee-source.tar.gz" "$d/ElyOffice-V-c0ffee-upstream-source.tar.gz" "$d/ElyOffice-V-c0ffee-libreoffice-external-source.tar"'
  mkdir -p "$at/scripts" "$at/packaging/macos" "$at/packaging/linux"
  cp "$root/scripts/ci.sh" "$root/scripts/upload.sh" "$root/scripts/pr-passed.sh" "$root/scripts/release-tests.sh" "$at/scripts/"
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
  write tests/scripts/vendor-tests.sh 'leak vendor-tests; echo vendor-tests >>"$RAN_LOG"'
  write tests/scripts/linux-glibc.sh '[ -z "${GLIBC_FAILS:-}" ]'
  write scripts/mac-ready.sh '[ -z "${MAC_NOT_READY:-}" ]'
  # lo-series.sh tests the series check.
  write scripts/share-check.sh :
  # $MOVE_CHECKOUT moves the checkout mid-release, as 0.1.21's did.
  write packaging/sign.sh '[ "${ELY_UPDATE_KEY:-}" = unused ] || exit 9; for f; do echo signed >"$f.sig"; done; [ -z "${MOVE_CHECKOUT:-}" ] || git -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -q --allow-empty -m moved'
  write packaging/macos/release.sh "leak release.sh; mkdir -p dist; touch dist/App-$1.pkg; fake-manifest dist/app-$1.json; packaging/source.sh dist"
  # The container's Cargo may differ from the host's.
  write packaging/linux/container.sh 'FORK_IS=${INSIDE_IS:-${FORK_IS:-}} exec "$@"'
  write packaging/linux/package.sh 'leak package.sh'
  write packaging/linux/bundle.sh 'mkdir -p dist; echo "${BYTES:-a}" >dist/ely-office-'"$1"'.deb; touch dist/ElyOffice-'"$1"'.AppImage; fake-manifest dist/ely-office-'"$1"'.json; fake-manifest dist/ely-doc-'"$1"'.json'
}
# macOS in one run; Linux builds, then uploads.
go() { # os
  rm -f "$STATE.moved"
  if [ "$1" = macos ]; then
    TAG_AT=${TAG_AT:-$(git -C "$work/$1" rev-parse HEAD)} V=$version \
      CI_OS=$1 PATH=$work/bin:$PATH ELY_SHARE=$work/share ELY_RELEASE_TOKEN=unused GH_TOKEN=unused GITHUB_TOKEN=unused \
      ELY_MICROSOFT_CLIENT_ID=unused ELY_UPDATE_KEY=unused \
      ELY_SIGN_IDENTITY=unused ELY_NOTARY_PROFILE=unused ELY_INSTALLER_IDENTITY=unused \
      "$work/$1/scripts/ci.sh" "$1" "v$version" >"$work/$1.out" 2>&1
    return
  fi
  build "$1" && fetch "$1" && publish "$1"
}
build() { # os
  env CARGO_BUILD_JOBS=8 CARGO_FORK_AUTO_UPDATE=0 V="$version" CI_OS="$1" PATH="$work/bin:$PATH" ELY_SHARE="$work/share" \
    ELY_MICROSOFT_CLIENT_ID=unused "$work/$1/scripts/ci.sh" "$1" "v$version" >"$work/$1.out" 2>&1
}
fetch() { # os; $TAMPER runs in the arrived folder
  rm -rf "$work/arrived"
  cp -r "$work/$1/dist" "$work/arrived"
  (cd "$work/arrived" && eval "${TAMPER:-:}")
}
publish() { # os; $AS names another platform to upload.sh
  local sha sums
  read -r sha sums < <(sed -n "s/^ci.sh: $1 built from \\([0-9a-f]*\\), SHA256SUMS \\([0-9a-f]*\\)$/\\1 \\2/p" "$work/$1.out")
  # $RESUM: whoever changed the list also names its new hash.
  [ -z "${RESUM:-}" ] || sums=$(sha256sum "$work/arrived/SHA256SUMS" | cut -d ' ' -f 1)
  TAG_AT=${TAG_AT:-$sha} V=$version CI_OS=$1 PATH=$work/bin:$PATH ELY_RELEASE_TOKEN=unused ELY_UPDATE_KEY=unused GH_TOKEN=unused GITHUB_TOKEN=unused \
    "$work/$1/scripts/upload.sh" "${AS:-$1}" "v$version" "$sha" "$work/arrived" "$sums" >>"$work/$1.out" 2>&1
}
run() { # os
  clone "$1"
  go "$1" || fail "$1: $(cat "$work/$1.out")"
}
uploads() { # name pattern, os
  awk -v n="$1" -v o="$2" '$2 ~ n && $3 == o' "$STATE" | wc -l
}

# sign.sh builds its program first, then gives it the seed.
mkdir -p "$BUILT_AT/debug"
printf '#!/usr/bin/env bash\n[ "$ELY_UPDATE_KEY" = seed ] && echo signed >"$1.sig"\n' >"$BUILT_AT/debug/sign-manifest"
chmod +x "$BUILT_AT/debug/sign-manifest"
ELY_UPDATE_KEY=seed PATH=$work/bin:$PATH "$root/packaging/sign.sh" "$work/m.json" || fail "sign.sh failed"
[ -s "$work/m.json.sig" ] || fail "sign.sh signed nothing"
[ ! -s "$STATE.leaks" ] || fail "building sign-manifest could read the seed: $(cat "$STATE.leaks")"
# A cloud build given a secret or setting builds nothing.
for name in ELY_RELEASE_TOKEN ELY_UPDATE_KEY GH_TOKEN GITHUB_TOKEN RUSTFLAGS RUSTUP_TOOLCHAIN CARGO_TARGET_DIR ELY_DIST; do
  clone linux
  : >"$RAN_LOG"
  ! env "$name=unused" V="$version" CI_OS=linux PATH="$work/bin:$PATH" ELY_SHARE="$work/share" ELY_MICROSOFT_CLIENT_ID=unused \
    "$work/linux/scripts/ci.sh" linux "v$version" >"$work/linux.out" 2>&1 || fail "linux built with $name set"
  grep -q "$name is not for a linux build" "$work/linux.out" || fail "linux stopped elsewhere: $(cat "$work/linux.out")"
  [ ! -s "$RAN_LOG" ] || fail "linux built with $name set: $(cat "$RAN_LOG")"
  rm -rf "${work:?}/linux"
done

# The gate: both workers, then every test with them named.
workers=$BUILT_AT/debug/ely-lok-worker,$BUILT_AT/debug/ely-pdf-worker
gate="build -p ely-lok --bins -p ely-pdf-worker | engines=1 incremental=0 workers=,
test --workspace | engines=1 incremental=0 workers=$workers
vendor-tests"
# A failed build or test uploads nothing.
for os in macos linux; do
  for step in build test; do
    clone "$os"
    : >"$RAN_LOG"
    ! STEP_FAILS=$step go "$os" || fail "$os released past a failing $step"
    grep -q "cargo $step failed" "$work/$os.out" || fail "$os did not run cargo $step: $(cat "$work/$os.out")"
    [ "$step" = test ] || ! grep -q "^test " "$RAN_LOG" || fail "$os tested past a failed build"
    [ ! -s "$STATE" ] || fail "$os uploaded past a failing $step: $(cat "$STATE")"
    rm -rf "${work:?}/$os"
  done
done
# A failed gate, or pr.yml not passed, builds nothing.
for os in macos linux; do
  for check in compatibility.py release-gate.py baseline.py; do
    clone "$os"
    : >"$RAN_LOG"
    ! GATE_FAILS=$check go "$os" || fail "$os released past a failing $check"
    [ ! -s "$RAN_LOG" ] || fail "$os built past a failing $check: $(cat "$RAN_LOG")"
    [ ! -s "$STATE" ] || fail "$os uploaded past a failing $check: $(cat "$STATE")"
    rm -rf "${work:?}/$os"
  done
done
clone macos
: >"$RAN_LOG"
! PR_PASSED=0 go macos || fail "macos released a commit pr.yml did not pass"
[ ! -s "$RAN_LOG" ] || fail "macos built a commit pr.yml did not pass: $(cat "$RAN_LOG")"
# Linux builds without a token to ask; its upload asks.
clone linux
! PR_PASSED=0 go linux || fail "linux uploaded a commit pr.yml did not pass"
grep -q "pr.yml has not passed on" "$work/linux.out" || fail "linux stopped elsewhere: $(cat "$work/linux.out")"
[ ! -s "$STATE" ] && [ ! -s "$STATE.made" ] || fail "uploaded a commit pr.yml did not pass: $(cat "$STATE")"
rm -rf "${work:?}/macos" "${work:?}/linux"
# Standard Cargo, on a host or inside, builds nothing.
while read -r os host inside where; do
  clone "$os"
  : >"$RAN_LOG"
  ! FORK_IS=${host#-} INSIDE_IS=${inside#-} go "$os" || fail "$os released with standard Cargo in $where"
  grep -q "${where//-/ } has cargo .*, not huacnlee/cargo" "$work/$os.out" || fail "$os did not name $where: $(cat "$work/$os.out")"
  [ ! -s "$RAN_LOG" ] || fail "$os built with standard Cargo in $where: $(cat "$RAN_LOG")"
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
: >"$RAN_LOG"
clone macos
! MAC_NOT_READY=1 go macos || fail "macOS released on a Mac not ready"
[ ! -s "$RAN_LOG" ] || fail "macOS built on a Mac not ready: $(cat "$RAN_LOG")"
[ ! -s "$STATE" ] || fail "macOS uploaded on a Mac not ready: $(cat "$STATE")"
rm -rf "${work:?}/macos"
: >"$RAN_LOG"
# macOS first: it builds the source and uploads none.
run macos
[ "$(cat "$RAN_LOG")" = "$gate" ] || fail "macOS gate ran: $(cat "$RAN_LOG")"
[ "$(uploads 'source' macos)" -eq 0 ] || fail "macOS uploaded source: $(cat "$STATE")"
[ "$(uploads 'App-macos.pkg' macos)" -eq 1 ] || fail "macOS skipped its pkg"
[ "$(uploads 'app-macos.json.sig' macos)" -eq 1 ] || fail "macOS left its manifest unsigned: $(cat "$STATE")"
# Made once, as a draft.
[ "$(wc -l <"$STATE.made")" -eq 1 ] || fail "releases made: $(cat "$STATE.made")"
python3 -c 'import json, sys; assert json.load(open(sys.argv[1]))["draft"] is True' "$STATE.made" ||
  fail "a public release from one platform: $(cat "$STATE.made")"
python3 -c 'import json, sys; assert json.load(open(sys.argv[1]))["target_commitish"] == sys.argv[2]' "$STATE.made" "$(git -C "$work/macos" rev-parse HEAD)" ||
  fail "the release names no commit: $(cat "$STATE.made")"
: >"$RAN_LOG"
run linux
[ "$(cat "$RAN_LOG")" = "$gate" ] || fail "Linux gate ran: $(cat "$RAN_LOG")"
[ "$(uploads '-source.tar' linux)" -eq 3 ] || fail "Linux did not upload the source: $(cat "$STATE")"
[ "$(uploads 'ely-doc-linux.json.sig' linux)" -eq 1 ] || fail "Linux left a manifest unsigned: $(cat "$STATE")"
[ "$(uploads 'ely-office-linux.deb' linux)" -eq 1 ] || fail "Linux uploaded no suite package: $(cat "$STATE")"
[ "$(uploads 'ElyOffice-linux.AppImage' linux)" -eq 1 ] || fail "Linux uploaded no AppImage: $(cat "$STATE")"
[ "$(uploads 'ely-office-linux.json.sig' linux)" -eq 1 ] || fail "Linux left its manifest unsigned: $(cat "$STATE")"
# Rerunning the same bytes uploads nothing, changes nothing.
before=$(cat "$STATE")
rm -rf "$work/linux"
run linux
grep -q "ElyOffice-V-c0ffee-source.tar.gz is already in v$version" "$work/linux.out" || fail "rerun: $(cat "$work/linux.out")"
! grep -q "uploading" "$work/linux.out" || fail "the rerun uploaded: $(cat "$work/linux.out")"
[ "$(cat "$STATE")" = "$before" ] || fail "the rerun changed the release: $(cat "$STATE")"
# Each refusal leaves the release untouched.
refused() { # why, then VAR=value for this run
  rm -rf "$work/linux"
  clone linux
  if [ -n "${2:-}" ]; then export "${2?}"; fi
  ! go linux || fail "linux released $1"
  if [ -n "${2:-}" ]; then unset "${2%%=*}"; fi
  [ "$(cat "$STATE")" = "$before" ] || fail "linux wrote the release $1: $(cat "$STATE")"
}
# Two drafts of one tag: neither is guessed at.
cp "$STATE.made" "$STATE.one" && cat "$STATE.one" >>"$STATE.made"
refused "with two releases of its tag"
grep -q "v$version has 1:draft 2:draft, not one draft" "$work/linux.out" || fail "two releases: $(cat "$work/linux.out")"
mv "$STATE.one" "$STATE.made"
# An unread list is no empty list: no second draft.
made=$(cat "$STATE.made")
for page in 1 2; do
  refused "with page $page of the releases unread" LIST_FAILS=$page
  grep -q "the releases cannot be read" "$work/linux.out" || fail "page $page unread: $(cat "$work/linux.out")"
  [ "$(cat "$STATE.made")" = "$made" ] || fail "a second release after page $page failed: $(cat "$STATE.made")"
done
refused "with no list for an answer" LIST_SAYS={}
grep -q "the releases cannot be read" "$work/linux.out" || fail "no list: $(cat "$work/linux.out")"
[ "$(cat "$STATE.made")" = "$made" ] || fail "a second release after no list: $(cat "$STATE.made")"
# Another tag's release first; the draft on page 2.
rm -rf "$work/linux"
clone linux
LIST_SAYS='[{"id": 9, "tag_name": "v0.0.1", "draft": false}]' go linux || fail "the draft on page 2: $(cat "$work/linux.out")"
[ "$(cat "$STATE.made")" = "$made" ] && [ "$(cat "$STATE")" = "$before" ] || fail "page 2's draft was not used: $(cat "$STATE.made")"
# Changed bytes or a half upload stop before any upload.
full=$(cat "$STATE")
grep -v ' ely-doc-linux.json ' "$STATE" >"$STATE.new" && mv "$STATE.new" "$STATE"
before=$(cat "$STATE")
# A public release takes nothing, though a file is missing.
refused "into a public release" PUBLIC=1
grep -q "v$version has 1:public, not one draft" "$work/linux.out" || fail "public release: $(cat "$work/linux.out")"
[ "$(cat "$STATE.made")" = "$made" ] || fail "a second release beside the public one: $(cat "$STATE.made")"
refused "into a draft published meanwhile" PUBLISHED=1
grep -q "is no longer the draft of v$version" "$work/linux.out" || fail "published meanwhile: $(cat "$work/linux.out")"
refused "other bytes under a published name" BYTES=b
grep -q "ely-office-linux.deb is in v$version as uploaded sha256:" "$work/linux.out" || fail "other bytes: $(cat "$work/linux.out")"
awk '$2 == "ely-office-linux.deb" { $4 = "starter" } 1' "$STATE" >"$STATE.new" && mv "$STATE.new" "$STATE"
before=$(cat "$STATE")
refused "over a half upload"
grep -q "ely-office-linux.deb is in v$version as starter" "$work/linux.out" || fail "half upload: $(cat "$work/linux.out")"
# A tag moved after the listing: no upload, no success.
moved() { [ -e "$STATE.moved" ] || fail "the tag never moved $1: $(cat "$work/linux.out")"; }
printf '%s\n' "$full" | grep -v ' ely-doc-linux.json ' >"$STATE"
before=$(cat "$STATE")
refused "with the tag moved after the listing" TAG_MOVES=listed
moved "after the listing"
grep -q "is at moved" "$work/linux.out" || fail "tag moved after the listing: $(cat "$work/linux.out")"
printf '%s\n' "$full" >"$STATE"
before=$full
refused "with the tag moved and nothing to upload" TAG_MOVES=listed
moved "with nothing to upload"
! grep -q "uploaded to" "$work/linux.out" || fail "success after the tag moved: $(cat "$work/linux.out")"
# A tag moved after one upload stops the next.
printf '%s\n' "$full" | grep -v ' ely-doc-linux.json' >"$STATE"
before=$(cat "$STATE")
rm -rf "$work/linux"
clone linux
! TAG_MOVES=uploaded go linux || fail "linux released with the tag moved after an upload"
moved "after an upload"
[ "$(($(wc -l <"$STATE") - $(printf '%s\n' "$before" | wc -l)))" -eq 1 ] || fail "uploads went on after the tag moved: $(cat "$STATE")"
# Moved tag, moved checkout or stale manifest make nothing.
: >"$STATE" && : >"$STATE.made"
before=
made_none() { [ ! -s "$STATE.made" ] || fail "a release made $1: $(cat "$STATE.made")"; }
refused "with its tag elsewhere" TAG_AT=0000000000000000000000000000000000000000
grep -q "nothing more is written" "$work/linux.out" || fail "tag elsewhere: $(cat "$work/linux.out")"
made_none "with the tag elsewhere"
# The list names another draft than the one just made.
refused "into another draft than it made" MADE_ID=7
grep -q "made draft 7 of v$version, the list has 1" "$work/linux.out" || fail "another draft: $(cat "$work/linux.out")"
: >"$STATE.made"
# What arrives must be what the build's log names.
refused "with a changed package" 'TAMPER=echo b >ely-office-linux.deb'
grep -q "ely-office-linux.deb: FAILED" "$work/linux.out" || fail "changed package: $(cat "$work/linux.out")"
made_none "with a changed package"
refused "with a missing package" 'TAMPER=rm ely-office-linux.deb'
made_none "with a missing package"
refused "with new sums over a changed package" 'TAMPER=echo b >ely-office-linux.deb; sha256sum ely* Ely* >SHA256SUMS'
grep -q "SHA256SUMS has sha256" "$work/linux.out" || fail "changed sums: $(cat "$work/linux.out")"
made_none "with new sums over a changed package"
export RESUM=1
refused "with a file outside its folder" 'TAMPER=sed -i.bak "2s|  .*|  ../outside|" SHA256SUMS'
grep -q "names '../outside', not a plain file" "$work/linux.out" || fail "file outside: $(cat "$work/linux.out")"
made_none "with a file outside its folder"
# Another build's packages, with that build's own hash.
refused "built from another commit" 'TAMPER=sed -i.bak "1s/ [0-9a-f]*$/ 0123abc/" SHA256SUMS'
grep -q "holds linux from 0123abc, not linux from" "$work/linux.out" || fail "other commit: $(cat "$work/linux.out")"
made_none "from another commit"
refused "built for another platform" 'TAMPER=sed -i.bak "1s/linux/windows/" SHA256SUMS'
grep -q "holds windows from" "$work/linux.out" || fail "other platform: $(cat "$work/linux.out")"
made_none "for another platform"
unset RESUM
refused "with another platform's manifest" MANIFEST_PLATFORM=windows-x86_64
grep -q "is for windows-x86_64, not linux-x86_64" "$work/linux.out" || fail "manifest platform: $(cat "$work/linux.out")"
made_none "with another platform's manifest"
refused "from a checkout moved mid-release" MOVE_CHECKOUT=1
grep -q "nothing more is written" "$work/linux.out" || fail "checkout moved: $(cat "$work/linux.out")"
made_none "from a moved checkout"
refused "with a stale manifest version" MANIFEST_VERSION=0.0.1
grep -q "says 0.0.1 at \[\]" "$work/linux.out" || fail "stale version: $(cat "$work/linux.out")"
made_none "with a stale manifest version"
refused "with manifest URLs under another tag" MANIFEST_TAG=v0.0.1
grep -q "download/v0.0.1/x" "$work/linux.out" || fail "stale URL tag: $(cat "$work/linux.out")"
made_none "with manifest URLs under another tag"
# arm64 Linux builds as linux; its manifests tell them apart.
refused "x86_64's packages as arm64's" AS=linux-arm64
grep -q "is for linux-x86_64, not linux-aarch64" "$work/linux.out" || fail "x86_64 as arm64: $(cat "$work/linux.out")"
made_none "from x86_64's packages as arm64's"
refused "arm64's packages as x86_64's" MANIFEST_PLATFORM=linux-aarch64
grep -q "is for linux-aarch64, not linux-x86_64" "$work/linux.out" || fail "arm64 as x86_64: $(cat "$work/linux.out")"
made_none "from arm64's packages as x86_64's"
rm -rf "$work/linux"
clone linux
AS=linux-arm64 MANIFEST_PLATFORM=linux-aarch64 go linux || fail "arm64 Linux: $(cat "$work/linux.out")"
[ "$(uploads 'ElyOffice-linux.AppImage' linux)" -eq 1 ] && [ "$(uploads 'ely-office-linux.json.sig' linux)" -eq 1 ] ||
  fail "arm64 Linux uploaded: $(cat "$STATE")"
[ "$(uploads '-source.tar' linux)" -eq 0 ] || fail "arm64 Linux uploaded source: $(cat "$STATE")"
[ ! -s "$STATE.leaks" ] || fail "these could read the seed or the token: $(sort -u "$STATE.leaks")"
echo "ci-upload: strict gate first; no build or test reads the seed or the token; Linux uploads only the bytes its log names, built for it from this commit; x86_64 Linux alone uploads source; a published file is never replaced; each write checks the tag and the checkout"
