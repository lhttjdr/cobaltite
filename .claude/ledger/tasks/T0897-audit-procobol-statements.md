---
id: T0897
title: Audit of finished work - Pro*COBOL: cursors, errors, options, dynamic SQL, arrays
short: 补查：Pro*COBOL 语句
state: ready-to-merge
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0897-audit-procobol
branch: t0897-audit-procobol
depends: []
claims: [design/cases/procobol-statements.tsv]
size: M
estimate_h: 2
actual_min: 78
progress: 100
started: 2026-12-29 01:59
updated: 2026-12-29 03:25
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: cursors, WHENEVER with its scope, SQLCA and SQLSTATE, precompiler options with their places, host arrays and FOR, dynamic SQL methods 1 to 4 with descriptors, AT with several connections, transactions. Host variables and indicators are T0870. Expected values measured on Oracle Database Free where the manual leaves them open; run and Java against the same database.

## Cases

`design/cases/procobol-statements.tsv` (PST001-PST174) with `design/procobol-statements.md`; programs in `apps/cobaltite-cli/tests/oracle-statements/<id>.cbl`, expected output `<id>.out`, text of a refusal `<id>.why` or `<id>.err`.

## Defects

Pages: Pro*COBOL Programmer's Guide 10.2. None corrected. "All ways" = run, compiled, Java.

### A. Silent wrong result

| # | Rows | Now | Expected | Page | Where |
| --- | --- | --- | --- | --- | --- |
| 1 | PST150, PST160, PST161 | Java: a parameter which only an SQL statement changes (`INTO :LINKAGE-ITEM`) is not given back; the caller sees 0 or blanks. run and compiled are right | the caller sees the value | 12-9; BY REFERENCE | the Java translation copies arguments in and not back, as it does not count INTO as a change |
| 2 | PST103, PST109 | all ways: FETCH INTO DESCRIPTOR of a NULL gives -1405 unless the item has an indicator set before; the GET with INDICATOR then fails | FETCH 0; the error only at a GET without INDICATOR, else indicator -1 | 10-13, 10-12 | `ansi_put_rows` in `crates/cobaltite-description/src/sql.rs`; the same rule in `CobolSql.java` |
| 3 | PST088 | all ways: PREPARE of a wrong text gives SQLCODE 0, the error comes later | the error at PREPARE (-904, -942) | 9-4, 9-14 | `docs/using/input/databases.md` states the present behaviour and changes too |
| 4 | PST122 | all ways: OPEN of a cursor AT :host-variable which is open at another connection gives 0 | SQL-02122 | 3-6, 8-27 | |

### B. Valid code refused

| # | Rows | Now | Page |
| --- | --- | --- | --- |
| 5 | PST046 | all ways: SELECT_ERROR entered inline is refused | 14-7, Table 14-2, 14-27 |
| 6 | PST086 | all ways: a place-holder twice in a dynamic PL/SQL block is refused | 9-22 |
| 7 | PST008 | Java only: WHENEVER DO PERFORM of a section with several paragraphs is refused | 8-12 |
| 14 | PST105 | all ways: EXECUTE ... USING DESCRIPTOR ... INTO DESCRIPTOR with RETURNING is refused; `sql.md` (lines 606, 683) gives the same wrong reason | 10-17, 10-14, E-32 |

An error with a number refused as "no page says which" (Error Messages 19, 154-7), all ways:

| # | Rows | Refused now | Expected |
| --- | --- | --- | --- |
| 15 | PST102 | ALLOCATE of an allocated descriptor | SQL-02146 |
| 16 | PST108, PST115 | GET and DEALLOCATE of one which is not allocated | SQL-02145 |
| 17 | PST110, PST111, PST112, PST113 | SET VALUE above MAX, GET VALUE 0, COUNT above MAX; COUNT = 0 is not refused but accepted with 0 | SQL-02147, SQL-02147, SQL-02148, SQL-02148 |
| 18 | PST114 | DESCRIBE OUTPUT of more columns than MAX | SQL-02149 |

USQ037 is wider than PST110: SET VALUE between COUNT and MAX stays open.

### C. Invalid code accepted (expected: refused before the run)

| # | Rows | Now accepted | Page |
| --- | --- | --- | --- |
| 8 | PST063 | OPEN before the DECLARE CURSOR in the source | 5-10 |
| 9 | PST067 | WITH HOLD of a cursor FOR UPDATE | 3-11, E-18 |
| 10 | PST123 | CONNECT AT a name without DECLARE DATABASE | 3-5, E-19 |
| 11 | PST142 | ROLLBACK TO SAVEPOINT with RELEASE | 3-14 |
| 12 | PST064 | two cursors whose names are equal in the first 31 characters | 5-9, 5-10 |

### D. Wrong message

