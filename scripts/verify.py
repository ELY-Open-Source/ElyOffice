#!/usr/bin/env python3
"""The gate: runs every check, fails if any did."""
import os
import shutil
import subprocess
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[1]
STEPS = (
    ("comments", ["tests/scripts/comments.py", str(root)]),
    ("waits", ["tests/scripts/waits.py", str(root)]),
    ("banners", ["tests/scripts/banners.py", str(root)]),
    ("guides", ["tests/scripts/guides.py", str(root)]),
    ("records", ["tests/scripts/records.py"]),
    ("agent-text", ["scripts/agent-text.py", "--check"]),
)


def formatted() -> bool:
    """`cargo fmt --check` over the workspace."""
    missing = [tool for tool in ("cargo", "rustfmt") if shutil.which(tool) is None]
    if missing:
        print(f"verify: format needs {' and '.join(missing)} on PATH")
        return False
    return subprocess.run([shutil.which("cargo"), "fmt", "--check"], cwd=root).returncode == 0


def linted() -> bool:
    """Workspace clippy; any warning fails."""
    cargo = shutil.which("cargo")
    if cargo is None:
        print("verify: clippy needs cargo on PATH")
        return False
    env = dict(os.environ, CARGO_CHECK_SHARED_DEPS="0")
    # Unset jobs: at most 19, not every core.
    env.setdefault("CARGO_BUILD_JOBS", str(min(19, os.cpu_count() or 1)))
    command = [cargo, "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"]
    return subprocess.run(command, cwd=root, env=env).returncode == 0


failed = []
for name, step in (("format", formatted), ("clippy", linted)):
    print(f"verify: {name}", flush=True)
    if not step():
        failed.append(name)
for name, (script, *args) in STEPS:
    print(f"verify: {name}", flush=True)
    if subprocess.run([sys.executable, str(root / script), *args], cwd=root).returncode != 0:
        failed.append(name)
if failed:
    print(f"verify: FAIL: {', '.join(failed)}")
    sys.exit(1)
print("verify: every check passed")
