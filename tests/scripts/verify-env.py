#!/usr/bin/env python3
"""verify's test and run steps under callers' settings."""
import contextlib
import importlib.util
import io
import json
import os
import subprocess
import sys
import tempfile
import types
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# Only these reach the log.
LOGGED = ("PKG_CONFIG_PATH", "ELY_GIT", "RUST_TEST_THREADS", "ELY_REQUIRE_ENGINES", "ELY_PDF_WORKER", "ELY_LOK_WORKER", "CARGO_BUILD_GC_MAX_SIZE", "CARGO_BUILD_GC_ENABLED", "CARGO_SHARE_WORKSPACE_UNITS", "SSH_ASKPASS", "GIT_ASKPASS", "CARGO_BUILD_JOBS")
# Each case sets these itself.
OWN = ("ELY_GIT", "ELY_PDF_WORKER", "ELY_LOK_WORKER", "ELY_LOK_DIR", "ELY_REQUIRE_ENGINES", "CARGO_BUILD_GC_MAX_SIZE", "CARGO_BUILD_GC_ENABLED", "CARGO_SHARE_WORKSPACE_UNITS", "CARGO_BUILD_JOBS")
CARGO = r'''
import json, os, sys
args = sys.argv[1:]
with open(os.environ["FAKE_LOG"], "a", encoding="utf-8") as log:
    log.write(json.dumps({"args": args, "env": {key: os.environ.get(key) for key in LOGGED}}) + "\n")
if args[0] == "build":
    package = args[args.index("-p") + 1].split("@")[0]
    if package == os.environ.get("FAKE_FAIL"):
        sys.exit(101)
    binary = "ely-lok-worker" if package == "ely-lok" else package
    print(json.dumps({"reason": "compiler-artifact", "target": {"name": binary}, "executable": f"/built/{binary}"}))
else:
    print("test result: ok. 1 passed; 0 failed; 0 ignored")
'''


def stand_in(bin_dir: Path) -> None:
    """A cargo on PATH that logs each call."""
    script = bin_dir / "cargo.py"
    script.write_text(f"LOGGED = {LOGGED!r}\n{CARGO}", encoding="utf-8")
    if os.name == "nt":
        (bin_dir / "cargo.cmd").write_text(f'@"{sys.executable}" "{script}" %*\r\n', encoding="utf-8")
    else:
        launcher = bin_dir / "cargo"
        launcher.write_text(f'#!/bin/sh\nexec "{sys.executable}" "{script}" "$@"\n', encoding="utf-8")
        launcher.chmod(0o755)


def run(bin_dir: Path, log: Path, step: str = "tested", **env: str) -> tuple[bool, list[dict], str]:
    """verify's `step` under `env`, with the stand-in cargo."""
    spec = importlib.util.spec_from_file_location("verify", ROOT / "scripts/verify.py")
    verify = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(verify)
    log.write_text("", encoding="utf-8")
    saved = dict(os.environ)
    for key in OWN:
        os.environ.pop(key, None)
    os.environ.update({"ELY_GIT": str(bin_dir / "git"), **env, "PATH": str(bin_dir), "FAKE_LOG": str(log)})
    out = io.StringIO()
    try:
        with contextlib.redirect_stdout(out):
            passed = getattr(verify, step)()
    finally:
        os.environ.clear()
        os.environ.update(saved)
    calls = [json.loads(line) for line in log.read_text(encoding="utf-8").splitlines()]
    return passed, calls, out.getvalue()


def ran_under(**env: str) -> tuple[bool, str]:
    """verify's run step under `env`, ElyPDF for real."""
    spec = importlib.util.spec_from_file_location("verify", ROOT / "scripts/verify.py")
    verify = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(verify)
    saved = dict(os.environ)
    os.environ.update(env)
    out = io.StringIO()
    try:
        with contextlib.redirect_stdout(out):
            passed = verify.ran()
    finally:
        os.environ.clear()
        os.environ.update(saved)
    return passed, out.getvalue()


def causes(lines: list[str]) -> list[list[str]]:
    """verify's notes on `lines` from cargo test's output."""
    spec = importlib.util.spec_from_file_location("verify", ROOT / "scripts/verify.py")
    verify = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(verify)
    failures = []
    passed_on = list(verify.unstarted(lines, failures))
    return failures if passed_on == lines else [["lines changed", ""]]


def scripted_env(**env: str) -> dict:
    """The environment verify gives a script step under `env`."""
    spec = importlib.util.spec_from_file_location("verify", ROOT / "scripts/verify.py")
    verify = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(verify)
    seen = {}
    verify.subprocess = types.SimpleNamespace(run=lambda *args, **kwargs: seen.update(kwargs["env"]) or subprocess.CompletedProcess(args, 0))
    saved = dict(os.environ)
    os.environ.update(env)
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            verify.scripted([("step", ["scripts/step.py"])])
    finally:
        os.environ.clear()
        os.environ.update(saved)
    return seen


