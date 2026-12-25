#!/usr/bin/env bash
# Usage: container.sh <command...>; runs it in AlmaLinux 8.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
[ $# -gt 0 ] || {
  echo "container.sh: give a command, such as scripts/build-libreoffice.sh" >&2
  exit 1
}
# Own Cargo home: its builds link glibc 2.28.
mkdir -p "$root/target/alma8-cargo" "$root/target/alma8-home"
own=(HOME="$root/target/alma8-home" CARGO_HOME="$root/target/alma8-cargo" PKG_CONFIG_PATH="$root/engines/openssl/lib/pkgconfig")
# Cloud machines without Docker already run inside AlmaLinux 8.
if [ "$(. /etc/os-release && echo "$ID ${VERSION_ID%%.*}")" = "almalinux 8" ]; then
  for name in RUSTUP_HOME CARGO_FORK_AUTO_UPDATE CARGO_BUILD_JOBS ELY_MICROSOFT_CLIENT_ID; do
    [ -z "${!name+set}" ] || own+=("$name=${!name}")
  done
  cd "$root"
  exec env -i PATH="$PATH" LANG=C.UTF-8 "${own[@]}" "$@"
fi
image=ely-office-linux-build
docker build -q -t "$image" "$root/packaging/linux" >/dev/null
# Engines shared from another clone resolve inside too.
share=()
[ -z "${ELY_SHARE:-}" ] || share=(-v "$ELY_SHARE:$ELY_SHARE")
# Init passes the stop signal on to the build.
docker run --rm --init --user "$(id -u):$(id -g)" -v "$root:$root" ${share[@]+"${share[@]}"} -w "$root" \
  -e "${own[0]}" -e "${own[1]}" -e "${own[2]}" \
  -e CARGO_BUILD_JOBS -e ELY_MICROSOFT_CLIENT_ID \
  "$image" "$@"
