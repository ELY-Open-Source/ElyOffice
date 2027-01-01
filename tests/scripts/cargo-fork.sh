#!/usr/bin/env bash
# cargo-fork.sh: which huacnlee/cargo a machine keeps.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
fail() {
  echo "FAIL: $*" >&2
  exit 1
}
. "$root/scripts/cargo-fork.sh"
line() { echo "cargo 1.102.0 ($1 $2) (huacnlee/cargo$3, https://huacnlee.github.io/cargo/)"; }
fork_fits "$(line "${fork_rev:0:9}" "$fork_date" '')" || fail "the pinned one, built here"
fork_fits "$(line "${fork_rev:0:9}" "$fork_date" ' 0.103.0-6')" || fail "the pinned one, downloaded"
fork_fits "$(line abcdef012 2999-01-01 ' 9.0.0')" || fail "a newer one would be replaced"
! fork_fits "$(line abcdef012 "$fork_date" '')" || fail "another of the same day counts"
! fork_fits "$(line 15a936eac 2026-12-23 ' 0.103.0-5')" || fail "an older one counts"
! fork_fits 'cargo 1.100.1 (abcdef012 2999-01-01)' || fail "the standard cargo counts"
! fork_fits '' || fail "no cargo counts"
# One version everywhere: Windows downloads what Linux builds.
grep -q "/v$fork_version/cargo-$fork_version-x86_64-pc-windows-msvc.zip\$" "$root/packaging/windows/machine/tools.tsv" ||
  fail "tools.tsv downloads another version than $fork_version"
# The Windows script's rust stage, its programs all stand-ins.
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export root work bin=$work/cargo/bin stop half
pinned=$(line "${fork_rev:0:9}" "$fork_date" '')
newer=$(line abcdef012 2999-01-01 ' 9.0.0')
older=$(line 15a936eac 2026-12-23 '')
cat >"$work/cut.sh" <<'CUT'
# Step $stop never ends: before it, or half done.
step() { echo "${1:-step}" >>"$work/steps"; [ "$(wc -l <"$work/steps")" -ne "$stop" ]; }
put() {
  step put || {
    # cp gives even half a file its mode.
    [ -z "$half" ] || { head -c 9 "$1" >"$2" && chmod +x "$2"; }
    exit 9
  }
  command cp "$1" "$2"
}
CUT
says() { printf '#!/usr/bin/env bash\necho "%s"\n' "$1"; }
mkdir "$work/kit"
says "$pinned" >"$work/kit/pinned"
# One program under every name, as rustup's is.
cat >"$work/kit/rustup" <<'FAKE'
#!/usr/bin/env bash
. "$work/cut.sh"
name=$(basename "$0" .exe)
case $name:$1 in
  rustup:--version) echo rustup ;;
  rustup:*) step || exit 9; [ "$1" != toolchain ] || : >"$work/toolchain" ;;
  # It fetches a toolchain it lacks, and so always answers.
  rustc:*) echo "rustc 1.100.1 (x)" ;;
  *) [ -e "$work/toolchain" ] && echo "$name" ;;
