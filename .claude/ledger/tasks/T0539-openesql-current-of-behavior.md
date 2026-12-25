---
id: T0539
title: "OpenESQL through ODBC: WHERE CURRENT OF, and cursors that scroll through BEHAVIOR (concurrency to the driver)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 2
actual_min: 0
progress: 0
state: running
worktree:
branch:
depends: T0511
claims: crates/cobaltite-description sql/to_odbc.rs, odbc driver, ir cursor options
---

## Brief

Split from T0511 (tasks/T0511-openesql-cursors-connections.md, Result/Open). Implement WHERE CURRENT OF through ODBC (psqlODBC needs an updatable cursor: pass the concurrency from the BEHAVIOR directives), scrolling through BEHAVIOR for FOR UPDATE cursors, and SENSITIVE/INSENSITIVE, which are refused today. Points: ask the PM for a USQ code. Java refuses ODBC kinds before running (NOT_YET, T0514). Tests via tools/odbc-test.sh naming the page IDs; docs en/zh/ja. Start after T0511 is merged.

## Time

## Log

- 2026-12-25 pm: split from T0511.

## Result

## Notes for others
- 2026-12-25 17:00 pm: from T0511 review (b): FETCH/CLOSE of a cursor opened at another connection runs on the cursor connection; no page says so. Cursor counterpart of USQ065: register a point (ask the PM for a code) or cite a page, with tests.
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0539-openesql-cursors. One agent: T0539, T0545, T0554 in order.