def main() -> int:
    faults = []
    seen = scripted_env(PYTHONUTF8="0", ELY_LOG="warn")
    if seen.get("PYTHONUTF8") != "1" or seen.get("ELY_LOG") != "warn":
        faults.append(f"a script step got PYTHONUTF8={seen.get('PYTHONUTF8')!r} and ELY_LOG={seen.get('ELY_LOG')!r}, not '1' and the caller's 'warn'")
    start = "  could not execute process `smtp.exe` (never executed)\n"
    cases = (
        (["error: test failed\n", "\n", "Caused by:\n", start, "\n", "Caused by:\n", "  The system cannot find the file specified. (os error 2)\n"], "The system cannot find the file specified. (os error 2)"),
        (["Caused by:\n", start, "     Running tests/other.rs (other.exe)\n", "  ok\n"], "cargo gave no cause"),
        (["Caused by:\n", start], "cargo gave no cause"),
    )
    for lines, cause in cases:
        noted = causes(lines)
        if noted != [[start.strip(), cause]]:
            faults.append(f"cargo's could-not-start lines {lines} gave {noted}, not the cause {cause!r}")
    passed, said = ran_under(ELY_LOG="warn")
    if not passed:
        faults.append(f"the run step failed under a caller's ELY_LOG=warn: {said[-600:]}")
    with tempfile.TemporaryDirectory() as temp:
        bin_dir, log = Path(temp), Path(temp) / "calls.jsonl"
        stand_in(bin_dir)
        kept = {"PKG_CONFIG_PATH": str(bin_dir / "pc"), "ELY_GIT": str(bin_dir / "own-git"), "RUST_TEST_THREADS": "3"}
        passed, calls, said = run(bin_dir, log, **kept)
        tests = [call for call in calls if call["args"][0] == "test"]
        if not passed or len(tests) != 1:
            faults.append(f"the test step did not run cargo test once: {said}")
        if "; exited 0" not in said:
            faults.append(f"the test step did not say cargo's exit code: {said}")
        for call in calls:
            for key, value in kept.items():
                if call["env"].get(key) != value:
                    faults.append(f"cargo {call['args'][0]} got {key}={call['env'].get(key)!r}, not the caller's {value!r}")
        apart = {"CARGO_BUILD_GC_MAX_SIZE": "none", "CARGO_BUILD_GC_ENABLED": None, "CARGO_SHARE_WORKSPACE_UNITS": "0"}
        for call in calls:
            for key, value in apart.items():
                if call["env"].get(key) != value:
                    faults.append(f"cargo {call['args'][0]} got {key}={call['env'].get(key)!r}, not {value!r}: worktrees would remove each other's units")
        passed, calls, said = run(bin_dir, log, CARGO_BUILD_GC_MAX_SIZE="20 GiB")
        capped = {call["env"]["CARGO_BUILD_GC_MAX_SIZE"] for call in calls}
        if not passed or capped != {"20 GiB"}:
            faults.append(f"a caller's CARGO_BUILD_GC_MAX_SIZE=20 GiB gave cargo {sorted(capped)}, not ['20 GiB']: {said}")
        passed, calls, said = run(bin_dir, log, ELY_REQUIRE_ENGINES="0")
        strict = [call["env"]["ELY_REQUIRE_ENGINES"] for call in calls if call["args"][0] == "test"]
        if not passed or strict != ["1"]:
            faults.append(f"a caller's ELY_REQUIRE_ENGINES=0 gave cargo test {strict}, not ['1']: {said}")
        passed, calls, said = run(bin_dir, log, SSH_ASKPASS="askpass", GIT_ASKPASS="askpass")
        asked = [call["env"][key] for call in calls for key in ("SSH_ASKPASS", "GIT_ASKPASS") if call["env"][key] is not None]
        if not passed or asked:
            faults.append(f"a caller's SSH_ASKPASS and GIT_ASKPASS reached cargo: {asked}: {said}")
        _, calls, said = run(bin_dir, log, "panics_listed")
        clippy = [call["env"] for call in calls if call["args"][0] == "clippy"]
        want = {**apart, "CARGO_BUILD_JOBS": str(min(19, os.cpu_count() or 1))}
        if len(clippy) != 1 or any(clippy[0].get(key) != value for key, value in want.items()):
            faults.append(f"panics.py's clippy got {clippy}, not verify's cargo settings {want}: {said}")
        passed, calls, said = run(bin_dir, log, FAKE_FAIL="ely-pdf-worker")
        if passed or any(call["args"][0] == "test" for call in calls):
            faults.append(f"a PDF worker that did not build still passed or tested: {said}")
        elif "ely-pdf-worker did not build" not in said:
            faults.append(f"the failed PDF worker is not named: {said}")
    for fault in faults:
        print(f"FAIL: {fault}")
    if not faults:
        print("PASS: the test step says cargo's exit code, keeps the caller's values, forces ELY_REQUIRE_ENGINES=1, drops SSH_ASKPASS and GIT_ASKPASS, keeps cargo's size cap off unless the caller sets one, its cleanup on and units per worktree, fails without a PDF worker, names a program cargo could not start with cargo's own cause only, runs its script steps with PYTHONUTF8=1; panics.py's clippy gets the same cargo settings; the run step passes under ELY_LOG=warn")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
