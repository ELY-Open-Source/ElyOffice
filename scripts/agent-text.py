#!/usr/bin/env python3
"""Writes docs/agent-text.md's inventory and checks its classification tables."""
import glob
import json
import re
import subprocess
import sys
from collections import Counter
from pathlib import Path

root = Path(__file__).resolve().parents[1]
REPORT = "docs/agent-text.md"
doc = root / REPORT
START, END = "<!-- agent-text:inventory -->", "<!-- /agent-text:inventory -->"
# Records, not guidance: left out of the inventory.
RECORDS = ("tasks/reviews/", "docs/perf/", "docs/releases/", "site/changelog/", "vendor/", "reference/")
# The library's guide, wherever a copy sits.
LIBRARY = ("../Ely-GPUI-Components/AGENTS.md", "reference/Ely-GPUI-Components/AGENTS.md", ".work/Ely-GPUI-Components/AGENTS.md")
EVERY = ("CLAUDE.md", "AGENTS.md")
POINTERS = ("AGENTS.md", "docs/standing.md")
SHELLS = ("Bash", "PowerShell", "Grep", "Glob")
# Heading, guide, sized, covered lines (None: all).
TABLES = (("## `AGENTS.md` 逐行归类", "AGENTS.md", False, None), ("## `docs/standing.md` 逐条归类", "docs/standing.md", True, (7, 43)))
MD = re.compile(r"[^\s'\"`;|&<>()=,]+\.md(?![\w./\\-])", re.I)


def git(*args: str) -> str:
    return subprocess.run(["git", "-C", str(root), *args], capture_output=True, text=True, encoding="utf-8", check=True).stdout


def files() -> list[str]:
    names = [n for n in git("ls-files", "*.md").split("\n") if n and not n.startswith(RECORDS) and n != REPORT]
    return sorted(set(names) | {n for n in LIBRARY if (root / n).is_file()}, key=str.lower)


def whole(low: str) -> re.Pattern:
    """`low` as a whole path."""
    return re.compile(r"(?:^|[^\w./-])" + re.escape(low) + r"(?![\w./-])")


def loading(name: str, cited: str) -> str:
    if name in EVERY:
        return "每会话"
    if re.fullmatch(r"site/video/[^/]+/(AGENTS|CLAUDE)\.md", name):
        return "目录内"
    if name in LIBRARY:
        return "组件库"
    return "被指向" if whole(name.lower()).search(cited) else "无人指向"


def norm(path: str) -> str:
    low = path.replace("\\", "/").lower()
    low = re.sub(r"^/([a-z])/", r"\1:/", low)
    return re.sub(r"(^|/)(\./)+", r"\1", low)


def where(path: str, cwd: str, known: dict[str, str]) -> str | None:
    """The listed file a path names, if any."""
    low = norm(path)
    if not re.match(r"^([a-z]:)?/", low):
        low = norm(cwd).rstrip("/") + "/" + low
    repo = norm(str(root)).rstrip("/") + "/"
    library = norm(str(root.parent / "Ely-GPUI-Components")).rstrip("/") + "/"
    if low.startswith(library):
        rel = "../ely-gpui-components/" + low[len(library):]
    elif low.startswith(repo):
        rel = re.sub(r"^\.claude/worktrees/[^/]+/", "", low[len(repo):])
    else:
        return None
    return known.get(rel)


def touches(transcripts: str, names: list[str]) -> tuple[int, Counter, Counter, int]:
    known = {n.lower(): n for n in names}
    read: Counter = Counter()
    other: Counter = Counter()
    unfiled = 0
    paths = glob.glob(transcripts, recursive=True)
    for path in paths:
        with open(path, encoding="utf-8", errors="replace") as fh:
            for line in fh:
                if '"tool_use"' not in line or ".md" not in line.lower():
                    continue
                try:
                    entry = json.loads(line)
                except ValueError:
                    continue
                content = (entry.get("message") or {}).get("content")
                cwd = str(entry.get("cwd", ""))
                for part in content if isinstance(content, list) else []:
                    if not (isinstance(part, dict) and part.get("type") == "tool_use"):
                        continue
                    tool, given = str(part.get("name", "")).split("__")[-1], part.get("input") or {}
                    if tool == "Read" and str(given.get("file_path", "")).lower().endswith(".md"):
                        name = where(str(given["file_path"]), cwd, known)
                        if name:
                            read[name] += 1
                        else:
                            unfiled += 1
                    elif tool in SHELLS:
                        said = " ".join(str(v) for v in given.values())
                        named = {where(token, cwd, known) for token in MD.findall(said)} - {None}
                        other.update(named)
    return len(paths), read, other, unfiled


