---
id: T0897
title: Audit of finished work - Pro*COBOL: cursors, errors, options, dynamic SQL, arrays
short: 补查：Pro*COBOL 语句
state: review
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0897-audit-procobol
branch: t0897-audit-procobol
depends: []
claims: [design/cases/procobol-statements.tsv]
size: M
estimate_h: 2
actual_min: 58
progress: 100
started: 2026-12-29 01:59
updated: 2026-12-29 02:57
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

PST106 (TYPE_CODE=ANSI, DESCRIBE OUTPUT) and PST105 (INTO DESCRIPTOR with RETURNING): valid code, refused because no page gives the exact result.

## Time

- 2026-12-29 01:59 → 2026-12-29 02:57 procobol-engineer (58 min)

## Log

- 2026-12-29 01:59 procobol-engineer: started; machine i-066288a22ad88002b
- 2026-12-29 02:57 procobol-engineer: 921449849 (table, programs, tests, design page), 3583ca8c4 (merge of main, ledger only); precheck ok

## Result

114 rows: 82 ok, 16 defect (13 defects), 14 refused, 2 unsettled (PST090, PST171). Commits 921449849, 3583ca8c4. Nothing corrected.

- `cargo test -p cobaltite-cli --test procobol_statements`: 3 of 3 (no database).
- `statements_of_pro_cobol` (`--test oracle`), at FREEPDB1, on the tree before the commit (same programs and tests): passed, 441 s with load 65; it runs run, compiled and Java.
- precheck of 3583ca8c4 against 7fb8d16c4: ok.

For the reviewer: PST084, PST102, PST105, PST106, PST108 are valid or run-time-error cases whose exact result the guides 10.2 and 19 do not give; I first expected a result and then made the rows `refused`, as the program refuses. No further search (skill evidence-search) was made for them.

Not tested: a second Oracle version, other editions of the guide than 10.2 and 19, the places under "Likely in other places too".

## Note

Also: host variables that are parameters, SQLCA and the connection across programs, CANCEL with an open cursor; and the situations of T0871 "Review 1", E.
