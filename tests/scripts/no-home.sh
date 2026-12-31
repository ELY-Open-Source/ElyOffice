#!/usr/bin/env bash
# Release builds hide the build machine's folders; no-home.py finds them.
set -euo pipefail

python3 -I - "$(cd "$(dirname "$0")/../.." && { pwd -W 2>/dev/null || pwd; })" <<'PY'
import os, re, shutil, subprocess, sys, tempfile, tomllib
root = sys.argv[1]
windows = os.name == "nt"
exe = ".exe" if windows else ""
bash = shutil.which("bash")
own = lambda name: os.environ.get(f"{name}_HOME") or os.path.join(os.path.expanduser("~"), f".{name}".lower())
real = {"RUSTUP_HOME": own("RUSTUP"), "CARGO_FORK_AUTO_UPDATE": "0", "PYTHONUTF8": "1"}


def run(command, home, cargo=None, at=None):
    env = {key: value for key, value in os.environ.items() if key not in ("CARGO_HOME", "CARGO_TARGET_DIR", "RUSTFLAGS")}
    env.update(real, HOME=home, USERPROFILE=home)
    if cargo:
        env["CARGO_HOME"] = cargo
    return subprocess.run(command, cwd=at, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")


def fail(what, done=None):
    sys.exit(f"FAIL: {what}" + (f": {done.returncode}\n{done.stdout}{done.stderr}" if done else ""))


def check(*paths, home, cargo=None, script=os.path.join(root, "scripts", "no-home.py")):
    return run([sys.executable, script, *paths], home, cargo)


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(text if isinstance(text, bytes) else text.encode())


work = os.path.realpath(tempfile.mkdtemp())
try:
    # Real builds, in homes named as homes may be.
    homes = ["plain", "O'Neil =a b", "Él 流𠀀📕"] + ([] if windows else ['quo"te\\'])
    for name in homes:
        home = os.path.join(work, name)
        clone = os.path.join(home, "src", "clone")
        for script in ("release-build.sh", "no-home.py"):
            write(os.path.join(clone, "scripts", script), open(os.path.join(root, "scripts", script), "rb").read())
        for file in ("rust-toolchain.toml", "rust-toolchain"):
            if os.path.exists(os.path.join(root, file)):
                shutil.copy(os.path.join(root, file), clone)
        write(os.path.join(clone, "Cargo.toml"), '[package]\nname = "one"\nversion = "0.0.0"\nedition = "2024"\n[workspace]\n')
        write(os.path.join(clone, "src", "main.rs"), 'include!(concat!(env!("OUT_DIR"), "/at.rs"));\nfn main() { println!("{}", at()); }\n')
        # Cargo picks where this goes, and rustc names it whole.
        write(os.path.join(clone, "build.rs"), "fn main() {\n    let at = std::path::Path::new(&std::env::var_os(\"OUT_DIR\").unwrap()).join(\"at.rs\");\n    std::fs::write(at, \"fn at() -> &'static str { file!() }\").unwrap();\n}\n")
        ways = [clone]
        if not windows:
            os.symlink(home, home + " link")
            ways.append(os.path.join(home + " link", "src", "clone"))
        for way in ways:
            at_home = os.path.dirname(os.path.dirname(way))
            program = os.path.join(way, "target", "release", "one" + exe)
            tool = os.path.join(way, "scripts", "no-home.py")
            for command, hidden in ((["cargo", "build", "--release"], False), ([bash, "scripts/release-build.sh"], True)):
                shutil.rmtree(os.path.join(way, "target"), ignore_errors=True)
                done = run(command, at_home, at=way)
                if done.returncode:
                    fail(f"{name}: {command[0]} does not build", done)
                done = check(program, home=at_home, script=tool)
                if (done.returncode == 0) != hidden:
                    fail(f"{name}: a build {'still names' if hidden else 'was not seen to name'} its folder", done)
    # Spellings no compiler here writes, and roots.
    count = 0
    def case(home, text, passes, cargo=None):
        global count
        for codec in ("utf-8", "utf-16-le"):
            count += 1
            path = os.path.join(work, f"case{count}", "program")
            write(path, b"\x7fELF\0\0" + text.encode(codec) + b"\0\0tail")
            done = check(os.path.dirname(path), home=home, cargo=cargo)
            if (done.returncode == 0) != passes or not passes and "program" not in done.stderr:
                fail(f"{home} in {text!a} as {codec}", done)
    top = "C:" if windows else ""
    for name in ("/home/ely", "/home/Ély", "/home/𠀀"):
        case(top + name, (top + name).replace("/", "\\") + "/x.rs", False)
        case(top + name, "cargo/registry/lib.rs ely/crates/one", True)
    case(top + "/home/ely", top + "/HOME/ELY/x.rs", False)
    # A longer name is another's folder, as GitHub's runneradmin.
    for other in ("ely2/x", "elyadmin/x", "ely-a/x", "ely_a/x", "ely.a/x"):
        case(top + "/home/ely", top + "/home/" + other, True)
        case(top + "/home/ely", top + "/home/" + other + " " + top + "/home/ely/x", False)
    for end in ("", ".", " a/x", "\u00e9/x", ";", "'s"):
        case(top + "/home/ely", top + "/home/ely" + end, False)
    case(top + "/home/ely", top + "/srv/cargo:/x.rs" if not windows else "C:/srv/cargo/x.rs", False, cargo=top + ("/srv/cargo" if windows else "/srv/cargo:"))
    case(top + "/home/ely", os.path.join(root, "crates"), False)
    if not windows:
        case("/root", "/root/private/x.rs", False)
        case("/root", "/rooted /root", True)
        case("/", "/usr/lib", True, cargo="/srv/cargo")
    # What could slip through is refused, not tried.
    for cargo in ("cargo", top + "/srv/a\nb", top + "/srv/a\x7fb"):
        done = check("--flags", home=top + "/home/ely", cargo=cargo)
        if done.returncode == 0 or "cannot hide" not in done.stderr:
            fail(f"CARGO_HOME={cargo!a} is not refused", done)
    for paths in ([os.path.join(work, "gone")], []):
        if check(*paths, home=top + "/home/ely").returncode == 0:
            fail("a missing path passes")
    # Every script that packs a release build checks it.
    scripts = [os.path.join(at, name) for at, _, names in os.walk(os.path.join(root, "packaging")) for name in names if name.endswith((".sh", ".ps1"))]
    for path in scripts + [os.path.join(root, "scripts", "ci.sh")]:
        text = re.sub(r"\\\r?\n", " ", open(path, encoding="utf-8").read())
        if re.search(r"cargo (?:build|rustc)\b[^\n]*(?:\s-r\b|--release|--profile[ =]release)", text):
            fail(f"{path} builds a release past release-build.sh")
        if "release-build.sh" in text and "no-home.py" not in text[text.rindex("release-build.sh"):]:
            fail(f"{path} packs a release build unchecked")
    print(f"PASS: {len(homes)} homes hidden in real builds, {count} spellings told apart, every release build checked")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY
