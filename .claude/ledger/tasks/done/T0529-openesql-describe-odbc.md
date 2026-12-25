---
id: T0529
title: "OpenESQL through ODBC: DESCRIBE, PREPARE INTO, USING/INTO DESCRIPTOR (SQLDA from ODBC types)"
owner: procobol-engineer
priority: high
size: M
estimate_h: 3
actual_min: 46
progress: 100
state: merged
commits: [47735711e, 4a7f3c5bf]
finished: 2026-12-25 17:21
worktree: ../koopa-rs-t0529-openesql-describe
branch: t0529-openesql-describe
depends: T0510
claims: crates/cobaltite-interp/src/sql/to_odbc.rs, OpenESQL SQLDA code, docs/using/input/openesql.md
---

## Brief

Valid OpenESQL programs that DESCRIBE a prepared statement, PREPARE ... INTO, or EXECUTE/OPEN ... USING DESCRIPTOR against an ODBC database are refused today ("an SQLDA", tested in T0510). Implement them: map ODBC column/parameter types (SQLDescribeCol/SQLDescribeParam) to SQLTYPE/SQLLEN as the OpenESQL pages give, honouring the DESCRIBEDT* / DESCRIBEVARCHAR* directives and BEHAVIOR (HRDBRHESQL18, HRDBRHESQL0C). Where a page is silent, register a point (next free USQ065) with decide("CODE"), tested at default and non-default level. Java: refuse before running (NOT_YET, T0514) and keep cross-check lists equal. Tests via tools/odbc-test.sh (PostgreSQL) naming the pages; docs en/zh/ja; compatibility table. Start after T0510 is merged into main.

## Time
- 2026-12-25 16:33 → 17:03 procobol-engineer (30 min)
- 2026-12-25 17:05 → 17:25 reviewer (20 min, review of T0521+T0529)
- 2026-12-25 17:30 → 17:36 reviewer (6 min, re-review)
- 2026-12-25 17:05 → 17:21 procobol-engineer (16 min, review fixes)

## Log

- 2026-12-25 15:40 pm: created from T0510 report (Open).

- 2026-12-25 16:34 procobol-engineer: started after T0521 (0d1ee020d); read HRDBRHESQL18 (SQLDA, SQLTYPE values), HRDBRHESQL0C (DESCRIBE: default DATE/TIME/TIMESTAMP-RECORD, BEHAVIOR=OPTIMIZED strings), describe()/in_sqlda of sql.rs.

- 2026-12-25 17:03 procobol-engineer: implemented: Odbc::described (SQLDescribeCol of the prepared statement), odbc::sqlvar_of/sqlname_of (HRDBRHESQL18 map), options DESCRIBEDTCHAR/DTREC/VARCHAR49/PICX + BEHAVIOR effect, Column.precision_scale (DECIMAL SQLLEN bytes), sqlda_columns with USQ074/USQ075, SQLDA refusal removed in to_odbc and sql.rs (USING/INTO DESCRIPTOR), in_sqlda reads DECIMAL precision/scale from bytes. Registry USQ074/USQ075 (count 42, 313 points, inventory 553), Unspecified.java regenerated.
- 2026-12-25 17:03 procobol-engineer: EC2: check --workspace --tests 0 warnings; tools/odbc-test.sh description 12/12, interp odbc 23/23 (none skipped); interp sql (no odbc) 190/190 earlier + 4 rerun; description lib 56/56; rules unspecified_sql 10/10, unspecified 21/21, manual_pages 3/3, lib 79/79; java unspecified 2/2, not_yet 1/1. DESCRIBE SELECT LIST FOR / BIND VARIABLES FOR found refused at lowering (cobaltite-ir, not in claims): to_odbc branch removed, lowering refusal pinned in what_open_esql_still_refuses. Commit 47735711e. progress 100.

