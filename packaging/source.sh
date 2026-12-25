#!/usr/bin/env bash
# Usage: source.sh <dist>; the source of what this commit builds.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
dist=${1:?the folder to write into}
version=$(awk -F'"' '/^version = / { print $2; exit }' "$root/Cargo.toml")
# Binaries match a commit only when the tree is clean.
changed=$(git -C "$root" status --porcelain --untracked-files=all)
[ -z "$changed" ] || {
  echo "source.sh: uncommitted changes; commit before a release:" >&2
  echo "$changed" >&2
  exit 1
}
commit=$(git -C "$root" rev-parse --short=12 HEAD)
mkdir -p "$dist"
# Sorted names, fixed times, no owners: reruns write equal bytes.
bare_tar() { # follow or keep links, then the folders
  python3 -c 'import os, sys, tarfile
def bare(entry):
    if os.path.basename(entry.name) in (".git", ".DS_Store"):
        return None
    entry.mtime, entry.uid, entry.gid, entry.uname, entry.gname = 1577836800, 0, 0, "", ""
    return entry
with tarfile.open(fileobj=sys.stdout.buffer, mode="w|", dereference=sys.argv[1] == "follow") as out:
    for folder in sys.argv[2:]:
        out.add(folder, os.path.basename(folder), filter=bare)' "$@"
}
# Our source as published: the committed tree.
ours=$dist/ElyOffice-$version-$commit-source.tar.gz
git -C "$root" archive --format=tar.gz --prefix="ElyOffice-$version/" -o "$ours" HEAD
echo "$ours"
# Copyleft upstream as shipped: patched MuPDF (AGPL), Git (GPLv2).
upstream=$dist/ElyOffice-$version-$commit-upstream-source.tar.gz
[ -f "$root/engines/mupdf-src/COPYING" ] || {
  echo "source.sh: no engines/mupdf-src; run scripts/build-mupdf.sh" >&2
  exit 1
}
[ -f "$root/reference/git/COPYING" ] || {
  echo "source.sh: no reference/git; run scripts/fetch-references.sh" >&2
  exit 1
}
# -n: no time in the gzip header.
bare_tar keep "$root/engines/mupdf-src" "$root/reference/git" | gzip -n >"$upstream"
echo "$upstream"
# Libraries LibreOffice's builds fetch, every platform's; hashes checked.
external=$dist/ElyOffice-$version-$commit-libreoffice-external-source.tar
built=$root/engines/lo-src/external/tarballs
pack=$(mktemp -d)
trap 'rm -rf "$pack"' EXIT
mkdir "$pack/libreoffice-external"
cp "$root/packaging/lo-tarballs.tsv" "$pack/libreoffice-external/"
while IFS=$'\t' read -r name hash url; do
  file=$pack/libreoffice-external/$name
  if [ -f "$built/$name" ]; then
    ln -s "$built/$name" "$file"
  else
    echo "source.sh: fetching $url"
    curl -fsSL -o "$file" "$url" || {
      echo "source.sh: cannot fetch $url" >&2
      exit 1
    }
  fi
  got=$(shasum -a 256 "$file" | cut -d ' ' -f 1)
  [ "$got" = "$hash" ] || {
    echo "source.sh: $name has sha256 $got, not $hash" >&2
    exit 1
  }
done <"$root/packaging/lo-tarballs.tsv"
# The kernel's fonts as upstream ships them; hashes checked.
fonts=$pack/libreoffice-external/fonts
mkdir "$fonts"
cp "$root/packaging/libreoffice/fonts/SOURCES.tsv" "$fonts/"
while IFS=$'\t' read -r _ _ url _ hash; do
  url=${url%%#*}
  file=$fonts/${url##*/}
  if [ ! -e "$file" ]; then
    if [ -f "$root/engines/fonts/.upstream/$hash" ]; then
      ln -s "$root/engines/fonts/.upstream/$hash" "$file"
    else
      echo "source.sh: fetching $url"
      curl -fsSL -o "$file" "$url" || {
        echo "source.sh: cannot fetch $url" >&2
        exit 1
      }
    fi
  fi
  got=$(shasum -a 256 "$file" | cut -d ' ' -f 1)
  [ "$got" = "$hash" ] || {
    echo "source.sh: ${url##*/} has sha256 $got, not $hash" >&2
    exit 1
  }
done < <(tail -n +2 "$root/packaging/libreoffice/fonts/SOURCES.tsv")
bare_tar follow "$pack/libreoffice-external" >"$external"
echo "$external"