def ranges(cell: str) -> list[int]:
    lines = []
    for part in re.split(r"[、,]", cell):
        bounds = re.findall(r"\d+", part)
        if len(bounds) == 1:
            lines.append(int(bounds[0]))
        elif len(bounds) == 2:
            lines += range(int(bounds[0]), int(bounds[1]) + 1)
    return lines


def coverage(text: str) -> list[str]:
    """Each table's rows cover its file's content lines once."""
    problems = []
    for heading, name, sized, span in TABLES:
        section = text.split(heading, 1)[1].split("\n## ", 1)[0]
        guide = (root / name).read_text(encoding="utf-8").removesuffix("\n").split("\n")
        seen: Counter = Counter()
        rows = re.findall(r"^\| ([0-9–、,]+) \| ([0-9]+ \| )?", section, re.M)
        for cell, size in rows:
            numbers = ranges(cell)
            if max(numbers) > len(guide):
                problems.append(f"{name} lines {cell} pass its last line")
                continue
            seen.update(set(numbers))
            if sized and sum(len(guide[n - 1].encode()) for n in numbers) != int(size.strip(" |")):
                problems.append(f"{name} lines {cell} are not {size.strip(' |')} bytes")
        covered = [n for n in seen if seen[n]]
        if not covered:
            problems.append(f"{name}: the table lists no lines")
            continue
        first, last = span or (1, len(guide))
        for number in range(first, last + 1):
            line = guide[number - 1]
            content = line.strip() and not line.startswith(("#", "```", "| ---"))
            if content and seen[number] != 1:
                problems.append(f"{name} line {number} lies in {seen[number]} rows")
    return problems


def main() -> None:
    if sys.argv[1:] == ["--check"]:
        problems = coverage(doc.read_text(encoding="utf-8"))
        for problem in problems:
            print(f"FAIL: {problem}")
        if problems:
            sys.exit(1)
        print("PASS: the classification tables cover their guides")
        return
    if len(sys.argv) != 2:
        sys.exit("usage: agent-text.py <glob of Claude Code transcripts, recursive> | --check")
    names = files()
    total, read, other, unfiled = touches(sys.argv[1], names)
    if total == 0:
        sys.exit(f"agent-text: no transcripts match {sys.argv[1]}")
    cited = " ".join((root / n).read_text(encoding="utf-8") for n in POINTERS).lower()
    rows = [f"计自 {total} 份会话记录（jsonl，递归）；Read 指不到清单里文件的 {unfiled} 次未归档。", "",
            "| 文件 | 字节 | 载入 | Read | 点名 |", "| --- | ---: | --- | ---: | ---: |"]
    for name in names:
        rows.append(f"| `{name}` | {(root / name).stat().st_size} | {loading(name, cited)} | {read[name]} | {other[name]} |")
    silent = [f"`{n}`" for n in names if read[n] == 0 and other[n] == 0]
    rows += ["", f"两列皆为 0（未被点名）的 {len(silent)} 份：" + ("、".join(silent) if silent else "无") + "。"]
    text = doc.read_text(encoding="utf-8")
    head, rest = text.split(START, 1)
    _, tail = rest.split(END, 1)
    doc.write_text(head + START + "\n" + "\n".join(rows) + "\n" + END + tail, encoding="utf-8", newline="\n")
    print(f"agent-text: {len(names)} files from {total} transcripts, {unfiled} reads unfiled")


if __name__ == "__main__":
    main()
