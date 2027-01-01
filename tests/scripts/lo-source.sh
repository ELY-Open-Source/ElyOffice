#!/usr/bin/env bash
# build-libreoffice.sh's source: whole again after a run cut short.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
fail() {
  echo "FAIL: $*" >&2
  exit 1
}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for name in $(compgen -e | grep '^GIT_' || true); do unset "$name"; done
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=$work/gitconfig
git config --global user.name t
git config --global user.email t@example.invalid
git config --global init.defaultBranch main
git config --global uploadpack.allowAnySHA1InWant true
git config --global protocol.file.allow always
git config --global core.autocrlf false
# Small repositories stand for LibreOffice's two.
git init -q "$work/words"
echo word >"$work/words/list"
git -C "$work/words" add . && git -C "$work/words" commit -qm words
git init -q "$work/core"
seq 2000 >"$work/core/big.cxx"
printf '/workdir\n' >"$work/core/.gitignore"
git -C "$work/core" submodule add -q "$work/words" dictionaries
git -C "$work/core" add . && git -C "$work/core" commit -qm core
pin=$(git -C "$work/core" rev-parse HEAD)
git config --global "url.$work/core.insteadOf" https://github.com/LibreOffice/core.git
git config --global "url.$work/words.insteadOf" https://github.com/LibreOffice/dictionaries.git

at=$work/ely src=$work/ely/engines/lo-src
mkdir -p "$at/scripts" "$at/patches/libreoffice" "$work/bin"
printf -- '--- /dev/null\n+++ b/added.cxx\n@@ -0,0 +1 @@\n+whole\n' >"$at/patches/libreoffice/0001-added.patch"
cp "$root/scripts/build-libreoffice.sh" "$at/scripts/"
echo "fetch libreoffice-core url $pin" >"$at/scripts/fetch-references.sh"
printf '#!/usr/bin/env bash\n' >"$at/scripts/lo-configured.sh"
# The source is ready here; no kernel is built.
printf '#!/usr/bin/env bash\necho ready\nexit 42\n' >"$at/scripts/apply-lo-patches.sh"
printf '#!/usr/bin/env bash\necho Linux\n' >"$work/bin/uname"
chmod +x "$at"/scripts/*.sh "$work/bin/uname"
ready() {
  local code=0
  PATH=$work/bin:$PATH "$at/scripts/build-libreoffice.sh" >"$work/log" 2>&1 || code=$?
  [ "$code" = 42 ] || fail "$1: exit $code: $(cat "$work/log")"
}
same() { cmp -s "$work/core/big.cxx" "$src/big.cxx" || fail "$1: big.cxx is not the commit's"; }

ready "a new tree"
same "a new tree"
head -c 100 "$work/core/big.cxx" >"$src/big.cxx"
ready "a file cut short"
same "a file cut short"
mkdir "$src/workdir"
echo mine >"$src/note"
# A patch's file stays behind, alone or with a loss.
for lost in '' big.cxx; do
  echo half >"$src/added.cxx"
  [ -z "$lost" ] || rm "$src/$lost"
  ready "a patch's file left behind${lost:+, $lost missing}"
  same "a patch's file left behind"
  [ ! -e "$src/added.cxx" ] || fail "a patch's file outlives its run${lost:+, $lost missing}"
done
[ -d "$src/workdir" ] && [ "$(cat "$src/note")" = mine ] || fail "a file no patch makes is gone"
stops() { # what it must say
  if PATH=$work/bin:$PATH "$at/scripts/build-libreoffice.sh" >"$work/log" 2>&1; then fail "went on: $1"; fi
  grep -q -- "$1" "$work/log" || fail "no word on \"$1\": $(cat "$work/log")"
}
: >"$src/.git/index.lock"
stops index.lock
[ -e "$src/.git/index.lock" ] || fail "another Git's lock is gone"
rm "$src/.git/index.lock"
# Another commit's tree is left as it stands.
git -C "$src" commit -q --allow-empty -m other
echo edited >>"$src/big.cxx"
echo half >"$src/added.cxx"
git -C "$src" status --porcelain >"$work/was"
git -C "$src" ls-files -s >>"$work/was"
stops "not at $pin"
{ git -C "$src" status --porcelain; git -C "$src" ls-files -s; } | cmp -s - "$work/was" || fail "another commit's tree was changed"
rm "$src/added.cxx"
git -C "$src" reset -q --hard "$pin"
# A configured tree is the builder's; nothing is put back.
touch "$src/config_host.mk"
echo patched >>"$src/big.cxx"
ready "a configured tree"
[ "$(tail -1 "$src/big.cxx")" = patched ] || fail "a configured tree lost a patch"
rm "$src/big.cxx"
stops 'repair it, or delete the tree'
echo "build-libreoffice.sh: the source is whole again after a run cut short"
