#!/usr/bin/env bash
# no-home.py --blank crosses the account out of built files alone.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
case $(uname) in Linux | Darwin) ;; *) echo "SKIP: engines are built so on Linux and macOS"; exit 0 ;; esac
python3 -I - "$root" <<'PY'
import importlib.util, os, shutil, subprocess, sys, tempfile, zipfile
root = sys.argv[1]
spec = importlib.util.spec_from_file_location("home", os.path.join(root, "scripts", "no-home.py"))
tool = importlib.util.module_from_spec(spec); spec.loader.exec_module(tool)
work = tempfile.mkdtemp()
real = tool.accounts
tool.accounts = lambda: ["/home/ada.b"]
def fail(what):
    sys.exit(f"FAIL: {what}")
def run(path):
    try:
        tool.blank([path])
    except SystemExit as stopped:
        return str(stopped)
    return ""
def read(path):
    with open(path, "rb") as f:
        return f.read()
def write(name, data):
    path = os.path.join(work, name)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(data)
    return path
def said(program):
    return subprocess.run([program], capture_output=True, text=True, check=True).stdout
def refused(path, why):
    before, told = read(path), run(os.path.dirname(path))
    if path not in told or why not in told or read(path) != before or os.listdir(os.path.dirname(path)) != [os.path.basename(path)]:
        fail(f"{path} is not told and left: {told!r}")
try:
    # Real programs still run; a neighbour keeps its name.
    lib = write("c/lib.c", b'const char *at(void) { return "/home/ada.b/x.c /home/ada.bc/y.c /home/ada.b"; }\n')
    main = write("c/main.c", b'#include <stdio.h>\nconst char *at(void);\nint main(void) { puts(at()); return 0; }\n')
    want = "/home/xxxxx/x.c /home/ada.bc/y.c /home/xxxxx\n"
    built = os.path.join(work, "built"); os.mkdir(built)
    program, archive = os.path.join(built, "a"), os.path.join(built, "libat.a")
    subprocess.run(["cc", "-o", program, lib, main], check=True)
    subprocess.run(["cc", "-c", "-o", os.path.join(work, "lib.o"), lib], check=True)
    subprocess.run(["ar", "rcs", archive, os.path.join(work, "lib.o")], check=True)
    os.chmod(program, 0o555)
    for path in (program, archive):
        os.utime(path, ns=(10**9, 10**9))
    size = os.path.getsize(program)
    if run(built) or said(program) != want:
        fail(f"the program says {said(program)!r}")
    kept = os.stat(program)
    if kept.st_mtime_ns != 10**9 or kept.st_mode & 0o777 != 0o555 or sys.platform != "darwin" and kept.st_size != size:
        fail("the program's length, time or mode changed")
    if os.stat(archive).st_mtime_ns == 10**9:
        fail("a changed archive looks unchanged to Cargo")
    linked = os.path.join(work, "linked")
    subprocess.run(["cc", "-o", linked, main, archive], check=True)
    if said(linked) != want:
        fail("a program linked with the changed archive says otherwise")
    before = {path: (read(path), os.stat(path).st_mtime_ns) for path in (program, archive)}
    if run(built) or before != {path: (read(path), os.stat(path).st_mtime_ns) for path in before}:
        fail("a second run changes something")
    # A failed signature leaves the file whole.
    ran, platform = [], sys.platform
    def codesign(command, check):
        ran.append(command)
        if len(ran) == 1:
            raise subprocess.CalledProcessError(1, command)
    macho = write("m/engine", b"\xcf\xfa\xed\xfe\0/home/ada.b/x.c\0")
    whole, called = read(macho), subprocess.run
    sys.platform, subprocess.run = "darwin", codesign
    try:
        try:
            run(macho); fail("a failed signature passes")
        except subprocess.CalledProcessError:
            pass
        if read(macho) != whole or os.listdir(os.path.dirname(macho)) != ["engine"]:
            fail("a failed signature leaves half a file")
        if run(macho) or b"/home/xxxxx/x.c" not in read(macho) or len(ran) != 3 or os.path.basename(ran[1][-1]) != "engine":
            fail(f"the second try did not sign: {ran}")
    finally:
        sys.platform, subprocess.run = platform, called
    # All else is told and left.
    refused(write("t/a.ini", b"path=/home/ada.b/engines\n"), "not a built file")
    packed = write("z/a.jar", b"")
    with zipfile.ZipFile(packed, "w") as z:
        z.writestr("a.txt", "/home/ada.b/engines")
    refused(packed, "not a built file")
    refused(write("j/A.class", b"\xca\xfe\xba\xbe\0\0\0\x3d/home/ada.b/A.java\0"), "not a built file")
    for number, name in enumerate(("/home/ada.b流/x", "/home/ada.b+long/x")):
        refused(write(f"u{number}/a", b"\x7fELF\0" + name.encode() + b"\0"), "unclear")
    twin = write("h/a", b"\x7fELF\0/home/ada.b/x\0")
    os.link(twin, os.path.join(work, "twin"))
    refused(twin, "hard link")
    # The checkout's home and the engines', not a container's.
    away = os.path.join(work, "co"); os.makedirs(os.path.join(away, "scripts"))
    tool.accounts, tool.ROOT = real, "/home/ada.b/checkout"
    os.environ["HOME"] = "/home/ada.b/checkout/target/home"
    if tool.accounts() != ["/home/ada.b"] or "/home/ada.b" not in tool.folders():
        fail(f"in a container the accounts are {tool.accounts()}")
    tool.ROOT = away
    os.symlink("/Users/grace/share/engines", os.path.join(away, "engines"))
    if "/Users/grace" not in tool.accounts():
        fail(f"beside shared engines the accounts are {tool.accounts()}")
    # A link's target counts; a folder unread is no pass.
    os.makedirs(os.path.join(work, "l")); os.symlink("/Users/grace/x", os.path.join(work, "l", "link"))
    if not list(tool.naming([os.path.join(work, "l")], tool.needles())):
        fail("a link into the home folder passes")
    if os.geteuid():
        os.makedirs(os.path.join(work, "shut", "in")); os.chmod(os.path.join(work, "shut", "in"), 0)
        try:
            list(tool.naming([os.path.join(work, "shut")], tool.needles())); fail("an unread folder passes")
        except PermissionError:
            pass
        os.chmod(os.path.join(work, "shut", "in"), 0o700)
    print("PASS: built files lose the account's name and still run; all else is told and left")
finally:
    shutil.rmtree(work)
PY
