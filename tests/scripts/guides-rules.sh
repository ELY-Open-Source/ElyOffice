#!/usr/bin/env bash
# guides.py and attribution.py fail each broken rule.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fail() {
  echo "FAIL: $*" >&2
  exit 1
}
git init -q "$work"
git -C "$work" config core.autocrlf false
mkdir -p "$work/apps/ely-a/src" "$work/crates/b/src" "$work/packaging"
cp "$root/clippy.toml" "$work/"
mkdir -p "$work/crates/ely-ui/src"
printf '#[allow(clippy::disallowed_methods)]
fn start() {}
' >"$work/crates/ely-ui/src/run.rs"
printf 'fn main() {}
' >"$work/apps/ely-a/src/main.rs"
printf 'doc\tdocx\tElyDoc\n' >"$work/packaging/types.tsv"
guides() {
  git -C "$work" add -A
  said=$(python3 "$root/tests/scripts/guides.py" "$work" 2>&1)
}
guides || fail "a tree within the rules failed: $said"
printf 'fn f(w: &mut Window) { w.on_window_should_close(cx, |_, _| true); }\n' >"$work/crates/b/src/close.rs"
! guides || fail "on_window_should_close passed"
case $said in *"crates/b/src/close.rs"*) ;; *) fail "the closing hook was not named: $said" ;; esac
rm "$work/crates/b/src/close.rs"
printf '#[allow(clippy::disallowed_methods)]
fn main() {}
' >"$work/apps/ely-a/src/main.rs"
! guides || fail "an app allowing a disallowed start passed"
case $said in *"apps/ely-a/src/main.rs: allows"*) ;; *) fail "the bypass was not named: $said" ;; esac
printf 'fn main() {}
' >"$work/apps/ely-a/src/main.rs"
grep -v 'gpui_platform::headless' "$root/clippy.toml" >"$work/clippy.toml"
! guides || fail "a clippy.toml missing an entry passed"
case $said in *"does not bar gpui_platform::headless"*) ;; *) fail "the missing entry was not named: $said" ;; esac
sed 's|^  { path = "gpui_platform::headless"|  # { path = "gpui_platform::headless"|' "$root/clippy.toml" >"$work/clippy.toml"
! guides || fail "a commented-out clippy.toml entry passed"
cp "$root/clippy.toml" "$work/"
printf '#[allow(clippy::all)]
fn main() {}
' >"$work/apps/ely-a/src/main.rs"
! guides || fail "an app allowing clippy::all passed"
printf 'fn main() {}
' >"$work/apps/ely-a/src/main.rs"
printf '#[allow(clippy::disallowed_methods)]
fn start() {}
#[allow(clippy::disallowed_methods)]
fn again() {}
' >"$work/crates/ely-ui/src/run.rs"
! guides || fail "a second allowance in run.rs passed"
printf '#[allow(clippy::disallowed_methods)]
fn start() {}
' >"$work/crates/ely-ui/src/run.rs"
printf 'odt\todt\tLibreOffice Writer\n' >>"$work/packaging/types.tsv"
! guides || fail "a file type naming LibreOffice passed"
case $said in *"names LibreOffice"*) ;; *) fail "LibreOffice was not named: $said" ;; esac
attribution() { said=$(printf '%s\n' "$1" | python3 "$root/tests/scripts/attribution.py" 2>&1); }
attribution $'T1: fix a thing\n\nThe body mentions co-authored-by in passing.' || fail "a plain message failed: $said"
! attribution "" || fail "no messages passed"
for line in "Co-Authored-By: Someone <a@b.c>" "  co-authored-by: x" "Generated with a tool" "🤖 made"; do
  ! attribution $'T2: a change\n\n'"$line" || fail "'$line' passed"
done
echo "PASS: guides.py and attribution.py fail each broken rule"
