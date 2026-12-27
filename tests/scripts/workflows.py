#!/usr/bin/env python3
"""Workflows: releases gated and apart; pull requests off our machines."""
import copy
import os
import re
import sys

try:
    import yaml
except ImportError:
    print("SKIP: no PyYAML")
    sys.exit(0)

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
# The runners pull requests may use: GitHub's, by name.
HOSTED = "ubuntu-24.04"
VERIFY_HOSTS = ["ubuntu-24.04", "windows-2025", "macos-15"]
VERIFY_CALL = re.compile(r"\s*(?:xvfb-run -a )?python3? scripts/verify\.py\s*")
ENGINE_LIST = "tests/engine-crates.txt"
# Checks' one cargo test line, excluding the shared list.
NO_ENGINE_TESTS = "ELY_GIT=$(command -v git) cargo test --workspace $(awk '!/^#/ && NF {print \"--exclude\", $1}' " + ENGINE_LIST + ")"
# The release jobs; publish.yml uploads what the clouds build.
RELEASES = {"macos", "macos-intel"}
BASE = "${{ github.event.pull_request.base.sha || github.event.before }}"
PANICS_CALL = 'git fetch -q --depth 1 origin "$PANICS_BASE" && python3 scripts/panics.py'
# Each release job's one ci.sh line, whole.
TAG = '"${{ github.ref_name }}"'
RELEASE_CALLS = {
    "macos": f'/opt/homebrew/bin/bash "$dir/scripts/ci.sh" macos {TAG}',
    "macos-intel": f'arch -x86_64 /Users/zacharyzhang/ely-share/bash-x86_64/bin/bash "$dir/scripts/ci.sh" macos {TAG}',
}


def read(*parts):
    with open(os.path.join(ROOT, *parts), encoding="utf-8") as f:
        return f.read()


def runs(job):
    return " ".join(step.get("run", "") for step in job["steps"])


def lines(job, word):
    """Each step's command lines naming `word`, stripped."""
    return [line.strip() for step in job.get("steps", []) for line in step.get("run", "").splitlines() if word in line]


# Only a plain line installs: no shell syntax to misread.
INSTALL = re.compile(r"\s*(?:sudo\s+)?apt(?:-get)?\s+install((?:\s+-[a-z]+)*)((?:\s+[a-z0-9][a-z0-9.+-]*)+)\s*")


def installed(job):
    """Packages on plain `[sudo] apt-get install` lines."""
    packages = set()
    for step in job["steps"]:
        for line in step.get("run", "").splitlines():
            match = INSTALL.fullmatch(line)
            if match:
                packages.update(match.group(2).split())
    return packages


def pr_faults(jobs, libraries):
    faults = []
    if sorted(jobs) != ["checks", "verify"]:
        faults.append(f"pr jobs are {sorted(jobs)}, not checks and verify")
    for name, job in jobs.items():
        missing = sorted(set(libraries) - installed(job))
        if missing:
            faults.append(f"pr {name} lacks README's {missing} on a plain apt-get install line")
    verify = jobs.get("verify", {})
    matrix = verify.get("strategy", {}).get("matrix", {})
    if verify.get("runs-on") != "${{ matrix.os }}" or matrix != {"os": VERIFY_HOSTS}:
        faults.append(f"pr verify runs on {verify.get('runs-on')!r} over {matrix!r}, not GitHub's {VERIFY_HOSTS}")
    calls = lines(verify, "verify.py")
    if not calls or not all(VERIFY_CALL.fullmatch(line) for line in calls):
        faults.append(f"pr verify does not run scripts/verify.py as a plain command: {calls!r}")
    tests = lines(jobs.get("checks", {}), "cargo test")
    if not tests or any(line != NO_ENGINE_TESTS for line in tests):
        faults.append(f"pr checks does not take its excluded packages from {ENGINE_LIST}: {tests!r}")
    for name, job in jobs.items():
        if name == "verify":
            continue
        if job.get("runs-on") != HOSTED:
            faults.append(f"pr {name} runs on {job.get('runs-on')!r}, not GitHub's {HOSTED}")
        env = job.get("env", {})
        if env.get("ELY_REQUIRE_ENGINES") != "1":
            faults.append(f"pr {name} lets missing engines skip")
        panics = lines(job, "panics.py")
        if env.get("PANICS_BASE") != BASE or not panics or any(line != PANICS_CALL for line in panics):
            faults.append(f"pr {name} counts panics against the change itself: {panics!r}")
    return faults


