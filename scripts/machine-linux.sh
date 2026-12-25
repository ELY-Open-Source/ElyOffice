#!/bin/bash
set -euo pipefail
# A Linux x86_64 sandbox without root, made ready to release.
mode=${1:-build}
[[ $mode == build || $mode == --reuse || $mode == --unpack ]] || {
  echo "usage: machine-linux.sh [--reuse | --unpack new-directory]" >&2
  exit 1
}
[[ $EUID == 1000 && $HOME == /home/exorig && $(uname -m) == x86_64 ]] || {
  echo "machine-linux.sh: only for the x86_64 sandbox whose user is exorig, 1000" >&2
  exit 1
}
here=$(cd "$(dirname "$0")/.." && pwd)
# Source, package lists and cargo all come from this commit.
rev=$(git -C "$here" rev-parse HEAD)
dirty=$(git -C "$here" status --porcelain)
[[ -z $dirty ]] || { printf 'machine-linux.sh: %s is not clean:\n%s\n' "$here" "$dirty" >&2; exit 1; }
pins=$here/packaging/linux/machine
fork_rev=$(sed -nE 's/.*--rev ([0-9a-f]{40}) cargo.*/\1/p' "$here/packaging/linux/Dockerfile")
[[ $fork_rev =~ ^[0-9a-f]{40}$ ]] || { echo "machine-linux.sh: no cargo revision in the Dockerfile" >&2; exit 1; }
B=/workspace/boot
D=/workspace/ely-logs
A=$B/engines
W=/workspace/ely2
mkdir -p "$D" "$B"
export LC_ALL=C
stamp(){ date -u +%FT%TZ; }
stage() (
  set -euo pipefail
  name=$1; shift
  start=$(stamp)
  flag=$D/bootstrap-$name
  result=ran
  trap 'code=$?; printf "%s\t%s\t%s\t%s\t%s\n" "$name" "$start" "$(stamp)" "$code" "$result" >>"$D/bootstrap.tsv"; echo "$code" >"$flag.exit"; echo "$name $result $code"' EXIT
  echo "$start $name"
  if declare -F "ok_$name" >/dev/null && "ok_$name" >>"$flag.log" 2>&1; then
    result=skipped
  else
    "$@" >>"$flag.log" 2>&1
  fi
)
parts(){
  cd "$A" || return 1
  grep -Fx "# commit $rev" SHA256SUMS || return 1
  sha256sum --strict -c SHA256SUMS || return 1
  awk '!/^#/ {print $2}' SHA256SUMS >"$D/bootstrap-listed" || return 1
  printf '%s\n' piece-* headers.zst >"$D/bootstrap-found" || return 1
  cmp "$D/bootstrap-listed" "$D/bootstrap-found"
}
unpack(){
  local dest=$1
  [[ $dest == /* && ! -e $dest ]]
  parts
  mkdir -p "$dest"
  cat piece-* | zstd -dc | tar -xpf - -C "$dest"
  zstd -dc headers.zst | tar -xpf - -C "$dest"
  grep -Fx "# kernel $(cat "$dest/engines/lo-src/instdir/program/ely-kernel-id")" SHA256SUMS
}
if [[ $mode == --unpack ]]; then stage unpack unpack "${2:?new absolute destination}"; exit 0; fi
ok_setup(){ [[ -L ~/ely && $(readlink -f ~/ely) == "$W" && -x $W/enter && -x $W/testenv && -x $W/withmedia && -x $W/skcmd ]] && grep -Fx "$rev" "$W/revision"; }
setup(){
  if [[ ! -d $W ]]; then mkdir "$W"; echo "$rev" >"$W/revision"; fi
  grep -Fx "$rev" "$W/revision"
  if [[ -L ~/ely && $(readlink ~/ely) == /workspace/ely ]]; then
    [[ ! -e $W/previous && ! -L $W/previous ]]
    mv -T ~/ely "$W/previous"
  fi
  if [[ ! -L ~/ely ]]; then ln -sT "$W" ~/ely; fi
  [[ $(readlink -f ~/ely) == "$W" ]]
  cd -L ~/ely
  cat >enter <<'ENTRY'
#!/bin/bash
set -euo pipefail
cd /home/exorig/ely
if [[ $1 != inner ]]; then exec unshare --user --map-root-user --mount --pid --fork "$0" inner "$@"; fi
shift
r=$PWD/ElyOffice
mkdir -p "alma$r" "$r"/target/alma8-home alma/opt/ely-cargo
touch alma/etc/resolv.conf
mount -t proc proc alma/proc
mount --rbind /dev alma/dev
mount --bind /etc/resolv.conf alma/etc/resolv.conf
mount --bind "$r" "alma$r"
p=/opt/rh/gcc-toolset-15/root/usr/bin:/opt/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
base=(/usr/bin/env -i PATH="$p" RUSTUP_HOME=/opt/rustup CARGO_FORK_AUTO_UPDATE=0 LANG=C.UTF-8)
if [[ $1 == root ]]; then shift; exec /usr/sbin/chroot alma "${base[@]}" HOME=/root "$@"; fi
exec unshare --user --map-user=1000 --map-group=1000 --root="$PWD/alma" --wd="$r" "${base[@]}" HOME="$r/target/alma8-home" CARGO_HOME=/opt/ely-cargo PKG_CONFIG_PATH="$r/engines/openssl/lib/pkgconfig" "$@"
ENTRY
  cat >testenv <<'HELP'
#!/bin/bash
exec ./withmedia env CARGO_BUILD_JOBS=8 XDG_RUNTIME_DIR=/run/user/1000 xvfb-run -a dbus-run-session -- "$@"
HELP
  cat >withmedia <<'HELP'
#!/bin/bash
lib=/opt/media/usr/lib/x86_64-linux-gnu
exec ./enter env LD_LIBRARY_PATH="$lib:/opt/media/lib/x86_64-linux-gnu" GST_PLUGIN_PATH="$lib/gstreamer-1.0" "$@"
HELP
  cat >skcmd <<'HELP'
#!/bin/bash
export LD_LIBRARY_PATH=$PWD/sk/usr/lib/x86_64-linux-gnu:$PWD/sk/lib/x86_64-linux-gnu
exec sk/usr/bin/skopeo "$@"
HELP
  chmod +x enter testenv withmedia skcmd
}
stage setup setup
cd -L ~/ely
R=$PWD/ElyOffice
E=$R/engines
K=$E/lo-src/instdir/program/ely-kernel-id
ok_clone(){
  local dirty
  [[ -d $R/.git && $(git -C "$R" rev-parse HEAD) == "$rev" && $(git -C "$R" rev-parse --is-shallow-repository) == false ]] || return 1
  dirty=$(git -C "$R" status --porcelain) || return 1
  echo "$dirty"
  [[ -z $dirty ]]
}
clone(){
  # Not git clone: enter may have made target/ here.
  git init -q "$R"
  git -C "$R" config remote.origin.url https://github.com/ELY-Open-Source/ElyOffice.git
  git -C "$R" config remote.origin.fetch '+refs/heads/*:refs/remotes/origin/*'
  git -C "$R" fetch --tags origin
  git -C "$R" checkout --detach "$rev"
  ok_clone
}
download(){
  curl -qfsSL --retry 3 -o "$3" "$2"
  echo "$1  $3" | sha256sum -c -
}
ok_image(){ [[ -f alma/.verified-image && -x alma/usr/bin/bash && -L alma/lib64 ]]; }
image(){
  while read -r hash url; do
    download "$hash" "https://deb.debian.org/debian/pool/main/${url}_amd64.deb" host.deb
    dpkg-deb -x host.deb sk
  done <"$pins/skopeo.tsv"
  mkdir -p alma
hash=8b469a3a78515e8a18ea8fc727e6a3679e1d0c5ba6f58d5b30be3d0d9b86cffe
src=docker://docker.io/library/almalinux@sha256:
./skcmd inspect --raw "$src$hash" > index.json
echo "$hash  index.json"|sha256sum -c
digest=$(python3 -c 'import json;print(next(m["digest"][7:] for m in json.load(open("index.json"))["manifests"] if m["platform"]["architecture"]=="amd64"))')
echo '{"default":[{"type":"insecureAcceptAnything"}]}' > unsigned.json
./skcmd --policy unsigned.json copy --preserve-digests "$src$digest" dir:rootimg
cd rootimg
echo "$digest  manifest.json"|sha256sum -c
for layer in $(python3 -c 'import json;print(*(m["digest"][7:] for m in json.load(open("manifest.json"))["layers"]))'); do
echo "$layer  $layer"|sha256sum -c
tar --no-same-owner -xpf "$layer" -C ../alma
done
touch ../alma/.verified-image
}
ok_media(){ [[ -f media/.complete && -s media/usr/lib/x86_64-linux-gnu/gstreamer-1.0/libgstlibav.so ]]; }
media(){
  while read -r hash path; do
    download "$hash" "https://archive.debian.org/debian/$path" media.deb
    dpkg-deb -x media.deb media
  done <"$pins/media.tsv"
  touch media/.complete
}
ok_packages(){ [[ -f alma/.provisioned ]] && ./enter root dnf -C check; }
packages(){
  cp "$pins/rpms.tsv" alma/tmp/pins
  ./enter root bash -euo pipefail <<'ROOT'
install_set(){
  awk -v ids="$1" '$1 ~ ids {print $2}' /tmp/pins >/tmp/selection
  mapfile -t rpms </tmp/selection
  dnf -y install "${rpms[@]}"
}
install_set 1
dnf config-manager --set-enabled powertools
install_set 2
cd /tmp
runtime=gcc-toolset-15-runtime-15.0-9.el8_10.x86_64
if ! rpm -q "$runtime"; then
  dnf download "$runtime"
  rpm -K "$runtime.rpm"
  rpm -ivh --excludepath=/opt/rh/gcc-toolset-15/root/var/spool/mail "$runtime.rpm"
fi
getent group ssh_keys >/dev/null || groupadd -r ssh_keys
# One mapped group: restore the real IDs, failed or not.
(
  cp -p /etc/group /tmp/group.orig
  trap 'cp -p /tmp/group.orig /etc/group' EXIT
  sed -i -E 's/^(dbus|ssh_keys):x:[0-9]+:/\1:x:0:/' /etc/group
  install_set 4
)
install_set 3
install_set '[5678]'
alternatives --set python3 /usr/bin/python3.11
dnf check
rpm -qa --qf '%{NAME}-%{EPOCHNUM}:%{VERSION}-%{RELEASE}.%{ARCH}\n' >/tmp/installed
while read -r id pkg; do grep -Fx "$pkg" /tmp/installed; done </tmp/pins
getent group exorig >/dev/null || echo "exorig:x:1000:" >> /etc/group
getent passwd exorig >/dev/null || echo "exorig:x:1000:1000::/home/exorig/ely/ElyOffice/target/alma8-home:/bin/bash" >> /etc/passwd
if [[ ! -s /etc/machine-id ]]; then dbus-uuidgen > /etc/machine-id; fi
dbus-uuidgen --ensure=/etc/machine-id
mkdir -p /run/user/1000
chmod 700 /run/user/1000
touch /.provisioned
ROOT
}
ok_rust(){ [[ -f alma/.rust ]] && ./enter rustc -V | grep -F 'rustc 1.100.1'; }
rust(){
  ./enter root bash -euo pipefail <<'ROOT'
export CARGO_HOME=/opt/cargo
curl -fsSL --retry 3 -o /tmp/rustup-init https://static.rust-lang.org/rustup/archive/1.29.2/x86_64-unknown-linux-gnu/rustup-init
echo "5be191e8c70a5007074254cb74d78dbfdd25cd5a61c27de7b8e5410122ec24f4  /tmp/rustup-init" | sha256sum -c -
chmod +x /tmp/rustup-init
/tmp/rustup-init -y --no-modify-path --profile minimal --default-toolchain 1.100.1 -c rustfmt,clippy
rustup set auto-self-update disable
rustup toolchain install 1.100.0 --profile minimal --no-self-update
chmod -R a+rX /opt/rustup /opt/cargo
touch /.rust
ROOT
}
ok_fork(){ ./enter cargo --version | grep -F huacnlee/cargo | grep -F "(${fork_rev:0:7}"; }
fork(){
  ./enter env CARGO_BUILD_JOBS=8 FORK_REV="$fork_rev" bash -euo pipefail <<'FORK'
cd /tmp
# rustup run: cargo may already be the fork.
CARGO_HOME=/tmp/fork-home rustup run 1.100.0 cargo install --force --locked --features all-static --root /tmp/fork --git https://github.com/huacnlee/cargo --rev "$FORK_REV" cargo
/tmp/fork/bin/cargo --version | grep -F huacnlee/cargo
[[ -e /opt/cargo/bin/cargo.rustup ]] || mv /opt/cargo/bin/cargo /opt/cargo/bin/cargo.rustup
mv /tmp/fork/bin/cargo /opt/cargo/bin/cargo
FORK
  ok_fork
}
ok_refs(){
  local cmd name url sha rest
  [[ -f .refs ]] || return 1
  while read -r cmd name url sha rest; do
    if [[ $cmd == fetch ]]; then [[ $(git -C "$R/reference/$name" rev-parse HEAD) == "$sha" ]] || return 1; fi
  done <"$R/scripts/fetch-references.sh"
}
refs(){ "$R/scripts/fetch-references.sh"; touch .refs; }
runtime_check(){
  mkdir -p alma/opt/media
  cp -a media/. alma/opt/media/
  ./withmedia bash -euo pipefail <<'ENV'
id
test "$(id -u)" = 1000
f=$(mktemp)
echo private >"$f"
chmod 000 "$f"
if cat "$f"; then exit 1; fi
rm "$f"
xdg-user-dirs-update --force
gst-inspect-1.0 avdec_h264 >/dev/null
gst-inspect-1.0 avdec_aac >/dev/null
rustc -V | grep -F 'rustc 1.100.1'
cargo -V | grep -F huacnlee/cargo
rustfmt -V
clippy-driver -V
ENV
}
# Wait for both workers before propagating a failed stage.
parallel(){
  "$1" & local p=$!
  "$2" & local q=$!
  local a=0 b=0
  wait "$p" || a=$?
  wait "$q" || b=$?
  if ((a)); then return "$a"; fi
  return "$b"
}
source_job(){ stage clone clone; if [[ $mode == build ]]; then stage refs refs; fi; }
base_job(){ stage image image; stage packages packages; stage rust rust; }
media_job(){ stage media media; }
inputs(){ parallel source_job media_job; }
inside(){ ./enter env CARGO_BUILD_JOBS=8 OMP_NUM_THREADS=8 "$@"; }
ok_openssl(){ [[ -s $E/openssl/lib/libcrypto.a && -s $E/openssl/glibc ]]; }
ok_mupdf(){ [[ -s $E/mupdf-build/libmupdf.a && -s $E/mupdf-build/.flags ]]; }
ok_git(){ [[ -x $E/git/bin/git && -s $E/git/.flags ]]; }
ok_lfs(){ [[ -x $E/git/libexec/git-core/git-lfs && -s $E/git/share/doc/git-lfs/LICENSE.md ]]; }
ok_ocr(){ [[ -s $E/tessdata/chi_tra.traineddata && -s $E/tessdata/chi_sim.traineddata && -s $E/tessdata/eng.traineddata ]]; }
ok_kernel(){ [[ -s $K ]] && inside scripts/share-check.sh engines/lo-src; }
stream(){
  tar --format=pax --sort=name --pax-option=delete=atime,delete=ctime,exthdr.name=%d/PaxHeaders/%f \
    --exclude='*.o' --exclude='*.d' --exclude='*.obj' --exclude='*.lo' -cf - \
    engines/{lo-src/instdir,mupdf-build/*.a,mupdf-build/.flags,openssl,git,tessdata,fonts}
}
header_stream(){
  tar --format=pax --sort=name --pax-option=delete=atime,delete=ctime,exthdr.name=%d/PaxHeaders/%f -cf - engines/mupdf-src/include
}
pack(){
  cd "$R"
  local out
  out=$(mktemp -d "$W/pack.XXXXXXXX")
  stream | zstd -T6 -5 | split -b 45M -d -a 4 - "$out/piece-"
  # The PDF worker builds C against these patched headers.
  header_stream | zstd -5 >"$out/headers.zst"
  cd "$out"
  [[ $(stat -c%s headers.zst) -le 47185920 ]]
  { echo "# commit $rev"; echo "# kernel $(cat "$K")"; sha256sum piece-* headers.zst; } >SHA256SUMS
  # One that failed ok_pack makes way.
  [[ ! -e $A ]] || mv -T "$A" "$(mktemp -d "$W/replaced.XXXXXXXX")"
  mv -T "$out" "$A"
}
ok_pack(){ [[ -s $A/SHA256SUMS ]] && (parts && grep -Fx "# kernel $(cat "$K")" SHA256SUMS); }
compare(){
  local scratch
  scratch=$(mktemp -d "$W/verify.XXXXXXXX")
  bash "$here/scripts/machine-linux.sh" --unpack "$scratch/tree"
  (cd "$R"; stream | sha256sum) >"$scratch/original"
  (cd "$scratch/tree"; stream | sha256sum) >"$scratch/restored"
  cat "$scratch/original" "$scratch/restored"
  cmp "$scratch/original" "$scratch/restored"
  (cd "$R"; header_stream | sha256sum) >"$scratch/source-h"
  (cd "$scratch/tree"; header_stream | sha256sum) >"$scratch/restored-h"
  cat "$scratch/source-h" "$scratch/restored-h"
  cmp "$scratch/source-h" "$scratch/restored-h"
}
reuse(){
  local scratch
  scratch=$(mktemp -d "$W/reuse.XXXXXXXX")
  unpack "$scratch/tree"
  [[ ! -e $E ]]
  mv -T "$scratch/tree/engines" "$E"
}
ok_reuse(){ [[ -s $K ]] && ok_pack; }
passed(){
  local f=$D/bootstrap-$1.exit
  [[ $f -nt $W/revision && $(cat "$f") == 0 ]]
}
ok_runtime(){
  passed runtime && [[ -d alma/run/user/1000 ]] &&
  ./withmedia bash -ec 'test "$(id -u)" = 1000; gst-inspect-1.0 avdec_h264 >/dev/null; gst-inspect-1.0 avdec_aac >/dev/null'
}
ok_workspace(){
  passed workspace && [[ $D/bootstrap-workspace.exit -nt $K ]] &&
  git -C "$R" diff --exit-code HEAD &&
  [[ -x $R/target/debug/ely-lok-worker && -x $R/target/debug/ely-pdf-worker && -x $R/target/debug/ely-doc ]]
}
ok_gate(){
  passed gate && ok_workspace && [[ $D/bootstrap-gate.exit -nt $R/target/debug/ely-lok-worker ]] &&
  grep -E '^vendor-tests: .* pass on linux$' "$D/bootstrap-gate.log"
}
parallel inputs base_job
stage fork fork
stage runtime runtime_check
if [[ $mode == build ]]; then
  stage openssl inside scripts/build-openssl.sh
  stage mupdf inside scripts/build-mupdf.sh
  stage git inside scripts/build-git.sh
  stage lfs inside scripts/fetch-git-lfs.sh
  stage ocr inside scripts/fetch-tessdata.sh
  stage kernel inside scripts/build-libreoffice.sh
  stage share inside scripts/share-check.sh engines/lo-src
  stage pack pack
  stage compare compare
else
  # The pack has no kernel tree for share-check.sh.
  stage reuse reuse
fi
stage workspace inside cargo build --workspace
stage gate ./testenv scripts/release-tests.sh
