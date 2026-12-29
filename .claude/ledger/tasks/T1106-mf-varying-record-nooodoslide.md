---
id: T1106
title: MF: length written of a RECORD VARYING record with an item behind an OCCURS DEPENDING ON table under NOODOSLIDE
short: 变长记录写出的长度
state: running
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree:
branch:
depends: []
claims: []
progress: 20
batch: 295
---

## Brief

HRLHLHPDF40I: length by the number of occurrences at the output statement; HRLHLHPDF40F (NOODOSLIDE): always the maximum. Since af483a839 the maximum is written without a word (RECORD VARYING without DEPENDING ON, item behind the table). Decide by pages and examples: 40F goes first, or a registered point. Row beside FILES-115, tests in the three ways, guide.

## Log

- 2026-12-29 12:03 pages read: HRLHLHPDF40I, HRLHLHPDF40F; the search goes on.
## Time

## Result

## Notes for others