def fleet_faults(jobs):
    faults = []
    if set(jobs) != RELEASES:
        faults.append(f"release jobs are {sorted(jobs)}, not {sorted(RELEASES)}")
    for name, job in jobs.items():
        runner = job.get("runs-on")
        if not isinstance(runner, list) or "self-hosted" not in runner:
            faults.append(f"release {name} runs on {runner!r}, not our own machine")
    return faults


failed = []
jobs = yaml.safe_load(read(".github", "workflows", "release.yml"))["jobs"]
failed += fleet_faults(jobs)
bad = copy.deepcopy(jobs)
bad["macos"]["runs-on"] = "macos-15"
if not fleet_faults(bad):
    failed.append("release macos on GitHub's host passes")
bad = copy.deepcopy(jobs)
bad["windows"] = copy.deepcopy(bad["macos"])
if not fleet_faults(bad):
    failed.append("a third release job passes")


def call_faults(jobs):
    faults = []
    for name, job in jobs.items():
        calls = lines(job, "scripts/ci.sh")
        if not calls or any(line != RELEASE_CALLS.get(name) for line in calls):
            faults.append(f"release {name} releases without scripts/ci.sh and its tests: {calls!r}")
    return faults


failed += call_faults(jobs)
for name in RELEASES:
    for how, swap in {"only in a comment": lambda run, call: run.replace(call, f"true # {call}"),
                      "echoed": lambda run, call: run.replace(call, f"echo {call}"),
                      "beside a second call": lambda run, call: run.replace(call, f'{call}\n"$dir/scripts/ci.sh" linux {TAG}')}.items():
        bad = copy.deepcopy(jobs)
        for step in bad[name]["steps"]:
            if "run" in step:
                step["run"] = swap(step["run"], RELEASE_CALLS[name])
        if bad == jobs:
            failed.append("a counterexample changed nothing")
        if not call_faults(bad):
            failed.append(f"release {name} with ci.sh {how} passes")
for name, job in jobs.items():
    if "needs" in job:
        failed.append(f"release {name} waits for {job['needs']}: one platform's failure stops another")
# macOS jobs start ci.sh under bash 5, never 3.2.
MAC_CI = {
    "macos": '/opt/homebrew/bin/bash "$dir/scripts/ci.sh"',
    "macos-intel": 'arch -x86_64 /Users/zacharyzhang/ely-share/bash-x86_64/bin/bash "$dir/scripts/ci.sh"',
}


def mac_faults(jobs):
    faults = []
    for name, call in MAC_CI.items():
        lines = [line.strip() for line in runs(jobs[name]).splitlines()]
        if not any(line.startswith(call + " ") for line in lines):
            faults.append(f"release {name} starts ci.sh without its bash 5 ({call})")
    return faults


failed += mac_faults(jobs)
for name, call in MAC_CI.items():
    bash = call.split(' "$dir')[0]
    for how, bad_call in {
        "under /bin/bash": call.replace(bash.split()[-1], "/bin/bash"),
        "by its shebang": '"$dir/scripts/ci.sh"',
        "only in a comment": f"true\n# {call}",
    }.items():
        bad = copy.deepcopy(jobs)
        for step in bad[name]["steps"]:
            if "run" in step:
                step["run"] = step["run"].replace(call, bad_call)
        if bad == jobs:
            failed.append("a counterexample changed nothing")
        if not mac_faults(bad):
            failed.append(f"release {name} starting ci.sh {how} passes")


PUBLISH_CALL = '/opt/homebrew/bin/bash "$dir/scripts/upload.sh" "$OS" "$TAG" "$COMMIT" "$HOME/ely-ci/incoming/$TAG/$OS" "$SUMS"'


# Only arm64: source.sh, run for x86_64, wants a clean tree.
UPLOADER = '[ "$OS" != linux-arm64 ] || git -C "$dir" checkout "$GITHUB_SHA" -- scripts/upload.sh'


def folders(job):
    """The checkouts a job works in."""
    return {line for line in lines(job, "dir=") if line.startswith("dir=")}


