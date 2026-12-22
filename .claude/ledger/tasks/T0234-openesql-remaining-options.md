---
id: T0234
title: "OpenESQL remaining options: GEN-SQLCA, BEHAVIOR=UNOPTIMIZED, AUTOCOMMIT, ESQLVERSION=2.0, TRANSACTION=AUTO"
owner: procobol-engineer
priority: medium
size: L
estimate_h: 3.6
actual_min: 0
progress: 10
started: 2026-12-23 01:08
state: running
worktree: ../koopa-rs-t0234-openesql-remaining
branch: t0234-openesql-remaining
depends: [T0229, T0231]
claims: [crates/cobaltite-rules/src/options.rs (OpenESQL part), crates/cobaltite-semantics (generated SQLCA)]
evidence: T0200 audit items #40 #47 #49 #51 #59; search records in docs/evidence.md (T0229)
updated: 2026-12-23 01:12
---

## Brief

Split from T0229 (its author sized the rest at 4–5 h). Implement or refuse with page IDs: GEN-SQLCA (generated SQLCA in the data division: a semantics change), BEHAVIOR=UNOPTIMIZED, AUTOCOMMIT, ESQLVERSION=2.0, TRANSACTION=AUTO. Split further before dispatch if more than one area. Start after T0229 is merged.

## Time
- 2026-12-23 01:08 → (open) procobol-engineer

## Log

- 2026-12-22 pm: created from T0229 Open.
- 2026-12-23 01:08 procobol-engineer: started; read README, T0229 Result, T0200 rows #40 #47 #49 #51 #59.

- 2026-12-23 01:12 procobol-engineer: pages read (ED 11.0 ja HRDBRHSQLO06, HRDBRHSQLO0K, HRDBRHSQLO08, HRDBRHSQLO05, HRDBRHESQL0Y, GUID-89019343, GUID-A6D23CA1, GUID-773F494B; ED 7.0 en GUID-F3AFCCF2; ED 2.3 ja GUID-643BE97C, GUID-F83D3B45). Plan:
  - (A) BEHAVIOR=UNOPTIMIZED accepted: OpenEsqlOptions.unoptimized; CLOSE_ON_COMMIT/ROLLBACK ignored, cursors stay open after COMMIT/ROLLBACK (GUID-A6D23CA1, GUID-773F494B); cursors not explicitly read only scroll (HRDBRHSQLO08, GUID-643BE97C); explicit FOR READ ONLY: whether it scrolls not stated -> scroll FETCH refused; primitives after UNOPTIMIZED refused (no column in the HRDBRHSQLO08 tables); ANSI92ENTRY with UNOPTIMIZED refused (conflicting close rules); SET SCROLLOPTION / SET CURSORTYPE refused under UNOPTIMIZED (HRDBRHESQL0Y: they take effect only then and change at run time whether later cursors scroll, which the IR fixes at DECLARE).
  - (B) AUTOCOMMIT, TRANSACTION=AUTO, ESQLVERSION=2.0 (= AUTOCOMMIT + CURSORCASE; its SET CONCURRENCY/SCROLLOPTION defaults matter only under UNOPTIMIZED, where KEYSET also scrolls) accepted; SET AUTOCOMMIT ON/OFF and BEGIN TRAN tracked per database in the description session (Rust sql.rs + Java CobolSql.java); in autocommit mode outside BEGIN TRAN each statement commits, and whether that closes the open cursors no page tells -> open cursors are marked (ended_by) so a FETCH needs its own answer, as after COMMIT today. SET AUTOCOMMIT ON then executes too (IR refusal removed).
  - (C) GEN-SQLCA: separable (semantics names like hirdb.rs + IR area like hirdb_area + Java), overlaps T0159 semantics files; proposed as its own task, refusal kept. Order: A, B, docs, then hand over.
## Result

## Notes for others
- 2026-12-23 pm: dispatched (box down for this task; write uncommitted, pre-review, test in the next round).
