#!/usr/bin/env python3
"""pr-steps.py runs pr.yml's commands, ending at what it cannot judge."""
import importlib.util
import os
import sys

try:
    import yaml
except ImportError:
    print("SKIP: no PyYAML")
    sys.exit(0)

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
spec = importlib.util.spec_from_file_location("pr_steps", os.path.join(ROOT, "scripts", "pr-steps.py"))
steps = importlib.util.module_from_spec(spec)
spec.loader.exec_module(steps)
failed = []


def check(what, holds):
    if not holds:
        failed.append(what)


def ends(what, call):
    try:
        call()
    except SystemExit as stop:
        return check(what, stop.code)
    failed.append(what)


with open(os.path.join(ROOT, ".github", "workflows", "pr.yml"), encoding="utf-8") as text:
    jobs = yaml.safe_load(text)["jobs"]
ENV = {"RUNNER_OS": "Linux", "PANICS_BASE": "b"}
for name in ("checks", "verify"):
    job = jobs[name]
    for system in ("Linux", "Windows"):
        left = {title: why for title, _, why in steps.planned(job, system, [])}
        runs = [step.get("name") or step["run"] for step in job["steps"] if "run" in step and step.get("if") in (None, f"runner.os == '{system}'")]
        check(f"{name} on {system} leaves out a command", [title for title, why in left.items() if not why] == runs)
    for value in [*job.get("env", {}).values(), *(v for step in job["steps"] for v in [step.get("run", ""), *step.get("env", {}).values()])]:
        steps.filled(value, ENV, "t")
ends("an unknown expression runs", lambda: steps.filled("${{ secrets.KEY }}", ENV))
ends("a missing token runs", lambda: steps.filled("${{ github.token }}", ENV))
ends("an expression without spaces runs as written", lambda: steps.filled("${{secrets.KEY}}", ENV))
ends("an unknown condition runs", lambda: steps.applies({"if": "always()"}, "Linux"))
ends("an unknown system is left out in silence", lambda: steps.applies({"if": "runner.os == 'Linus'"}, "Linux"))
ends("one given name leaves out two steps", lambda: list(steps.planned({"steps": [{"name": "a", "run": "b"}] * 2}, "Linux", ["a"])))
ends("an unknown action passes", lambda: list(steps.planned({"steps": [{"uses": "some/action@v1"}]}, "Linux", [])))
ends("a given step pr.yml lacks passes", lambda: list(steps.planned(jobs["verify"], "Linux", ["nothing"])))
env, token = steps.parted(dict(os.environ, **ENV, GH_TOKEN="made-up"), "Linux")
check("a failing line passes", steps.ran({"run": "false\ntrue"}, None, env) == 1)
check("a broken pipe passes under bash", steps.ran({"run": "false | cat", "shell": "bash"}, None, env) == 1)
check("a step cannot export", steps.ran({"run": 'echo "ELY_TOLD=yes" >>"$GITHUB_ENV"'}, None, env) == 0 and env.get("ELY_TOLD") == "yes")

told = {"run": '[ "$T" = made-up ]', "env": {"T": "${{ github.token }}"}}
check("the step that names the token lacks it", steps.ran(told, None, env, token) == 0)
check("another step sees the token", steps.ran({"run": '[ -z "${GH_TOKEN+set}" ] && ! env | grep -q made-up'}, None, env, token) == 0)

if failed:
    sys.exit("FAIL: " + "; ".join(failed))
print("PASS: pr-steps.py runs every command of pr.yml and stops at what it cannot judge")
