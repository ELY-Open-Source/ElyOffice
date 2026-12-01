#!/usr/bin/env bash
# vendor's gpui is crates.io's release plus patches/gpui.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
mode=${1:-check}
case $mode in
  check | write) ;;
  *) echo "usage: vendor-gpui.sh [check|write]" >&2; exit 2 ;;
esac
version=0.3.15
# Each crate with the hash crates.io's index gives it.
crates="gpui-pre 933811cd383807da1024c6804f7edc070075d2459c36b2f6981e159f11407086
gpui-pre-linux e91cb845a791ee8ce6b8b150eb2214eda5ccbf23b84367cc366422e2269754cb
gpui-pre-macos 2549aa2c7e494f6ddf9338c2773756aab7dc1770b3c13cb7e017a48c9e240d70
gpui-pre-windows b0613af77cece0b3ed9086a77a4f799010ff9f0ce2be32766e5eea738a7c1858"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/vendor"
# Inside another repository git apply skips every path.
git init -q "$work"
# Patched files keep upstream's line endings.
git -C "$work" config core.autocrlf false
while read -r name sum; do
  crate=$work/$name.crate
  curl -fsSL -o "$crate" "https://static.crates.io/crates/$name/$name-$version.crate"
  got=$(shasum -a 256 "$crate" | cut -d' ' -f1)
  if [ "$got" != "$sum" ]; then
    echo "vendor-gpui: $name $version hash $got, want $sum" >&2
    exit 1
  fi
  tar -xzf "$crate" -C "$work/vendor"
  mv "$work/vendor/$name-$version" "$work/vendor/$name"
done <<<"$crates"
for patch in "$root"/patches/gpui/*.patch; do
  (cd "$work" && git apply "$patch") || {
    echo "vendor-gpui: ${patch##*/} does not apply" >&2
    exit 1
  }
done
failed=0
while read -r name _; do
  if [ "$mode" = write ]; then
    rm -rf "$root/vendor/$name"
    cp -R "$work/vendor/$name" "$root/vendor/$name"
  elif ! diff -r "$work/vendor/$name" "$root/vendor/$name"; then
    echo "vendor-gpui: vendor/$name is not $version plus patches/gpui" >&2
    failed=1
  fi
done <<<"$crates"
[ "$failed" = 0 ] || exit 1
count=$(find "$root/patches/gpui" -name '*.patch' | wc -l | tr -d ' ')
echo "vendor-gpui: $mode: four crates at $version plus $count patches"
