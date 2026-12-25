#!/usr/bin/env bash
# agent-text.py files sample reads; stale rows fail its check.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 - "$root/scripts/agent-text.py" "$work" <<'EOF'
import importlib.util, json, sys
from pathlib import Path

spec = importlib.util.spec_from_file_location("agent_text", sys.argv[1])
text = importlib.util.module_from_spec(spec)
spec.loader.exec_module(text)
work = Path(sys.argv[2])
repo = str(text.root).replace("\\", "/")
library = str(text.root.parent / "Ely-GPUI-Components").replace("\\", "/")
names = ["docs/standing.md", "AGENTS.md", "../Ely-GPUI-Components/AGENTS.md"]


def call(tool, given, cwd=repo):
    return {"cwd": cwd, "message": {"content": [{"type": "tool_use", "name": tool, "input": given}]}}


lines = [
    call("Read", {"file_path": f"{repo}/docs/standing.md"}),
    call("Read", {"file_path": f"{repo}/.claude/worktrees/lane/DOCS/Standing.md"}),
    call("Read", {"file_path": "./docs/standing.md"}),
    call("Read", {"file_path": f"{repo}/my notes.md"}),
    call("Read", {"file_path": repo.replace("ElyOffice", "NotElyOffice") + "/docs/standing.md"}),
    call("Read", {"file_path": f"{repo}/.work/notes/docs/standing.md"}),
    call("mcp__magpie__Bash", {"command": "cat docs/standing.md docs/standing.md/child docs\\agents.md\\child agents.md"}),
    call("PowerShell", {"command": f"Get-Content {library}/AGENTS.md"}),
    call("Grep", {"pattern": "x", "path": "../NotElyOffice/agents.md"}),
]
(work / "s.jsonl").write_text("\n".join(json.dumps(line) for line in lines), encoding="utf-8")
total, read, other, unfiled = text.touches(str(work / "*.jsonl"), names)
want = (1, {"docs/standing.md": 3}, {"docs/standing.md": 1, "AGENTS.md": 1, "../Ely-GPUI-Components/AGENTS.md": 1}, 3)
got = (total, dict(read), dict(other), unfiled)
if got != want:
    sys.exit(f"FAIL: agent-text filed {got}, not {want}")
report = text.doc.read_text(encoding="utf-8")
for name in ("AGENTS.md", "docs/standing.md"):
    head, table = report.split(f"## `{name}` 逐", 1)
    at = table.index("\n| --- |")
    stale = f"{head}## `{name}` 逐{table[:at]}\n| 9000–9001 | 1 | gone |{table[at:]}"
    want = text.coverage(report) + [f"{name} lines 9000–9001 pass its last line"]
    try:
        got = text.coverage(stale)
    except IndexError as error:
        got = repr(error)
    if sorted(got) != sorted(want):
        sys.exit(f"FAIL: a row past the end of {name} gave {got}, not {want}")
print("PASS: agent-text.py files sample reads by the real roots and refuses rows past a guide's end")
EOF
