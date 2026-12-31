#!/usr/bin/env python3
"""Usage: no-home.py <path>... — fails where build folders are named."""
import os
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))


def needles(folders):
    """Each folder, lower case: either slash, UTF-8 and UTF-16."""
    found = set()
    for folder in folders:
        for sep in "/\\":
            text = folder.rstrip("/\\").replace("\\", "/").replace("/", sep).lower()
            found |= {text.encode(), text.encode("utf-16-le")}
    return found


def naming(paths, wanted):
    """The files under `paths` that hold one of `wanted`."""
    files = [path for path in paths if os.path.isfile(path)]
    for path in paths:
        files += [os.path.join(at, name) for at, _, names in os.walk(path) for name in names]
    for path in files:
        if os.path.islink(path):
            continue
        with open(path, "rb") as f:
            data = f.read().lower()
        if any(needle in data for needle in wanted):
            yield path


def main():
    home = os.path.expanduser("~")
    folders = {ROOT, home, os.environ.get("CARGO_HOME") or os.path.join(home, ".cargo")}
    # A root user's home is a word in any program.
    wanted = needles(folder for folder in folders if folder not in ("/", "/root"))
    missing = [path for path in sys.argv[1:] if not os.path.exists(path)]
    if missing or not sys.argv[1:]:
        sys.exit(f"no-home.py: nothing to check at {missing or 'no path'}")
    found = sorted(naming(sys.argv[1:], wanted))
    if found:
        sys.exit("FAIL: these name the build machine's folders:\n" + "\n".join(found))
    print("PASS: no file names the build machine's folders")


if __name__ == "__main__":
    main()
