#!/usr/bin/env bash
# Release builds hide the build machine's folders; no-home.py finds them.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
bin=$work/bin
case $(uname) in
  MINGW* | MSYS*) root=$(cygpath -m "$root") work=$(cygpath -m "$work") ;;
esac
# A cargo that notes what it was asked, and where.
mkdir "$work/bin"
printf '#!/bin/sh\npwd >"%s/at"\nfor arg; do printf "%%s\\n" "$arg"; done >"%s/args"\n' "$work" "$work" >"$work/bin/cargo"
chmod +x "$work/bin/cargo"
[ "$(PATH="$bin:$PATH" command -v cargo)" = "$bin/cargo" ] || { echo "FAIL: the real cargo would run"; exit 1; }
for home in "$work/plain" "$work/O'Neil" "$work/a b" "$work/流 É" "$root/target/alma8-cargo"; do
  (cd / && PATH="$bin:$PATH" CARGO_HOME=$home "$root/scripts/release-build.sh" -p one)
  python3 -I - "$root" "$home" "$work" <<'PY'
import os, sys, tomllib
root, home, work = sys.argv[1:]
args = open(os.path.join(work, "args"), encoding="utf-8").read().splitlines()
flags = tomllib.loads(args[1])["target"]["cfg(all())"]["rustflags"]
same = lambda path: path.replace("\\", "/").lower()
want = [f"--remap-path-prefix={root}=ely", f"--remap-path-prefix={home}=cargo"]
if args[0] != "--config" or args[2:] != ["build", "--release", "-p", "one"] or [same(f) for f in flags] != [same(w) for w in want]:
    sys.exit(f"FAIL: {home}: cargo was asked {args}")
PY
done
[ -f "$(cat "$work/at")/.cargo/config.toml" ] || { echo "FAIL: cargo runs outside the checkout"; exit 1; }
python3 -I - "$root" "$work" <<'PY'
import os, re, subprocess, sys
root, work = sys.argv[1:]
check = os.path.join(root, "scripts", "no-home.py")
def run(home, cargo, *paths):
    env = dict(os.environ, HOME=home, USERPROFILE=home, PYTHONUTF8="1")
    env.pop("CARGO_HOME", None)
    if cargo:
        env["CARGO_HOME"] = cargo
    return subprocess.run([sys.executable, check, *paths], capture_output=True, text=True, encoding="utf-8", env=env)
count = 0
def case(home, text, passes, cargo=None, codec="utf-8"):
    global count
    count += 1
    folder = os.path.join(work, f"case{count}")
    os.makedirs(os.path.join(folder, "in"))
    with open(os.path.join(folder, "in", "program"), "wb") as f:
        f.write(b"\x7fELF\0\0" + text.encode(codec) + b"\0\0tail")
    done = run(home, cargo, folder)
    if (done.returncode == 0) != passes or (not passes and "program" not in done.stderr):
        sys.exit(f"FAIL: {home} in {text!r} as {codec}: {done.returncode} {done.stdout}{done.stderr}")
for codec in ("utf-8", "utf-16-le"):
    for home in ("/home/ely", "/home/Ély", "/home/流", "C:\\Users\\Ely"):
        case(home, home + "/x.rs", False, codec=codec)
        case(home, home.replace("\\", "/") + "\\x.rs", False, codec=codec)
        case(home, "cargo/registry/lib.rs ely/crates/one", True, codec=codec)
    case("/home/ely", "/HOME/ELY/x.rs", False, codec=codec)
    case("/home/ely", "/srv/Cargo/registry/x.rs", False, cargo="/srv/cargo", codec=codec)
    case("/home/ely", os.path.join(root, "crates"), False, codec=codec)
    case("/root", "/root/private/x.rs", False, codec=codec)
    case("/root", "/rooted /root", True, codec=codec)
    case("/root", "/root/cargo/x.rs", False, cargo="/root/cargo", codec=codec)
if run("/home/ely", None, os.path.join(work, "gone")).returncode == 0 or run("/home/ely", None).returncode == 0:
    sys.exit("FAIL: a missing path passes")
# Every script that builds a release checks what it packs.
for at, _, names in os.walk(os.path.join(root, "packaging")):
    for name in names:
        if name.endswith(".sh"):
            text = open(os.path.join(at, name), encoding="utf-8").read()
            if re.search(r"cargo build .*--release", text):
                sys.exit(f"FAIL: {name} builds a release past release-build.sh")
            if "release-build.sh" in text and "no-home.py" not in text[text.rindex("release-build.sh"):]:
                sys.exit(f"FAIL: {name} packs a release build unchecked")
print(f"PASS: five Cargo homes hidden, {count} spellings told apart, every release build checked")
PY
