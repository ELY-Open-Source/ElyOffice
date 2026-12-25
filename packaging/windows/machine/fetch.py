"""Usage: fetch.py list.tsv folder: each file, its SHA-256 checked."""
import hashlib
import sys
import urllib.request
from pathlib import Path

TRIES = 3


def digest(path: Path) -> str:
    """The SHA-256 of a file."""
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def fetch(want: str, url: str, target: Path) -> None:
    """Download `url` to `target`; raises after the last try."""
    part = target.with_name(target.name + ".part")
    for left in reversed(range(TRIES)):
        try:
            with urllib.request.urlopen(url, timeout=120) as reply:
                part.write_bytes(reply.read())
            break
        except OSError as error:
            print(f"{url}: {error}, {left} tries left", flush=True)
            if not left:
                raise
    got = digest(part)
    if got != want:
        sys.exit(f"fetch.py: {target.name} hash {got}, want {want}")
    part.replace(target)


def main() -> None:
    """Fetch what the folder lacks."""
    table, folder = Path(sys.argv[1]), Path(sys.argv[2])
    folder.mkdir(parents=True, exist_ok=True)
    for line in table.read_text().splitlines():
        want, name, url = line.split("\t")
        target = folder / name
        if not target.exists() or digest(target) != want:
            fetch(want, url, target)
        print(f"ok    {name}", flush=True)


if __name__ == "__main__":
    main()
