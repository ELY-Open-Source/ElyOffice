"""Usage: cygwin.py folder packages: a local Cygwin mirror."""
import hashlib
import lzma
import re
import sys
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

MIRROR = "https://mirrors.kernel.org/sourceware/cygwin/"
# setup names a mirror's folder after its escaped address.
FOLDER = "https%3a%2f%2fmirrors.kernel.org%2fsourceware%2fcygwin%2f"
TRIES = 3


def get(name: str) -> bytes:
    """One file of the mirror; raises after the last try."""
    for left in reversed(range(TRIES)):
        try:
            with urllib.request.urlopen(MIRROR + name, timeout=60) as reply:
                return reply.read()
        except OSError as error:
            print(f"{name}: {error}, {left} tries left", flush=True)
            if not left:
                raise
    raise AssertionError("no tries")


def packages(index: str) -> dict[str, dict[str, str]]:
    """Each package's current fields, by name."""
    found = {}
    for block in index.split("\n@ ")[1:]:
        # Older versions follow, each under a [heading].
        current = block.split("\n[")[0]
        found[block.split("\n", 1)[0]] = dict(re.findall(r"^([\w-]+): (.+)$", current, re.M))
    return found


def closure(known: dict[str, dict[str, str]], asked: list[str]) -> list[list[str]]:
    """Archives of `asked`, Base and all they need."""
    missing = [name for name in asked if "install" not in known.get(name, {})]
    if missing:
        sys.exit(f"cygwin.py: the mirror has no {', '.join(missing)}")
    todo = asked + [name for name, field in known.items() if "Base" in field.get("category", "").split()]
    files: dict[str, list[str]] = {}
    while todo:
        name = todo.pop()
        if name in files:
            continue
        field = known.get(name, {})
        files[name] = field.get("install", "").split()
        if not files[name]:
            # setup stops on one it truly needs.
            print(f"no archive for {name}", flush=True)
        todo.extend(need.split()[0] for need in field.get("depends2", "").split(",") if need.strip())
    return [entry for entry in files.values() if entry]


def save(root: Path, entry: list[str]) -> None:
    """One archive into the mirror, its SHA-512 checked."""
    path, _, want = entry
    target = root / path
    if not target.resolve().is_relative_to(root.resolve()):
        raise ValueError(f"{path} leaves the mirror")
    if target.exists() and hashlib.sha512(target.read_bytes()).hexdigest() == want:
        return
    data = get(path)
    if hashlib.sha512(data).hexdigest() != want:
        raise ValueError(f"{path}: wrong SHA-512")
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(data)


def main() -> None:
    """Mirror the packages; setup checks the index's signature."""
    root = Path(sys.argv[1]) / FOLDER
    (root / "x86_64").mkdir(parents=True, exist_ok=True)
    index = get("x86_64/setup.xz")
    (root / "x86_64/setup.xz").write_bytes(index)
    (root / "x86_64/setup.xz.sig").write_bytes(get("x86_64/setup.xz.sig"))
    wanted = closure(packages(lzma.decompress(index).decode()), sys.argv[2].split(","))
    with ThreadPoolExecutor(8) as pool:
        list(pool.map(lambda entry: save(root, entry), wanted))
    print(f"{len(wanted)} archives in {root}")


if __name__ == "__main__":
    main()
