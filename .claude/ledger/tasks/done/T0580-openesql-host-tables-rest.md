---
id: T0580
title: "OpenESQL host tables in EXECUTE, OPEN and CALL; VARBINARY; hex COMP-1/2 parameter test"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3
actual_min: 41
progress: 100
state: merged
commits: 79211537a
worktree: ../koopa-rs-t0580-openesql-tables-exec
branch: t0580-openesql-tables-exec
depends: T0512 T0576
claims: crates/cobaltite-description sql/odbc + to_odbc.rs, cobaltite-interp sql (OpenESQL), docs/using/input/openesql.md; added by T0580 01:05: cobaltite-ir/src/sql.rs (OpenESQL host tables), cobaltite-rules unspecified/sql.toml + tests/unspecified_sql.rs (USQ090), cobaltite-java Unspecified.java + tests/sql.rs NOT_YET, cobaltite-semantics build.rs (SQL TYPE VARBINARY), docs unspecified-behaviour/evidence/compatibility
---

## Brief

Left open by T0512 (tasks/T0512-openesql-host-tables-types.md, Result/Open): host tables used in EXECUTE, OPEN and CALL, VARBINARY columns, and no test for hexadecimal COMP-1/COMP-2 parameters. Valid MF OpenESQL code is refused today, so high. Find the MF pages first (OpenESQL host arrays, HRDBRHESQL0K/0T and neighbours), then implement or refuse with page; ODBC tests via odbc-test.sh; Java equal or refused as not yet; docs en/zh/ja; compatibility table.

## Time

- 2026-12-26 00:41 → 01:22 runtime-engineer (41 min)
- 2026-12-26 01:22 → 01:27 reviewer (5 min)

## Log

- 2026-12-25 pm: created from T0512's report.
- 2026-12-26 00:41: started; reading T0512/T0576 results and MF pages.
- 2026-12-26 01:05: pages: EXECUTE xhp1742952515067 and CALL iaq1742951816041 have FOR :host_integer; OPEN xth1742952515813 has none; ホスト配列 BKDBDBHOSTU002 (VC 11.0, downloaded to reference) lists INSERT/UPDATE/DELETE input, SELECT/FETCH INTO, and CALL/EXECUTE multiple operations, not OPEN. Done in worktree: ODBC EXECUTE of prepared INSERT/UPDATE/DELETE with tables (to_odbc.rs sets_done, using()); OPEN USING tables of OpenESQL = new point USQ090 (cobaltite-ir sql_rows, claim extended to cobaltite-ir/src/sql.rs and cobaltite-rules sql.toml, nobody else running there); hex COMP-1/2 parameter test; docs en/zh/ja (openesql, unspecified-behaviour 345/USQ 61, evidence/sql, compatibility). EC2: interp sql 226/226, odbc-test.sh 16/16 + 37/37, java unspecified 2/2 (regenerated). CALL through ODBC stays refused as a whole (T0577 area). Next: VARBINARY. progress 55 (3 of 4 items coded+tested, docs done for them).

- 2026-12-26 01:22: VARBINARY/LONG-VARBINARY done (semantics SQL TYPE expansion, ir varchar/is_sql_binary, description set_host and ODBC param/fitted_cell, Raw::VarBinary/LongVarBinary, Java setHost mirror); manual_pages exempt line iaq1742951816041 removed (now cited); docs en/zh/ja + compatibility. EC2: interp sql 228/228, odbc-test.sh desc 16/16 + interp 38/38, java sql 257/257, java unspecified 2/2, descriptions 3/3, rules manual_pages 3/3 + unspecified_sql 17/17, semantics/ir/description green, cargo check --workspace --tests 0 warnings. Committed 79211537a. progress 100.

- 2026-12-26 01:27 reviewer: review of 79211537a vs 38dfd64b1: PASS (see Review). Read-only; no build.

## Result

