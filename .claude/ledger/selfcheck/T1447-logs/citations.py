#!/usr/bin/env python3
"""Check every file path and line citation in design/interfaces.md and design/README.md.
A line citation has the form `<path>` line N (`token`) or `<path>` lines N (`token`), M (`token`);
for a range N-M or N to M the token must stand somewhere in the range. Every named token (the
backticked text inside the parentheses after the line number) must stand on the cited line.
A line number without a named token, or without the path before it, is a fault."""
import os, re, sys

ROOT = "/home/demo/Workspaces/koopa-rs"
bad = 0
cites = 0
paths = 0
PATH = re.compile(r"`((?:crates|apps|docs|design|tools|reference)/[^`\s]+)`")
ITEM = re.compile(r"(\d+)(?:\s*(?:-|to)\s*(\d+))?\s*\(((?:`[^`]+`|[^`)])*)\)")
KEY = re.compile(r"\blines?\s+")


def read(path):
    with open(os.path.join(ROOT, path), encoding="utf-8", errors="replace") as f:
        return f.read().splitlines()


for name in ("design/interfaces.md", "design/README.md"):
    text = open(os.path.join(ROOT, name), encoding="utf-8").read()
    # 1. every backticked path exists (skipping globs and placeholders)
    for m in PATH.finditer(text):
        p = m.group(1)
        if any(c in p for c in "*<>{}…$") or " " in p:
            continue
        if not os.path.exists(os.path.join(ROOT, p)):
            print(f"FAULT {name}: no file {p}")
            bad += 1
            continue
        paths += 1
    # 2. each `path` ... line N (`token`) citation: token stands on line N or in the range N-M
    path_positions = [m for m in PATH.finditer(text)]
    covered = [False] * len(text)
    for i, m in enumerate(path_positions):
        p = m.group(1)
        if any(c in p for c in "*<>{}…$") or " " in p:
            continue
        if not os.path.isfile(os.path.join(ROOT, p)):
            continue
        end = path_positions[i + 1].start() if i + 1 < len(path_positions) else len(text)
        lines = read(p)
        for k in KEY.finditer(text, m.end(), end):
            item = ITEM.match(text, k.end())
            if not item:
                continue
            pos = k.end()
            while item:
                a = int(item.group(1))
                b = int(item.group(2)) if item.group(2) else a
                inner = item.group(3)
                tokens = re.findall(r"`([^`]+)`", inner)
                if not tokens:
                    print(f"FAULT {name}: {p} line {a}: no named symbol in ({inner})")
                    bad += 1
                if a < 1 or b > len(lines) or a > b:
                    print(f"FAULT {name}: {p} has {len(lines)} lines, cited {a}-{b}")
                    bad += 1
                else:
                    chunk = "\n".join(lines[a - 1:b])
                    for tok in tokens:
                        cites += 1
                        if tok not in chunk:
                            print(f"FAULT {name}: {p} line {a}{'-'+str(b) if b != a else ''}: no `{tok}` on it")
                            bad += 1
                pos = item.end()
                for x in range(m.start(), pos):
                    covered[x] = True
                sep = re.match(r"\s*(?:,|and|;)\s*(?:lines?\s+)?", text[pos:])
                if not sep:
                    break
                probe = pos + sep.end()
                nxt = ITEM.match(text, probe)
                if not nxt:
                    break
                pos = probe
                item = nxt
    # 3. no line number left without a path and a named symbol
    for m in re.finditer(r"\blines?\s+\d+", text):
        if not covered[m.start()]:
            print(f"FAULT {name}: line citation without a path and a named symbol: {text[m.start():m.start()+50]!r}")
            bad += 1

print(f"citations: {cites} named symbols checked on their cited lines, {paths} paths checked, {bad} faults")
sys.exit(bool(bad))
