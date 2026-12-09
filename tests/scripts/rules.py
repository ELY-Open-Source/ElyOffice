#!/usr/bin/env python3
"""Tracked-file rules: checkout, length, guide size, line endings."""
import subprocess
import sys
from pathlib import Path

CODE = ["*.rs", "*.c", "*.h", "*.sh", "*.py", "*.ts", "*.tsx", "*.js", "*.mjs", "*.css", "*.swift", "*.nsi", "*.ps1", "*.html"]
SKIPPED = [":(exclude,glob)**/vendor/**", ":!reference", ":!patches"]
LIMIT = 1000
GUIDE = 30000


def git(root: Path, *args: str) -> subprocess.CompletedProcess:
    """Git in `root`, output kept as bytes."""
    return subprocess.run(["git", "-C", str(root), *args], capture_output=True)


def checkout(root: Path) -> str | None:
    """Why `root` fails the checkout rule, or None."""
    prefix = git(root, "rev-parse", "--show-prefix")
    if prefix.returncode != 0:
        return f"{root} is not in a git checkout; every rule reads tracked files"
    if prefix.stdout.strip():
        return f"{root} is not the top of its git checkout but {prefix.stdout.decode().strip()} in it; every rule reads tracked files"
    listed = git(root, "ls-files", "-z")
    if listed.returncode != 0:
        return f"git cannot list {root}'s files: {listed.stderr.decode(errors='replace').strip()}"
    if not listed.stdout:
        return f"{root} tracks no files; every rule reads tracked files"
    return None


def long(root: Path) -> list[str] | None:
    """Code files over the limit; None if git failed."""
    listed = git(root, "ls-files", "-z", "--", *CODE, *SKIPPED)
    if listed.returncode != 0:
        print(f"FAIL: git cannot list code files: {listed.stderr.decode(errors='replace').strip()}")
        return None
    found = []
    for name in filter(None, listed.stdout.decode().split("\0")):
        data = (root / name).read_bytes()
        # An unterminated last line counts.
        lines = data.count(b"\n") + (1 if data and not data.endswith(b"\n") else 0)
        if lines > LIMIT:
            found.append(f"{name}: {lines} lines")
    return found


def crlf(root: Path) -> list[str] | None:
    """Tracked text with CRLF outside vendor; None if git failed."""
    listed = git(root, "ls-files", "--eol", "-z")
    if listed.returncode != 0:
        print(f"FAIL: git cannot list line endings: {listed.stderr.decode(errors='replace').strip()}")
        return None
    bad = []
    for record in filter(None, listed.stdout.decode().split("\0")):
        info, path = record.split("\t", 1)
        if info.split()[0] in ("i/crlf", "i/mixed") and not path.startswith("vendor/"):
            bad.append(path)
    return bad


def main() -> None:
    """Every rule here; exits 1 if any failed."""
    root = Path(sys.argv[1] if len(sys.argv) > 1 else Path(__file__).resolve().parents[2])
    why = checkout(root)
    if why:
        print(f"FAIL: {why}")
        sys.exit(1)
    failed = False
    over = long(root)
    if over is None:
        failed = True
    elif over:
        print(f"FAIL: files over {LIMIT} lines:", *over, sep="\n")
        failed = True
    guide = root / "AGENTS.md"
    if guide.is_file() and guide.stat().st_size > GUIDE:
        print(f"FAIL: AGENTS.md is {guide.stat().st_size} bytes, over {GUIDE}: move detail into docs")
        failed = True
    bad = crlf(root)
    if bad is None:
        failed = True
    elif bad:
        print("FAIL: CRLF in the index:", *bad, sep="\n")
        failed = True
    attrs = git(root, "check-attr", "text", "eol", "--", "probe.rs")
    probe = (attrs.stdout + attrs.stderr).decode(errors="replace").replace("\n", " ")
    if attrs.returncode != 0 or "text: auto" not in probe or "eol: lf" not in probe.split("text: auto", 1)[1]:
        print(f"FAIL: new files are not normalized to LF: {probe}")
        failed = True
    if failed:
        sys.exit(1)
    print(f"PASS: code within {LIMIT} lines, AGENTS.md within {GUIDE} bytes, tracked text LF")


if __name__ == "__main__":
    main()
