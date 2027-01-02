"""Notices of every crate built into packages. Usage: crates.py <package>..."""
import json
import pathlib
import re
import subprocess
import sys

NAMES = ("licen", "copying", "notice", "copyright", "unlicense")
# Below the top folder: Inter-LICENSE.txt, OFL.txt, COPYING.
BELOW = re.compile(r"(^|[-_.])(licen[cs]es?|ofl|unlicense)([-_.]|$)|^(copying|notice|copyright)|notice\.txt$", re.I)
CODE = (".rs", ".py", ".sh", ".c", ".h", ".ui")
FONTS = (".ttf", ".otf", ".ttc", ".woff", ".woff2")
# What a crate keeps there is not built in.
ASIDE = (".", "target", "test", "example", "bench")


def walk(folder):
    """The crate's own files, no inner crate's."""
    for path in sorted(folder.iterdir(), key=lambda path: path.name):
        if path.is_file():
            yield path
        elif not path.name.startswith(ASIDE) and not (path / "Cargo.toml").is_file():
            yield from walk(path)


def words(name):
    """A file name less its licence words and signs."""
    return re.sub(r"licen[cs]es?|ofl|unlicense|copying|notice|copyright|font|[^a-z0-9]", "", name.lower())


def texts(folder):
    """A crate's own texts, its contents' texts, bare fonts."""
    own, held, fonts = [], [], []
    for path in walk(folder):
        at = path.relative_to(folder).parts
        # REUSE keeps whole texts, such as LICENSES/MIT.txt.
        reuse = len(at) > 1 and at[-2].upper() == "LICENSES" and path.suffix == ".txt"
        named = path.name.lower().startswith(NAMES) if len(at) == 1 else BELOW.search(path.name) and path.suffix not in CODE
        if (named or reuse) and path.stat().st_size:
            (own if len(at) == 1 or reuse and len(at) == 2 else held).append(path)
        elif path.suffix.lower() in FONTS:
            fonts.append(path)
    # The text names the font, or no font at all.
    bare = [font for font in fonts if not any(
        text.parent in font.parents and words(font.stem).startswith(words(text.stem)) for text in held)]
    return own, held, bare


def main():
    root = pathlib.Path(__file__).resolve().parent.parent
    standard = root / "packaging" / "licenses"
    host = next(line.split()[1] for line in subprocess.run(
        ["rustc", "-vV"], check=True, capture_output=True, encoding="utf-8").stdout.splitlines() if line.startswith("host:"))
    meta = json.loads(subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked",
         "--manifest-path", str(root / "Cargo.toml")],
        check=True, capture_output=True, encoding="utf-8").stdout)
    by_id = {package["id"]: package for package in meta["packages"]}
    own = set(meta["workspace_members"])
    members = [pid for pid in own if by_id[pid]["name"] in sys.argv[1:]]
    if len(members) != len(sys.argv) - 1:
        sys.exit(f"crates.py: unknown package among {sys.argv[1:]}")
    # Cargo decides which normal edges link on this target.
    tree = subprocess.run(
        ["cargo", "tree", "--locked", "-e", "normal", "--target", host, "--prefix", "none", "-f", "{p}",
         "--manifest-path", str(root / "Cargo.toml"), *[arg for pid in members for arg in ("-p", pid)]],
        check=True, capture_output=True, encoding="utf-8").stdout
    linked = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
    wanted = {pid for pid, package in by_id.items() if (package["name"], "v" + package["version"]) in linked}

    out, missing = [], []
    for pid in sorted(wanted - own, key=lambda pid: (by_id[pid]["name"], by_id[pid]["version"])):
        package = by_id[pid]
        folder = pathlib.Path(package["manifest_path"]).parent
        files, held, bare = texts(folder)
        if bare:
            missing.append(f"{package['name']} {package['version']}'s fonts {', '.join(font.name for font in bare)}")
        if package.get("license_file"):
            files.append(folder / package["license_file"])
        head = f"{package['name']} {package['version']} — {package['license'] or 'no licence field'}"
        out.append("=" * 78 + f"\n{head}\n" + "=" * 78)
        if not files:
            # None of its own: the standard text, with its authors.
            ids = (package["license"] or "").replace("(", " ").replace(")", " ").replace("/", " ").split()
            text = next((standard / f"{spdx}.txt" for spdx in ids if (standard / f"{spdx}.txt").is_file()), None)
            if text is None:
                missing.append(head)
                continue
            authors = ", ".join(package["authors"]) or package["name"] + " developers"
            out.append(f"Copyright (c) {authors}\n--- {text.stem}\n{text.read_text(encoding='utf-8')}")
        out += [f"--- {path.relative_to(folder).as_posix() if path.is_relative_to(folder) else path.name}\n"
                f"{path.read_text(encoding='utf-8', errors='replace')}" for path in dict.fromkeys(files + held)]
    if missing:
        sys.exit("crates.py: no licence text for:\n  " + "\n  ".join(missing))
    sys.stdout.buffer.write(("\n".join(out) + "\n").encode())


if __name__ == "__main__":
    main()
