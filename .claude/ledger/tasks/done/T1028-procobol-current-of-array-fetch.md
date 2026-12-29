---
id: T1028
title: Pro*COBOL: FETCH of two or more rows with a cursor used by CURRENT OF
short: Pro*COBOL：CURRENT OF 批量取数出错
state: merged
priority: high
size: S
estimate_h: 2
owner: docs-writer
worktree: ../koopa-rs-t1028-current-of
branch: t1028-current-of
depends: [T0909]
claims: [crates/cobaltite-description (to_database.rs), crates/cobaltite-java]
progress: 100
actual_min: 5
batch: 295
---

## Brief

PCR-094, by reading: only the first row of a FETCH into host tables loses its hidden ROWID, so a successful FETCH of two or more rows with CURRENT OF is broken in Rust and Java. Confirm at Oracle, correct, and test with UPDATE and DELETE ... WHERE CURRENT OF after it (which row is current: the page), partly filled last FETCH, FOR n.

## Cases

G = Pro*COBOL Programmer's Guide 10.2. For run, compiled and Java alike.

- C01 FETCH of 3 rows, no error | host tables and indicators have the columns, no ROWID (PCR-094)
- C02 UPDATE CURRENT OF after it | only the last row returned changes (G 7-13, 5-12)
- C03 FOR n FETCH of fewer than the tables have, then DELETE | the last of the n rows (PCR-101)
- C04 Last FETCH, NOT FOUND, 2 of 3 rows, then UPDATE | the last row it returned (PCR-102)
- C05 FETCH of no row, then UPDATE | SQL-02118 (PCR-103)
- C06 Host tables in the UPDATE or DELETE itself | stays refused (G 7-5)

## Log
- 2026-12-29 07:57 docs-writer: code, tests, rows and docs written on top of T0909; checked by reading and rustfmt only. Blocked: needs a pool machine with Oracle.
- 2026-12-29 12:48 PM: closed, in main with 09e9ae845.

## Time
- 2026-12-29 07:53 → 07:58 docs-writer: 5 min
- PCR-103 says what is ours. Patch saved anew.

## Result

- Nothing compiled, nothing committed. Patch: ~/.cobaltite/patches/batch294/t0909/t1028.patch, on 99ca27a8b with T0909's t0909-review3.patch (staged in the worktree; tree ab04c19be).
- `take_rowids` (Rust) and `takeRowids` (Java) take the hidden ROWID from every row, on the good path and after an error, and keep that of the last.
- Which row: G 7-13 "the latest row returned by a FETCH statement". G 7-14 says CURRENT OF cannot be used with host tables and selects the ROWID instead; read as host tables in the UPDATE or DELETE (as 7-5), not as those of the FETCH.
- Affected: none that ran. A FETCH of two rows or more ended the run (one value too many in the second row).
- To run: `cargo check --locked --workspace --tests`; description `the_row_of_current_of`; cli Oracle suite (`current_of_after_a_fetch_of_host_tables_7_13`, `rows_before_an_error_with_current_of_5_12_7_6`, forupdate); java `sql`; rules `design_cases`, `manual_pages`; `docs_contents`; precheck.
- Not confirmed at Oracle that it failed before: by reading only.

## Notes for others
- T0933 clears `current_rows` in `open_failed`/`openFailed` and marks cursors stale: other lines, same map.

## Review 1 (2026-12-29, pass by reading)

Text: last review of T0939. Minor: PCR-103 rests on "ours: not positioned on a row", 5-12 speaks only of no fetch done or a cursor not open. Not tested yet.
