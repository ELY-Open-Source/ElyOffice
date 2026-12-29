#!/usr/bin/env bash
# Release builds start 02:30 to 09:00, New York time.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
fail() {
  echo "FAIL: $*" >&2
  exit 1
}
for at in 0230 0231 0800 0859; do
  "$root/scripts/release-window.sh" "$at" >/dev/null || fail "$at is refused"
done
for at in 0000 0229 0900 0901 1200 2359; do
  ! "$root/scripts/release-window.sh" "$at" >/dev/null 2>&1 || fail "$at is let through"
done
# Both Mac jobs ask before they build.
python3 - "$root/.github/workflows/release.yml" <<'PY' || fail "a job of release.yml builds without asking"
import re, sys
jobs = re.split(r"(?m)^  (?=macos)", open(sys.argv[1], encoding="utf-8").read())[1:]
sys.exit(not (len(jobs) == 2 and all(-1 < j.find("scripts/release-window.sh") < j.find("scripts/ci.sh") for j in jobs)))
PY
echo "release-window: builds start from 02:30 up to 09:00 in New York; both Mac jobs ask first"