| # | Rows | Now | Page |
| --- | --- | --- | --- |
| 13 | PST035 | `--preprocess`: CREATE OR REPLACE VIEW works, but run writes "preprocessing: Could not parse REPLACE VIEW ..." to standard error | 2-2, 3-10 |

### Likely in other places too (not tried)

- 1: FETCH, blocks, CALL ... INTO, GET DESCRIPTOR into a parameter in Java; perhaps EXEC CICS ... INTO.
- 13: other SQL with the word REPLACE or COPY under `--preprocess`.

### Refused, where a second look may pay

PST106 (TYPE_CODE=ANSI, DESCRIBE OUTPUT): valid code, refused because no page gives the exact result.

PST088 (defect 3) and PST090 belong together: 9-4 says that a data definition statement is "executed once the PREPARE is completed".

## Time

- 2026-12-29 01:59 → 2026-12-29 02:57 procobol-engineer (58 min)
- 2026-12-29 03:03 → 2026-12-29 03:10 procobol-engineer (7 min)
- 2026-12-29 03:12 → 2026-12-29 03:25 procobol-engineer (13 min)

## Log

- 2026-12-29 01:59 procobol-engineer: started; machine i-066288a22ad88002b
- 2026-12-29 02:57 procobol-engineer: 921449849 (table, programs, tests, design page), 3583ca8c4 (merge of main, ledger only); precheck ok
- 2026-12-29 03:10 procobol-engineer: corrections of Review 1 written, not committed: nothing was built or run at a database. The program built at 00:53 in the main checkout reads the new and changed programs with `check --for run,compile,java` and refuses the 8 `refused` rows without a database with their new `.why`, by `run` and by `check`.
- 2026-12-29 03:25 procobol-engineer: main merged (5337afdb8), af74bfc4d; i-0cd464944c086fd77

## Result

After Review 1: 129 rows, 89 ok, 25 defect (18 defects), 13 refused, 2 unsettled. Commit af74bfc4d, on 5337afdb8 (merge of main with batch 291). New: PST069-PST073, PST094-PST096, PST110-PST116.

- `procobol_statements`: 3 of 3. `statements_of_pro_cobol` at FREEPDB1 (run, compiled, Java): 115 of the 116 rows with a database as the table says; PST072 not. The FETCH of a held cursor which ROLLBACK closed is refused (USQ077), and my "SQLCODE below 0" had no page: the row is `refused` now, and PST07x ran green again. The whole 116 were not run again after that.
- precheck of af74bfc4d against 34af1c436: ok.

The rest of this section is of the first version.

114 rows: 82 ok, 16 defect (13 defects), 14 refused, 2 unsettled (PST090, PST171). Commits 921449849, 3583ca8c4. Nothing corrected.

- `cargo test -p cobaltite-cli --test procobol_statements`: 3 of 3 (no database).
- `statements_of_pro_cobol` (`--test oracle`), at FREEPDB1, on the tree before the commit (same programs and tests): passed, 441 s with load 65; it runs run, compiled and Java.
- precheck of 3583ca8c4 against 7fb8d16c4: ok.

For the reviewer: PST084, PST102, PST105, PST106, PST108 are valid or run-time-error cases whose exact result the guides 10.2 and 19 do not give; I first expected a result and then made the rows `refused`, as the program refuses. No further search (skill evidence-search) was made for them.

Not tested: a second Oracle version, other editions of the guide than 10.2 and 19, the places under "Likely in other places too".

## Note

Also: host variables that are parameters, SQLCA and the connection across programs, CANCEL with an open cursor; and the situations of T0871 "Review 1", E.

## Review 1 (RETURN)

T0897 (3583ca8c4): RETURN. This was read only, nothing was run. Three of the five late `refused` rows go against pages we already hold. The 13 defects hold on their pages. "EM" = Database Error Messages, "G" = Pro*COBOL guide 10.2.

**Before the merge**
1. PST102 and PST108 (and design page §6): "no page says which" is wrong. EM 10.2 p. 58-6 and EM 19 p. 154-7 give SQL-02146 "Attempt to allocate an existing descriptor" and SQL-02145 "Invalid dynamic descriptor" (unallocated, or deallocated before). EM 8.1.5 to 9.0 have both too. Expect SQLCODE -2146 and -2145, state `defect`. Leave SQLSTATE open: Table 8-4 does not map them. `docs/using/input/sql.md` already cites EM 19 for SQL-02114 and SQL-02117, so the search was not enough.
2. PST105: the reason is wrong. G 10-17 says "The INTO clause implements the RETURNING clause", and E-32 calls INTO "An ANSI output descriptor". So the RETURNING items belong to the INTO descriptor: valid code refused, `defect`. The program must change too: G 10-14 requires the REF form of SET DESCRIPTOR for DML returning, but it sets no REF DATA and uses GET.
3. PST084: refused without a search. EM 19 has ORA-01008 "not all variables bound", and Table 8-4 has 07001 without an error number. What SQLLIB gives stays open. Do the search, measure the database side, then set the state. The program also tests more variables than place-holders (ORA-01006 is a candidate), which the row does not name and the run never reaches: split it.
4. PST106: `refused` is right for now. The search is in `docs/using/input/databases.md` (G 10.2 to 26, Pro*C 19); point the row to it.
5. Sources that do not carry the row (the results look right):
   - PST150, 151, 160: G 12-9 shows only an SQL-CONTEXT in the Linkage Section. G 3-5 ("pass it to each subprogram") is nearer; add the COBOL page for BY REFERENCE.
   - PST033: 2-20 says nothing of an SQLCA in the Linkage Section.
   - PST035: Table 2-1 is on 2-3, not 2-2.
   - PST124: "measured: OCI" names no file.

