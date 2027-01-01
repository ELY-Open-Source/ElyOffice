#!/usr/bin/env bash
# A Windows x64 machine, made ready to release.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
fail() {
  echo "machine-windows.sh: $*" >&2
  exit 1
}
[[ $(uname -s)-$(uname -m) == MINGW*-x86_64 ]] || fail "only for Windows x64, from Git for Windows' bash"
# LibreOffice's build takes no space in its path.
[[ $root =~ ^/[a-z]/[A-Za-z0-9/_.-]+$ ]] || fail "$root: want a plain path on a drive, such as /c/ely/ElyOffice"
powershell -NoProfile -Command 'if (-not ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { exit 1 }' ||
  fail "needs an administrator"
dirty=$(git status --porcelain)
[ -z "$dirty" ] || fail "$root is not clean: $dirty"
python -c 'import sys; sys.exit(sys.version_info < (3, 12))' || fail "needs Python 3.12 on PATH"
npm --version >/dev/null || fail "needs Node with npm on PATH"
roots=/usr/ssl/certs/ca-bundle.crt
[ -f "$roots" ] || fail "Git for Windows has no $roots"

T=/c/ely
W='C:\ely'
pins=$root/packaging/windows/machine
logs=$T/logs
vs="/c/Program Files/Microsoft Visual Studio/2022/Community"
. scripts/cargo-fork.sh
channel=$(awk -F'"' '$1 ~ /^channel/ { print $2 }' rust-toolchain.toml)
mkdir -p "$logs" "$T/bin" "$T/git-tools" "$T/inputs"
# Git Bash has no flock.
mkdir "$T/machine-windows.lock" || fail "another run is on, or one was killed: then remove $T/machine-windows.lock"
trap 'rmdir "$T/machine-windows.lock"' EXIT

# Later builds on this machine source these two as well.
cat >"$T/env.sh" <<ENV
export CARGO_HOME='$W\\cargo' RUSTUP_HOME='$W\\rustup' CARGO_FORK_AUTO_UPDATE=0
# LibreOffice's make breaks on a machine account's dollar sign.
USERNAME=\$(id -un)
export USERNAME
export PATH="$T/bin:$T/cargo/bin:$T/npm:$T/cmake-3.31.8-windows-x86_64/bin:$(dirname "$(command -v python)"):\$PATH"
ENV
# Rust's: MSVC's link and Cygwin's curl before Git's.
cat >"$T/rust.sh" <<ENV
. $T/env.sh
vc=\$(compgen -G "$vs/VC/Tools/MSVC/14.44.*" | sort -V | tail -1)
sdk=\$(compgen -G "/c/Program Files (x86)/Windows Kits/10/bin/10.0.*/x64" | sort -V | tail -1)
export PATH="\$vc/bin/Hostx64/x64:\$sdk:$T/git-tools:\$PATH"
ENV
. "$T/env.sh"

stamp() { date -u +%FT%TZ; }
stage() ( # name, then its command; skipped if ok_name holds
  set -euo pipefail
  name=$1 start=$(stamp) result=ran
  shift
  trap 'code=$?; printf "%s\t%s\t%s\t%s\t%s\n" "$name" "$start" "$(stamp)" "$code" "$result" | tee -a "$logs/machine-windows.tsv"' EXIT
  echo "== $name $start"
  if declare -F "ok_$name" >/dev/null && "ok_$name" >>"$logs/$name.log" 2>&1; then
    result=skipped
  else
    "$@" >>"$logs/$name.log" 2>&1 </dev/null
  fi
)
# ci.sh refuses the variable, so rust.sh leaves it out.
rusted() { CARGO_NET_RETRY=10 bash -c ". $T/rust.sh"' && type -P link curl cargo && "$@"' rusted "$@"; }
# Cygwin's login shell, without Git Bash's folders and HOME.
cyg() {
  local plain
  plain=$(tr ':' '\n' <<<"$PATH" | grep -vE '^(/usr/local/bin|/usr/bin|/bin|/mingw64/bin|/c/Program Files/Git/(usr|mingw64)/bin)$' | paste -sd: -)
  MSYS2_ARG_CONV_EXCL='*' env -u HOME PATH="$plain" /c/cygwin64/bin/bash.exe -lc "$1"
}

# A new Windows holds few roots, all that Python reads.
online() { SSL_CERT_FILE=$(cygpath -w "$roots") python -I "$@"; }

