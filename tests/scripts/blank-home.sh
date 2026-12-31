#!/usr/bin/env bash
# no-home.py --blank crosses the account out of programs alone.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
case $(uname) in Linux | Darwin) ;; *) echo "SKIP: engines are built so on Linux and macOS"; exit 0 ;; esac
python3 -I - "$root" <<'PY'
import importlib.util, os, shutil, subprocess, sys, tempfile
root = sys.argv[1]
spec = importlib.util.spec_from_file_location("home", os.path.join(root, "scripts", "no-home.py"))
tool = importlib.util.module_from_spec(spec); spec.loader.exec_module(tool)
work = tempfile.mkdtemp()
real, folders = tool.accounts, tool.folders
def lives(*homes):
    tool.accounts = lambda: list(homes)
    tool.folders = lambda: dict.fromkeys(homes, "home")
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
    os.utime(path, ns=(10**9, 10**9))
    return path
def refused(name, data, why):
    path = write(name, data); folder = os.path.dirname(path)
    told = run(folder)
    if path not in told or why not in told or read(path) != data or os.stat(path).st_mtime_ns != 10**9 or os.listdir(folder) != [os.path.basename(path)]:
        fail(f"{data!r} is not told and left: {told!r}")
try:
    # Two accounts, one name beginning the other, in either order.
    text = "/home/ada/x.c /home/ada lab/y.c"
    for order in (("/home/ada", "/home/ada lab"), ("/home/ada lab", "/home/ada")):
        lives(*order)
        at = f"real{len(order[0])}"
        source = write(f"{at}/c/a.c", f'#include <stdio.h>\nconst char text[] = "{text}";\nint main(void) {{ puts(text); return 0; }}\n'.encode())
        program = os.path.join(work, at, "built", "a"); os.mkdir(os.path.dirname(program))
        subprocess.run(["cc", "-o", program, source], check=True)
        os.chmod(program, 0o555); os.utime(program, ns=(10**9, 10**9))
        size, told = os.path.getsize(program), run(os.path.dirname(program))
        said = subprocess.run([program], capture_output=True, text=True, check=True).stdout
        if told or said != "/home/xxx/x.c /home/xxxxxxx/y.c\n" or list(tool.naming([program], tool.needles())):
            fail(f"with {order} the program says {said!r}: {told}")
        kept, whole = os.stat(program), read(program)
        if kept.st_mtime_ns != 10**9 or kept.st_mode & 0o777 != 0o555 or sys.platform != "darwin" and kept.st_size != size:
            fail("the program's length, time or mode changed")
        if run(program) or read(program) != whole or os.stat(program).st_ino != kept.st_ino:
            fail("a second run changes something")
    # Any other end, case or encoding is told and left.
    lives("/home/ada")
    elf = b"\x7fELF\0"
    odd = [b"/home/ada" + end for end in (b"\0", b" lab/x", b",inc/x", b"'s/x", b'"', b".", "流/x".encode(), b"")]
    odd += [b"/Home/Ada/x\0", "/home/ada/x".encode("utf-16-le"), b"\\home\\ada\\x\0"]
    for number, name in enumerate(odd):
        refused(f"odd{number}/a", elf + b"/home/ada/x\0" + name, "in another way")
    # A longer name is another's folder, and stays.
    near = write("near/a", elf + b"/home/ada/x\0/home/ada.b/y\0/home/adam/z\0")
    if run(near) or read(near) != elf + b"/home/xxx/x\0/home/ada.b/y\0/home/adam/z\0":
        fail(f"beside a neighbour the file reads {read(near)!r}")
    head = b"!<arch>\n" + f"{'settings.txt/':<16}{0:<12}{0:<6}{0:<6}{'100644':<8}{12:<10}`\n".encode()
    for name, data in (("a.ini", b"path=/home/ada/engines\n"), ("a.deb", head + b"/home/ada/x\n"), ("liba.a", head + b"/home/ada/x\n"), ("A.class", b"\xca\xfe\xba\xbe/home/ada/A\0")):
        refused(f"not-{name}/{name}", data, "no program")
    twin = write("h/a", elf + b"/home/ada/x\0"); os.link(twin, os.path.join(work, "twin"))
    if "hard link" not in run(twin) or b"/home/ada/" not in read(twin):
        fail("one of two hard links is changed")
    # A failed signature leaves the file whole.
    ran, platform, called = [], sys.platform, subprocess.run
    def codesign(command, check):
        ran.append(command)
        if len(ran) == 1:
            raise subprocess.CalledProcessError(1, command)
    macho = write("m/engine", b"\xcf\xfa\xed\xfe\0/home/ada/x.c\0")
    whole = read(macho)
    sys.platform, subprocess.run = "darwin", codesign
    try:
        try:
            run(macho); fail("a failed signature passes")
        except subprocess.CalledProcessError:
            pass
        if read(macho) != whole or os.listdir(os.path.dirname(macho)) != ["engine"]:
            fail("a failed signature leaves half a file")
        if run(macho) or b"/home/xxx/x.c" not in read(macho) or len(ran) != 3 or os.path.basename(ran[1][-1]) != "engine":
            fail(f"the second try did not sign: {ran}")
    finally:
        sys.platform, subprocess.run = platform, called
    # The checkout's home and the engines', not a container's.
    away = os.path.join(work, "co"); os.makedirs(os.path.join(away, "scripts"))
    tool.accounts, tool.folders, tool.ROOT = real, folders, "/home/ada.b/checkout"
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
        shut = os.path.join(work, "shut", "in"); os.makedirs(shut); os.chmod(shut, 0)
        try:
            list(tool.naming([os.path.dirname(shut)], tool.needles())); fail("an unread folder passes")
        except PermissionError:
            pass
        os.chmod(shut, 0o700)
    print("PASS: programs lose the account's name and still run; all else is told and left")
finally:
    shutil.rmtree(work)
PY
