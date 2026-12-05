#!/usr/bin/env python3
"""Rules agents.md once stated, checked on tracked files."""
import re
import subprocess
import tomllib
import sys
from pathlib import Path

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[2]
# Only ely_ui starts gpui; clippy.toml bars the rest.
STARTS = ("crates/ely-ui/src/run.rs", "crates/ely-ui/src/pick.rs", "crates/ely-ui/tests/startup_panic.rs")
ENTRIES = (
    "gpui_platform::application",
    "gpui_platform::headless",
    "gpui_platform::linux",
    "gpui_platform::application_with_web_backend",
    "gpui_platform::single_threaded_web",
    "gpui::Application::with_platform",
    "gpui::Application::new_inaccessible",
)


def tracked(*patterns: str) -> list[str]:
    out = subprocess.run(["git", "-C", str(root), "ls-files", "-z", "--", *patterns], check=True, capture_output=True).stdout
    return [name for name in out.decode().split("\0") if name]


failed = []
for name in tracked("apps/*.rs", "crates/*.rs"):
    text = (root / name).read_text(encoding="utf-8")
    # Drawn title bars skip the window hook; use guard_close.
    if "on_window_should_close" in text:
        failed.append(f"{name}: uses on_window_should_close; ask through shell::guard_close")
    allows = text.count("disallowed_methods")
    if allows > (1 if name in STARTS else 0):
        failed.append(f"{name}: allows a disallowed gpui start {allows} times; start through ely_ui::run")
    if re.search(r"(allow|expect)\s*\(\s*clippy\s*::\s*(all|style)\b", text):
        failed.append(f"{name}: allows a whole clippy group, which hides disallowed starts")
config = root / "clippy.toml"
barred = tomllib.loads(config.read_text(encoding="utf-8")).get("disallowed-methods", []) if config.is_file() else []
listed = {entry["path"] if isinstance(entry, dict) else entry for entry in barred}
for entry in ENTRIES:
    if entry not in listed:
        failed.append(f"clippy.toml: does not bar {entry}")
# File types never name LibreOffice.
for name in tracked("packaging/types.tsv"):
    if "libreoffice" in (root / name).read_text(encoding="utf-8").lower():
        failed.append(f"{name}: names LibreOffice")
for line in failed:
    print(f"FAIL: {line}")
if failed:
    sys.exit(1)
print("PASS: closing, gpui starts and file types keep the guide's rules")
