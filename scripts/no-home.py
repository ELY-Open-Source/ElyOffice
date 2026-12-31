#!/usr/bin/env python3
"""Usage: no-home.py <path>... finds build folders named; --flags hides them."""
import os
import re
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")


def folders():
    """What a release may not name, and what replaces it."""
    home = os.path.expanduser("~")
    named = [(home, "home"), (os.path.normpath(ROOT), "ely"),
             (os.environ.get("CARGO_HOME") or os.path.join(home, ".cargo"), "cargo")]
    found = {}
    for folder, name in named:
        fault = refused(folder)
        if fault:
            sys.exit(f"no-home.py: cannot hide {folder!a}: {fault}")
        # Behind a link, a compiler may name either.
        for one in (folder, os.path.realpath(folder)):
            # A bare disk root says nothing of the machine.
            if not re.fullmatch(r"(?:[A-Za-z]:)?[/\\]*", one):
                found[one.rstrip("/\\")] = name
    return found


def refused(folder):
    """Why this folder could slip through, if it could."""
    if sys.platform in ("cygwin", "msys"):
        return "this Python names folders as no Windows program does"
    if not os.path.isabs(folder):
        return "it is not absolute"
    if re.search(r"[\x00-\x1f\x7f]", folder):
        return "it holds a control character"
    try:
        folder.encode()
    except UnicodeEncodeError:
        return "it is not UTF-8"
    return None


def flags():
    """A TOML array of rustc flags, all ASCII."""
    quoted = lambda text: "".join(c if re.fullmatch(r"[\w./:= -]", c, re.A) else f"\\U{ord(c):08X}" for c in text)
    return "[" + ", ".join(f'"--remap-path-prefix={quoted(at)}={to}"' for at, to in folders().items()) + "]"


def plain(data):
    """ASCII in lower case, one slash: for both sides."""
    return data.lower().replace(b"\\", b"/")


def needles():
    """Each folder in UTF-8 and UTF-16."""
    # "/root" alone may be any word.
    named = [folder + "/" if folder == "/root" else folder for folder in folders()]
    return {plain(folder.encode(codec)) for folder in named for codec in ("utf-8", "utf-16-le")}


def naming(paths, wanted):
    """The files under `paths` that hold one of `wanted`."""
    files = [path for path in paths if os.path.isfile(path)]
    for path in paths:
        files += [os.path.join(at, name) for at, _, names in os.walk(path) for name in names]
    for path in files:
        if os.path.islink(path):
            continue
        with open(path, "rb") as f:
            data = plain(f.read())
        if any(needle in data for needle in wanted):
            yield path


def main():
    if sys.argv[1:] == ["--flags"]:
        return print(flags())
    missing = [path for path in sys.argv[1:] if not os.path.exists(path)]
    if missing or not sys.argv[1:]:
        sys.exit(f"no-home.py: nothing to check at {missing or 'no path'}")
    found = sorted(naming(sys.argv[1:], needles()))
    if found:
        sys.exit("FAIL: these name the build machine's folders:\n" + "\n".join(map(ascii, found)))
    print("PASS: no file names the build machine's folders")


if __name__ == "__main__":
    main()
