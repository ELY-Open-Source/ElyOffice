#!/usr/bin/env bash
# no-home.py finds a build folder's name however it is written.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 -I - "$root" "$work" <<'PY'
import os, subprocess, sys
root, work = sys.argv[1:]
check = os.path.join(root, "scripts", "no-home.py")
home = os.path.expanduser("~")
run = lambda *paths: subprocess.run([sys.executable, check, *paths], capture_output=True, text=True)
def case(name, data, passes):
    folder = os.path.join(work, name)
    os.makedirs(os.path.join(folder, "in"))
    with open(os.path.join(folder, "in", "program"), "wb") as f:
        f.write(b"\x7fELF\0" + data + b"\0tail")
    done = run(folder)
    if (done.returncode == 0) != passes or (not passes and "program" not in done.stderr):
        sys.exit(f"FAIL: {name}: {done.returncode} {done.stdout}{done.stderr}")
case("clean", b"cargo/registry/src/lib.rs ely/crates/ely-doc", True)
case("home", (home + "/x.rs").encode(), False)
case("checkout", os.path.join(os.path.abspath(root), "crates").encode(), False)
case("slashes", home.replace("\\", "/").encode(), False)
case("upper", home.upper().encode(), False)
case("wide", home.encode("utf-16-le"), False)
if run(os.path.join(work, "gone")).returncode == 0 or run().returncode == 0:
    sys.exit("FAIL: a missing path passes")
print("PASS: a build folder is found with either slash, any case, and in UTF-16")
PY
