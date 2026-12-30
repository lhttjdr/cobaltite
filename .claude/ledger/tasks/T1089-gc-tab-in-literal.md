---
id: T1089
title: GnuCOBOL: a tab in an ordinary literal is kept, cobc 3.2 pads it
short: GC：普通字面量里的制表符应补空格
state: running
priority: medium
size: S
estimate_h: 1
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1070-t1089
branch: t1070-t1089
depends: [T1060]
claims: [crates/cobaltite-cobol]
progress: 0
batch: 302
---

## Brief

VALUE "A<TAB>B" gives X"41202042" in cobc 3.2 (tab stops of 8, --tab-length); we keep x"09". Measure the other places too (comments do not matter), correct in the reader for GC, rows, tests in three ways.

## Log
- 2026-12-30 13:10 task-investigator: study: true in main. The padding is there and gives what cobc gives; only the condition of Pro*COBOL is in the way. 1 h, points written. studies/T1089.md.

## Time
- 2026-12-30 13:11 → (open) java-engineer

## Result

## Notes for others
