#!/usr/bin/env bash
# The project's rules, as verify runs them.
set -euo pipefail

here=$(cd "$(dirname "$0")/.." && pwd)
exec python3 "$here/scripts/verify.py" --rules "${1:-$here}"
