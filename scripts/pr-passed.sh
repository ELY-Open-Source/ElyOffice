#!/usr/bin/env bash
# Usage: pr-passed.sh <commit>; fails unless pr.yml passed on it.
set -euo pipefail

sha=${1:?the commit}
: "${ELY_RELEASE_TOKEN:?a GitHub token that reads workflow runs}"
passed=$(curl -fsS -H "Authorization: Bearer $ELY_RELEASE_TOKEN" -H "Accept: application/vnd.github+json" -H "X-GitHub-Api-Version: 2022-11-28" \
  "https://api.github.com/repos/ELY-Open-Source/ElyOffice/actions/workflows/pr.yml/runs?head_sha=$sha&status=success" |
  python3 -c 'import json, sys; print(json.load(sys.stdin)["total_count"])' | tr -d '\r')
[ "$passed" -ge 1 ] || {
  echo "pr-passed.sh: pr.yml has not passed on $sha; nothing is built or uploaded" >&2
  exit 1
}
