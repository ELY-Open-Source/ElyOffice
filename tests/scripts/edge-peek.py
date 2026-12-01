"""Real window: the hidden right panel peeks on hover."""
import json
import os
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "perf"))
import drive
import run

STRIP = "Peek right panel"
# Set inside linux.sh's Xvfb, which has no window manager.
INSIDE_X = "ELY_EDGE_PEEK_X"
linux, inside_x = sys.platform.startswith("linux"), os.environ.get(INSIDE_X) == "1"
if sys.platform == "darwin":
    sys.exit(print("SKIP: no pointer driver for macOS here"))
if linux and not inside_x:
    # X11: XTest moves the pointer; the X server reports leaves.
    tool = os.path.relpath(os.path.abspath(__file__), os.path.join(drive.ROOT, "tests", "perf"))
    env = dict(os.environ, ELY_PERF_TOOL=tool, ELY_PERF_DISPLAY="23", **{INSIDE_X: "1"})
    sys.exit(subprocess.run(["bash", os.path.join(drive.ROOT, "tests", "perf", "linux.sh")], env=env).returncode)
for args in (["-p", "ely-lok", "--bin", "ely-lok-worker"], ["-p", "ely-doc"]):
    subprocess.run(["cargo", "build", "-q", *args, "--manifest-path", os.path.join(drive.ROOT, "Cargo.toml")], check=True)
meta = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1", "--manifest-path",
                       os.path.join(drive.ROOT, "Cargo.toml")], capture_output=True, text=True, check=True).stdout
target = json.loads(meta)["target_directory"]
work = tempfile.mkdtemp()
run.HOST = drive.Linux() if linux else drive.host(work)
run.HOST.exe = lambda slug, frames: os.path.join(target, "debug", slug + (".exe" if os.name == "nt" else ""))
home = os.path.join(work, "home")
os.makedirs(os.path.join(home, "ely-doc"))
with open(os.path.join(home, "ely-doc", "settings.json"), "w", encoding="utf-8") as out:
    json.dump({"panels": {"right_hidden": True}}, out)
sample = os.path.join(drive.ROOT, "tests", "fixtures", "office", "t.docx")
app = run.App("ely-doc", home, args=[sample])
try:
    app.wait(r": opened t\.docx as tab", timeout=120)
    pid = app.process.pid
    app.front()
    x, _, width, _ = map(int, run.HOST.rect(pid).split(","))
    if x <= 20 and width >= 1900:
        sys.exit("FAIL: the window fills the screen; the pointer cannot leave it")
    run.HOST.park(pid)

    def step(act, said, why):
        since = len(app.lines())
        act()
        app.wait(rf"layout: edge panel {said}", since=since, timeout=10)
        print(f"ok: {why}")

    hover = lambda: run.HOST.helper("hover", pid, STRIP) if linux else run.HOST.ui("hover", pid, STRIP)
    step(hover, "shown", "the pointer on the strip shows the panel")
    step(lambda: run.HOST.park(pid), "hidden", "leaving the window from the strip hides it")
    step(hover, "shown", "coming back to the pixel it left shows it again")
    step(lambda: run.HOST.park(pid), "hidden", "leaving again hides it")
finally:
    app.stop()
print(f"ok: edge peek on {run.HOST.name}")
