---
id: T0471
title: "LOB mock vs Oracle: FILECLOSEALL with no open file (ORA-22289) and LOADFROMFILE 0 on an opened BFILE (ORA-21560)"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1
actual_min: 39
progress: 100
state: merged
started: 2026-12-25 10:47
updated: 2026-12-25 11:33
finished: 2026-12-25 11:33
worktree: ../koopa-rs-t0471-lob-mock-differences
branch: t0471-lob-mock-differences
depends: T0380
commits: [953ceaf85, 49b0edafb]
evidence:
  - Pro*COBOL Programmer's Guide 10.2, 13-4 Table 13-1
  - PL/SQL Packages and Types Reference 19 DBMS_LOB GUID-027FBE8C GUID-25F5EE35 GUID-4D20E628 GUID-35960696
claims: crates/cobaltite-description/src/lob*, Java LOB mock, apps/cobaltite-cli/tests/oracle*.rs (LOB cases)
---

## Brief

Measured by T0380 on Oracle Free 23.26.4 (tasks/T0380-ub-sql-rest.md, Notes for others): DBMS_LOB.FILECLOSEALL with no file open raises ORA-22289, but the mock gives no error; LOADFROMFILE of amount 0 on an opened BFILE raises ORA-21560, but both the Rust and Java paths load nothing without error. Make the mock (Rust and Java) and the database path agree with the measurement, or register the point; tests at the place, Oracle suite, docs en/zh/ja.

## Time
- 2026-12-25 10:47 → 11:03 procobol-engineer (16 min)
- 2026-12-25 11:10 → 11:33 procobol-engineer (23 min)

## Log

- 2026-12-25 08:22 pm: created from T0380's notes.
- 2026-12-25 10:47 procobol-engineer: started in worktree; box stopped, code first.
- 2026-12-25 10:52 procobol-engineer: evidence: Pro*COBOL Guide 10.2 13-4 Table 13-1 ("functional equivalent to the PL/SQL interface": LOADFROMFILE() = LOAD FROM FILE, FILECLOSEALL() = FILE CLOSE ALL; 13-12/13-14 silent). DBMS_LOB 19 downloaded to reference/oracle/plsql-packages-19/DBMS_LOB.html (README row + SHA256SUMS in the branch): FILECLOSEALL raises UNOPENED_FILE "No file has been opened in the session" (GUID-027FBE8C); LOADFROMFILE INVALID_ARGVAL for amount < 1 (GUID-25F5EE35; Rules and Limits GUID-4D20E628); codes 22289 / 21560 (Exceptions GUID-35960696). So documented, no new USQ point; T0380's refusal of LOAD 0 at every level replaced by ORA-21560.
- 2026-12-25 11:00 procobol-engineer: committed 953ceaf85 (checked by reading only; box stopped). lob.rs `documented_error` (AMERICAN texts measured by T0380; another NLS_LANG language refused before execution); FILE CLOSE ALL with none open -> -22289; LOAD 0 -> -21560 before the USQ008 check (opened or not), after locator/target checks. DB path sends amount 0 to LOADFROMFILE (oracle.rs, lob/database.rs; CobolDatabase.java, CobolSql.java DB branch); Java mock same. Tests: cases.rs `lob_errors_of_dbms_lob` (called from lobs_of_pro_cobol via lob_points_no_manual_settles; default + measured, opened/unopened, FILE CLOSE ALL none/one open/again, JAPANESE refusals with empty stdout; runs in interp and Java), java tests/sql.rs zero step now -21560 with no warning, oracle.rs: LOBZERO replaced by LOBERRORS which runs to ROLLBACK/DROP (settles the CBL_LP row-lock note), DB vs answers, run and Java on both. Docs en/zh/ja: compatibility README bullet, unspecified-behaviour, using/input/sql.md (LOBs), using/input/databases.md, evidence/sql.md; sql.toml comment. progress 60 (basis: code + docs + tests written; EC2 check/tests, Oracle runs and the SJIS measurement left).
- 2026-12-25 11:02 procobol-engineer: JA16SJIS X'822041' AMOUNT 2 program written but NOT committed (no .out until measured): apps/cobaltite-cli/tests/oracle-sjis/lobwrite-822041.cbl, untracked in the worktree. Unverified assumption the Oracle run checks: FILE CLOSE ALL after the only open BFILE was closed by FILE CLOSE ALL gives ORA-22289 again (doc wording "No file has been opened in the session"; mock uses "none open now"); LOBERRORS pins it. Remaining estimate: ~1 h active (EC2 check + interp/java tests ~20 min, oracle-test.sh + oracle_sjis ~20 min, sjis .out + doc line ~20 min).
- 2026-12-25 11:10 procobol-engineer: box up (PM). 953ceaf85 green: check workspace 0 warnings, interp sql 158/158, java sql 186/186.
- 2026-12-25 11:20 procobol-engineer: oracle-test: oracle 17/18, lob_points failed: second FILE CLOSE ALL after one that closed the only open BFILE gave SQLCODE 0 on the DB (the mock assumed -22289). Measured in SQL*Plus (task container): FILECLOSEALL no error after FILEOPEN+FILECLOSE, again, after a failed FILEOPEN (ORA-22288), after ROLLBACK. So "No file has been opened in the session" literally. Fix: Session files_opened/files_unknown by (runtime context, AT); BFILE OPEN inserts; CONNECT and COMMIT/ROLLBACK RELEASE reset; REQUEST BEGIN marks unknown if one was opened -> FILE CLOSE ALL refused (tested). Java same. oracle_sjis: PROGRAM_COUNT 69->70.
- 2026-12-25 11:28 procobol-engineer: SJIS X'822041' AMOUNT 2 measured on the JA16SJIS container: run and compiled SQLCODE -22921, nothing stored (length 0); Java refuses (X'8220' as U+FFFD). .out/.java.out committed; docs sqlca.md en/zh/ja bullet.
- 2026-12-25 11:33 procobol-engineer: second run green: check 0 warnings (workspace + cli --features oracle), interp sql 158/158, java sql 186/186, oracle-test (task slot) description 51/51, oracle 18/18, oracle_sjis 8/8 (two_codes rerun after the .out), manual_pages 3/3. Committed 49b0edafb. target/tmp removed. progress 100.

