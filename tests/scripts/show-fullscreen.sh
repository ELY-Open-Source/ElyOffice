#!/usr/bin/env bash
# ElyShow: on macOS the show covers menu bar and Dock.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
[ "$(uname)" = Darwin ] || { echo "SKIP: macOS only"; exit 0; }
work=$(mktemp -d)
# Redirected, an app logs to this file alone.
log="$work/home/Library/Application Support/ElyOffice/ely-show/ely.log"
. "$root/tests/scripts/lok-workers.sh"
cleanup() {
  local status=$?
  [ -z "${pid:-}" ] || kill "$pid" 2>/dev/null || true
  [ -z "${pid:-}" ] || wait "$pid" 2>/dev/null || true
  # Its engines write into the folder until they end.
  HOME="$work/home" lok_engines_gone "$log" "$root/target/debug/ely-show" || exit 1
  [ "$status" = 0 ] && rm -rf "$work" || echo "kept $work" >&2
  exit "$status"
}
trap cleanup EXIT
fail() {
  echo "FAIL: $*" >&2
  exit 1
}

cargo build -q -p ely-lok --bin ely-lok-worker --manifest-path "$root/Cargo.toml"
cargo build -q -p ely-show --manifest-path "$root/Cargo.toml"
osascript -e 'tell application "System Events" to get name of first process' >/dev/null 2>&1 ||
  { echo "SKIP: needs Accessibility permission"; exit 0; }
cp "$root/tests/fixtures/office/t.pptx" "$work/deck.pptx"
mkdir -p "$work/home"
HOME="$work/home" ELY_LOG=info ELY_LOCALE=en ELY_NO_DIALOG=1 "$root/target/debug/ely-show" "$work/deck.pptx" >"$work/out" 2>&1 &
pid=$!
# The screen the show fills, in points.
screen=$(swift -e 'import AppKit; let f = NSScreen.screens[0].frame; print(Int(f.width), Int(f.height))')
windows() {
  osascript -e "tell application \"System Events\" to tell (first process whose unix id is $pid)" \
    -e 'set out to ""' \
    -e 'repeat with w in windows' \
    -e 'set {x, y} to position of w' \
    -e 'set {a, b} to size of w' \
    -e 'set out to out & x & " " & y & " " & a & " " & b & linefeed' \
    -e 'end repeat' -e 'return out' -e 'end tell' 2>/dev/null || true
}
# Window names; the owner's name is localized.
bars() {
  swift -e 'import CoreGraphics
let l = CGWindowListCopyWindowInfo(.optionOnScreenOnly, kCGNullWindowID) as! [[String: Any]]
for w in l { if let n = w["kCGWindowName"] as? String, ["Menubar", "Dock"].contains(n) { print(n) } }' | sort -u
}
# Unseen bars would pass; this proves we see them.
before=$(bars)
grep -qx Menubar <<<"$before" || { echo "SKIP: needs Screen Recording permission (no menu bar window seen)"; exit 0; }
# No key is sent to a window that never drew.
ready=
for _ in $(seq 60); do
  grep -qs "lok: first tile drawn" "$log" && [ -n "$(windows)" ] && { ready=1; break; }
  sleep 1
done
[ -n "$ready" ] || fail "no window drew its deck in 60 s: $(tail -5 "$log")"
osascript -e "tell application \"System Events\" to set frontmost of (first process whose unix id is $pid) to true" -e 'delay 1' \
  -e 'tell application "System Events" to key code 96' >/dev/null
for _ in $(seq 20); do
  windows | grep -qx "0 0 $screen" && break
  sleep 1
done
windows | grep -qx "0 0 $screen" || fail "no show window covers the screen ($screen): $(windows | tr '\n' ';')"
# Menu bar and Dock hide; neither draws over the slide.
shown=$(bars)
[ -z "$shown" ] || fail "still on screen over the show: $shown"
osascript -e 'tell application "System Events" to key code 53' >/dev/null
echo "ok: the show covers the whole screen and hides $(echo $before)"
