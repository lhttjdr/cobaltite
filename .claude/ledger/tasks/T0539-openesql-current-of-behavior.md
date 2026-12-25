---
id: T0539
title: "OpenESQL through ODBC: WHERE CURRENT OF, and cursors that scroll through BEHAVIOR (concurrency to the driver)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 2
actual_min: 0
progress: 80
updated: 2026-12-25 20:36
state: running
started: 2026-12-25 18:40
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0539-openesql-cursors
branch: t0539-openesql-cursors
depends: T0511
claims: crates/cobaltite-description sql/to_odbc.rs, odbc driver, ir cursor options
---

## Brief

Split from T0511 (tasks/T0511-openesql-cursors-connections.md, Result/Open). Implement WHERE CURRENT OF through ODBC (psqlODBC needs an updatable cursor: pass the concurrency from the BEHAVIOR directives), scrolling through BEHAVIOR for FOR UPDATE cursors, and SENSITIVE/INSENSITIVE, which are refused today. Points: ask the PM for a USQ code. Java refuses ODBC kinds before running (NOT_YET, T0514). Tests via tools/odbc-test.sh naming the page IDs; docs en/zh/ja. Start after T0511 is merged.

## Time
- 2026-12-25 18:40 → (open) runtime-engineer

## Log
- 2026-12-25 18:42 runtime-engineer: started in worktree koopa-rs-t0539-openesql-cursors (main 1b7641b8d + ledger); reading T0511 Result, to_odbc.rs, odbc.rs, driver.

- 2026-12-25 19:00 runtime-engineer: psqlODBC 16.00 probed with a C program on EC2: SQL_SCROLL_OPTIONS KEYSET|STATIC (no DYNAMIC), CONCURRENCY LOCK/VALUES -> 01S02 (ROWVER kept), SENSITIVITY HYC00, POSITIONED_STATEMENTS 0; WHERE CURRENT OF works only with UseDeclareFetch=1;Fetch=1 (server cursor named by SQLSetCursorName, PG folds unquoted names); updatable cursor FOR UPDATE -> FETCH 42601 (driver bug).
- 2026-12-25 19:20 runtime-engineer: pages: DECLARE CURSOR vrs1742952484075 (SCROLL/OPTIMISTIC pick a supported option), UPDATE/DELETE (Positioned) bmh1742952517431/fut1742952514698 (ODBC cursor name = COBOL name; switch to the cursor connection for the statement), FETCH wyi1742952484157 (same switch; answers note (b)), UPD_CURSOR/RO_CURSOR/UPD_CONCURRENCY BKDBDBESQL08F004-006 (standard ODBC types).
- 2026-12-25 20:30 runtime-engineer: implemented: rules CursorType/Concurrency kept from primitives; runtime Cursor updates/concurrency/written/sensitive; to_odbc opening() (type, concurrency, sensitivity, cursor name), positioned() at the cursor connection; driver open_as, scroll_options, optimistic, SQLSetCursorName. SCROLL/OPTIMISTIC with several options refused (point in T0545). Tests: odbc interp 27/27 (2 new: cursors_through_odbc_by_behavior_hrdbrhsqlo08, positioned_update_through_odbc_bmh1742952517431), interp sql 201/201, check workspace 0 warnings. Docs en/zh/ja openesql.md + compat note 19. progress 80 (code+tests+docs done; commit and remaining runs left).
- 2026-12-25 pm: split from T0511.

## Result

## Notes for others
- 2026-12-25 17:00 pm: from T0511 review (b): FETCH/CLOSE of a cursor opened at another connection runs on the cursor connection; no page says so. Cursor counterpart of USQ065: register a point (ask the PM for a code) or cite a page, with tests.
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0539-openesql-cursors. One agent: T0539, T0545, T0554 in order.
