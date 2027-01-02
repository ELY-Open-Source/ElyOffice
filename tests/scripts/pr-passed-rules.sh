#!/usr/bin/env bash
# pr-passed.sh against made-up runs: which let a commit out.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/bin"
cat >"$work/bin/curl" <<'STUB'
#!/usr/bin/env bash
case ${!#} in
  */workflows/pr.yml/runs\?head_sha=*) cat "$RUNS/runs" ;;
  */actions/runs/*/jobs\?filter=all*) id=${!###*/runs/}; cat "$RUNS/${id%%/*}" ;;
  *) echo "curl stub: unexpected ${!#}" >&2; exit 22 ;;
esac
STUB
chmod +x "$work/bin/curl"
cat >"$work/cases.py" <<'PY'
import json, os, sys

work, sha, before = sys.argv[1], "a" * 40, "b" * 40
ALL = ["checks", "verify (ubuntu-24.04)", "verify (windows-2025)", "verify (macos-15)"]


def jobs(**other):
    """Four passing checks, but for `other`, by place."""
    return [{"name": name, "run_attempt": 1, "conclusion": other.get(f"n{at}", "success")} for at, name in enumerate(ALL)]


def run(event, its, after=before, status="completed", branch="main", head=sha, ended=None, title=None):
    """A run that ended as its checks did, unless `ended` says."""
    ends = {job["conclusion"] for job in its}
    own = next((end for end in ("failure", "timed_out", "cancelled") if end in ends), "success")
    return {"event": event, "status": status, "conclusion": (ended or own) if status == "completed" else None, "head_branch": branch, "head_sha": head, "display_title": title or f"{event} after {after}"}, its


push, hand = "push", "workflow_dispatch"
waits = run(push, jobs(n0=None, n1=None, n2=None), status="queued")
CASES = {
    "yes push passed": [run(push, jobs())],
    "yes push passed once rerun": [run(push, jobs(n1="failure") + [{"name": ALL[1], "run_attempt": 2, "conclusion": "success"}], ended="success")],
    "yes ours wait and the hand run passed": [waits, run(hand, jobs())],
    "yes ours were cancelled and the hand run passed": [run(push, jobs(n0="cancelled", n2="skipped")), run(hand, jobs())],
    "yes the inactive jobs are left aside": [run(push, jobs() + [{"name": "hosted-checks-inactive", "run_attempt": 1, "conclusion": "skipped"}])],
    "no run at all": [],
    "no push failed": [run(push, jobs(n2="failure"))],
    "no push still runs": [run(push, jobs(), status="in_progress")],
    "no check is skipped": [run(push, jobs(n0="skipped"))],
    "no check is missing": [run(push, jobs()[:3])],
    "no later attempt failed": [run(push, jobs() + [{"name": ALL[0], "run_attempt": 2, "conclusion": "failure"}])],
    "no pull request stands for main": [run("pull_request", jobs())],
    "no other branch's push": [run(push, jobs(), branch="b")],
    "no other commit's push": [run(push, jobs(), head="c" * 40)],
    "no hand run without a push": [run(hand, jobs())],
    "no hand run over ours failing": [run(push, jobs(n2="failure")), run(hand, jobs())],
    "no hand run over ours failing, then cancelled": [run(push, jobs(n2="failure") + [{"name": ALL[2], "run_attempt": 2, "conclusion": "cancelled"}], ended="cancelled"), run(hand, jobs())],
    "no hand run over ours timing out": [run(push, jobs(n1="timed_out")), run(hand, jobs())],
    "no hand run against itself": [run(push, jobs(n0="cancelled"), after=sha), run(hand, jobs(), after=sha)],
    "no hand run against another base": [waits, run(hand, jobs(), after="d" * 40)],
    "no run that failed over four green checks": [run(push, jobs(), ended="failure")],
    "no run cancelled over four green checks": [run(push, jobs(), ended="cancelled")],
    "no hand run that failed over four green checks": [waits, run(hand, jobs(), ended="failure")],
    "no hand run over a push that failed and lists no job": [run(push, [], ended="failure"), run(hand, jobs())],
    "no hand run over a push that timed out and lists no job": [run(push, [], ended="timed_out"), run(hand, jobs())],
    "no base from a title that only ends like one": [waits, run(hand, jobs(), title=f"mine after {before}")],
    "no jobs cut short": [run(push, jobs())],
    "no runs cut short": [run(push, jobs())],
    "no hand run while the push's jobs are cut short": [run(push, jobs(n0="cancelled")), run(hand, jobs())],
    "no hand run that failed": [waits, run(hand, jobs(n3="failure"))],
}
for at, (what, runs) in enumerate(CASES.items()):
    folder = os.path.join(work, f"case-{at:02}")
    os.mkdir(folder)
    with open(os.path.join(folder, "what"), "w", newline="\n") as out:
        out.write(what)
    for id, (_, its) in enumerate(runs, 1):
        with open(os.path.join(folder, str(id)), "w") as out:
            json.dump({"total_count": len(its) + 97 * ("jobs" in what and "cut short" in what and id == 1), "jobs": its}, out)
    with open(os.path.join(folder, "runs"), "w") as out:
        json.dump({"total_count": len(runs) + ("runs cut short" in what), "workflow_runs": [dict(told, id=id) for id, (told, _) in enumerate(runs, 1)]}, out)
PY
python3 "$work/cases.py" "$work"
count=0
for at in "$work"/case-*; do
  what=$(cat "$at/what") got=yes
  said=$(RUNS=$at ELY_RELEASE_TOKEN=made-up PATH="$work/bin:$PATH" "$root/scripts/pr-passed.sh" "$(printf 'a%.0s' {1..40})" 2>&1) || got=no
  [ "$got" = "${what%% *}" ] || { echo "FAIL: $what: $got: $said" >&2; exit 1; }
  # A refusal is the gate's own, not a crash.
  [ "$got" = yes ] || grep -q "pr.yml has not passed on" <<<"$said" || { echo "FAIL: $what: $said" >&2; exit 1; }
  ! grep -q Traceback <<<"$said" || { echo "FAIL: $what: $said" >&2; exit 1; }
  count=$((count + 1))
done
echo "PASS: pr-passed.sh takes main's push, or a hand run where ours never failed, in $count cases"
