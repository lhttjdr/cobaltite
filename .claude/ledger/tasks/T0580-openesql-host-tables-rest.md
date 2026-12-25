---
id: T0580
title: "OpenESQL host tables in EXECUTE, OPEN and CALL; VARBINARY; hex COMP-1/2 parameter test"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3
actual_min: 0
progress: 55
state: running
worktree: ../koopa-rs-t0580-openesql-tables-exec
branch: t0580-openesql-tables-exec
depends: T0512 T0576
claims: crates/cobaltite-description sql/odbc + to_odbc.rs, cobaltite-interp sql (OpenESQL), docs/using/input/openesql.md; added by T0580 01:05: cobaltite-ir/src/sql.rs (OpenESQL host tables), cobaltite-rules unspecified/sql.toml + tests/unspecified_sql.rs (USQ090), cobaltite-java Unspecified.java + tests/sql.rs NOT_YET, cobaltite-semantics build.rs (SQL TYPE VARBINARY), docs unspecified-behaviour/evidence/compatibility
---

## Brief

Left open by T0512 (tasks/T0512-openesql-host-tables-types.md, Result/Open): host tables used in EXECUTE, OPEN and CALL, VARBINARY columns, and no test for hexadecimal COMP-1/COMP-2 parameters. Valid MF OpenESQL code is refused today, so high. Find the MF pages first (OpenESQL host arrays, HRDBRHESQL0K/0T and neighbours), then implement or refuse with page; ODBC tests via odbc-test.sh; Java equal or refused as not yet; docs en/zh/ja; compatibility table.

## Time

- 2026-12-26 00:41 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created from T0512's report.
- 2026-12-26 00:41: started; reading T0512/T0576 results and MF pages.
- 2026-12-26 01:05: pages: EXECUTE xhp1742952515067 and CALL iaq1742951816041 have FOR :host_integer; OPEN xth1742952515813 has none; ホスト配列 BKDBDBHOSTU002 (VC 11.0, downloaded to reference) lists INSERT/UPDATE/DELETE input, SELECT/FETCH INTO, and CALL/EXECUTE multiple operations, not OPEN. Done in worktree: ODBC EXECUTE of prepared INSERT/UPDATE/DELETE with tables (to_odbc.rs sets_done, using()); OPEN USING tables of OpenESQL = new point USQ090 (cobaltite-ir sql_rows, claim extended to cobaltite-ir/src/sql.rs and cobaltite-rules sql.toml, nobody else running there); hex COMP-1/2 parameter test; docs en/zh/ja (openesql, unspecified-behaviour 345/USQ 61, evidence/sql, compatibility). EC2: interp sql 226/226, odbc-test.sh 16/16 + 37/37, java unspecified 2/2 (regenerated). CALL through ODBC stays refused as a whole (T0577 area). Next: VARBINARY. progress 55 (3 of 4 items coded+tested, docs done for them).

## Result

## Notes for others
- 2026-12-26 00:40 pm: dispatched from origin/main 38dfd64b1.