settings() {
  # The references hold paths over 260 characters.
  powershell -NoProfile -Command '$ErrorActionPreference = "Stop"; Set-ItemProperty HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem LongPathsEnabled 1'
  git config --system core.longpaths true
}
inputs() { online "$pins/fetch.py" "$pins/tools.tsv" "$W\\inputs"; }

vs_id=Microsoft.VisualStudio.Component
parts=Microsoft.VisualStudio.Workload.NativeDesktop,$vs_id.VC.Tools.x86.x64,$vs_id.VC.14.44.17.14.x86.x64,$vs_id.VC.ATL,$vs_id.VC.ATLMFC,$vs_id.VC.CMake.Project,$vs_id.VC.Llvm.Clang,$vs_id.Windows11SDK.26100
ok_visual_studio() {
  local found
  found=$("/c/Program Files (x86)/Microsoft Visual Studio/Installer/vswhere.exe" -products '*' -version '[17.0,18.0)' \
    -requires ${parts//,/ } -property installationPath)
  echo "$found"
  [ -n "$found" ]
}
visual_studio() {
  powershell -NoProfile -ExecutionPolicy Bypass -File "$(cygpath -w "$pins/visual-studio.ps1")" -Folder "$W\\inputs" -Parts "$parts"
  ok_visual_studio
}

packages=autoconf,automake,bison,bsdtar,cabextract,doxygen,flex,gawk,gettext-devel,git,gnupg,gperf,libxml2-devel,libpng-devel,make,mintty,nano,nasm,openssh,openssl,patch,perl,pkg-config,rsync,unzip,wget,zip,perl-Archive-Zip,perl-Font-TTF,perl-IO-String,python3,curl,which,diffutils,file,findutils,tar,xz,util-linux
cygwin_tools() { cyg 'for tool in autoconf automake bison curl flex gawk git gperf make patch perl pkg-config python3 rsync shasum unzip zip; do [ -x "/usr/bin/$tool" ] || { echo "no /usr/bin/$tool"; exit 1; }; done'; }
# Inside, so another's Cygwin never carries it.
mine=/c/cygwin64/.ely-packages
ok_cygwin() { [ -f "$mine" ] && [ "$(cat "$mine")" = "$packages" ] && cygwin_tools; }
ours() { [ ! -e /c/cygwin64 ] || [ -f "$mine" ] || fail "C:\\cygwin64 is not from this script; remove it first"; }
cygwin() {
  ours
  # Its own downloads gave up there; setup checks this mirror.
  online "$pins/cygwin.py" "$W\\cygwin-mirror" "$packages"
  # Another may have come while this downloaded.
  ours
  # Setup never restores a lost file; start anew.
  rm -rf /c/cygwin64
  mkdir /c/cygwin64
  : >"$mine"
  "$T/inputs/setup-x86_64.exe" -q -n -N -d -L -R 'C:\cygwin64' -l "$W\\cygwin-mirror" -P "$packages"
  cygwin_tools
  echo "$packages" >"$mine"
}

# The folder is another's: a python3 there is never replaced.
python3_beside() {
  local new=$1/python3.ely-$$.exe
  [ -e "$1/python3.exe" ] || { cp "$1/python.exe" "$new" && mv -n "$new" "$1/python3.exe" && rm -f "$new"; }
  "$1/python3.exe" -c 'import sys; sys.exit(sys.version_info < (3, 12))' ||
    fail "$1/python3.exe does not run Python 3.12 or newer; repair or remove it"
}
tools() {
  local lo=/c/cygwin64/opt/lo python
  mkdir -p "$lo/bin"
  python -I -m zipfile -e "$W\\inputs\\cmake-3.31.8-windows-x86_64.zip" "$W"
  python -I -m zipfile -e "$W\\inputs\\ninja-win.zip" "$W\\bin"
  python -I -m zipfile -e "$W\\inputs\\jom_1_1_4.zip" "$W\\inputs\\jom"
  python -I -m zipfile -e "$W\\inputs\\nasm-2.15.05-win32.zip" "$W\\inputs"
  python -I -m tarfile --filter data -e "$W\\inputs\\meson-1.7.2.tar.gz" 'C:\cygwin64\opt\lo'
  cp "$T"/inputs/{make.exe,pkgconf-2.4.3.exe,jom/jom.exe,nasm-2.15.05/nasm.exe} "$lo/bin/"
  printf '#!/bin/bash\nexec python3 /opt/lo/meson-1.7.2/meson.py "$@"\n' >"$lo/bin/meson"
  # Native make goes before Cygwin's.
  echo 'export PATH=/opt/lo/bin:$PATH' >/c/cygwin64/etc/profile.d/ely-tools.sh
  # Git's curl fails there: no revocation list over port 80.
  printf '#!/bin/bash\nexec /c/cygwin64/bin/curl.exe "$@"\n' >"$T/git-tools/curl"
  printf '#!/bin/bash\nexec /c/cygwin64/bin/unzip.exe "$@"\n' >"$T/git-tools/unzip"
  printf '#!/bin/bash\nexec /c/cygwin64/bin/perl.exe C:/cygwin64/bin/shasum "$@"\n' >"$T/git-tools/shasum"
  # Rust's tests start python3, which must be a program.
  python=$(dirname "$(command -v python)")
  python3_beside "$python"
  python3 --version
  MSYS2_ARG_CONV_EXCL='*' "$T/inputs/nsis.exe" /S
  "/c/Program Files (x86)/NSIS/makensis.exe" -VERSION
  npm install -g --prefix "$W\\npm" pnpm@12.30.1
  pnpm --version
}

# This machine's own programs, never others on PATH.
forked() { [ -e "$T/cargo/bin/cargo.exe" ] && fork_fits "$("$T/cargo/bin/cargo.exe" --version)"; }
ok_rust() { rustup_whole "$T/cargo/bin" .exe && [[ $("$T/cargo/bin/rustc.exe" --version) == "rustc $channel "* ]] && forked && "$T/cargo/bin/rustfmt.exe" --version && "$T/cargo/bin/clippy-driver.exe" --version; }
rust() {
  local bin=$T/cargo/bin
  # rustup-init may have been cut short.
  if rustup_whole "$bin" .exe; then
    "$bin/rustup.exe" toolchain install "$channel" --profile minimal -c rustfmt,clippy --no-self-update
    "$bin/rustup.exe" default "$channel"
  else
    "$T/inputs/rustup-init.exe" -y --no-modify-path --profile minimal --default-toolchain "$channel" -c rustfmt,clippy
  fi
  "$bin/rustup.exe" set auto-self-update disable
  if ! forked; then
    python -I -m zipfile -e "$W\\inputs\\cargo.zip" "$W\\inputs\\cargo"
    # Renamed in, so a cut leaves one or other.
    cp "$T/inputs/cargo/cargo.exe" "$bin/cargo.new.exe"
    mv -f "$bin/cargo.new.exe" "$bin/cargo.exe"
  fi
  "$bin/cargo.exe" --version
  ok_rust
}

openssl() {
  # vcpkg's release 2026.07.29.
  local at=9e593bb18ea69cc5095e012465dcd675a822ed0d
  local repo=(git --git-dir=engines/vcpkg/.git --work-tree=engines/vcpkg)
  if [ "$("${repo[@]}" rev-parse -q --verify HEAD)" != "$at" ] || ! "${repo[@]}" diff --quiet HEAD; then
    # Another commit's packages would count as installed.
    rm -rf engines/vcpkg
    git init -q engines/vcpkg
    git -C engines/vcpkg fetch -q --depth 1 https://github.com/microsoft/vcpkg.git "$at"
    git -C engines/vcpkg checkout -q -f --detach "$at"
  fi
  engines/vcpkg/bootstrap-vcpkg.bat -disableMetrics
  # vcpkg's own downloads failed there; it checks these again.
  online "$pins/fetch.py" "$pins/vcpkg.tsv" "$(cygpath -w engines/vcpkg/downloads)"
  engines/vcpkg/vcpkg.exe install openssl:x64-windows-static
}
kernel() {
  cyg "cd '$(cygpath -m "$root")' && scripts/build-libreoffice.sh"
  scripts/share-check.sh engines/lo-src
}

stage settings settings
stage inputs inputs
stage visual_studio visual_studio
stage cygwin cygwin
stage tools tools
stage rust rust
stage doctor scripts/doctor.sh
stage references scripts/fetch-references.sh
stage git rusted scripts/build-git.sh
stage lfs rusted scripts/fetch-git-lfs.sh
stage ocr rusted scripts/fetch-tessdata.sh
stage openssl openssl
stage mupdf scripts/build-mupdf.sh
stage crates rusted cargo fetch --locked
stage kernel kernel
stage workspace rusted cargo build --workspace
stage gate rusted scripts/release-tests.sh
