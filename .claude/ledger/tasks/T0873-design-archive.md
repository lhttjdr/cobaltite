---
id: T0873
title: Detailed design of finished work archived in design/, and a test that keeps the case tables true
short: 设计存档
state: ready-to-merge
worktree: ../koopa-rs-t0873-design-archive
branch: t0873-design-archive
priority: high
owner: docs-writer
size: L
estimate_h: 4.0
actual_min: 67
progress: 100
depends: []
started: 2026-12-29 00:54
updated: 2026-12-29 02:12
commits: [df34620f3, 6482785fb, 660cdb751, f4eb3b245, 25840fb4a, b15fe1e55, c8c8e9bef, ba3116afa, 207559ac8, 0439fad49, 82bd7a087, 01434891b]
claims: [design/ but for the tables of T0869 to T0871, one test of the tables]
---

## Brief

Asked by the user on 2026-12-29 ("detailed design has to be archived"). Structure and format: design/README.md on main.

1. A test (crate cobaltite-rules, beside manual_pages): each design/cases/*.tsv has the header, unique ids, known states, a source for each row, and the named test exists in the named file.
2. Pages, in this order; one commit each, the code read and not only the task files:
   a. files-between-runs: locks, side files, ledgers, joins (T0844, T0668, T0859 in work: leave its part open).
   b. unknown-contents: HOSTFD, areas of files that are not open, marks (T0707, T0846).
   c. rules-as-data: directives, releases, sets of DIALECT (T0688, T0690, T0853).
   d. unspecified-behaviour: registry and resolver (T0356).
   e. opentp1: DAM, TAM, MCF, transactions (T0607 to T0611, T0608).
   f. plsql-interpreter: types, LOBs, conversions (T0842, T0840).
   g. procobol-runtime: connection, cursors, binds, SQLCA.
   h. graph-and-dataflow: uses, flow, keys of the incremental export.
3. Case tables of the finished tasks: the rows that their tests hold, as far as they can be taken from the tests and task files. Rows without a test are marked `no-test`, not left out.

Sources: tasks/done/T####-*.md (Result, Review), the code, the tests. The code is the truth where a task file differs; a difference between code and manual is reported as a possible defect, not written down as the design.

## Time
- 2026-12-29 00:54 → 2026-12-29 01:14 docs-writer: 20 min (pages a to d)
- 2026-12-29 01:15 → 2026-12-29 01:44 docs-writer: 29 min (pages e to h)
- 2026-12-29 01:54 → 2026-12-29 02:12 docs-writer: 18 min (return of review 1)

## Log
- 2026-12-29 00:54 docs-writer: started; the test of the tables first, then pages a to h
- 2026-12-29 (after 00:54) docs-writer: test df34620f3 (design_cases, 3 passed); page a files-between-runs committed, 74 rows. Two defects seen by a run of the main build: a foreign `<name>.cobaltite-records` is deleted by keyed I-O; an unreadable one is taken as none
- 2026-12-29 01:14 docs-writer: pages b 660cdb751, c f4eb3b245, d 25840fb4a; main merged 3e280e975. Pages e to h wait for the PM.
- 2026-12-29 01:44 docs-writer: pages e c8c8e9bef, f ba3116afa, g 207559ac8, h 0439fad49; main merged 82bd7a087. Pool i-039d74b59e1fcab2b: design_cases, manual_pages, docs_contents 3/3 each; precheck.sh ok. No product code changed, no product tests run.
- 2026-12-29 01:53 reviewer: first review of 82bd7a087: RETURN. Rows against their page or test (UKC-003, PCR-050, PLS-080, PLS-081, OTP-047, FBR-005, -027, -029, -051, -071), two wrong statements of the pages, gaps in design_cases.rs; findings in the report to the PM.
- 2026-12-29 02:12 docs-writer: return answered in 01434891b: the 19 points, both doubts, and further rows of the same kinds. Pool i-039d74b59e1fcab2b: all tests of cobaltite-rules 0 failed (19 binaries of 19, and the unit and doc tests); precheck.sh ok (81 s).

## Result

Pages a to h with their tables:

| Table | Rows | defect | no-test |
| --- | --- | --- | --- |
| files-between-runs (FBR) | 74 | 3 | 1: more than 128 runs with one doubt |
| unknown-contents (UKC) | 46 | 0 | 1: HOSTFD, two programs with files of one name, one cancelled |
| rules-as-data (RAD) | 43 | 0 | 0 |
| unspecified-behaviour (UNS) | 28 | 1 | 0 |
| opentp1 (OTP) | 94 | 0 | 1: the run killed between two files of a commit |
| plsql-interpreter (PLS) | 105 | 5 | 3: Java with the interpreter; cursor variable as a bind; NOCOPY and AUTHID |
| procobol-runtime (PCR) | 70 | 3 | 3: `plsql = "mock"` with `connect`; a statement before CONNECT; the end of the run without COMMIT |
| graph-and-dataflow (GRF) | 62 | 3 | 2: GLOBAL, debugging and reporting USE procedures; a source which cannot be parsed |

A way that is known only from reading is `read` in its column (rows with one: FBR 5, UKC 15, UNS 1, OTP 2, PLS 104, PCR 55).

Possible defects:

1. Tried with run: a foreign file `<name>.cobaltite-records` beside a keyed file is deleted by OPEN I-O (`setup_ledger` in crates/cobaltite-runtime/src/keyed.rs; `setupLedger` in KeyedFile.java, read only). The sequential path leaves it and warns. No page, ours.
2. Tried with run: a side file that cannot be read (chmod 000) is taken as none, OPEN I-O gives 00, so old records can be read (keyed.rs `side_state`, `is_of_later_version`, `setup_ledger`; KeyedFile.java read only). No page, ours.
3. Known, T0859: a second SELECT joined to a store without a ledger reads old records.
4. Tried with run: a point reached while running takes the policy of the first program, not of the file of the statement, against docs/unspecified-behaviour.md, "Configuration". Project with UCA001 = refuse for sub/** and measured else: the CALL in sub/B.cbl is accepted; the other way round it is refused. `programs[0].unspecified` in crates/cobaltite-interp/src/lib.rs, objects.rs, opentp1.rs; the same in cobaltite-llvm emit.rs and cobaltite-native (read only).
5. **Wrong data.** `plsql = "interpreter"` with `connect`: a block that ends with an unhandled exception leaves its changes in the transaction; Oracle undoes them, as those of any failed statement. Shown at Oracle Free 23.26: INSERT of row 1; block `BEGIN INSERT INTO T VALUES (2); RAISE_APPLICATION_ERROR(-20001, 'STOP'); END;`; `SELECT COUNT(*)` gives 1 with `plsql = "database"` and 2 with `"interpreter"`. Neither run.rs `executed` nor sql/interpreted.rs `execute_block_answered` sets a savepoint. (Row PLS of design/cases/plsql-interpreter.tsv.) A CALL of a stored subprogram goes the same way (read only).
6. **Wrong result.** The interpreter has the formats of the territory AMERICA whatever NLS_LANG says, though CONNECT sets the territory of the session (`session_block`). Shown with `NLS_LANG = AMERICAN_JAPAN.AL32UTF8` and `connect`: `:V := TO_CHAR(D)` gives 26-12-23 with `"database"`, 23-DEC-26 with `"interpreter"`; `D DATE := '26-12-23'` runs and is ORA-01843; `SELECT DATE '2026-12-23' INTO D FROM DUAL` runs and is ORA-01843, as the column comes as a text of the session and `fitted_from_db` reads it as DD-MON-RR. Production has JAPANESE_JAPAN. The same after ALTER SESSION SET NLS_DATE_FORMAT, NLS_NUMERIC_CHARACTERS (read only). Not in the docs.
7. **Valid block refused.** A dynamic block without a word of time zones takes the time zones away from the block around it (`executed` sets `Zones::unread()` and nothing puts back what was there): `T := DATE '2024-01-31'` (T TIMESTAMP WITH TIME ZONE) after `EXECUTE IMMEDIATE 'BEGIN NULL; END;'` is refused with "the time zones ..., which this block did not read"; without the EXECUTE IMMEDIATE it runs. Shown without a database.
8. **Wrong data.** `plsql = "interpreter"` with `connect`: CREATE and DROP of a stored subprogram or package are kept by the interpreter and do not commit; Oracle commits before and after DDL. Shown at Oracle Free 23.26: INSERT of a row, `CREATE OR REPLACE PROCEDURE T0873_P IS BEGIN NULL; END;`, ROLLBACK, `SELECT COUNT(*)`: 1 with `"database"`, 0 with `"interpreter"` (`run_unnoted`, `Stored::Create`, `Stored::Drop` in sql/interpreted.rs). SQL Language Reference 19, COMMIT.
9. **Silent wrong result, `plsql = "database"` (the default).** A static `EXEC SQL CREATE OR REPLACE PROCEDURE T0873_Q(X OUT NUMBER) IS BEGIN X := 7; END; END-EXEC` loses its last `;`: the procedure is created invalid (USER_ERRORS: PLS-00103 end-of-file), SQLCODE is 0, and the first call of it is ORA-06575 (CALL) or PLS-00905 (block). The same text by EXECUTE IMMEDIATE works. Shown at Oracle Free 23.26. Only blocks and packages get the `;` back (`is_create_package` in sql/database.rs); PROCEDURE and FUNCTION are missing. Java has the same condition (`CobolDatabase.java`, read only). Pro*COBOL Programmer's Guide 10.2, 6-16.
10. **Misleading message.** A value from a database that is longer than its host variable is refused with "the description of the input has ..." (`cut_refused` in sql.rs), also with `connect`. Seen with a long text of USER_ERRORS into PIC X(200). In 5-5 and 4-20 the guide contradicts itself, so the refusal itself stands.
11. **Wrong error.** `plsql = "interpreter"` with `connect`: CALL of a procedure which is only in the database is ORA-06576 "not a valid function or procedure name", and in a block PLS-00201, though the database has it. It should run there or be refused as not yet. Shown at Oracle Free 23.26. The guide says the interpreter keeps what the session creates, but not what comes of the others.
12. **Valid code refused.** `DEFINITIONS` (cobaltite-description/src/sql.rs, `CobolSql.java`) has ALTER, so ALTER SESSION and ALTER SYSTEM end cursors as COMMIT does. SQL Language Reference 19, chapter 10 (10-3, "Session Control Statements", "System Control Statement"): they do not commit. Shown at Oracle Free 23.26 with ALTER SESSION: OPEN C1, FETCH, `EXEC SQL ALTER SESSION SET NLS_DATE_FORMAT = 'YYYY-MM-DD' END-EXEC`, FETCH. Without an option the second row; with `--precompiler-option CLOSE_ON_COMMIT=YES` the second FETCH is refused as USQ077. Same place: a cursor FOR UPDATE and the transaction state (read only). docs/using/input/sql.md documents it as "does not tell ALTER SESSION apart"; the page does.
13. **Loss of files.** `analyze -o <dir>` removes `<dir>` whole before it writes, without looking what it is. With `-o` the folder of the project the sources are deleted, each file is told as missing, and the exit code is 0 with an empty graph. Shown (copy of a project, `analyze --project p2 -o p2`). With `--base b/manifest.json -o b` the base is removed and the run ends with "No such file". `write_base`, `write_upper` in apps/cobaltite-cli/src/analyze.rs. It should refuse a folder which holds the project, the base or anything it did not write.
14. **An upper layer is taken as a base.** `--base <upper>/manifest.json` is accepted, though an upper folder has only the unit files it wrote and no links.jsonl and shared.jsonl. Shown: base; change D, upper 1; remove C, which B calls; upper 2 from upper 1 ends with "units/src/b.cbl.cgu.gz: No such file" (from the base it works). Read only: where no unit file is needed all links and shared vertices count as new, as the missing files are read as empty (`read_lines`). docs/ai/graph-export/README.md, Layers, has an upper layer measured from the base only, but nothing refuses the other.
15. **Data flow lost.** XML PARSE performs its processing procedure once in the flow (`statement` in cobaltite-semantics/src/flow.rs), not once for each event, so nothing goes from the end of the procedure to its start. Shown (IBM): `XML PARSE DOC PROCESSING PROCEDURE P1. ... P1. DISPLAY A. MOVE XML-EVENT TO A.`: no REACHES from the MOVE to the DISPLAY. Enterprise COBOL 6.4 Language Reference SC27-8713-03, XML PARSE statement.

Docs that differ from the code or the rules, not changed here:

- docs/unspecified-behaviour.md: says that the translated Java program carries `Policy::resolved`; no product code calls it, each SQL statement carries its levels. It also has task ids, "Done", "Open questions" and "Still open" lists.
- docs/execution/semantic-rules.md, "When rules are missing": `run` refuses unless all run rules are known (code: only a program that needs one, `for_programs`); `java` needs the rules of IBM (Micro Focus is translated too). "Before, ..." sentences are history.
- UCA001 accepted is refused by compile "as they cannot give its warning", but compiled programs tell notices at their end (cobaltite-native described.rs).


## Result of the return (01434891b)

| Table | Rows | defect | no-test | unsettled |
| --- | --- | --- | --- | --- |
| files-between-runs | 75 | 4 | 2 | |
| unknown-contents | 48 | 1 | 2 | |
| rules-as-data | 44 | 1 | | 1 |
| unspecified-behaviour | 29 | 1 | | |
| opentp1 | 94 | | 1 | |
| plsql-interpreter | 107 | 6 | 4 | |
| procobol-runtime | 75 | 4 | 4 | 1 |
| graph-and-dataflow | 62 | 3 | 2 | |

- New defect rows: UKC-047, PCR-050, FBR-051, PLS-107 (same cause as PLS-028), RAD-044. New unsettled: PCR-074. New no-test: FBR-075, UKC-048, PCR-075, PLS-106.
- Further rows corrected beyond the review: OTP-006, 013, 051, 065; UKC-037, 038 (test added); PCR-015, 016, 021, 034, 041, 043; PLS-022, 029, 043; RAD-036, 037; FBR-002.
- design_cases fails now for points 15 to 19. The editions of the page IDs are in crates/cobaltite-rules/tests/pages/editions.tsv, written by tools/dev/editions.py: pool machines get no reference/.
- Not changed: docs/using/input/interpreters.md:121 (zh:95, ja:96) states the INTO targets after TOO_MANY_ROWS as a fact (T0909).

## Notes for others
- docs/ai/graph-export/units.md: the example of the manifest has `"format": 9` and the text "that of this cobaltite (12)"; `FORMAT` is 20.
- Doubt, read only, not shown: OpenTP1 `Session::serve` sets `rollback_only` to false, so TXINFORM in a service whose client's transaction can only roll back would say TX-ACTIVE, not TX-ROLLBACK-ONLY (PCBL0183).
- Messages of cobaltite-plsql to the user contain ids of ledger tasks.

## Review 1 (RETURN, 82bd7a087)

Expected against the page (all `ok` today):
1. UKC-003 and unknown-contents.md "HOSTFD": no page gives spaces for the rest of a shorter record; READ says undefined (HRLHLHPDFB02 of 2.1 en, HRLHLHPDFB03 of VC 2.3 U2 ja, rule 3), MF-run.toml has `run.files.rest-of-area` open. The test has no shorter record. PM: `defect`, task T0909.
2. PCR-050 SQLERRD(3) after a failure: 10.2, 8-9 "undefined, with one exception". `defect`, T0909.
3. PLS-080 targets after NO_DATA_FOUND, TOO_MANY_ROWS: LR 23, 7-2 undefined: source `measured:`; point in T0909. docs/using/input/interpreters.md:121 states it as a fact.
4. PLS-081 FORALL: only when the exception is handled (LR 23, 12-28).
5. FBR-051 two hard links to one indexed file lose changes: `defect`, T0909.
6. OTP-047: 01605 only with atomic_update Y, 01600 with N (PCBL0042).
Rows against tests: 7. FBR-005 INPUT beside INPUT AUTOLOCK is 00/00. 8. FBR-027, 071: UFI033 is refused at OPEN; 071 leaves out UFI034. 9. FBR-029 "each organization and mode": five combinations only. 10. UKC-005 claims REWRITE, DELETE, 49: only WRITE 48 and READ 47 tested; HRCDRHCDIR8S does not give the codes. 11. PCR-023: with answers FETCH after COMMIT is refused; tell the two apart.
Pages: 12. unspecified-behaviour.md: the reason for UCA001 in compiled programs is not true (described.rs:224 tells notices; the refusal is emit.rs:4047). 13. dataflow.tsv, procobol-host-variables.tsv are not in the branch. 14. MF page IDs without edition: HRLHLHPDFB03 is READ in 2.1 to 4.0 ja and RELEASE from 5.0, HRLHLHPDFB07 REWRITE then RAISE; design/README.md demands the edition; about 15 FBR rows.
design_cases.rs does not fail for: 15. `no-test` with `yes|yes|yes`. 16. `ok`/`refused` with a test and only `read`/`n/a`/`no`. 17. a page ID that does not exist; files named in pages; a page without a table and the reverse. 18. `#[ignore]` or `cfg(windows)` tests without a mark. 19. rows that name only a catch-all (`cases.rs::cases`): name the case file and case.
Doubts: RAD-029 stops at level 17, HRCDRHCDIR3T of 2.2 U2 to 2.3 U2 says `$SET` not allowed too, `directives/MF.toml` gives no warning (T0896). PLS-028: source is the measurement.
The author looks for other rows of the kinds 1 to 11.
