#!/usr/bin/env bash
# Usage: release-window.sh [HHMM]: may a release build start?
set -euo pipefail

# A machine without the zone answers in UTC.
zone=$(TZ=America/New_York date +%Z)
[ -n "${1:-}" ] || [[ $zone == E[SD]T ]] || {
  echo "release-window.sh: this machine does not know New York's time ($zone)" >&2
  exit 1
}
at=${1:-$(TZ=America/New_York date +%H%M)}
if [ "$((10#$at))" -lt 230 ] || [ "$((10#$at))" -ge 900 ]; then
  echo "release-window.sh: it is $at in New York; release builds start from 02:30 up to 09:00. Rerun this job then." >&2
  exit 1
fi
echo "release-window.sh: $at in New York, inside the window"
