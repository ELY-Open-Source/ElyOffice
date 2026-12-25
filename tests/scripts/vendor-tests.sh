#!/usr/bin/env bash
# vendor's crates run their own tests, each on its platform.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root/vendor"
# The apps' versions; only dev-dependencies resolve afresh.
cp "$root/Cargo.lock" Cargo.lock
case $(uname -s) in
  Linux) host=linux ;;
  Darwin) host=macos ;;
  MINGW* | MSYS* | CYGWIN*) host=windows ;;
  *) echo "FAIL: vendor-tests has no list for $(uname -s)"; exit 1 ;;
esac
# Absent: arboard (a desktop clipboard).
ran=()
mkdir -p target
# platform, crate, then what its tests need.
while read -r on crate args; do
  case $on in "" | "#"*) continue ;; esac
  [ "$on" = any ] || [ "$on" = "$host" ] || continue
  # fdpass_systemd asks systemd itself; sandboxes run none.
  if [ "$crate" = zbus ] && [ ! -d /run/systemd/system ]; then
    echo "SKIP: zbus fdpass_systemd, no systemd runs here"
    args="$args -- --skip fdpass_systemd"
  fi
  log=target/vendor-tests-$crate.log
  # shellcheck disable=SC2086
  cargo test --quiet -p "$crate" $args </dev/null 2>&1 | tee "$log" || { echo "FAIL: vendor/$crate's tests"; exit 1; }
  ran+=("$crate")
done <<'PLAN'
any accesskit_atspi_common
any mail-parser --all-features
any pulldown-cmark
any xim-ctext
# zbus's e2e test needs zbus_xml, from zbus's own repository.
linux zbus --lib --test basic --test builder_message_stream --test connection_closed --test issues
PLAN
echo "vendor-tests: ${ran[*]} pass on $host"