- 2026-12-25 17:25 reviewer: review of 0d1ee020d (T0521) + 47735711e (T0529), c15f90841..47735711e, read-only -> RETURN, 2 must-fix:
  1. sql.rs in_sqlda (~4177) now reads DECIMAL precision/scale from the bytes of SQLLEN, but `describe` (~3739) still writes a number when `precision_scale` is None, which is every description-answer column (`length = [7, 2]`). SQLLEN PIC S9(4) COMP-5, the form of the MF SQLDA, is little-endian here (cobaltite-runtime number.rs Native is_little), so p*256+s is stored [s, p] and read back as precision s, scale p. Scenario: an OpenESQL program with a COMP-5 SQLDA, run with description answers: DESCRIBE of a DECIMAL(7,2) column, then FETCH USING DESCRIPTOR -> "SQLLEN of PRICE has the precision 2 and the scale 7"; it worked before. All tests use BINARY SQLLEN (cases.rs:153), so none shows it. Fix: write the two bytes for 484/485 in `describe` on every path (precision_scale from the answer's [p, s]), and add a COMP-5 SQLDA test both ways (DESCRIBE then USING DESCRIPTOR; a program setting the bytes). Db2 (BINARY, big-endian) and the Oracle SQLDA (describes_oracle) are unaffected.
  2. DESCRIBEVARCHAR49 / DESCRIBEVARCHARPICX: only sqlvar_of has a unit test; the directive -> OpenEsqlOptions.describe_varchar49 -> sqlda_columns path has none (testing.md: each directive and each value). Add a place test: a VARCHAR column with SQL(DESCRIBEVARCHAR49) -> 448/449 and SQL(DESCRIBEVARCHARPICX) -> 452/453, as `directed` does for DESCRIBEDTCHAR/DTREC.
  Doubt: options.rs Behavior(ansi) sets describe_dt_char = Some(false) for BEHAVIOR=ANSI, so `DESCRIBEDTCHAR` followed by `BEHAVIOR=ANSI` gives records; GUID-158F8CE2 only says OPTIMIZED sets DESCRIBEDTCHAR ("leave" the default for others), so ANSI should probably not override an explicit DESCRIBEDTCHAR. PREPARE INTO runs SQLPrepare before USQ074/USQ075 can refuse (no data effect; acceptable).
  Checked OK: USQ074/USQ075 literal decides, place tests at default and unguaranteed, registry incl. measured; refusals before the SQLDA is written; DESCRIBE of an unprepared name unreachable (internal message); Java NOT_YET x3 with T0514; page IDs in tests; T0521: commit_allowed before the driver on written, EXECUTE IMMEDIATE and EXECUTE paths, tested; WroteOrLocked only when the statements said Maybe; TEMPORARY excluded; docs en/zh/ja present.

- 2026-12-25 17:21 procobol-engineer: review fixes, commit 4a7f3c5bf. (1) sql.rs describe writes the bytes [p, s] of 484/485 from precision_scale or the answer length on every path; Java CobolSql describe/usingDescriptor ported the same (write the bytes; read precision/scale from the two bytes). Test describe_with_a_comp5_sqlda_hrdbrhesql18: COMP-5 SQLDA under MF rules (SQLLEN shows 519, row right) and default rules (1794), plus a program setting the bytes itself (EXECUTE USING DESCRIPTOR value 1.50); passes in Java too (cross-check, not NOT_YET). (2) Place tests through ODBC: VARCHAR(12) with SQL(DESCRIBEVARCHAR49) -> 449/12, DESCRIBEVARCHARPICX -> 453/12, both -> last wins 453 (psqlODBC Unicode gives SQL_VARCHAR for VARCHAR, so the directive path is reached; no point noticed). (3) Doubt accepted: describe_dt_given; an explicit DESCRIBEDTCHAR/DTREC is not changed by BEHAVIOR (GUID-158F8CE2 only OPTIMIZED sets DTCHAR; GUID-D9FDAD96 DTREC overrides): tests DESCRIBEDTCHAR+BEHAVIOR=ANSI -> 385/10, DESCRIBEDTREC+BEHAVIOR=OPTIMIZED -> 387/6. Docs openesql en/zh/ja. EC2: check --workspace --tests 0 warnings; odbc-test description 12/12, interp 23/23; interp sql 191/191; java sql 219/219; rules lib 79/79, manual_pages 3/3. progress 100.

- 2026-12-25 17:36 reviewer: re-review of 4a7f3c5bf (47735711e unchanged) -> PASS. (1) describe writes [p, s] for 484/485 from precision_scale or the answer length (Rust precedence of & over == is right; Java parenthesized), in_sqlda reads the bytes in Rust and Java; describe_with_a_comp5_sqlda_hrdbrhesql18 covers MF little-endian (519) and default big-endian (1794) round trips and a program setting the bytes, run by the Java cross-check. (2) DESCRIBEVARCHAR49 -> 449, DESCRIBEVARCHARPICX -> 453, both -> last wins, through ODBC. (3) describe_dt_given keeps an explicit DESCRIBEDTCHAR/DTREC against a later BEHAVIOR or UNOPTIMIZED, tested both ways. (4) openesql.md en/zh/ja agree, CJK spacing ok.

## Result
Commit 47735711e on t0529-openesql-describe (after T0521 0d1ee020d). DESCRIBE and PREPARE INTO through ODBC fill the SQLDA from SQLDescribeCol: TINYINT/SMALLINT/INTEGER 502/500/496 len 1/2/4; NUMERIC/DECIMAL 484 with precision, scale in SQLLEN bytes 1, 2; CHAR 452; VARCHAR 452 (DESCRIBEVARCHARPICX) or 448 (DESCRIBEVARCHAR49); dates/times 386/390/394 (DESCRIBEDTREC, BEHAVIOR=ANSI/UNOPTIMIZED) or 384/388/392 (DESCRIBEDTCHAR, BEHAVIOR=OPTIMIZED/MAINFRAME); odd SQLTYPE when nullable; SQLNAME, or the position for an unnamed column. FETCH/EXECUTE/OPEN USING DESCRIPTOR and FETCH INTO DESCRIPTOR run through ODBC. Points: USQ074 (open SQLTYPE/SQLLEN: BIGINT, date/time SQLLEN, float, long, W types, unknown nullability; unguaranteed by-name) and USQ075 (date/time default; unguaranteed records), both tested at default and unguaranteed at the place (describe_through_odbc_usq074_usq075), registry test dynamic_sql_of_openesql_...; not yet at every level: binary/other ODBC types, SQLLEN overflow, precision > 255 (same test). Tests: describe_through_odbc_hrdbrhesql0c, describe_through_odbc_usq074_usq075, unit sqlvars_of_odbc_types_hrdbrhesql18; what_open_esql_still_refuses +2 (SELECT LIST FOR / BIND VARIABLES FOR refused at lowering). Java: ODBC kinds refused before running; 2 new tests in NOT_YET (T0514). Docs en/zh/ja: using/input/openesql.md, unspecified-behaviour.md (313 points, USQ 42, rows, sections, inventory 553), evidence/sql.md, dialects/compatibility/README.md note 19, todo.md item narrowed; unspecified-inventory.tsv +2. Open: DESCRIBE SELECT LIST FOR and BIND VARIABLES FOR of OpenESQL are refused by cobaltite-ir lowering (valid per HRDBRHESQL0C; follow-up needed, high: valid MF code refused); DESCRIBEVARCHAR49/PICX place-tested through ODBC (review fix 4a7f3c5bf); DECIMAL SQLLEN written as bytes on every path, COMP-5 SQLDA tested, Java same; explicit DESCRIBEDT* wins over BEHAVIOR; BKDBDBDATAS019-022 fetched to scratch, not added to reference/ (SHA256SUMS). Merge note: registry counts (USQ 40->42, 311->313, inventory 551->553) collide with other tasks adding USQ points: take the union, regenerate Unspecified.java.
## Notes for others
- 2026-12-25 16:21 pm: dispatched after batch 264 (main c15f90841).
- 2026-12-25 17:04 pm: 0d1ee020d/47735711e verified; review dispatched. DESCRIBE SELECT LIST/BIND VARIABLES lowering -> T0546.
- 2026-12-25 17:06 pm: review 2 must-fix (COMP-5 SQLLEN p/s swap regression; DESCRIBEVARCHAR49/PICX place test). Sent back.
- 2026-12-25 17:20 pm: 47735711e/4a7f3c5bf verified; re-review sent.
- 2026-12-25 17:21 pm: re-review PASS; ready-to-merge (t0529-openesql-describe 4a7f3c5bf).
- 2026-12-25 18:38 pm: merged in batch 267 (main 1b7641b8d).
