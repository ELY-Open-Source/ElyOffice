#!/usr/bin/env python3
"""verify's test step keeps the caller's values and fails on a bad PDF worker."""
import contextlib
import importlib.util
import io
import json
import os
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CARGO = r'''
import json, os, sys
args = sys.argv[1:]
with open(os.environ["FAKE_LOG"], "a", encoding="utf-8") as log:
    log.write(json.dumps({"args": args, "env": dict(os.environ)}) + "\n")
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
    script.write_text(CARGO, encoding="utf-8")
    if os.name == "nt":
        (bin_dir / "cargo.cmd").write_text(f'@"{sys.executable}" "{script}" %*\r\n', encoding="utf-8")
    else:
        launcher = bin_dir / "cargo"
        launcher.write_text(f'#!/bin/sh\nexec "{sys.executable}" "{script}" "$@"\n', encoding="utf-8")
        launcher.chmod(0o755)


def run(bin_dir: Path, log: Path, **env: str) -> tuple[bool, list[dict], str]:
    """verify's test step under `env`, with the stand-in cargo."""
    spec = importlib.util.spec_from_file_location("verify", ROOT / "scripts/verify.py")
    verify = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(verify)
    log.write_text("", encoding="utf-8")
    saved = dict(os.environ)
    os.environ.update(env, PATH=str(bin_dir), FAKE_LOG=str(log))
    out = io.StringIO()
    try:
        with contextlib.redirect_stdout(out):
            passed = verify.tested()
    finally:
        os.environ.clear()
        os.environ.update(saved)
    calls = [json.loads(line) for line in log.read_text(encoding="utf-8").splitlines()]
    return passed, calls, out.getvalue()


def main() -> int:
    faults = []
    with tempfile.TemporaryDirectory() as temp:
        bin_dir, log = Path(temp), Path(temp) / "calls.jsonl"
        stand_in(bin_dir)
        kept = {"PKG_CONFIG_PATH": str(bin_dir / "pc"), "ELY_GIT": str(bin_dir / "git"), "RUST_TEST_THREADS": "3"}
        passed, calls, said = run(bin_dir, log, **kept)
        tests = [call for call in calls if call["args"][0] == "test"]
        if not passed or len(tests) != 1:
            faults.append(f"the test step did not run cargo test once: {said}")
        for call in calls:
            for key, value in kept.items():
                if call["env"].get(key) != value:
                    faults.append(f"cargo {call['args'][0]} got {key}={call['env'].get(key)!r}, not the caller's {value!r}")
        passed, calls, said = run(bin_dir, log, FAKE_FAIL="ely-pdf-worker")
        if passed or any(call["args"][0] == "test" for call in calls):
            faults.append(f"a PDF worker that did not build still passed or tested: {said}")
        elif "ely-pdf-worker did not build" not in said:
            faults.append(f"the failed PDF worker is not named: {said}")
    for fault in faults:
        print(f"FAIL: {fault}")
    if not faults:
        print("PASS: the test step keeps the caller's values; a PDF worker that does not build fails it")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
