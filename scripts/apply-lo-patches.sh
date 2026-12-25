#!/usr/bin/env bash
# Usage: apply-lo-patches.sh [--check] <lo-src> — applies the missing patches.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
check=
[ "${1:-}" != --check ] || { check=1; shift; }
src=${1:?usage: apply-lo-patches.sh [--check] <lo-src>}
patches=("$root"/patches/libreoffice/*.patch)
files=$(sed -n 's|^+++ b/||p' "${patches[@]}" | cut -f1 | sort -u)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

broken() {
  echo "apply-lo-patches.sh: could not compare $src with the series: $*" >&2
  exit 1
}
# Patched in an index alone: no checkout converts a file.
format=$(git -C "$src" rev-parse --show-object-format)
git init -q --bare --object-format="$format" "$work/repo"
git -C "$src" rev-parse --path-format=absolute --git-path objects >"$work/repo/objects/info/alternates"
git -C "$src" -c core.quotePath=false ls-tree -r HEAD >"$work/tree"
echo "$files" >"$work/files"
awk 'NR == FNR { want[$0]; next } { path = $0; sub(/^[^\t]*\t/, "", path); if (path in want) print }' \
  "$work/files" "$work/tree" >"$work/pinned"

# Whether $src is HEAD plus the first $1 patches.
holds() {
  local n=$1 at f i
  # Its own files each time: nothing old to mistake.
  at=$(mktemp -d "$work/XXXXXX") || broken "no room to work in"
  local -x GIT_INDEX_FILE=$at/index
  git --git-dir="$work/repo" update-index --index-info <"$work/pinned" || broken "no index"
  # In batches: one process each takes Windows an hour.
  for ((i = 0; i < n; i += 50)); do
    git --git-dir="$work/repo" apply --cached --whitespace=nowarn "${patches[@]:$i:$((n - i < 50 ? n - i : 50))}" ||
      broken "the first $n patches do not apply to its commit"
  done
  git --git-dir="$work/repo" -c core.quotePath=false ls-files -s >"$at/listed" || broken "no list of blobs"
  awk '{ id = $2; sub(/^[^\t]*\t/, ""); print id " " $0 }' "$at/listed" >"$at/blobs" || broken "no list of blobs"
  unset GIT_INDEX_FILE
  for f in $files; do
    if [ -e "$src/$f" ]; then echo "$f" || broken "no list of files"; fi
  done >"$at/present" || broken "no list of files"
  git -C "$src" hash-object --no-filters --stdin-paths <"$at/present" >"$at/ids" || broken "a file cannot be read"
  paste -d ' ' "$at/ids" "$at/present" >"$at/files" || broken "no list of files"
  LC_ALL=C sort "$at/blobs" >"$at/want" && LC_ALL=C sort "$at/files" >"$at/have" || broken "no sorted lists"
  local same=0
  cmp -s "$at/want" "$at/have" || same=$?
  [ "$same" -le 1 ] || broken "the lists cannot be read"
  return "$same"
}

pin=$(sed -n 's/^fetch libreoffice-core [^ ]* \([0-9a-f]\{40\}\).*/\1/p' "$root/scripts/fetch-references.sh")
[ -n "$pin" ] || { echo "apply-lo-patches.sh: no libreoffice-core pin in fetch-references.sh" >&2; exit 1; }
# Files no patch touches stay as the pin has them.
git -C "$src" diff --name-only --no-renames --ignore-submodules=dirty "$pin" >"$work/diff"
LC_ALL=C sort "$work/diff" >"$work/changed"
LC_ALL=C sort "$work/files" >"$work/touched"
stray=$(LC_ALL=C comm -23 "$work/changed" "$work/touched")
if [ -n "$stray" ]; then
  echo "apply-lo-patches.sh: $src changes files no patch in the series touches:" $stray >&2
  exit 1
fi

head=$(git -C "$src" rev-parse HEAD)
[ "$head" = "$pin" ] || { echo "apply-lo-patches.sh: $src is at $head, not the pinned $pin" >&2; exit 1; }
# --check: the pinned commit plus the whole series, applying nothing.
if [ -n "$check" ]; then
  if holds "${#patches[@]}"; then
    echo "apply-lo-patches.sh: $src holds all ${#patches[@]} patches"
    exit 0
  fi
fi
n=${#patches[@]}
while [ "$n" -ge 0 ] && ! holds "$n"; do
  n=$((n - 1))
done
if [ "$n" -lt 0 ]; then
  echo "apply-lo-patches.sh: $src matches no prefix of the patch series" >&2
  exit 1
fi
echo "apply-lo-patches.sh: $n of ${#patches[@]} patches already in $src"
if [ -n "$check" ]; then
  missing=()
  for ((i = n; i < ${#patches[@]}; i++)); do missing+=("${patches[$i]##*/}"); done
  echo "apply-lo-patches.sh: $src lacks ${#missing[@]}: ${missing[*]}" >&2
  exit 1
fi
for ((i = n; i < ${#patches[@]}; i++)); do
  # The user's whitespace setting must not alter the tree.
  git -C "$src" apply --whitespace=nowarn "${patches[$i]}"
  echo "apply-lo-patches.sh: applied ${patches[$i]##*/}"
done
