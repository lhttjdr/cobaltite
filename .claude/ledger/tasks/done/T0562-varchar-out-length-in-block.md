---
id: T0562
title: "VARCHAR output in a PL/SQL block: length field set to the maximum first (Pro*COBOL 10.2 6-8)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: dropped
worktree:
branch:
depends: T0541
claims: description sql block binds for VARCHAR OUT, Java CobolSql
---

## Brief

Pro*COBOL 10.2 p. 6-8: for a VARCHAR host variable used as output in a PL/SQL block, the program must set the length field to the maximum length first. Cobaltite does not check or use this. Read the page (and 19c), decide what happens when the length field is not set (bind size from the length field?), and implement it in run and Java with tests, or refuse with the search recorded where the manual does not settle it.

Done: tests naming the page at the place, run and Java equal or Java refuses before running, docs en/zh/ja, compatibility table if support changes, 0 warnings, committed (git show --stat checked), never red.

## Time

## Log

- 2026-12-25 pm: created from the T0541/T0544 report (tasks/T0544-indicator-minus-2.md, Open).

## Result

## Notes for others
- 2026-12-26 06:07 pm: dropped: covered by T0571 (VARCHAR sized by its length field in a block, 6-1, 6-2, 6-8; tests and docs) and T0634 (USQ096, longer value than the field).
