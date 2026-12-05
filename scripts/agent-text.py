#!/usr/bin/env python3
"""Writes docs/agent-text.md's inventory: agent-facing files, bytes, reads."""
import glob
import json
import re
import subprocess
import sys
from collections import Counter
from pathlib import Path

root = Path(__file__).resolve().parents[1]
doc = root / "docs/agent-text.md"
START, END = "<!-- agent-text:inventory -->", "<!-- /agent-text:inventory -->"
LIBRARY = "../Ely-GPUI-Components/"
# Sources whose cited Markdown counts as agent-facing.
SOURCES = ["agents.md", "docs/standing.md"]
WORK_LIST = "## 工作清单"


def cited(text: str) -> set[str]:
    """Markdown named in `text`, bare names found in docs."""
    found = set()
    for name in re.findall(r"[\w./-]+\.md", text):
        if name.startswith((".work/", "tasks/reviews/")) or name.lower() == "agents.md":
            continue
        for path in (name, "docs/" + name):
            if (root / path).is_file():
                found.add(path)
                break
    return found - {"docs/agent-text.md"}


def files() -> list[str]:
    names = {"CLAUDE.md", "agents.md", "tasks/TASKS.md", "PRD.md", "docs/acceptance.md", LIBRARY + "AGENTS.md", "reference/Ely-GPUI-Components/AGENTS.md"}
    for source in SOURCES:
        names |= cited((root / source).read_text(encoding="utf-8"))
    tasks = (root / "tasks/TASKS.md").read_text(encoding="utf-8")
    names |= cited(tasks[tasks.index(WORK_LIST):])
    tracked = subprocess.run(["git", "-C", str(root), "ls-files", "site/video/*/AGENTS.md", "site/video/*/CLAUDE.md"],
                             capture_output=True, text=True, check=True).stdout.split()
    names |= set(tracked)
    return sorted(n for n in names if (root / n).is_file())


def where(path: str) -> str | None:
    """A read path relative to this repository."""
    path = path.replace("\\", "/")
    for marker, prefix in (("/github/ely-gpui-components/", LIBRARY), ("/github/elyoffice/", "")):
        at = path.lower().find(marker)
        if at >= 0:
            rest = path[at + len(marker):]
            rest = re.sub(r"^\.claude/worktrees/[^/]+/|^\.work/[^/]+/[^/]+/", "", rest)
            return prefix + rest
    return None


def reads(transcripts: str) -> tuple[int, Counter]:
    count: Counter = Counter()
    paths = glob.glob(transcripts, recursive=True)
    for path in paths:
        with open(path, encoding="utf-8", errors="replace") as fh:
            for line in fh:
                if '"Read"' not in line:
                    continue
                try:
                    content = (json.loads(line).get("message") or {}).get("content")
                except ValueError:
                    continue
                for part in content if isinstance(content, list) else []:
                    if isinstance(part, dict) and part.get("type") == "tool_use" and part.get("name") == "Read":
                        name = where(str((part.get("input") or {}).get("file_path", "")))
                        if name and name.endswith(".md"):
                            count[name] += 1
    return len(paths), count


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit("usage: agent-text.py <glob of Claude Code transcripts, recursive>")
    total, count = reads(sys.argv[1])
    if total == 0:
        sys.exit(f"agent-text: no transcripts match {sys.argv[1]}")
    rows = [f"Read 计自 {total} 份会话记录（jsonl，递归）。", "", "| 文件 | 字节 | Read |", "| --- | ---: | ---: |"]
    names = files()
    for name in names:
        rows.append(f"| `{name}` | {(root / name).stat().st_size} | {count[name]} |")
    unread = [f"`{name}`" for name in names if count[name] == 0]
    rows += ["", "Read 为 0：" + "、".join(unread) + "。"]
    text = doc.read_text(encoding="utf-8")
    head, rest = text.split(START, 1)
    _, tail = rest.split(END, 1)
    doc.write_text(head + START + "\n" + "\n".join(rows) + "\n" + END + tail, encoding="utf-8", newline="\n")
    print(f"agent-text: {len(names)} files from {total} transcripts")


if __name__ == "__main__":
    main()
