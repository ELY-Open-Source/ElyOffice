#!/usr/bin/env bash
# ci.sh uses shared engines only through links to them.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
fail() {
  echo "FAIL: $*" >&2
  exit 1
}
# The caller's settings must not reach these builds.
for name in $(compgen -e | grep -E '^(ELY_|CARGO_|RUSTFLAGS$|RUSTUP_TOOLCHAIN$|GH_TOKEN$|GITHUB_TOKEN$)'); do unset "$name"; done
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
share=$work/share
mkdir -p "$share/engines" "$share/reference" "$share/engines"$'\n' "$share/reference"$'\n' "$work/elsewhere"
# Intel Macs check for the pinned OpenSSL.
mkdir -p "$share/engines/openssl/lib/pkgconfig"
: >"$share/engines/openssl/lib/pkgconfig/libcrypto.pc"
version=$(awk -F'"' '/^version = / { print $2; exit }' "$root/Cargo.toml")
# pr.yml passed; ci-upload.sh tests the gates.
mkdir -p "$work/bin"
# pr.yml passed on whichever commit is asked about.
cat >"$work/bin/curl" <<'STUB'
#!/usr/bin/env python3
import json, sys
from urllib.parse import parse_qs, urlsplit
sha = parse_qs(urlsplit(sys.argv[-1]).query).get("head_sha", [""])[0]
checks = ["checks", "verify (ubuntu-24.04)", "verify (windows-2025)", "verify (macos-15)"]
print(json.dumps({
    "total_count": 1 if sha else len(checks),
    "workflow_runs": [{"id": 7, "event": "push", "status": "completed", "conclusion": "success", "head_branch": "main", "head_sha": sha, "display_title": ""}],
    "jobs": [{"name": name, "run_attempt": 1, "conclusion": "success"} for name in checks],
}))
STUB
chmod +x "$work/bin/curl"
# The release check wants huacnlee/cargo; ci-upload.sh tests it.
printf '#!/usr/bin/env bash\necho "cargo 1.101.0 (huacnlee/cargo 0.102.0-9)"\n' >"$work/bin/cargo"
chmod +x "$work/bin/cargo"
# The host's glibc, or AlmaLinux 8's inside the container.
printf '#!/usr/bin/env bash\n[ -n "${INSIDE:-}" ] && echo "glibc 2.28" || echo "glibc 2.42"\n' >"$work/bin/getconf"
chmod +x "$work/bin/getconf"
# A clone ($os or macos); packaging stops before uploads.
attempt() { # name, setup; sets status, writes the output
  local clone=$work/$1
  mkdir -p "$clone/scripts" "$clone/packaging/macos" "$clone/packaging/linux"
  cp "$root/scripts/ci.sh" "$root/scripts/pr-passed.sh" "$clone/scripts/"
  mkdir -p "$clone/tests/perf"
  : | tee "$clone/scripts/compatibility.py" "$clone/scripts/release-gate.py" >"$clone/tests/perf/baseline.py"
  git -C "$clone" init -q
  git -C "$clone" -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -q --allow-empty -m t
  printf '#!/usr/bin/env bash\necho "packaging reached"\nexit 1\n' | tee "$clone/packaging/macos/release.sh" >"$clone/packaging/linux/package.sh"
  printf '#!/usr/bin/env bash\nINSIDE=1 "$@"\n' >"$clone/packaging/linux/container.sh"
  chmod +x "$clone/packaging/macos/release.sh" "$clone/packaging/linux/package.sh" "$clone/packaging/linux/container.sh"
  cp "$root/Cargo.toml" "$root/rust-toolchain.toml" "$clone/"
  cp "$root/packaging/apps.tsv" "$clone/packaging/"
  mkdir -p "$clone/tests/scripts"
  printf '#!/usr/bin/env bash\n' | tee "$clone/tests/scripts/engine-arch.sh" >"$clone/scripts/mac-ready.sh"
  printf '#!/usr/bin/env bash\necho "release tests ran"\n' >"$clone/scripts/release-tests.sh"
  chmod +x "$clone/tests/scripts/engine-arch.sh" "$clone/scripts/release-tests.sh" "$clone/scripts/mac-ready.sh"
  # share-check-rules.sh tests the check itself; here only its call.
  printf '#!/usr/bin/env bash\necho "series check $*"\n[ ! -e "%s/series-lags" ]\n' "$work" >"$clone/scripts/share-check.sh"
  chmod +x "$clone/scripts/share-check.sh"
  (cd "$clone" && eval "$2")
  status=0
  # Only macOS is given the secrets and signing names.
  local given=(ELY_SHARE="$share" ELY_MICROSOFT_CLIENT_ID=unused)
  [ "${os:-macos}" != macos ] ||
    given+=(ELY_RELEASE_TOKEN=unused ELY_UPDATE_KEY=unused ELY_SIGN_IDENTITY=unused ELY_NOTARY_PROFILE=unused ELY_INSTALLER_IDENTITY=unused)
  env "${given[@]}" PATH="$work/bin:$PATH" \
    "$clone/scripts/ci.sh" "${os:-macos}" "v$version" >"$work/$1.out" 2>&1 ||
    status=$?
}
# The target as stored plus a newline and x.
target() { readlink "$1" && printf x; }
passes() { # name, setup; reaches the release step
  attempt "$1" "$2"
  grep -q 'packaging reached' "$work/$1.out" || fail "$1 was refused: $(cat "$work/$1.out")"
  grep -qx 'series check engines/lo-src' "$work/$1.out" || fail "$1 never checked the patch series"
  for part in engines reference; do
    [ "$(target "$work/$1/$part")" = "$share/$part"$'\n'x ] || fail "$1 has no $part link to $share/$part"
  done
}
refused() { # name, setup; stopped before the release step
  attempt "$1" "$2"
  [ "$status" -ne 0 ] || fail "$1 exited 0"
  grep -q 'is not a link to' "$work/$1.out" || fail "$1 was let through: $(cat "$work/$1.out")"
  ! grep -q 'packaging reached' "$work/$1.out" || fail "$1 reached the release step"
}
passes absent ':'
passes linked 'ln -s "$share/engines" engines && ln -s "$share/reference" reference'
for part in engines reference; do
  refused "built-$part" "mkdir $part"
  refused "elsewhere-$part" "ln -s \"\$work/elsewhere\" $part"
  refused "newline-$part" "ln -s \"\$share/$part\"\$'\\n' $part"
  refused "dangling-$part" "ln -s \"\$work/gone\" $part"