def publish_faults(flow):
    """Started by hand, on the signing Mac, own checkout."""
    faults = []
    # YAML 1.1 reads the key `on` as true.
    if list(flow[True]) != ["workflow_dispatch"]:
        faults.append(f"publish starts on {list(flow[True])}, not by hand alone")
    if list(flow["jobs"]) != ["publish"] or flow["jobs"]["publish"].get("runs-on") != ["self-hosted", "macos-signing"]:
        faults.append("publish is not one job on the signing Mac")
        return faults
    job = flow["jobs"]["publish"]
    if "${{" in runs(job):
        faults.append("publish puts an expression into its script")
    if lines(job, "upload.sh") != [UPLOADER, PUBLISH_CALL]:
        faults.append(f"publish does not take its own upload.sh for arm64 alone, then call it once, whole: {lines(job, 'upload.sh')!r}")
    # upload.sh empties dist, where macOS keeps its packages.
    taken = set().union(*(folders(release) for release in jobs.values()))
    if len(folders(job)) != 1 or folders(job) & taken:
        faults.append(f"publish works in {sorted(folders(job))}, not a checkout of its own")
    return faults


publish = yaml.safe_load(read(".github", "workflows", "publish.yml"))
failed += publish_faults(publish)
for how, change in {
    "started by a push": lambda flow: flow[True].update(push={"branches": ["main"]}),
    "on GitHub's host": lambda flow: flow["jobs"]["publish"].update({"runs-on": "macos-15"}),
    "with an input in its script": lambda flow: flow["jobs"]["publish"]["steps"][0].update(run=flow["jobs"]["publish"]["steps"][0]["run"] + "\necho ${{ inputs.tag }}"),
    "in a release job's checkout": lambda flow: flow["jobs"]["publish"]["steps"][0].update(run=re.sub("^dir=.*$", "dir=$HOME/ely-ci/ElyOffice", flow["jobs"]["publish"]["steps"][0]["run"], flags=re.M)),
    "with its own upload.sh for every platform": lambda flow: flow["jobs"]["publish"]["steps"][0].update(run=flow["jobs"]["publish"]["steps"][0]["run"].replace(UPLOADER, UPLOADER.split(" || ")[1])),
    "with the tag's upload.sh": lambda flow: flow["jobs"]["publish"]["steps"][0].update(run=flow["jobs"]["publish"]["steps"][0]["run"].replace(UPLOADER, "true")),
    "without upload.sh": lambda flow: flow["jobs"]["publish"]["steps"][0].update(run="true"),
    "with a second job": lambda flow: flow["jobs"].update(other=copy.deepcopy(flow["jobs"]["publish"])),
}.items():
    bad = copy.deepcopy(publish)
    change(bad)
    if not publish_faults(bad):
        failed.append(f"publish {how} passes")

ci = read("scripts", "ci.sh")
gate, package = ci.find("\nscripts/release-tests.sh\n"), ci.find("\ndist=$root/dist\n")
if gate < 0 or package < 0 or gate > package:
    failed.append("ci.sh does not run scripts/release-tests.sh before packaging")

pr = yaml.safe_load(read(".github", "workflows", "pr.yml"))["jobs"]
libraries = re.findall(r"\blib\S+-dev\b", re.search(r"^sudo apt install .*$", read("README.md"), re.M).group(0))
failed += pr_faults(pr, libraries)

# Each must be caught: our labels, expressions, groups, comments.
name = "checks"
for runner in ["ely-windows", ["self-hosted"], "${{ matrix.os }}", {"group": "ours"}, ["ubuntu-24.04", "ely"]]:
    bad = copy.deepcopy(pr)
    bad[name]["runs-on"] = runner
    if not pr_faults(bad, libraries):
        failed.append(f"runs-on {runner!r} passes")
for key, value in [("os", VERIFY_HOSTS + ["self-hosted"]), ("os", ["ely-windows", "macos-15"]), ("os", VERIFY_HOSTS[:2]),
                   ("include", [{"os": "ely-windows"}]), ("exclude", [{"os": "macos-15"}])]:
    bad = copy.deepcopy(pr)
    bad["verify"]["strategy"]["matrix"][key] = value
    if not pr_faults(bad, libraries):
        failed.append(f"pr verify with matrix {key} {value!r} passes")
bad = copy.deepcopy(pr)
bad["verify"]["runs-on"] = "ely-windows"
if not pr_faults(bad, libraries):
    failed.append("pr verify on our own machine passes")
