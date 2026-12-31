#!/usr/bin/env bash
# blank-home.py crosses the account out of built files alone.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
case $(uname) in Linux | Darwin) ;; *) echo "SKIP: engines are built so on Linux and macOS"; exit 0 ;; esac
python3 -I - "$root" <<'PY'
import importlib.util, os, shutil, subprocess, sys, tempfile, zipfile
root = sys.argv[1]
spec = importlib.util.spec_from_file_location("blank", os.path.join(root, "scripts", "blank-home.py"))
blank = importlib.util.module_from_spec(spec); spec.loader.exec_module(blank)
work = tempfile.mkdtemp()
home = "/home/ada.b"
def run(path):
    blank.account, sys.argv = lambda: home, ["blank-home.py", path]
    try:
        blank.main()
    except SystemExit as stopped:
        return str(stopped)
    return ""
def fail(what):
    sys.exit(f"FAIL: {what}")
try:
    # A real program: compiled, it runs before and after.
    source, program = os.path.join(work, "a.c"), os.path.join(work, "built", "a")
    os.mkdir(os.path.dirname(program))
    with open(source, "w") as f:
        f.write('#include <stdio.h>\nint main(void) { puts("/home/ada.b/x.c /home/ada.bc/y.c /home/ada.b"); return 0; }\n')
    subprocess.run(["cc", "-o", program, source], check=True)
    os.utime(program, ns=(1, 1_000_000_000))
    size = os.path.getsize(program)
    said = run(os.path.dirname(program)) or subprocess.run([program], capture_output=True, text=True, check=True).stdout
    if said != "/home/xxxxx/x.c /home/ada.bc/y.c /home/xxxxx\n":
        fail(f"the program says {said!r}")
    if sys.platform != "darwin" and os.path.getsize(program) != size or os.stat(program).st_mtime_ns != 1_000_000_000:
        fail("the program's length or time changed")
    before = open(program, "rb").read()
    if run(os.path.dirname(program)) or open(program, "rb").read() != before:
        fail("a second run changes something")
    # A setting and a zip are told, not touched.
    text, packed = os.path.join(work, "t", "a.ini"), os.path.join(work, "z", "a.jar")
    os.mkdir(os.path.dirname(text)); os.mkdir(os.path.dirname(packed))
    with open(text, "w") as f:
        f.write("path=/home/ada.b/engines\n")
    with zipfile.ZipFile(packed, "w") as z:
        z.writestr("a.txt", "/home/ada.b/engines")
    for path in (text, packed):
        before = open(path, "rb").read()
        if path not in run(os.path.dirname(path)) or open(path, "rb").read() != before:
            fail(f"{os.path.basename(path)} is not refused untouched")
    print("PASS: built files lose the account's name, others are told and left")
finally:
    shutil.rmtree(work)
PY
