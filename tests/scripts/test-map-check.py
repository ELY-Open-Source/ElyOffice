#!/usr/bin/env python3
"""test-map.py --check and verify's staged check, on scratch copies."""
import contextlib
import importlib.util
import io
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PAGE = b"# map\n\n| UX-01 | a |\n| UX-02 | b |\n"
SHORT = b"# map\n\n| UX-01 | a |\n"


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def git(repo: Path, *args: str) -> None:
    subprocess.run(["git", *args], cwd=repo, check=True, capture_output=True)


def main() -> int:
    for key in [key for key in os.environ if key.startswith("GIT_")]:
        del os.environ[key]
    mapper = load("test_map", ROOT / "scripts/test-map.py")
    verify = load("verify", ROOT / "scripts/verify.py")
    faults = []
    scratch = ROOT / "target"
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=scratch) as temp:
        page = Path(temp) / "page.md"
        page.write_bytes(PAGE)
        if not mapper.same(page, PAGE):
            faults.append("--check refused a page equal to what it writes")
        for name, data in (("a line short", SHORT), ("with CRLF", PAGE.replace(b"\n", b"\r\n"))):
            page.write_bytes(data)
            if mapper.same(page, PAGE):
                faults.append(f"--check took a page {name}")
        if mapper.same(Path(temp) / "gone.md", PAGE):
            faults.append("--check took a missing page")

        repo = Path(temp) / "repo"
        (repo / "docs").mkdir(parents=True)
        git(repo, "init", "-q")
        git(repo, "config", "core.autocrlf", "false")
        work = repo / "docs/test-map.md"
        work.write_bytes(PAGE)
        git(repo, "add", "docs/test-map.md")
        cases = []

        def staged() -> bool:
            with contextlib.redirect_stdout(io.StringIO()) as said:
                ok = verify.staged(repo)
            cases.append(said.getvalue().strip())
            return ok

        if not staged():
            faults.append(f"a staged, current page failed: {cases[-1]}")
        work.write_bytes(SHORT)
        git(repo, "add", "docs/test-map.md")
        work.write_bytes(PAGE)
        if staged() or "unstaged" not in cases[-1]:
            faults.append(f"an index a line short passed: {cases[-1]!r}")
        if work.read_bytes() != PAGE:
            faults.append("the staged check changed the working page")
        git(repo, "add", "docs/test-map.md")
        work.write_bytes(SHORT)
        if staged() or "unstaged" not in cases[-1]:
            faults.append(f"an unstaged edit passed: {cases[-1]!r}")
        git(repo, "rm", "-q", "--cached", "-f", "docs/test-map.md")
        if staged() or "not tracked" not in cases[-1]:
            faults.append(f"an untracked page passed: {cases[-1]!r}")
    for fault in faults:
        print(f"FAIL: {fault}")
    if not faults:
        print("PASS: --check compares bytes and refuses a short, CRLF or missing page; the staged check refuses an index a line short, an unstaged edit and an untracked page, and leaves the working page as found")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