for how, swap in {"left out": lambda run: "true", "only in a comment": lambda run: "# python3 scripts/verify.py" + chr(10) + "true",
                  "echoed": lambda run: run.replace("python3 scripts/verify.py", "echo python3 scripts/verify.py")}.items():
    bad = copy.deepcopy(pr)
    for step in bad["verify"]["steps"]:
        if "verify.py" in step.get("run", ""):
            step["run"] = swap(step["run"])
    if bad == pr:
        failed.append("a counterexample changed nothing")
    if not pr_faults(bad, libraries):
        failed.append(f"pr verify with scripts/verify.py {how} passes")
FIXED = "cargo test --workspace --exclude ely-lok"
for how, swap in {
    "named in a comment": lambda run: f"# cargo test uses {ENGINE_LIST}\n{FIXED}",
    "echoed": lambda run: f"echo {run}\n{FIXED}",
    "beside a fixed list": lambda run: f"{run}\n{FIXED}",
    "named in a trailing comment": lambda run: f"{FIXED} # {ENGINE_LIST}",
}.items():
    bad = copy.deepcopy(pr)
    for step in bad["checks"]["steps"]:
        if step.get("run", "").strip() == NO_ENGINE_TESTS:
            step["run"] = swap(step["run"])
    if bad == pr:
        failed.append("a counterexample changed nothing")
    if not pr_faults(bad, libraries):
        failed.append(f"pr checks with its list {how} passes")
bad = copy.deepcopy(pr)
bad["deploy"] = copy.deepcopy(bad["checks"])
if not pr_faults(bad, libraries):
    failed.append("a third pr job passes")
lib = libraries[0]
moves = {
    "only in a comment": lambda run: run.replace(f" {lib}", "") + f"\n# {lib}",
    "after &&": lambda run: re.sub(f" {lib}(.*)", rf"\1 && echo {lib}", run),
    "after ;": lambda run: re.sub(f" {lib}(.*)", rf"\1; echo {lib}", run),
    "piped on": lambda run: re.sub(f" {lib}(.*)", rf"\1 | tee {lib}", run),
    "in an echoed install": lambda run: re.sub(f"^(.*install.* {lib}.*)$", r"echo \1", run, flags=re.M),
    "behind a quoted ;": lambda run: re.sub(f"^(.*install.* {lib}.*)$", r'echo ";" \1', run, flags=re.M),
    "under sudo -l": lambda run: re.sub(f"^(\\s*)sudo (.*install.* {lib}.*)$", r"\1sudo -l \2", run, flags=re.M),
}


def moved(move):
    """The pr jobs with `lib`'s install line changed by `move`."""
    bad = copy.deepcopy(pr)
    for step in bad[name]["steps"]:
        if "run" in step and lib in step["run"]:
            step["run"] = move(step["run"])
    if bad == pr:
        failed.append("a counterexample changed nothing")
    return bad


for how, move in moves.items():
    if not pr_faults(moved(move), libraries):
        failed.append(f"{lib} {how} passes")
# apt itself installs as apt-get does.
if pr_faults(moved(lambda run: run.replace("apt-get install", "apt install")), libraries):
    failed.append("apt install is taken for missing libraries")
bad = copy.deepcopy(pr)
del bad[name]["env"]["PANICS_BASE"]
if not pr_faults(bad, libraries):
    failed.append("panics counted against HEAD passes")
for how, swap in {"only in a comment": lambda run: f"true # {PANICS_CALL}", "echoed": lambda run: f"echo {PANICS_CALL}",
                  "beside a second call": lambda run: f"{PANICS_CALL}\npython3 scripts/panics.py"}.items():
    bad = copy.deepcopy(pr)
    for step in bad[name]["steps"]:
        if step.get("run", "").strip() == PANICS_CALL:
            step["run"] = swap(step["run"])
    if bad == pr:
        failed.append("a counterexample changed nothing")
    if not pr_faults(bad, libraries):
        failed.append(f"pr checks with panics.py {how} passes")

if failed:
    sys.exit("FAIL: " + "; ".join(failed))
print(f"PASS: {len(jobs)} release jobs stand alone behind the test gate, macOS under bash 5, all on our own machines; "
      "publish runs by hand on the signing Mac; "
      f"pr checks stays on {HOSTED}, installs README's libraries and counts panics against the base; "
      f"pr verify runs scripts/verify.py on {', '.join(VERIFY_HOSTS)}")
