#!/usr/bin/env python3
"""Usage: no-home.py [--flags | --blank] <path>... finds build folders named."""
import os
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")


# Single-machine ELF and Mach-O, and archives of them.
BUILT = (b"\x7fELF", b"\xcf\xfa\xed\xfe", b"!<arch>\n")
# What may follow a folder's name.
ENDS = rb"(?=[/\0\"' \t\r\n:;,)\]>]|$)"


def accounts():
    """The home folders the checkout and its engines lie in."""
    # A container's HOME is another; shared engines lie elsewhere.
    lie = [ROOT, os.path.join(ROOT, "engines"), os.path.join(ROOT, "engines", "lo-src"), os.path.expanduser("~")]
    found = [re.match(r"/(?:home|Users)/[^/]+", path) for at in lie for path in (os.path.normpath(at), os.path.realpath(at))]
    return sorted({match[0] for match in found if match and match[0] != "/Users/Shared"})


def folders():
    """What a release may not name, and what replaces it."""
    home = os.path.expanduser("~")
    named = [(home, "home"), (os.path.normpath(ROOT), "ely"),
             (os.environ.get("CARGO_HOME") or os.path.join(home, ".cargo"), "cargo")]
    named = [(account, "home") for account in accounts()] + named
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
    for path in under(paths):
        if os.path.islink(path):
            data = os.fsencode(os.readlink(path))
        else:
            with open(path, "rb") as f:
                data = f.read()
        data = plain(data)
        if any(needle in data for needle in wanted):
            yield path


def under(paths):
    """Every file and link of `paths`; an unread folder raises."""
    def stop(error):
        raise error
    for path in paths:
        if not os.path.isdir(path):
            yield path
            continue
        for at, inside, names in os.walk(path, onerror=stop):
            yield from (os.path.join(at, name) for name in names)
            yield from (os.path.join(at, name) for name in inside if os.path.islink(os.path.join(at, name)))


def crossed(data, home):
    """`data` without the account's name, or why it stays."""
    top, name = home.rsplit("/", 1)
    whole, count = re.subn(re.escape(home.encode()) + ENDS, f"{top}/".encode() + b"x" * len(name.encode()), data)
    # A longer name is a neighbour's; other ends are unclear.
    if re.search(re.escape(home.encode()) + rb"(?![A-Za-z0-9._-])", whole):
        return whole, count, "it is unclear where the folder's name ends"
    return whole, count, None


def blank(paths):
    """Crosses the account out of whole built files."""
    changed, left = 0, []
    for path in sorted(set(under(paths))):
        if os.path.islink(path):
            continue
        with open(path, "rb") as f:
            data = before = f.read()
        fault = None
        for home in accounts():
            data, _, unclear = crossed(data, home)
            fault = fault or unclear
        if data == before and not fault:
            continue
        kept = os.stat(path)
        if not before.startswith(BUILT):
            fault = "it is not a built file: a setting, or under a checksum"
        elif kept.st_nlink > 1:
            fault = "it has another hard link"
        if fault:
            left.append(f"{path}: {fault}")
            continue
        replace(path, data, kept)
        changed += 1
    if left:
        sys.exit("FAIL: these name the home folder and stay as they were:\n" + "\n".join(left))
    print(f"no-home.py: {changed} built files no longer name the home folder")


def replace(path, data, kept):
    """Puts `data` in place of `path`, signed where macOS asks."""
    # Beside it, for one volume; codesign signs the file's name.
    with tempfile.TemporaryDirectory(dir=os.path.dirname(os.path.abspath(path))) as work:
        new = os.path.join(work, os.path.basename(path))
        with open(new, "wb") as f:
            f.write(data)
        if sys.platform == "darwin" and data.startswith(BUILT[1]):
            subprocess.run(["codesign", "--force", "--sign", "-", new], check=True)
            subprocess.run(["codesign", "--verify", "--strict", new], check=True)
        shutil.copymode(path, new)
        # Cargo links a changed archive again; make keeps the rest.
        if not data.startswith(b"!<arch>\n"):
            os.utime(new, ns=(kept.st_atime_ns, kept.st_mtime_ns))
        os.replace(new, path)


def main():
    if sys.argv[1:] == ["--flags"]:
        return print(flags())
    blanking = sys.argv[1:2] == ["--blank"]
    paths = sys.argv[2 if blanking else 1:]
    missing = [path for path in paths if not os.path.exists(path)]
    if missing or not paths:
        sys.exit(f"no-home.py: nothing to check at {missing or 'no path'}")
    if blanking:
        return blank(paths)
    found = sorted(naming(paths, needles()))
    if found:
        sys.exit("FAIL: these name the build machine's folders:\n" + "\n".join(map(ascii, found)))
    print("PASS: no file names the build machine's folders")


if __name__ == "__main__":
    main()
