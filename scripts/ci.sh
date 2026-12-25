#!/usr/bin/env bash
# A platform's release. Usage: ci.sh <macos|windows|linux> <tag>
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
# Bash 3.2 exits 0 after a set -u abort.
if [ "$(uname -s)" = Darwin ] && [ "${BASH_VERSINFO[0]}" -lt 5 ]; then
  echo "ci.sh: bash $BASH_VERSION; macOS needs bash 5 (doctor.sh)" >&2
  exit 1
fi
# Python's UTF-8 mode: a service's console is cp1252 on Windows.
export PYTHONUTF8=1
os=${1:?macos, windows or linux}
tag=${2:?the release tag, such as v0.1.3}
version=$(awk -F'"' '/^version = / { print $2; exit }' "$root/Cargo.toml")
[ "$tag" = "v$version" ] || {
  echo "ci.sh: tag $tag is not v$version" >&2
  exit 1
}
# A cloud build takes no secret and no stray setting.
if [ "$os" != macos ]; then
  for name in $(compgen -e | grep -E '^(ELY_|CARGO_|RUSTFLAGS$|RUSTUP_TOOLCHAIN$|GH_TOKEN$|GITHUB_TOKEN$)' |
    grep -vxE 'ELY_(SHARE|PATH|MICROSOFT_CLIENT_ID)|CARGO_(HOME|BUILD_JOBS|FORK_AUTO_UPDATE)'); do
    echo "ci.sh: $name is not for a $os build; unset it" >&2
    exit 1
  done
fi
# Each script that needs a secret is given it.
export -n ELY_RELEASE_TOKEN ELY_UPDATE_KEY
# Nothing here uses gh; no child may see its token.
unset GH_TOKEN GITHUB_TOKEN
# The compatibility list names this version and its patches.
python3 "$root/scripts/compatibility.py" --check
# The record counts unreviewed fixes, explains a short gap.
python3 "$root/scripts/release-gate.py" "$version"
# This system's benchmark of this version, slowdowns explained.
python3 "$root/tests/perf/baseline.py" --check "$version" "$os"
sha=$(git -C "$root" rev-parse HEAD)
: "${ELY_MICROSOFT_CLIENT_ID:?the Microsoft OAuth client ID}"
# Windows and Linux only build; the Mac signs.
if [ "$os" = macos ]; then
  : "${ELY_RELEASE_TOKEN:?the GitHub token that uploads}"
  : "${ELY_UPDATE_KEY:?the release key that signs update manifests}"
  ELY_RELEASE_TOKEN=$ELY_RELEASE_TOKEN "$root/scripts/pr-passed.sh" "$sha"
  : "${ELY_SIGN_IDENTITY:?the Developer ID Application certificate}"
  : "${ELY_NOTARY_PROFILE:?the notarytool keychain profile}"
  : "${ELY_INSTALLER_IDENTITY:?the Developer ID Installer certificate}"
  # A hung coreaudiod or locked keychain fails here, not late.
  "$BASH" "$root/scripts/mac-ready.sh" "$ELY_NOTARY_PROFILE"
fi
[ -z "${ELY_PATH:-}" ] || PATH=$ELY_PATH:$PATH
# Its scripts run this bash, not Homebrew's arm64 one.
[ "$(uname -s)" != Darwin ] || PATH=$(dirname "$BASH"):$PATH
cd "$root"
# Linux builds and packages in the AlmaLinux 8 container.
inside=()
case $os in
  macos | windows) ;;
  linux) inside=(packaging/linux/container.sh) ;;
  *)
    echo "ci.sh: no release for $os" >&2
    exit 1
    ;;