- Commit 79211537a on t0580-openesql-tables-exec.
- EXECUTE of a prepared INSERT/UPDATE/DELETE with host tables in USING through ODBC, once per row, FOR :n honoured, USQ087 on a later row error (xhp1742952515067, BKDBDBHOSTU002); prepared statement with a result set refused. Test execute_with_host_tables_through_odbc_xhp1742952515067.
- OPEN USING with host tables (OpenESQL) = new point USQ090, refused at lowering at the default, unguaranteed level tested (host_tables_in_open_of_open_esql_usq090). Search record in docs/evidence/sql.md.
- SQL TYPE VARBINARY(n)/LONG-VARBINARY(n): sent as SQL_VARBINARY/SQL_LONGVARBINARY; into them bytes unchanged, x"00" fill, longer column cut with SQLWARN1/01004; answers path errors on a longer answer (varbinary_host_variables_of_open_esql_tvg1742952540748, varbinary_through_odbc_tvg1742952540748).
- Hex COMP-1/COMP-2 parameters as SQL_DOUBLE tested (hexadecimal_floating_point_through_odbc_uie1742952528511).
- Java: answers-path VARBINARY mirrored; the three ODBC tests listed NOT_YET (T0514).
- CALL with tables through ODBC not done: CALL through ODBC is refused as a whole (T0577).

## Notes for others
- 2026-12-26 01:22 T0580: for T0601: BKDBDBHOSTU002 says FOR <= 0 processes no rows and the smallest of FOR and the dimension is used; row_count refuses n<1 for OpenESQL today. For T0577: CALL with host tables through ODBC waits on CALL through ODBC. Gaps left: an implicit 49-level group (not SQL TYPE) as VARBINARY with a binary column still "needs a text"; SQL TYPE ROWID not expanded in semantics.
- 2026-12-26 00:40 pm: dispatched from origin/main 38dfd64b1.
- 2026-12-26 01:22 pm: 79211537a verified; review dispatched. USQ090 taken here (T0605 told to use USQ091).

## Review

- 2026-12-26 01:27 reviewer: **PASS** for 79211537a (no must-fix).
  - Checked: EXECUTE row-by-row path (to_odbc.rs ExecutePrepared, `dynamic_params_of` index i*n+k matches `host_values(&s.uses, row_count)`; FOR host last, excluded by `using()`); result-set / non-DML refusal before any execution, reached by `execute_with_host_tables_through_odbc_xhp1742952515067`; USQ087 at default and unguaranteed through EXECUTE; one-set error = driver error (matches scalar EXECUTE via `called`); USQ090 at lowering, default and unguaranteed, plus registry test; VARBINARY layout matches GUID-B5BE97B5/GUID-03F56450, set_host and Java setHost mirror with identical messages; docs en/zh/ja, totals 345/USQ 61, Unspecified.java 3 rows, compatibility tables; reference row and SHA256SUMS hash dcbf660a… equal the file in the main checkout.
  - Doubts / follow-ups (not blocking):
    1. FOR :n <= 0: BKDBDBHOSTU002 (downloaded here) says no rows are processed; `row_count` gives "the number of rows is 0, and has to be from 1 to 32767", now also for EXECUTE. Already passed to T0601; it is a misleading message for valid MF code, so T0601 should stay high.
    2. `only_ascii` (sql.rs:2062): with a source encoding set (e.g. Shift_JIS), `host_value` -> `host_sent` refuses non-ASCII bytes of a VARBINARY (and BINARY) host variable before ODBC binds its raw bytes; not tested. Pre-existing for BINARY.
    3. LONG-VARBINARY parts are always level 03 (build.rs part_at); an item declared at level 05 or deeper gets children with a lower level number than itself. Manual shows only level 01; untested.
    4. semantics expands VARBINARY/LONG-VARBINARY for every dialect, though GUID-03F56450 says OpenESQL only (VARBINARY: OpenESQL and DB2 ECM).
    5. `param` for VARBINARY checks the length item before the NULL indicator: a NULL with a garbage length is an error.
- 2026-12-26 01:27 pm: review PASS; ready-to-merge at 79211537a. Doubts 2-5 -> T0616.
- 2026-12-26 02:40 pm: merged in batch 277 (main c89bf5c76).
