#!/usr/bin/env python3
"""Commit messages on stdin carry no attribution lines."""
import re
import sys

LINE = re.compile(r"^\s*(co-authored-by:|generated with\b|🤖)", re.IGNORECASE)
text = sys.stdin.read()
if not text.strip():
    sys.exit("FAIL: no commit messages were read")
found = [line.strip() for line in text.splitlines() if LINE.search(line)]
for line in found:
    print(f"FAIL: an attribution line: {line}")
if found:
    sys.exit(1)
print("PASS: no commit carries an attribution line")
