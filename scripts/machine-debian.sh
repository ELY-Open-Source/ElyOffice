#!/usr/bin/env bash
# Debian or Ubuntu, x86_64 or arm64, readied to release.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
case $(uname -s)-$(uname -m) in
  Linux-x86_64) arch=x86_64 node_arch=x64 node_sum=d97f6cf3dcda8aac8401ffc168b0e6b6debb387a10816752e40e4bc88de33fa2 ;;
  Linux-aarch64) arch=aarch64 node_arch=arm64 node_sum=2c80687029b236cb3db838be270e061391b6cee0bf32ac9aa303a3f15c405152 ;;
  *) arch='' ;;
esac
if [ -z "$arch" ] || ! command -v apt-get >/dev/null || ! sudo -n true; then
  echo "machine-debian.sh: only for x86_64 or arm64 Debian or Ubuntu with passwordless sudo" >&2
  exit 1
fi
# A shell's Git settings would answer for ElyTree's tests.
for name in $(compgen -e | grep '^GIT_' || true); do unset "$name"; done
export LANG=C.UTF-8 CARGO_FORK_AUTO_UPDATE=0 CARGO_HOME=${CARGO_HOME:-$HOME/.cargo}
# One job per 4 GB; links take 3.
memory=$(awk '$1 == "MemTotal:" { print int($2 / 4000000) }' /proc/meminfo)
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-$((memory > 0 ? memory : 1))}
inside=packaging/linux/container.sh
# One per machine: two would share, then stop, one dockerd.
exec 9>/tmp/ely-machine-debian.lock
flock -n 9 || { echo "machine-debian.sh: another run holds /tmp/ely-machine-debian.lock" >&2; exit 1; }
mkdir -p target
times=$root/target/machine-debian.tsv
pidfile=$root/target/dockerd.pid
step='' started='' daemon=''
now() { date -u +%FT%TZ; }
record() { [ -z "$step" ] || printf '%s\t%s\t%s\t%s\n' "$step" "$started" "$(now)" "$1" | tee -a "$times"; }
at() {
  record 0
  step=$1 started=$(now)
  echo "== $step $started"
}
finish() {
  local code=$?
  record "$code"
  [ -z "$daemon" ] || [ ! -s "$pidfile" ] || sudo kill "$(cat "$pidfile")"
}
trap finish EXIT

at packages
sudo apt-get update -q
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -q \
  build-essential pkg-config git curl xz-utils procps python3 docker.io libdbus-1-dev libfontconfig-dev libxcb1-dev libxkbcommon-x11-dev \
  perl dbus-daemon libglib2.0-bin desktop-file-utils xdg-user-dirs xvfb mesa-vulkan-drivers fonts-noto-cjk \
  libgstreamer-plugins-base1.0-0 gstreamer1.0-plugins-base gstreamer1.0-plugins-good gstreamer1.0-libav
least=$(awk '$1 == "least" && $2 == "node" { print "v" $3 }' scripts/doctor.sh)
recent() { command -v npm >/dev/null && printf '%s\n' "$least" "$(node --version)" | sort -VC; }
if ! recent; then
  node=node-v22.24.0-linux-$node_arch
  curl -fsSL --retry 3 -o target/node.tar.xz "https://nodejs.org/dist/v22.24.0/$node.tar.xz"
  echo "$node_sum  target/node.tar.xz" | sha256sum -c -
  sudo tar -xJf target/node.tar.xz -C /usr/local --strip-components=1 --no-same-owner "$node"/{bin,include,lib,share}
  hash -r
  recent || {
    echo "machine-debian.sh: want node $least; PATH finds $(command -v node) $(node --version), npm $(command -v npm)" >&2
    exit 1
  }
fi
command -v pnpm >/dev/null || sudo npm install -g pnpm@12.30.1
xdg-user-dirs-update

at rust
export PATH=$CARGO_HOME/bin:$PATH
other=$(command -v rustup || true)
if [ -n "$other" ] && [ "$other" != "$CARGO_HOME/bin/rustup" ]; then
  echo "machine-debian.sh: $other is not in $CARGO_HOME/bin; set CARGO_HOME to its folder's parent, or remove it" >&2
  exit 1
fi
dockerfile=packaging/linux/Dockerfile
. scripts/cargo-fork.sh
# The fork replaces this cargo, never a system one.
if ! rustup_whole "$CARGO_HOME/bin" ''; then
  sum=$(sed -nE "s/^ *$arch\) sum=([0-9a-f]{64}) .*/\1/p" "$dockerfile")
  url=$(grep -oE 'https://static\.rust-lang\.org/rustup/archive/[0-9.]+' "$dockerfile")
  curl -fsSL --retry 3 -o target/rustup-init "$url/$arch-unknown-linux-gnu/rustup-init"
  echo "$sum  target/rustup-init" | sha256sum -c -
  chmod +x target/rustup-init
  target/rustup-init -y --profile minimal --default-toolchain none
fi
channel=$(awk -F'"' '$1 ~ /^channel/ { print $2 }' rust-toolchain.toml)
rustup toolchain install "$channel" --profile minimal -c rustfmt,clippy --no-self-update
if ! fork_fits "$(cargo --version)"; then
  rustup toolchain install 1.100.0 --profile minimal --no-self-update
  # rustup run: cargo may already be the fork.
  rustup run 1.100.0 cargo install --force --locked --features all-static --root "$root/target/fork" \
    --git https://github.com/huacnlee/cargo --rev "$fork_rev" cargo
  # Renamed in, so a cut leaves one or other.
  cp "$root/target/fork/bin/cargo" "$CARGO_HOME/bin/cargo.new"
  mv -f "$CARGO_HOME/bin/cargo.new" "$CARGO_HOME/bin/cargo"
fi
fork_fits "$(cargo --version)" || { echo "machine-debian.sh: $(cargo --version) is not huacnlee/cargo $fork_rev" >&2; exit 1; }

at docker
if ! docker info >/dev/null 2>&1; then
  if pgrep -x dockerd >/dev/null; then
    echo "machine-debian.sh: dockerd runs but $(id -un) cannot reach it; join the docker group, sign in again" >&2
    exit 1
  fi
  # The root disk's overlay cannot hold Docker's own.
  data=/var/lib/docker
  [ ! -d /scratch ] || data=/scratch/docker
  sudo rm -f "$pidfile"
  sudo dockerd --pidfile "$pidfile" --data-root "$data" -G "$(id -gn)" >target/dockerd.log 2>&1 9>&- &
  daemon=1
  for _ in $(seq 60); do
    docker info >/dev/null 2>&1 && break
    sleep 1
  done
  docker info >/dev/null || { tail -20 target/dockerd.log >&2; exit 1; }
fi
scripts/doctor.sh
[[ $("$inside" cargo --version) == *huacnlee/cargo* ]]

at references
scripts/fetch-references.sh
for name in build-openssl build-mupdf build-git fetch-git-lfs fetch-tessdata build-libreoffice; do
  at "$name"
  "$inside" "scripts/$name.sh"
done
at share-check
scripts/share-check.sh engines/lo-src

at workspace
export PKG_CONFIG_PATH=$root/engines/openssl/lib/pkgconfig
cargo build --workspace
at tests
XDG_RUNTIME_DIR=$(mktemp -d)
export XDG_RUNTIME_DIR
xvfb-run -a scripts/release-tests.sh

at packages-built
for slug in $(awk -F'\t' '$4 == 1 { print $1 }' packaging/apps.tsv); do "$inside" packaging/linux/package.sh "$slug"; done
"$inside" packaging/linux/bundle.sh
"$inside" tests/scripts/linux-glibc.sh
