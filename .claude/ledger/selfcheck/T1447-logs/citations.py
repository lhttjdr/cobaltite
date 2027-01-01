#!/usr/bin/env python3
"""Check every file path and line number cited in design/interfaces.md and design/README.md."""
import os, re, sys
ROOT = "/home/demo/Workspaces/koopa-rs"
bad = 0
checked = 0
for name in ("design/interfaces.md", "design/README.md"):
    text = open(os.path.join(ROOT, name), encoding="utf-8").read()
    # paths in code spans, with optional "lines N and M"
    for m in re.finditer(r"`((?:crates|apps|docs|design|tools|reference)/[^`\s]+)`(?: lines? ([0-9][0-9, andto..-]*))?", text):
        path, nums = m.group(1), m.group(2)
        if any(c in path for c in "*<>{}"):
            continue
        if not os.path.exists(os.path.join(ROOT, path)):
            print(f"FAULT {name}: no file {path}")
            bad += 1
            continue
        checked += 1
        if nums and os.path.isfile(os.path.join(ROOT, path)):
            n = sum(1 for _ in open(os.path.join(ROOT, path), encoding="utf-8", errors="replace"))
            for num in re.findall(r"\d+", nums):
                if int(num) > n:
                    print(f"FAULT {name}: {path} has {n} lines, cited line {num}")
                    bad += 1
    # "path:line" inside backticks
    for m in re.finditer(r"`((?:crates|apps|docs|design|tools)/[^`:\s]+):(\d+)`", text):
        path, num = m.group(1), int(m.group(2))
        if any(c in path for c in "*<>{}"):
            continue
        if not os.path.exists(os.path.join(ROOT, path)):
            print(f"FAULT {name}: no file {path}")
            bad += 1
        else:
            n = sum(1 for _ in open(os.path.join(ROOT, path), encoding="utf-8", errors="replace"))
            checked += 1
            if num > n:
                print(f"FAULT {name}: {path} has {n} lines, cited line {num}")
                bad += 1
print(f"citations: {checked} checked, {bad} faults")
sys.exit(bool(bad))
