#!/usr/bin/env python3
"""Runs one pr.yml job's own commands here, step by step."""
import argparse
import os
import platform
import re
import shutil
import subprocess
import sys
import tempfile

import yaml

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
# Actions whose work the machine has done already.
GIVEN = ("actions/checkout", "actions/setup-node", "actions/cache")
SYSTEMS = {"Linux": "Linux", "Windows": "Windows", "Darwin": "macOS"}
SYSTEM = re.compile(r"runner\.os == '(\w+)'")
EXPRESSION = re.compile(r"\$\{\{\s*(.+?)\s*\}\}")
BASE = "github.event.pull_request.base.sha || github.event.before"


def filled(text, env, token=None):
    """`text`, its expressions filled; an unknown one ends all."""
    known = {"github.workspace": ROOT, "github.token": token, BASE: env.get("PANICS_BASE"), "runner.os": env["RUNNER_OS"]}

    def value(match):
        found = known.get(match.group(1))
        if not found:
            sys.exit(f"pr-steps: no value for {match.group(0)}")
        return found

    return EXPRESSION.sub(value, str(text))


def applies(step, system):
    """Whether the step's `if` holds on `system`."""
    when = step.get("if")
    if when is None:
        return True
    match = SYSTEM.fullmatch(when)
    if not match or match.group(1) not in SYSTEMS.values():
        sys.exit(f"pr-steps: cannot judge if: {when}")
    return match.group(1) == system


def parted(env, system):
    """The environment every step shares, and GitHub's token apart."""
    shared = dict(env, RUNNER_OS=system)
    return shared, shared.pop("GH_TOKEN", None)


def planned(job, system, given):
    """Each step's name, itself, and why it is left out."""
    names = [step.get("name") for step in job["steps"]]
    for name in given:
        if names.count(name) != 1:
            sys.exit(f"pr-steps: {names.count(name)} steps are named {name!r}")
    for step in job["steps"]:
        name = step.get("name") or step.get("uses") or step["run"]
        if "uses" in step:
            if step["uses"].split("@")[0] not in GIVEN:
                sys.exit(f"pr-steps: cannot run {step['uses']}")
            yield name, step, "the machine's own"
        elif not applies(step, system):
            yield name, step, f"not for {system}"
        else:
            yield name, step, "given" if name in given else None


def ran(step, shell, env, token=None):
    """The step's exit code; what it exports stays in `env`."""
    with tempfile.TemporaryDirectory() as work:
        script, exports = os.path.join(work, "step.sh"), os.path.join(work, "env")
        with open(script, "w", encoding="utf-8", newline="\n") as out:
            out.write(filled(step["run"], env))
        open(exports, "w").close()
        here = dict(env, GITHUB_ENV=exports.replace("\\", "/"), **{key: filled(value, env, token) for key, value in step.get("env", {}).items()})
        # As GitHub: pipefail only where a shell is named.
        flags = ["--noprofile", "--norc", "-eo", "pipefail"] if step.get("shell", shell) else ["-e"]
        # From PATH: Windows would find WSL's bash first.
        code = subprocess.run([shutil.which("bash"), *flags, script.replace("\\", "/")], cwd=ROOT, env=here).returncode
        with open(exports, encoding="utf-8") as lines:
            env.update(line.rstrip("\n").split("=", 1) for line in lines if line.strip())
    return code


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("job")
    parser.add_argument("--given", action="append", default=[], help="a step the machine has done")
    parser.add_argument("--list", action="store_true", help="names the steps, runs none")
    args = parser.parse_args()
    with open(os.path.join(ROOT, ".github", "workflows", "pr.yml"), encoding="utf-8") as text:
        job = yaml.safe_load(text)["jobs"][args.job]
    env, token = parted(os.environ, SYSTEMS[platform.system()])
    plan = list(planned(job, env["RUNNER_OS"], args.given))
    if not args.list:
        env.update({key: filled(value, env) for key, value in job.get("env", {}).items()})
    shell = job.get("defaults", {}).get("run", {}).get("shell")
    for name, step, left in plan:
        print(f"== {name}" + (f": left out, {left}" if left else ""), flush=True)
        if not left and not args.list and (code := ran(step, shell, env, token)):
            sys.exit(f"pr-steps: {args.job}: {name}: exit {code}")
    print(f"pr-steps: {args.job}: {sum(not left for *_, left in plan)} steps {'listed' if args.list else 'passed'}")


if __name__ == "__main__":
    main()