done
# An engine lagging the series stops the release.
: >"$work/series-lags"
attempt lagging ':'
[ "$status" -ne 0 ] || fail "a lagging engine exited 0"
! grep -q 'packaging reached' "$work/lagging.out" || fail "a lagging engine reached the release step"
grep -q 'series check engines/lo-src' "$work/lagging.out" || fail "the lagging engine was not stopped by the series check"
rm "$work/series-lags"
# Packaging must take the kernel the check read.
for name in ELY_LO_APP ELY_LO_DIR; do
  (
    export "$name=$work/elsewhere"
    attempt "other-$name" ':'
    [ "$status" -ne 0 ] || fail "$name exited 0"
    ! grep -q 'packaging reached' "$work/other-$name.out" || fail "$name reached the release step"
    grep -q "unset $name" "$work/other-$name.out" || fail "$name was not named: $(cat "$work/other-$name.out")"
  )
done
# Linux: OpenSSL built against the container's glibc only.
for row in "2.28 passes" "2.42 refused" "none refused"; do
  set -- $row
  rm -f "$share/engines/openssl/glibc"
  [ "$1" = none ] || echo "glibc $1" >"$share/engines/openssl/glibc"
  os=linux attempt "linux-$1" ':'
  case $2 in
    passes) grep -q 'release tests ran' "$work/linux-$1.out" && grep -q 'packaging reached' "$work/linux-$1.out" || fail "glibc $1 was refused: $(cat "$work/linux-$1.out")" ;;
    refused)
      [ "$status" -ne 0 ] || fail "glibc $1 exited 0"
      grep -q 'the container glibc 2.28; run packaging/linux/container.sh scripts/build-openssl.sh' "$work/linux-$1.out" || fail "glibc $1 was let through: $(cat "$work/linux-$1.out")"
      ! grep -q 'release tests ran' "$work/linux-$1.out" || fail "glibc $1 ran the release tests"
      ;;
  esac
done
# A missing Linux OpenSSL names the container rebuild.
mv "$share/engines/openssl/lib/pkgconfig/libcrypto.pc" "$work/libcrypto.pc"
os=linux attempt linux-missing ':'
mv "$work/libcrypto.pc" "$share/engines/openssl/lib/pkgconfig/"
[ "$status" -ne 0 ] || fail "a missing OpenSSL exited 0"
grep -q 'no pinned OpenSSL in engines/openssl; run packaging/linux/container.sh scripts/build-openssl.sh' "$work/linux-missing.out" || fail "a missing OpenSSL was let through: $(cat "$work/linux-missing.out")"
! grep -q 'release tests ran' "$work/linux-missing.out" || fail "a missing OpenSSL ran the release tests"
echo "ci-share: links pass; own builds, other and newline targets refused; a lagging series or a kernel named elsewhere stops it; Linux's OpenSSL must match the container's glibc"
