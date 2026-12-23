"""Each app's launcher carries that app's icon (#272)."""
import importlib.util
import os
import subprocess
import sys

if sys.platform != "win32":
    sys.exit(print("SKIP: only Windows has the launcher"))
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
CHECK = os.path.join(ROOT, "packaging", "windows", "start-icon.py")
spec = importlib.util.spec_from_file_location("start_icon", CHECK)
start_icon = importlib.util.module_from_spec(spec)
spec.loader.exec_module(start_icon)
TARGET = os.environ.get("CARGO_TARGET_DIR", os.path.join(ROOT, "target"))
EXE = os.path.join(TARGET, "debug", "ely-start.exe")


def build(slug):
    env = {key: value for key, value in os.environ.items() if key != "ELY_LAUNCHES"}
    if slug:
        env["ELY_LAUNCHES"] = slug
    command = ["cargo", "build", "-q", "-p", "ely-start"]
    return subprocess.run(command, cwd=ROOT, env=env, capture_output=True, text=True, encoding="utf-8")


def carries(slug):
    ico = os.path.join(ROOT, "assets", "icons", f"{slug}.ico")
    return subprocess.run([sys.executable, CHECK, EXE, ico], capture_output=True).returncode == 0


with open(os.path.join(ROOT, "packaging", "apps.tsv"), encoding="utf-8") as table:
    slugs = [line.split("\t")[0] for line in table if line.startswith("ely-")]
assert slugs, "apps.tsv names no app"
for at, slug in enumerate(slugs):
    build(slug).check_returncode()
    if not carries(slug):
        sys.exit(f"FAIL: {slug}'s launcher has another icon or none")
    if carries(slugs[at - 1]):
        sys.exit(f"FAIL: the check takes {slug}'s icon for {slugs[at - 1]}'s")
if build("ely-none").returncode == 0:
    sys.exit("FAIL: a launcher for an unknown app builds")
build(None).check_returncode()
if start_icon.embedded(EXE):
    sys.exit("FAIL: a launcher for no app has an icon")
print(f"PASS: {len(slugs)} launchers carry their apps' icons")
