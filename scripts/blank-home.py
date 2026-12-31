#!/usr/bin/env python3
"""Usage: blank-home.py <path>... crosses the account out of built engines."""
import os
import re
import subprocess
import sys

ROOT = os.path.realpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
# ELF, Mach-O (thin, universal) and archives of either.
BUILT = (b"\x7fELF", b"\xcf\xfa\xed\xfe", b"\xca\xfe\xba\xbe", b"!<arch>\n")
SIGNED = BUILT[1:3]


def account():
    """The home folder the engines were built in, or None."""
    # A container's HOME is not where the checkout lies.
    for folder in (ROOT, os.path.realpath(os.path.expanduser("~"))):
        found = re.match(r"/(?:home|Users)/[^/]+", folder)
        if found and found[0] != "/Users/Shared":
            return found[0]
    return None


def blanked(data, home):
    """`data` with the account's name crossed out, and how often."""
    top, name = os.path.split(home)
    whole = re.compile(re.escape(home.encode()) + rb"(?![A-Za-z0-9._-])")
    return whole.subn(f"{top}/".encode() + b"x" * len(name.encode()), data)


def main():
    home = account()
    if home is None:
        return print("blank-home.py: not built in a home folder")
    paths = [path for path in sys.argv[1:] if os.path.isfile(path)]
    for path in sys.argv[1:]:
        if not os.path.exists(path):
            sys.exit(f"blank-home.py: no {path}")
        paths += [os.path.join(at, name) for at, _, names in os.walk(path) for name in names]
    changed, other = 0, []
    for path in sorted(set(paths)):
        if os.path.islink(path):
            continue
        with open(path, "rb") as f:
            data = f.read()
        after, count = blanked(data, home)
        if not count:
            continue
        # Elsewhere it is a setting, or under a checksum.
        if not data.startswith(BUILT):
            other.append(path)
            continue
        kept = os.stat(path)
        os.chmod(path, kept.st_mode | 0o200)
        with open(path, "r+b") as f:
            f.write(after)
        # macOS kills a program changed under its signature.
        if sys.platform == "darwin" and data.startswith(SIGNED):
            subprocess.run(["codesign", "--force", "--sign", "-", path], check=True, stderr=subprocess.DEVNULL)
        os.chmod(path, kept.st_mode)
        # make goes by these times.
        os.utime(path, ns=(kept.st_atime_ns, kept.st_mtime_ns))
        changed += 1
    if other:
        sys.exit("FAIL: blank-home.py changes no text or archive that names the home folder:\n" + "\n".join(other))
    print(f"blank-home.py: {changed} files no longer name the home folder")


if __name__ == "__main__":
    main()
