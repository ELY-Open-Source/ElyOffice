#!/usr/bin/env bash
# Bundled libraries' licences. Usage: lib-licenses.sh <lib dir> <licence dir>
set -euo pipefail

kept=$(cd "$(dirname "$0")/../licenses/linux" && pwd)
libs=${1:?the bundled libraries}
out=${2:?licence folder}
broken() {
  echo "lib-licenses.sh: $*" >&2
  exit 1
}
shopt -s nullglob
for lib in "$libs"/*.so*; do
  name=$(basename "$lib")
  owner=$(rpm -q --whatprovides --qf '%{NAME} %{VERSION} %{SOURCERPM}\n' "${ELY_SYSTEM_LIBS:-/usr/lib64}/$name") ||
    broken "no package owns $name"
  read -r package version source <<<"$owner"
  # One source's packages keep its text in any of them.
  built=$(rpm -qa --qf '%{SOURCERPM} %{NAME}\n' | awk -v from="$source" '$1 == from { print $2 }' | sort -u)
  texts=$(for each in $built; do rpm -ql "$each"; done | grep -iE '/(licen[cs]e|copying)[^/]*$' | sort -u || true)
  into=$out/libraries/${source%%-"$version"-*}
  mkdir -p "$into"
  for text in $texts; do
    if [ -s "$text" ] && [ -f "$text" ]; then cp "$text" "$into/"; fi
  done
  # Left out by the system; ours fits one version.
  own=$kept/${source%%-"$version"-*}-$version.txt
  if [ -z "$(ls "$into")" ] && [ -s "$own" ]; then cp "$own" "$into/"; fi
  [ -n "$(ls "$into")" ] || broken "$name of $package $version has no licence text; keep it as $own"
done
