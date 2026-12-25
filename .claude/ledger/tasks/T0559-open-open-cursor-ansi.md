---
id: T0559
title: "OPEN of an already open cursor under MODE=ANSI: SQL-02117 per Precompilers 1.8 Table 6-4"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0552
claims: Pro*COBOL OPEN of open cursor (description sql, Java CobolSql)
---

## Brief

OPEN of a cursor already open under MODE=ANSI/ANSI14 is a plain refusal, but Precompilers 1.8 Table 6-4 gives SQL-02117 for it (check Error Messages 19/21 for SQL-02117 and the MODE=ORACLE behaviour too). Implement what the manuals give in run and Java, with tests per MODE value; if a MODE is not settled, keep it refused with the search recorded.

Done: tests naming the page, run and Java equal or Java refuses before running, docs en/zh/ja, compatibility table if support changes, 0 warnings, committed, never red.

## Time

## Log

- 2026-12-25 pm: created from T0552 "Notes for others" (tasks/T0552-closed-cursor-statements.md).

## Result

## Notes for others
- 2026-12-25 19:36 pm: add from T0552 review: (a) a settled CLOSE after COMMIT no longer calls db.close, so the driver statement stays open until next OPEN/end: close it; (c) add an Oracle test of the settled re-CLOSE with the database at the default level under MODE=ORACLE (0) and MODE=ANSI (SQL-02114); (d) drive the never-opened CLOSE refusal under MODE=ANSI14 too.
