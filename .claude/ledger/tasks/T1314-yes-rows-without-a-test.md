---
id: T1314
title: Case rows which say yes for a way that no test drives
short: 用例表写着已测、其实没有测试的行
state: todo
priority: high
size: S
estimate_h: 5
owner: -
worktree:
branch:
depends: [T1304]
claims: []
progress: 0
batch: -
---

## Brief

The external design rests on rows which nobody runs. Found by tools/dev/ways.py (T1304): 111 old rows, 70 of them in procobol-host-variables (compiled yes), the list is selfcheck/T1304-old-rows.txt; and 14 rows of delivery 306 (MFL-035 to 041, 050 to 054, CALLS-1850, STR-189). For each: drive the way in a test, or write the truth into the row. A red one is a defect: tell the PM. Pro*COBOL and Micro Focus tables first. ways.py --confirm prints them.

Also: the guide lookups by first match (found.md, 2026-12-31, review of T0702) are converted to `only()`.

## Log

## Time

## Result

## Notes for others