**Defects**
- None of the 13 has to be split. PST103/109 are one, as are PST150/160/161. With items 1 and 2 there are 3 more: ALLOCATE twice, use of an unallocated descriptor, INTO DESCRIPTOR.
- No. 3 (PST088) touches PST090: G 9-4 says DDL is "executed once the PREPARE is completed". One task should settle both.

**May follow**
- No row in this table (T0870 has host tables, FOR and SQLWARN; I did not check the older tests for each):
  - Descriptors: VALUE or COUNT above MAX (SQL-02147, SQL-02148), more columns than MAX (SQL-02149), DEALLOCATE of one not allocated (10-11), FOR with ALLOCATE/SET/GET/FETCH (10-7). SQL-02147/02148 also bear on USQ037 and the "not told" list in `sql.md`.
  - Method 4: OPEN or EXECUTE USING an SQLDA with bind values (11-25).
  - MODE=ANSI: OPEN of an open cursor, CLOSE of a closed one (SQL-02117, SQL-02114).
  - WITH HOLD and ROLLBACK by version: open in 10.2 (3-11), closed by default in 19 (CWH_SQL99, E.14).
  - CONNECT: ALTER AUTHORIZATION, SYSDBA/SYSOPER, AUTO_CONNECT (3-7, 3-8).
  - Others: cursor variables, CONTEXT/THREADS, COMMIT COMMENT/FORCE, ORASTXTF 2 and 3 and the ORACA counters (8-19, 8-20), WHENEVER PERFORM with TIMES/UNTIL/VARYING (8-12), ASSUME_SQLCODE (8-28).
  - The list `design/open-forms/procobol-statements.txt` (T0889, 446 lines) is not tied to these rows yet.
- `.why` texts C1, DB7, RELEASE, MODE and MAX (PST062, 063, 123, 142, 044, 048) would match any message with that word; name words only the right refusal has.
- Doubt: PST008 uses E1 as a data name and as a paragraph. Rename the paragraph so that the Java refusal is tested alone.

## Review 2 (PASS)

T0897 second look (af74bfc4d): PASS. Read only; the test counts are the author's.

**Points of review 1:** 1, 2, 4 and 5 are met. PST102/108 have -2146/-2145, PST105 uses REF DATA, and the new sources carry their rows (Enterprise COBOL 6.4 p. 320 is the BY REFERENCE page). Point 3 is met in part: PST084/096 are split and the local search is recorded, but the web was not searched (the entry says so), and ORA-01008/01006 were measured for EXECUTE IMMEDIATE of PL/SQL, not for this EXECUTE USING. No block: the refusal is already on main.

**New rows:** right by their pages (Error Messages 19, 154-2, 154-3, 154-7; 10.2, 58-6, 58-7; guide 10.2 and 19). PST072 as `refused` is right: 19, E.14 closes the cursor, and no page we hold says what the FETCH gives (USQ077).

**What it breaks:** nothing found. No product code changed, the merge of main lost no test of `oracle.rs`, and 129 rows = 89 + 25 + 13 + 2. The 116 database rows were not rerun as a whole after PST072 changed; the batch test covers that.

**May follow (for the tasks, not this commit)**
- PST084/096: web search, measure an INSERT with too few and too many binds, and register the point. It is a plain "not supported" text without a USQ code, so no policy level applies.
- Defect 14 also touches USQ027: inventory, `docs/unspecified-behaviour.md`, `sql/cases.rs:3686`.
- Defects 15 to 18 also change the "What is refused, as the manuals do not tell it" list in `docs/using/input/sql.md` (en, zh, ja). The task file names `sql.md` only for 14.
- PST113 (defect 17): COUNT = 0 is accepted today, so correcting it gives existing programs -2148. The report and the guide must say so.
- Task file: defects 1 and 13 still cite 12-9 and 2-2/3-10; take the pages from the table.
