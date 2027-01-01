#!/usr/bin/env python3
"""Regenerate selfcheck/T1450-matrix.tsv with the tree dimension added (T1450 round 2, point 5).
Reads the existing matrix (drops a previous tree column), duplicates every combination for the two
repository states (main 33d6257cf7 without 代码; with T1445's 代码 joined 4d997b2120) and rewrites
the /code entries' answers."""
import csv, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
PATH = os.path.join(HERE, "..", "T1450-matrix.tsv")
TREES = ["main-33d6257cf7-no-code", "with-T1445-code-4d997b2120"]
OLD_CODE = "代码 (/code, T1445 joined 4d997b2120, in main after the 313 push)"
NEW_CODE = "代码 (/code, T1445 joined 4d997b2120, comes later; not in main 33d6257cf7)"

rows = list(csv.reader(open(PATH, encoding="utf-8"), delimiter="\t"))
old_header = rows[0]
if old_header[0] == "tree":
    old_header = old_header[1:]
    old_rows = [r[1:] for r in rows[1:]]
else:
    old_rows = rows[1:]
assert old_header[4] == "entry" and old_header[-1].startswith("answer"), old_header

out = [["tree"] + old_header]
counts = {t: 0 for t in TREES}
for r in old_rows:
    r = list(r)
    r[4] = r[4].replace(OLD_CODE, NEW_CODE)
    for tree in TREES:
        nr = [tree] + r
        entry, route, answer = r[4], r[5], r[-1]
        if entry.startswith("代码"):
            if route == "screen list":
                if tree.startswith("main"):
                    nr[-1] = ("main 33d6257cf7: no; T1445 joined 4d997b2120 comes later; after T1450: when it lands, "
                              "child of 知识 after 知识 and before 搜索; rows: G1 G10 G15 state the main counts without it, "
                              "and G1 G8 G10 G15 the counts with it")
                else:
                    nr[-1] = ("with T1445 (4d997b2120): yes, child of 知识 after 知识 and before 搜索; after T1450: same "
                              "under 知识; rows: G1 G8 G10 G15 (21 links, 26 labels, 25 nav icons in #main-menu, 26 in the aside)")
            elif tree.startswith("main"):
                nr[-1] = ("none: 代码 is not in main 33d6257cf7 (T1445 joined 4d997b2120, comes later); on main /code is "
                          "not a route, as /nowhere; G8 covers /code once merged, G1 G10 G15 state main counts without it")
        out.append(nr)
        counts[tree] += 1

with open(PATH, "w", encoding="utf-8", newline="") as f:
    w = csv.writer(f, delimiter="\t", lineterminator="\n")
    w.writerows(out)
print("header:", "\t".join(out[0]))
print("data rows:", len(out) - 1, counts)
