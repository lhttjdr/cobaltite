---
id: T0471
title: "LOB mock vs Oracle: FILECLOSEALL with no open file (ORA-22289) and LOADFROMFILE 0 on an opened BFILE (ORA-21560)"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1
actual_min: 16
progress: 60
state: waiting-for-box
started: 2026-12-25 10:47
updated: 2026-12-25 11:03
worktree: ../koopa-rs-t0471-lob-mock-differences
branch: t0471-lob-mock-differences
depends: T0380
commits: [953ceaf85]
evidence:
  - Pro*COBOL Programmer's Guide 10.2, 13-4 Table 13-1
  - PL/SQL Packages and Types Reference 19 DBMS_LOB GUID-027FBE8C GUID-25F5EE35 GUID-4D20E628 GUID-35960696
claims: crates/cobaltite-description/src/lob*, Java LOB mock, apps/cobaltite-cli/tests/oracle*.rs (LOB cases)
---

## Brief

Measured by T0380 on Oracle Free 23.26.4 (tasks/T0380-ub-sql-rest.md, Notes for others): DBMS_LOB.FILECLOSEALL with no file open raises ORA-22289, but the mock gives no error; LOADFROMFILE of amount 0 on an opened BFILE raises ORA-21560, but both the Rust and Java paths load nothing without error. Make the mock (Rust and Java) and the database path agree with the measurement, or register the point; tests at the place, Oracle suite, docs en/zh/ja.

## Time
- 2026-12-25 10:47 → 11:03 procobol-engineer (16 min)
- 2026-12-25 11:10 → (open) procobol-engineer

## Log

- 2026-12-25 08:22 pm: created from T0380's notes.
- 2026-12-25 10:47 procobol-engineer: started in worktree; box stopped, code first.
- 2026-12-25 10:52 procobol-engineer: evidence: Pro*COBOL Guide 10.2 13-4 Table 13-1 ("functional equivalent to the PL/SQL interface": LOADFROMFILE() = LOAD FROM FILE, FILECLOSEALL() = FILE CLOSE ALL; 13-12/13-14 silent). DBMS_LOB 19 downloaded to reference/oracle/plsql-packages-19/DBMS_LOB.html (README row + SHA256SUMS in the branch): FILECLOSEALL raises UNOPENED_FILE "No file has been opened in the session" (GUID-027FBE8C); LOADFROMFILE INVALID_ARGVAL for amount < 1 (GUID-25F5EE35; Rules and Limits GUID-4D20E628); codes 22289 / 21560 (Exceptions GUID-35960696). So documented, no new USQ point; T0380's refusal of LOAD 0 at every level replaced by ORA-21560.
- 2026-12-25 11:00 procobol-engineer: committed 953ceaf85 (checked by reading only; box stopped). lob.rs `documented_error` (AMERICAN texts measured by T0380; another NLS_LANG language refused before execution); FILE CLOSE ALL with none open -> -22289; LOAD 0 -> -21560 before the USQ008 check (opened or not), after locator/target checks. DB path sends amount 0 to LOADFROMFILE (oracle.rs, lob/database.rs; CobolDatabase.java, CobolSql.java DB branch); Java mock same. Tests: cases.rs `lob_errors_of_dbms_lob` (called from lobs_of_pro_cobol via lob_points_no_manual_settles; default + measured, opened/unopened, FILE CLOSE ALL none/one open/again, JAPANESE refusals with empty stdout; runs in interp and Java), java tests/sql.rs zero step now -21560 with no warning, oracle.rs: LOBZERO replaced by LOBERRORS which runs to ROLLBACK/DROP (settles the CBL_LP row-lock note), DB vs answers, run and Java on both. Docs en/zh/ja: compatibility README bullet, unspecified-behaviour, using/input/sql.md (LOBs), using/input/databases.md, evidence/sql.md; sql.toml comment. progress 60 (basis: code + docs + tests written; EC2 check/tests, Oracle runs and the SJIS measurement left).
- 2026-12-25 11:02 procobol-engineer: JA16SJIS X'822041' AMOUNT 2 program written but NOT committed (no .out until measured): apps/cobaltite-cli/tests/oracle-sjis/lobwrite-822041.cbl, untracked in the worktree. Unverified assumption the Oracle run checks: FILE CLOSE ALL after the only open BFILE was closed by FILE CLOSE ALL gives ORA-22289 again (doc wording "No file has been opened in the session"; mock uses "none open now"); LOBERRORS pins it. Remaining estimate: ~1 h active (EC2 check + interp/java tests ~20 min, oracle-test.sh + oracle_sjis ~20 min, sjis .out + doc line ~20 min).

## Result
Code-first round: 953ceaf85 on t0471-lob-mock-differences (not yet compiled or tested: box stopped). Open: on EC2 `cargo check --locked --workspace --tests`, `-p cobaltite-interp --test sql lobs_of_pro_cobol`, `-p cobaltite-java --test sql` (lobs_of_pro_cobol, accepted_lob_points_warn_as_run_does_13_14_13_16), `-p cobaltite-rules --test manual_pages`, then tools/oracle-test.sh (lob_points_measured_usq006_usq007_usq008) and oracle_sjis with lobwrite-822041 to measure and commit its .out.

## Notes for others
- 2026-12-25 08:45 pm: from T0380 review doubt: the LOAD-0 test program stops before ROLLBACK/DROP, so CBL_LP may be left with a row lock; make the lob test steps clean up or tolerate ORA-00054. Source: tasks/T0380-ub-sql-rest.md
- 2026-12-25 10:04 pm: from T0454 re-review: add an Oracle program writing X'822041' with AMOUNT 2 into a CLOB at a JA16SJIS database (measure what it stores), to pin bytes_of_sent_chars at the WRITE place. Source: tasks/T0454-decode-shown-java.md
- 2026-12-25 10:47 pm: dispatched code-first (box down; user 09:36 "派").
- 2026-12-25 11:04 pm: 953ceaf85 committed uncompiled (branch only; must be green before review). Waiting for box. COPY amount 0 -> T0481.
