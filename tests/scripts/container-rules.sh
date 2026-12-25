#!/usr/bin/env bash
# container.sh: Docker on other systems, in place on AlmaLinux 8.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
fail() {
  echo "FAIL: $*" >&2
  exit 1
}
[ "$(uname -s)" = Linux ] || {
  echo "SKIP: not Linux"
  exit 0
}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
at=$work/repo
mkdir -p "$at/packaging/linux" "$work/bin"
cp "$root/packaging/linux/container.sh" "$at/packaging/linux/"
printf '#!/usr/bin/env bash\necho "docker $*" >>"%s/docker.log"\n' "$work" >"$work/bin/docker"
chmod +x "$work/bin/docker"
: >"$work/docker.log"
export PATH=$work/bin:$PATH STRAY=1 ELY_LO_DIR=/elsewhere CARGO_BUILD_JOBS=3 ELY_MICROSOFT_CLIENT_ID=id
# A real AlmaLinux 8 tests Docker by private mount only.
if [ "$(. /etc/os-release && echo "$ID ${VERSION_ID%%.*}")" != "almalinux 8" ]; then
  "$at/packaging/linux/container.sh" env >"$work/out"
  grep -q "^docker run .* -e CARGO_BUILD_JOBS .*env$" "$work/docker.log" || fail "no Docker run: $(cat "$work/docker.log")"
  [ ! -s "$work/out" ] || fail "ran beside Docker: $(cat "$work/out")"
fi
# A private mount makes this system AlmaLinux 8.
unshare --user --map-root-user --mount true 2>/dev/null || {
  echo "SKIP: no user namespace to change the system's name in"
  exit 0
}
as_release() { # id, version, then the command
  printf 'ID="%s"\nVERSION_ID="%s"\n' "$1" "$2" >"$work/os-release"
  : >"$work/docker.log"
  # shellcheck disable=SC2016 # Expanded inside the namespace.
  unshare --user --map-root-user --mount bash -c 'mount --bind "$1" "$(readlink -f /etc/os-release)" && shift && exec "$@"' "$0" "$work/os-release" "${@:3}"
}
as_release almalinux 8.10 "$at/packaging/linux/container.sh" env >"$work/out"
[ ! -s "$work/docker.log" ] || fail "Docker inside AlmaLinux 8: $(cat "$work/docker.log")"
for line in "HOME=$at/target/alma8-home" "CARGO_HOME=$at/target/alma8-cargo" "PKG_CONFIG_PATH=$at/engines/openssl/lib/pkgconfig" \
  CARGO_BUILD_JOBS=3 ELY_MICROSOFT_CLIENT_ID=id; do
  grep -qxF "$line" "$work/out" || fail "in place without $line: $(cat "$work/out")"
done
! grep -E '^(STRAY|ELY_LO_DIR)=' "$work/out" || fail "the caller's settings came in"
[ "$(as_release almalinux 8.10 "$at/packaging/linux/container.sh" pwd)" = "$at" ] || fail "in place elsewhere than the checkout"
! as_release almalinux 8.10 "$at/packaging/linux/container.sh" false || fail "a failing command passed"
# Newer systems link a newer glibc: Docker.
for release in "almalinux 9.4" "debian 12"; do
  # shellcheck disable=SC2086 # Two words on purpose.
  as_release $release "$at/packaging/linux/container.sh" env >"$work/out"
  [ -s "$work/docker.log" ] && [ ! -s "$work/out" ] || fail "$release ran in place"
done
# doctor.sh wants Docker only where container.sh does.
wants() { grep -cE '^((MISSING|BROKEN) +)?docker' <<<"$1" || true; }
[ "$(wants "$(as_release almalinux 8.10 bash "$root/scripts/doctor.sh" || true)")" = 0 ] || fail "doctor.sh wants Docker on AlmaLinux 8"
[ "$(wants "$(as_release debian 12 bash "$root/scripts/doctor.sh" || true)")" = 1 ] || fail "doctor.sh wants no Docker on Debian"
echo "container-rules: Docker elsewhere, in place on AlmaLinux 8 with only its own settings; a failure is passed on; doctor.sh agrees"
