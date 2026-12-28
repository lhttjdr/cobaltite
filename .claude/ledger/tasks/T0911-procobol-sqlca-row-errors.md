---
id: T0911
title: Pro*COBOL - SQLCA warnings and errors in a row of a host table
short: Pro*COBOL 状态区与行内错误
state: running
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0911-procobol-sqlca
branch: t0911-procobol-sqlca
depends: [T0870]
claims: [crates/cobaltite-description, crates/cobaltite-java/src/CobolDatabase.java, crates/cobaltite-java/src/CobolSql.java, crates/cobaltite-java/src/CobolDescription.java, crates/cobaltite-java/src/Unspecified.java, crates/cobaltite-rules, crates/cobaltite-interp/tests/sql, apps/cobaltite-cli/src/schema.rs, apps/cobaltite-cli/tests/oracle, apps/cobaltite-cli/tests/oracle-refused, apps/cobaltite-cli/tests/oracle-defects, apps/cobaltite-cli/tests/oracle.rs, vendor/oracle, vendor/odpic-sys, Cargo.toml, Cargo.lock, AGENTS.md, design, docs]
size: M
estimate_h: 5
progress: 95
commits: [20344cbcb, dcd85443f]
---

## Brief
Defects of the audit T0870, by number in its task file ("## Defects", with pages and programs); rows in design/cases/procobol-host-variables.tsv (branch t0870-audit-hostvars). S2, S3, S4, S9, R5, R8. Silent wrong results first (S4: rows before the failed one are lost). UPDATE and DELETE without WHERE: see point 3 of "Review 1" in the T0870 file. All fields of the SQLCA at a real database.
Every corrected row changes from `defect` to `ok` with its test at the database (run, compiled, Java). Neighbours named in the Result of T0870 ("Where else") get rows too.

## Cases
"M" = measured with Oracle Database Free 23.26.4 through OCI, the client of SQLLIB (design/probes/procobol-sqlca). Pages: Programmer's Guide 10.2 unless named. All rows: run, compiled, Java.

Part F of Review 1
- C01 FETCH into tables of 2, rows 1-3 good, row 4 1/0: second FETCH -1476, SQLERRD(3) 3 (total), element 1 has row 3, element 2 as before; SQLSTATE 22012 | 7-6, 8-6, 8-24; M
- C02 COUNT(V) with NULLs by FETCH: SQLWARN0 and 2 W, SQLCODE 0, SQLSTATE 01003 | 8-9, 6-16, 8-22; M
- C03 GROUP BY into tables, full FETCH: SQLWARN2 W; the FETCH which ends with 1403: no flag, the client hides it | 8-9; M
- C04 INSERT ... SELECT SUM(V): page has W, client gives nothing: USQ115 refused when SQLWARN is looked at, blank at unguaranteed | 8-9; M
- C05 70000 into S9(4) COMP in row 2 of tables of 3: -1455, SQLERRD(3) 1, element 1 has row 1, SQLSTATE 22003 | 7-6, 8-24; M
- C06 next FETCH after C05: USQ117 refused; after CLOSE and OPEN it works | 7-6 silent; M (three different rows)
- C07 fewer host variables than columns: SELECT INTO, FETCH, method 3 (PREPARE, OPEN, FETCH), group item, tables: SQLWARN0 and 3 W, SQLCODE 0, first columns | 8-9
- C08 1/0 in row 1 with ORDER BY, with an aggregate, TO_NUMBER('x'): OPEN 0, first FETCH has the error, second FETCH -1002 | 5-9, 5-10; M with prefetch 0 (with 1 OCI has it at execute: noted)
R5, R8, S4, S9
- C09 COMP-3 S9(3)V99 and DISPLAY S9(3): 1000 gives -1457, item unchanged, SQLSTATE 22003 | 4-31, 8-24; M
- C10 65543 into S9(4) COMP: -1455, item has the low-order bytes (7); 1E19 into S9(18): unchanged; -1 into 9(4) COMP: -1455, unchanged | 4-31; M
- C11 columns before the failed one are set, those after not, indicator of the failed one unchanged | M
- C12 -5 into PIC 9(3) DISPLAY or COMP-3: refused with its own text (4-12 silent; type 153 not drivable, ORA-24353)
- C13 FETCH error in row 1, in row 3 of a table; SELECT INTO tables error in row 2: SQLERRD(3) 0, 2, 1, the rows before are in the tables | 7-6, 8-8; M
- C14 more host variables than columns: USQ116 refused, nothing stored | 8-9 against 9-17; M ORA-01007
S2, S3, points 2 to 5
- C15 CREATE PROCEDURE, FUNCTION, PACKAGE, BODY, TRIGGER, TYPE, FORCE VIEW, ALTER COMPILE not compiling: SQLWARN0 and 5 W, SQLCODE 0; blank after the next statement; valid CREATE none | 8-9, 6-16; M
- C16 the same by EXECUTE IMMEDIATE, by PREPARE and EXECUTE, and in a block | 8-9; M
- C17 WHENEVER SQLWARNING acts at SQLWARN2, 3 and 5 | 8-11
- C18 analytic function, COUNT(*), no NULL: no flag | M
- C19 UPDATE and DELETE without WHERE: USQ115 refused when SQLWARN is looked at, else runs; blank at unguaranteed; with WHERE no refusal | 5-8, 9-10, E-66 against 8-9; M no ORA-24348
- C20 the same with release 8.0: SQLWARN4 W; warnings of the database with 8.0: USQ115 | 8.0.5, 9-20, 9-25
- C21 SQLSTATE beside only SQLWARN3 or 5: USQ115 | Table 8-4 has no class
Also answers without a database
- C22 rows and an error in the answers: rows before are given with SQLERRD(3); `sqlwarn` 2 gives SQLSTATE 01003 | 7-6, 8-22

