#!/usr/bin/env python3
"""The gate: runs every check, fails if any did."""
import os
import shutil
import subprocess
import sys
import tomllib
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


def cargo_ran(step: str, args: list[str], **env: str) -> bool:
    """Cargo with `args`; a missing cargo fails the step."""
    cargo = shutil.which("cargo")
    if cargo is None:
        print(f"verify: {step} needs cargo on PATH")
        return False
    env = dict(os.environ, **env)
    # Unset jobs: at most 19, not every core.
    env.setdefault("CARGO_BUILD_JOBS", str(min(19, os.cpu_count() or 1)))
    return subprocess.run([cargo, *args], cwd=root, env=env).returncode == 0


def linted() -> bool:
    """Workspace clippy; any warning fails."""
    args = ["clippy", "--workspace", "--all-targets", "--", "-D", "warnings"]
    return cargo_ran("clippy", args, CARGO_CHECK_SHARED_DEPS="0")


def built() -> bool:
    """The two workers and every app in packaging/apps.tsv."""
    try:
        version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
        apps = [line.split("\t")[0] for line in (root / "packaging/apps.tsv").read_text(encoding="utf-8").splitlines() if line]
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError, KeyError, TypeError) as error:
        print(f"verify: build cannot read Cargo.toml or packaging/apps.tsv: {type(error).__name__}: {error}")
        return False
    # Versioned: some names clash with the library's.
    packages = [arg for name in ["ely-lok", "ely-pdf-worker", *apps] for arg in ("-p", f"{name}@{version}")]
    return cargo_ran("build", ["build", "--bins", *packages])


failed = []
for name, step in (("format", formatted), ("clippy", linted), ("build", built)):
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
