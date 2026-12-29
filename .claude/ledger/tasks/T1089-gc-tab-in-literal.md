---
id: T1089
title: GnuCOBOL: a tab in an ordinary literal is kept, cobc 3.2 pads it
short: GC：普通字面量里的制表符应补空格
state: planned
priority: medium
size: S
estimate_h: 1
owner: grammar-engineer
worktree:
branch:
depends: [[T1060]]
claims: [[crates/cobaltite-cobol]]
progress: 0
batch: 295
---

## Brief

VALUE "A<TAB>B" gives X"41202042" in cobc 3.2 (tab stops of 8, --tab-length); we keep x"09". Measure the other places too (comments do not matter), correct in the reader for GC, rows, tests in three ways.

## Log

## Time

## Result

## Notes for others