esac
FAKE
names='rustc rustdoc rustfmt cargo-fmt cargo-clippy clippy-driver'
cat >"$work/kit/init" <<FAKE
#!/usr/bin/env bash
set -e
. "$work/cut.sh"
put "$work/kit/rustup" "$bin/rustup.exe"
for name in $names cargo; do step || exit 9; ln -f "$bin/rustup.exe" "$bin/\$name.exe"; done
step || exit 9
: >"$work/toolchain"
FAKE
chmod +x "$work"/kit/*
{
  echo 'set -euo pipefail; . "$work/cut.sh"; . "$root/scripts/cargo-fork.sh"; T=$work W=$work channel=1.100.1'
  sed -n '/^forked()/p; /^ok_rust()/p; /^rust() {/,/^}/p' "$root/scripts/machine-windows.sh"
  cat <<'FAKES'
python() { put "$work/kit/pinned" "$work/inputs/cargo/cargo.exe"; }
cp() { put "$@"; }
mv() { step || exit 9; command mv "$@"; }
# Another Rust on PATH answers for none of it.
rustc() { echo "rustc $channel (x)"; }
cargo() { "$work/kit/pinned"; }
rustfmt() { :; }
clippy-driver() { :; }
rust
FAKES
} >"$work/stage.sh"
machine() { # the cargo it starts with, or none; a name rustup lacks
  rm -rf "$work/cargo" "$work/inputs" "$work/toolchain"
  mkdir -p "$bin" "$work/inputs/cargo"
  cp "$work/kit/init" "$work/inputs/rustup-init.exe"
  [ -n "$1" ] || return 0
  cp "$work/kit/rustup" "$bin/rustup.exe"
  for name in $names; do ln "$bin/rustup.exe" "$bin/$name.exe"; done
  [ -z "${2:-}" ] || rm "$bin/$2.exe"
  says "$1" >"$bin/cargo.exe"
  chmod +x "$bin/cargo.exe"
  # An older toolchain runs; its parts are asked for anew.
  : >"$work/toolchain"
}
run() { stop=$1 half=$2; : >"$work/steps"; bash "$work/stage.sh" >"$work/log" 2>&1; }
made() { # what, the cargo before, the cargo after; a name rustup lacks
  local at how steps
  machine "$2" "${4:-}"
  run 0 '' || fail "$1: the stage failed: $(cat "$work/log")"
  mapfile -t steps <"$work/steps"
  # Cut before each step and within each write.
  for how in '' half; do
    for at in $(seq "${#steps[@]}"); do
      [ -z "$how" ] || [ "${steps[at - 1]}" = put ] || continue
      machine "$2" "${4:-}"
      ! run "$at" "$how" || fail "$1: step $at was not cut"
      run 0 '' || fail "$1, cut ${how:-before} at step $at: the next run failed: $(cat "$work/log")"
      [ "$("$bin/cargo.exe")" = "$3" ] || fail "$1, cut ${how:-before} at step $at: cargo is $("$bin/cargo.exe")"
      cmp -s "$bin/rustup.exe" "$work/kit/rustup" || fail "$1, cut ${how:-before} at step $at: rustup is not whole"
      [ ! -e "$bin/cargo.new.exe" ] || fail "$1, cut ${how:-before} at step $at: cargo.new.exe stays"
    done
  done
}
made "an empty machine" '' "$pinned"
made "a newer fork" "$newer" "$newer"
made "an older fork" "$older" "$pinned"
made "rustup cut short of its last name" "$older" "$pinned" clippy-driver
# A working rustfmt of its own stays, and the fork.
machine "$newer"
rm "$bin/rustfmt.exe"
says 'rustfmt of its own' >"$bin/rustfmt.exe"
chmod +x "$bin/rustfmt.exe"
run 0 '' || fail "a rustfmt of its own: the stage failed: $(cat "$work/log")"
[ "$("$bin/rustfmt.exe")" = 'rustfmt of its own' ] || fail "another's rustfmt was replaced"
[ "$("$bin/cargo.exe")" = "$newer" ] || fail "a rustfmt of its own costs the newer fork"
printf '#!/usr/bin/env bash\nexit 1\n' >"$bin/rustfmt.exe"
! run 0 '' || fail "a broken rustfmt passed"
grep -qF "$bin/rustfmt.exe is not rustup's" "$work/log" || fail "the broken rustfmt is not named: $(cat "$work/log")"
[ "$("$bin/cargo.exe")" = "$newer" ] || fail "a broken rustfmt costs the newer fork"
machine "$older"
rustup_whole "$bin" .exe >/dev/null || fail "a whole rustup counts as cut short"
rm "$bin"/{rustc,rustdoc,rustfmt,cargo-fmt,cargo-clippy,clippy-driver}.exe
! rustup_whole "$bin" .exe >/dev/null 2>&1 || fail "rustup alone counts as whole"

# python3.exe, beside a Python that is another's.
eval "$(sed -n '/^python3_beside() {/,/^}/p' "$root/scripts/machine-windows.sh")"
py=$work/py
mkdir "$py"
says python >"$py/python.exe"
chmod +x "$py/python.exe"
python3_beside "$py" >/dev/null || fail "no python3.exe was made"
cmp -s "$py/python.exe" "$py/python3.exe" || fail "python3.exe is not python.exe"
says 'another that works' >"$py/python3.exe"
python3_beside "$py" >/dev/null || fail "a working python3.exe was refused"
grep -q 'another that works' "$py/python3.exe" || fail "another's python3.exe was replaced"
printf '#!/usr/bin/env bash\nexit 1\n' >"$py/python3.exe"
cp "$py/python3.exe" "$work/was"
! (fail() { echo "$*"; exit 1; }; python3_beside "$py") >"$work/log" || fail "a python3.exe that does not work passed"
grep -qF "$py/python3.exe" "$work/log" || fail "the broken python3.exe is not named"
cmp -s "$py/python3.exe" "$work/was" || fail "a broken python3.exe was replaced, not named"
[ "$(ls "$py" | wc -l)" = 2 ] || fail "something else stays: $(ls "$py")"
echo "cargo-fork.sh: an older fork is replaced, a newer one kept"