## Result
Commits 953ceaf85, 49b0edafb on t0471-lob-mock-differences. LOAD of amount 0 gives ORA-21560 (opened or not) and FILE CLOSE ALL in a session where no BFILE was opened ORA-22289, in the answers (Rust, Java) as on the database (DBMS_LOB 19 documents both; 13-4 equivalence); database paths send amount 0. FILE CLOSE ALL after REQUEST BEGIN, where a BFILE had been opened, is refused (whether the session goes on is unknown). CBL_LP note settled (LOBERRORS runs to ROLLBACK/DROP). SJIS X'822041' AMOUNT 2: ORA-22921, nothing stored (lobwrite-822041). Tests: check 0 warnings; interp sql 158/158; java sql 186/186; manual_pages 3/3; oracle-test task slot description 51, oracle 18/18, oracle_sjis 8/8. Docs en/zh/ja: compatibility README, unspecified-behaviour, using/input/sql.md, databases.md, sqlca.md, evidence/sql.md; reference README + SHA256SUMS (DBMS_LOB 19). Open: COPY amount 0 is T0481. Not tested: the reset by COMMIT/ROLLBACK RELEASE alone (not observable without a new CONNECT, which is tested).

## Notes for others
- 2026-12-25 08:45 pm: from T0380 review doubt: the LOAD-0 test program stops before ROLLBACK/DROP, so CBL_LP may be left with a row lock; make the lob test steps clean up or tolerate ORA-00054. Source: tasks/T0380-ub-sql-rest.md
- 2026-12-25 10:04 pm: from T0454 re-review: add an Oracle program writing X'822041' with AMOUNT 2 into a CLOB at a JA16SJIS database (measure what it stores), to pin bytes_of_sent_chars at the WRITE place. Source: tasks/T0454-decode-shown-java.md
- 2026-12-25 10:47 pm: dispatched code-first (box down; user 09:36 "派").
- 2026-12-25 11:04 pm: 953ceaf85 committed uncompiled (branch only; must be green before review). Waiting for box. COPY amount 0 -> T0481.
- 2026-12-25 11:34 pm: 49b0edafb verified; review dispatched.
- 2026-12-25 11:37 pm: review (a1dae32bd9b93aac9) passed; ready-to-merge. Unmeasured orders relayed to T0481.
- 2026-12-25 12:26 pm: merged in batch 256 (main f0f88393e).