esac
# Releases build with huacnlee/cargo only.
fork() { # the command it runs in
  local got
  got=$("$@" cargo --version)
  [[ $got == *huacnlee/cargo* ]] || {
    echo "ci.sh: ${*:-this host} has $got, not huacnlee/cargo (https://huacnlee.github.io/cargo/)" >&2
    exit 1
  }
}
fork
[ ${#inside[@]} -eq 0 ] || fork "${inside[@]}"

# Intel Macs run under Rosetta: x86_64 Rust, pinned OpenSSL.
intel=
if [ "$os" = macos ] && [ "$(uname -s)-$(uname -m)" = Darwin-x86_64 ]; then
  intel=1
  channel=$(awk -F'"' '$1 ~ /^channel/ { print $2 }' rust-toolchain.toml)
  export RUSTUP_TOOLCHAIN=$channel-x86_64-apple-darwin PKG_CONFIG_PATH=$root/engines/openssl/lib/pkgconfig
fi
# Linux's MuPDF links the pinned static OpenSSL too.
pinned_ssl=
if [ -n "$intel" ] || [ "$os" = linux ]; then
  pinned_ssl=1
fi

# Engines another clone on this host built; else built here.
if [ -n "${ELY_SHARE:-}" ]; then
  for part in engines reference; do
    # Never mix this clone's own build with shared engines.
    if [ "$os" != windows ] && { [ -e "$part" ] || [ -L "$part" ]; }; then
      # A sentinel keeps a trailing newline in the target.
      target=$( (readlink "$part" || true) && printf x)
      target=${target%x}
      [ "$target" = "$ELY_SHARE/$part"$'\n' ] || {
        echo "ci.sh: $root/$part is not a link to $ELY_SHARE/$part; remove it" >&2
        exit 1
      }
    fi
    if [ ! -e "$part" ]; then
      case $os in
        windows) powershell -NoProfile -Command "New-Item -ItemType Junction -Path '$part' -Target '$(cygpath -w "$ELY_SHARE/$part")' | Out-Null" ;;
        *) ln -s "$ELY_SHARE/$part" "$part" ;;
      esac
    fi
  done
else
  scripts/fetch-references.sh
  [ -z "$pinned_ssl" ] || ${inside[@]+"${inside[@]}"} scripts/build-openssl.sh
  ${inside[@]+"${inside[@]}"} scripts/build-mupdf.sh
  ${inside[@]+"${inside[@]}"} scripts/build-git.sh
  ${inside[@]+"${inside[@]}"} scripts/fetch-git-lfs.sh
  ${inside[@]+"${inside[@]}"} scripts/fetch-tessdata.sh
  ${inside[@]+"${inside[@]}"} scripts/build-libreoffice.sh
fi
# Packaging must take the kernel checked here.
for name in ELY_LO_APP ELY_LO_DIR; do
  [ -z "${!name:-}" ] || {
    echo "ci.sh: $name names another kernel; unset $name" >&2
    exit 1
  }
done
# Shared engines may lag the series or lose their tree.
scripts/share-check.sh engines/lo-src

rebuild=scripts/build-openssl.sh
[ "$os" != linux ] || rebuild="packaging/linux/container.sh $rebuild"
if [ -n "$pinned_ssl" ]; then
  [ -f "$root/engines/openssl/lib/pkgconfig/libcrypto.pc" ] || {
    echo "ci.sh: no pinned OpenSSL in engines/openssl; run $rebuild" >&2
    exit 1
  }
fi
# Linux's OpenSSL built in the container, not on the host.
if [ "$os" = linux ]; then
  built="no glibc record"
  [ ! -f engines/openssl/glibc ] || built=$(cat engines/openssl/glibc)
  wanted=$("${inside[@]}" getconf GNU_LIBC_VERSION | tr -d '\r')
  [ "$built" = "$wanted" ] || {
    echo "ci.sh: engines/openssl has $built, the container $wanted; run $rebuild" >&2
    exit 1
  }
fi
[ "$(uname -s)" != Darwin ] || tests/scripts/engine-arch.sh "$(uname -m)"
# One failing test and nothing ships.
scripts/release-tests.sh

dist=$root/dist
rm -rf "$dist"
batch=$(awk -F'\t' '$4 == 1 { print $1 }' packaging/apps.tsv)
case $os in
  macos) packaging/macos/release.sh 1 ;;
  windows)
    packaging/windows/installer.sh
    ;;
  linux)
    for slug in $batch; do ${inside[@]+"${inside[@]}"} packaging/linux/package.sh "$slug"; done
    ${inside[@]+"${inside[@]}"} packaging/linux/bundle.sh
    # The packaged binaries need AlmaLinux 8's glibc at most.
    ${inside[@]+"${inside[@]}"} tests/scripts/linux-glibc.sh
    ;;
esac

# A checkout moved while building ships nothing.
head=$(git rev-parse HEAD)
[ "$head" = "$sha" ] || {
  echo "ci.sh: the checkout moved from $sha to $head while building" >&2
  exit 1
}
if [ "$os" = macos ]; then
  ELY_RELEASE_TOKEN=$ELY_RELEASE_TOKEN ELY_UPDATE_KEY=$ELY_UPDATE_KEY scripts/upload.sh macos "$tag" "$sha"
  exit
fi
# The Mac compares what arrives with these.
cd "$dist"
files=()
for file in *; do
  if [ -f "$file" ]; then files+=("$file"); fi
done
{
  echo "# $os $sha"
  sha256sum "${files[@]}"
} >SHA256SUMS
echo "ci.sh: $os built from $sha, SHA256SUMS $(sha256sum SHA256SUMS | cut -d ' ' -f 1)"
