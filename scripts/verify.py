#!/usr/bin/env python3
"""The gate: runs every check, fails if any did."""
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

pnpm = shutil.which("pnpm")
if pnpm is None:
    print("verify: FAIL: pnpm is not on PATH; the comments check parses TypeScript with site's packages")
    sys.exit(1)
print("verify: site packages", flush=True)
if subprocess.run([pnpm, "install", "--frozen-lockfile"], cwd=root / "site").returncode != 0:
    print("verify: FAIL: site packages")
    sys.exit(1)
failed = []
for name, (script, *args) in STEPS:
    print(f"verify: {name}", flush=True)
    if subprocess.run([sys.executable, str(root / script), *args], cwd=root).returncode != 0:
        failed.append(name)
if failed:
    print(f"verify: FAIL: {', '.join(failed)}")
    sys.exit(1)
print("verify: every check passed")
