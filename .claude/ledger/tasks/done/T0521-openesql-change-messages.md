---
id: T0521
title: "OpenESQL: misleading change messages (FOR UPDATE locks; MySQL DDL implicit commit)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 11
progress: 100
state: merged
commits: [0d1ee020d]
finished: 2026-12-25 16:33
worktree: ../koopa-rs-t0529-openesql-describe
branch: t0529-openesql-describe
depends: T0509
claims: crates/cobaltite-description/src/sql/to_odbc.rs, docs/using/input/openesql.md
---

## Brief

From the T0509 review (tasks/T0509-openesql-dirty-flag-fixes.md, 2026-12-25 13:5x):
1. PostgreSQL SELECT ... FOR UPDATE gets a transaction id, so USQ055/USQ058 refuse with "changes which no COMMIT or ROLLBACK ended" although nothing was written. Refusing is conservative and acceptable, but the message misleads, and openesql.md (en/zh/ja, "a query which only reads changes nothing") is inaccurate for FOR UPDATE. Fix the wording ("wrote or locked rows") or tell locks from writes if PostgreSQL lets us ask; test.
2. mysql: a definition (DDL) is marked Surely (to_odbc.rs:205), but MySQL DDL commits implicitly (MySQL reference manual, "Statements That Cause an Implicit Commit"). So INSERT; CREATE TABLE; end of run warns "which were rolled back" when the INSERT was committed. Fix the state after DDL on mysql, or refuse DDL on mysql while changes are pending, citing the page; test with the driver mock (no real MySQL by decision).
3. Nit: name HRDBRHESQL17 in the comment of texts_of_minus_19701_and_19702_through_odbc_usq059.

Done: code checklist of the ledger README; docs en/zh/ja.

## Time
- 2026-12-25 16:22 → 16:33 procobol-engineer (11 min)

## Log

- 2026-12-25 pm: created from T0509 review.
- 2026-12-25 16:23 procobol-engineer: started; reading to_odbc.rs, openesql.md.

- 2026-12-25 16:33 procobol-engineer: PG FOR UPDATE: Changes::WroteOrLocked (txid assigned, only queries ran), message "wrote or locked rows"; mysql DDL: commits_implicitly (AS_WRITTEN DDL but CREATE/DROP TEMPORARY), refused before the driver when the connection has pending statements, Odbc::committed() after success, TEMPORARY leaves state; written, EXECUTE IMMEDIATE and EXECUTE paths. Test definitions_commit_with_mysql_through_odbc_usq055 (kind=mysql on the test PostgreSQL), what_a_run_changed extended with FOR UPDATE. HRDBRHESQL17 in USQ059 comment.
- 2026-12-25 16:33 procobol-engineer: EC2: cargo check --workspace --tests 0 warnings; tools/odbc-test.sh description 11/11, interp 21/21 (none skipped); java not_yet_are_tests 1/1. Commit 0d1ee020d. progress 100 (3/3 brief items).

- 2026-12-25 17:25 reviewer: review of 0d1ee020d (T0521) + 47735711e (T0529), c15f90841..47735711e, read-only -> RETURN, 2 must-fix:
  1. sql.rs in_sqlda (~4177) now reads DECIMAL precision/scale from the bytes of SQLLEN, but `describe` (~3739) still writes a number when `precision_scale` is None, which is every description-answer column (`length = [7, 2]`). SQLLEN PIC S9(4) COMP-5, the form of the MF SQLDA, is little-endian here (cobaltite-runtime number.rs Native is_little), so p*256+s is stored [s, p] and read back as precision s, scale p. Scenario: an OpenESQL program with a COMP-5 SQLDA, run with description answers: DESCRIBE of a DECIMAL(7,2) column, then FETCH USING DESCRIPTOR -> "SQLLEN of PRICE has the precision 2 and the scale 7"; it worked before. All tests use BINARY SQLLEN (cases.rs:153), so none shows it. Fix: write the two bytes for 484/485 in `describe` on every path (precision_scale from the answer's [p, s]), and add a COMP-5 SQLDA test both ways (DESCRIBE then USING DESCRIPTOR; a program setting the bytes). Db2 (BINARY, big-endian) and the Oracle SQLDA (describes_oracle) are unaffected.
  2. DESCRIBEVARCHAR49 / DESCRIBEVARCHARPICX: only sqlvar_of has a unit test; the directive -> OpenEsqlOptions.describe_varchar49 -> sqlda_columns path has none (testing.md: each directive and each value). Add a place test: a VARCHAR column with SQL(DESCRIBEVARCHAR49) -> 448/449 and SQL(DESCRIBEVARCHARPICX) -> 452/453, as `directed` does for DESCRIBEDTCHAR/DTREC.
  Doubt: options.rs Behavior(ansi) sets describe_dt_char = Some(false) for BEHAVIOR=ANSI, so `DESCRIBEDTCHAR` followed by `BEHAVIOR=ANSI` gives records; GUID-158F8CE2 only says OPTIMIZED sets DESCRIBEDTCHAR ("leave" the default for others), so ANSI should probably not override an explicit DESCRIBEDTCHAR. PREPARE INTO runs SQLPrepare before USQ074/USQ075 can refuse (no data effect; acceptable).
  Checked OK: USQ074/USQ075 literal decides, place tests at default and unguaranteed, registry incl. measured; refusals before the SQLDA is written; DESCRIBE of an unprepared name unreachable (internal message); Java NOT_YET x3 with T0514; page IDs in tests; T0521: commit_allowed before the driver on written, EXECUTE IMMEDIATE and EXECUTE paths, tested; WroteOrLocked only when the statements said Maybe; TEMPORARY excluded; docs en/zh/ja present.

## Result
Commit 0d1ee020d on t0529-openesql-describe. (1) Changes::WroteOrLocked: a PostgreSQL transaction with an id where only queries ran is reported as "statements ... which wrote or locked rows ... (SELECT ... FOR UPDATE)" in USQ055/USQ058 messages; unit uncommitted_of_the_connections_odbc_usq055, what_a_run_changed_through_odbc_usq055 (function write and FOR UPDATE, default + unguaranteed). (2) kind=mysql: a definition (AS_WRITTEN DDL except CREATE/DROP TEMPORARY) leaves nothing open (Odbc::committed); one after pending statements is refused before the driver (written, EXECUTE IMMEDIATE, EXECUTE), citing MySQL 8.4 RM 15.3.3; test definitions_commit_with_mysql_through_odbc_usq055. (3) HRDBRHESQL17 named. Docs en/zh/ja: using/input/openesql.md, evidence/sql.md. No compatibility change (mysql stays ◐). Java: new test in NOT_YET (T0514). Shared code: Odbc trait +committed() (driver.rs only impl), Changes +WroteOrLocked.
## Notes for others
- 2026-12-25 16:21 pm: dispatched with T0529 (same to_odbc.rs), same agent and branch, first.
- 2026-12-25 17:04 pm: 0d1ee020d/47735711e verified; review dispatched. DESCRIBE SELECT LIST/BIND VARIABLES lowering -> T0546.
- 2026-12-25 17:06 pm: review PASS (0d1ee020d); merges with T0529 (same branch).
- 2026-12-25 17:21 pm: re-review PASS; ready-to-merge (t0529-openesql-describe 4a7f3c5bf).
- 2026-12-25 18:38 pm: merged in batch 267 (main 1b7641b8d).
