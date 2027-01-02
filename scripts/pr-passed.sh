#!/usr/bin/env bash
# Usage: pr-passed.sh <commit>; fails unless pr.yml passed on main's push.
set -euo pipefail

sha=${1:?the commit}
: "${ELY_RELEASE_TOKEN:?a GitHub token that reads workflow runs}"
api=https://api.github.com/repos/ELY-Open-Source/ElyOffice/actions
get() { curl -fsS -H "Authorization: Bearer $ELY_RELEASE_TOKEN" -H "Accept: application/vnd.github+json" -H "X-GitHub-Api-Version: 2022-11-28" "$1"; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
get "$api/workflows/pr.yml/runs?head_sha=$sha&per_page=100" >"$work/runs"
ids=$(python3 -c 'import json, sys
for run in json.load(sys.stdin)["workflow_runs"]:
    if run["head_branch"] == "main" and run["event"] in ("push", "workflow_dispatch"):
        print(run["id"])' <"$work/runs" | tr -d '\r')
for id in $ids; do get "$api/runs/$id/jobs?filter=all&per_page=100" >"$work/$id"; done
python3 - "$sha" "$work" <<'PY' || { echo "pr-passed.sh: pr.yml has not passed on $sha; nothing is built or uploaded" >&2; exit 1; }
import json, os, re, sys

sha, work = sys.argv[1:]
CHECKS = {"checks", "verify (ubuntu-24.04)", "verify (windows-2025)", "verify (macos-15)"}


def read(name, key):
    """All of a list; a page that holds only some ends it."""
    with open(os.path.join(work, name), encoding="utf-8") as text:
        said = json.load(text)
    if said["total_count"] != len(said[key]):
        sys.exit(f"pr-passed.sh: {len(said[key])} of {said['total_count']} {key} read; cannot judge")
    return said[key]


def passed(run, jobs):
    """Whether the run, and each check's latest attempt, succeeded."""
    if (run["status"], run["conclusion"]) != ("completed", "success"):
        return False
    last = {}
    for job in sorted(jobs, key=lambda job: job["run_attempt"]):
        last[job["name"]] = job["conclusion"]
    return all(last.get(name) == "success" for name in CHECKS)


def base(run):
    """The commit before the push, as the run's name tells."""
    told = re.fullmatch(run["event"] + r" after ([0-9a-f]{40})", run["display_title"])
    return told and told.group(1)


runs = [run for run in read("runs", "workflow_runs") if run["head_branch"] == "main" and run["head_sha"] == sha]
pushes = [(run, read(str(run["id"]), "jobs")) for run in runs if run["event"] == "push"]
if any(passed(run, jobs) for run, jobs in pushes):
    sys.exit(0)
for run in runs:
    if run["event"] != "workflow_dispatch" or not passed(run, read(str(run["id"]), "jobs")):
        continue
    told = base(run)
    if not told or told == sha or told not in [base(push) for push, _ in pushes]:
        print(f"pr-passed.sh: run {run['id']} by hand compared with {told}, not with what main held before", file=sys.stderr)
    elif any(push["conclusion"] in ("failure", "timed_out") for push, _ in pushes):
        print(f"pr-passed.sh: run {run['id']} by hand cannot stand for a push that failed", file=sys.stderr)
    elif failed := [job["name"] for _, jobs in pushes for job in jobs if job["conclusion"] in ("failure", "timed_out") and job["name"] in CHECKS]:
        print(f"pr-passed.sh: run {run['id']} by hand cannot stand for what failed on the push: {sorted(set(failed))}", file=sys.stderr)
    else:
        sys.exit(0)
sys.exit(1)
PY