## Time
- 2026-12-29 02:03 → @END@ procobol-engineer

## Log
- 2026-12-29 02:19 Rust side written and compiles; case table written after it (order wrong); Java next
- 2026-12-29 03:07 Related suites: rules, description and Java pass but for five tests of numbers too large (corrected, to run again). Rows of review points 6 to 21 corrected; FOR of 0 is told by 8.0.5, 10-12 (no rows), so PHV060 and PHV161 are defects. Each defect row has a program and a test which fails when it holds; design page written. Database suites to run again on the current sources (databases restarted 03:04)
- 2026-12-29 03:15 All-blank PIC N is stored as NULL, not as one blank (4-30): PHV186 is a defect, for T0912. Other findings of the database run corrected in the test programs; whole run again
- 2026-12-29 03:35 All related suites green, committed 20344cbcb (one commit: the test of the defects ties code, programs and table together, so D and E are in it)
- 2026-12-29 03:52 main (batch 291) merged, all of it run again and green, dcd85443f. Database user T0911 dropped, probe folders removed

## Result

C01 to C22 done in run, compiled and Java, but where the table says otherwise. Table: 186 rows (122 ok, 41 defect, 22 refused, 1 unsettled); points 1 to 23 of Review 1 of T0870 are answered in the rows, the design page and the probes.

New points: USQ115 (flags in doubt), USQ116 (more host variables than columns), USQ117 (FETCH after a number too large). 116 and 117 have no level which accepts them.

**Programs which ran and stop now** (by default, named in the user guide): a program which reads SQLWARN or has WHENEVER SQLWARNING and runs UPDATE or DELETE without WHERE, or a group function in INSERT, UPDATE, DELETE, MERGE (USQ115; `--unspecified USQ115=unguaranteed` runs it with blank flags). A compiled program stops there whichever flag it reads, also SQLWARN1 only; run and Java where it looks.

Not shown: that the new tests fail without the fix. The new tests were not run against the old code. The outputs of the old code are those under "## Defects" of T0870.

New defects found, for T0912/T0913, each with a program in tests/oracle-defects:
- PHV186, silent: PIC N of blanks only is stored as NULL, 4-30 has one blank.
- PHV060, PHV161: FOR of 0 is refused; 8.0.5 (10-12) says no rows are processed.
- PHV149: a cut text without an indicator in a host table is refused; 7-7 settles it (cut, SQLWARN1, counted).

Not searched on the web (no browser connected): USQ115 to 117, FOR 0, P in a picture; docs/evidence/sql.md says so. By the evidence rule that search is still due before the refusals are final.

## Notes for others
- T0906: when it merges, `defects_with_the_database` fails for PHV122, 145, 166 and 169 on purpose: move these programs to tests/oracle and set the rows to ok. It conflicts with this branch in lib.rs, sql.rs, sql/oracle.rs, CobolDatabase.java, CobolSql.java and sqlca.md (three languages); both change the warning ORA-24344.
- main merges without a conflict since dcd85443f.
