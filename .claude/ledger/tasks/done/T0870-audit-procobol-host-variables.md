---
id: T0870
title: Audit of finished work - host variables, indicators, arrays and SQLCA of Pro*COBOL
short: 补查：宿主变量
batch: 296
state: merged
worktree: ../koopa-rs-t0870-audit-hostvars
branch: t0870-audit-hostvars
priority: high
owner: procobol-engineer
size: M
estimate_h: 2.0
actual_min: 71
progress: 100
depends: []
claims: [design/cases/procobol-host-variables.tsv, apps/cobaltite-cli/tests/oracle/host*.cbl, crates/cobaltite-interp/tests/sql/cases.rs, apps/cobaltite-cli/tests/input.rs]
commits: [fbb54e27a, ab2f0d1a5]
updated: 2026-12-29 02:02
---

## Brief

Asked by the user on 2026-12-29: finished work was reviewed without a list of cases, so defects may be left. Design after the fact: a case table of the area, and every row run, not read.

Area: Pro*COBOL static and dynamic SQL against a real Oracle database: input and output of every USAGE and PICTURE that the guide allows, NULL and indicators, truncation, VARCHAR, host arrays and FOR, group items, cursors (open twice, fetch after the end, WHERE CURRENT OF, after COMMIT), SQLCA fields after each statement, WHENEVER, precompiler options which change a value (MODE, DBMS, PICX, UNSAFE_NULL, END_OF_FETCH, HOLD_CURSOR).

1. Write the table from the manual, not from the code: `design/cases/procobol-host-variables.tsv` with the columns id, form or situation, expected result, page ID (or measured: file), test, state (ok, defect, no test, refused, unsettled). Dimensions: .claude/skills/task-work/cases.md. About 60 to 120 rows; rows whose failure is silent (wrong value, wrong data, wrong status) come first.
2. Look for the test of each row. A row without one is run as a small program: run, compiled, Java; they must agree with the page and with each other.
3. Defects: note input, output, expected result and page. Do not fix them here: the PM makes tasks. A row without a test and without a defect gets a test.
4. Report the yield: rows, rows without a test, defects by severity (silent wrong result; valid code refused; wrong message), and where else the same mistake is likely.

## Defects

Database: Free 23.26.4, AL32UTF8. `T (K NUMBER PRIMARY KEY, V VARCHAR2(10))`, `C1` a cursor. Run, compiled and Java give the same unless said. "OCI" is what the database gives to a program which binds the same external datatype through OCI itself (measured). Pages: Pro*COBOL Programmer's Guide 10.2. Rows: ids of `design/cases/procobol-host-variables.tsv`. Causes named are from reading, not proved by a change.

### Silent wrong result

**S1. A static CREATE PROCEDURE, FUNCTION or TRIGGER loses its last semicolon** (6-16, 8-9)
```
EXEC SQL CREATE PROCEDURE P1 AS BEGIN NULL; END; END-EXEC.
```
Output: SQLCODE 0, SQLWARN blank. USER_SOURCE has `PROCEDURE P1 AS BEGIN NULL; END`, the object is INVALID (PLS-00103, end-of-file). Expected: a valid object. CREATE PACKAGE is right. Also OR REPLACE and `END P1;`.

**S2. SQLWARN5 and SQLWARN0 are never set when a CREATE does not compile** (8-9)
```
EXEC SQL CREATE PACKAGE P1 AS PROCEDURE A(X NOSUCH); END; END-EXEC.
```
Output: SQLCODE 0, SQLWARN blank. Expected: W in SQLWARN0 and SQLWARN5. The same with EXECUTE IMMEDIATE. With S1 a program cannot see that its procedure is broken.

**S3. SQLWARN2 is never set at a database** (8-9, 8-11)
```
UPDATE T SET V = NULL WHERE K = 2 ...  EXEC SQL SELECT COUNT(V) INTO :N FROM T END-EXEC.
```
Output: SQLWARN blank, WHENEVER SQLWARNING does not act. Expected: W in SQLWARN0 and SQLWARN2 (OCI: ORA-24347).

**S4. An error in a later row of a FETCH or SELECT INTO host tables loses the rows before it** (7-6, 8-8)
```
rows K = 1, 2, 3; TK OCCURS 3
EXEC SQL SELECT 10 / (K - 2) INTO :TK FROM T ORDER BY K END-EXEC.
```
Output: SQLCODE -1476, SQLERRD(3) 0, TK(1) as before. Expected: -1476, SQLERRD(3) 1, TK(1) = -10 (OCI: 1 row, row 1 in the buffer). FETCH the same; error in row 3: 0 instead of 2.

**S5. NULL into a VARCHAR2 host variable leaves the old text** (4-8)
```
PICX=VARCHAR2.  MOVE "zz" TO V. EXEC SQL SELECT NULL INTO :V:I FROM DUAL END-EXEC.
```
Output: I -1, V `zz  `. Expected: I -1, V blank ("filled with blanks"). Also `VAR V IS VARCHAR2(4)`, also with answers. With UNSAFE_NULL=YES the look at V stops the program as "not known".

**S6. COMP-1 and COMP-2 go to the database with other digits, and come back one bit off** (4-5; OCI)
```
--dialect mf.  MOVE 0.1 TO B (COMP-2), A (COMP-1).  INSERT INTO T2 VALUES (:B, :A)
```
Output: `.09999999999999999` and `.1`. OCI: `.1` and `.100000001490116`. 123456789.123 of COMP-1: `123456790`, OCI `123456792`. So `WHERE N = :B` does not find the row with 0.1. With the IBM rules 0.1 goes as `.100000000000000006` (more than 15 digits). FETCH of 0.1 into COMP-2: X'999999999999B93F', OCI X'9A9999999999B93F'. Cause of the last: `nearest_to_zero`, `crates/cobaltite-runtime/src/floating.rs:179`, right for MOVE and VALUE, not for what Oracle writes.

**S7. VAR IS STRING: the LOW-VALUE is at the end of the item, not after the text** (4-36; OCI)
```
01 S PIC X(6).  VAR S IS STRING(6).  SELECT 'abc' INTO :S FROM DUAL
```
Output: `abc  ` and X'00' in byte 6. Expected: X'00' in byte 4. Also with answers.

**S8. PIC X JUSTIFIED RIGHT gets a fetched text at the right** (4-4)
```
01 J PIC X(5) JUSTIFIED RIGHT.  SELECT 'cd' INTO :J FROM DUAL
```
Output: `[   cd]`. Expected: `[cd   ]`: Oracle writes the bytes and pads on the right. Also with answers.

**S9. Java: the error of the first row comes at OPEN** (5-10)
```
rows K = 1; DECLARE C1 CURSOR FOR SELECT 10 / (K - 1) FROM T
OPEN C1.  FETCH C1 INTO :K
```
Output in Java: OPEN -1476, then FETCH ends the program as of a closed cursor. Run and compiled: OPEN 0, FETCH -1476, as expected.

### Valid code refused at a database

**R1. A group item in VALUES** (4-17, 7-4, 7-15)
```
01 G. 05 K PIC S9(4) COMP. 05 V PIC X(4).   INSERT INTO T VALUES (:G)
```
Output: "not supported with a database yet: host variables which are not those of the statement". Expected: one row. Also with a group of indicators, a table of groups, a group of tables. SELECT INTO and FETCH into a group work; with answers INSERT works. Cause: `to_bind`, `crates/cobaltite-description/src/sql/to_database.rs:431`, finds binds by the name of the host variable.

**R2. FOR :n EXECUTE s USING host tables** (7-12, 9-23)
```
PREPARE S1 FROM 'INSERT INTO T VALUES (:a, :b)'.  FOR :N EXECUTE S1 USING :TK, :TV
```
Output: "bind variables which are not one for one with the host variables of USING". Expected: n rows. Without FOR it works. Cause: the same function counts :N.

**R3. A blank before the indicator in VALUES** (4-19)
```
INSERT INTO T VALUES (:K, :V :I)
```
Output: refused at the database. `:V:I`, `:V INDICATOR :I` and `INTO :V :I` work.

**R4. A character column into a numeric host variable** (4-31, Table 4-9)
```
01 A PIC S9(4) COMP.  SELECT '1234' INTO :A FROM DUAL
```
Output: "in the description of the input, :A needs a number, not a text", and there is no description. Expected: 1234; `10F` an error in SQLCODE (OCI -3400).

**R5. A number too large ends the program** (4-31, Table 8-4)
```
01 A PIC S9(4) COMP.  SELECT 65543 INTO :A FROM DUAL
```
Output: exit 3, "does not fit into :A: Oracle gives an error then ... which the guide does not tell apart". Expected: SQLCODE -1455 for COMP, -1457 for COMP-3 and DISPLAY (OCI), WHENEVER SQLERROR acts. Also -5 into PIC 9(3).

**R6. A number between -1 and 1 into PIC X** (4-8)
```
01 B PIC X(8).  SELECT -0.5 INTO :B FROM DUAL
```
Output: refused, as the 0 before the point is not shown in the guides. OCI: `-.5`.

**R7. More decimals than a DISPLAY item has** (4-5)
```
01 A PIC S9(3)V99.  SELECT 1.999 INTO :A FROM DUAL
```
Output: refused. OCI: cut, as COMP-3 is: 1.99.

**R8. Another number of host variables than columns** (8-9)
```
SELECT K, V INTO :K FROM T
```
Output: refused. Expected: K is given, W in SQLWARN0 and SQLWARN3. More host variables than columns likewise.

**R9. Compiled only: UNSAFE_NULL=YES with a NULL, and SQL-02112** (14-30, 14-27)
```
UNSAFE_NULL=YES.  SELECT 5, NULL INTO :K, :V FROM DUAL
```
Output: exit 3, "not supported in a compiled program: V would not be known", although V is not used. Run and Java go on with SQLCODE 0. SELECT INTO of more rows than the tables have: the same, for SQLERRD(3), which the program does not use.

### Wrong or missing message, too lenient

- **L1** CREATE OR REPLACE PROCEDURE prints "preprocessing: Could not parse REPLACE PROCEDURE ..." on standard error; the statement is sent (8-9).
- **L2** `INSERT INTO T VALUES (:TK(1), :TV(1))` is not refused but sent as `:TK(1)`: SQLCODE -3001. 7-3 and 7-10: no subscripts.
- **L3** `FOR 2 INSERT ...` runs; 7-13 has a literal as illegal.
- **L4** PIC A (4-16) and COMP with V (4-13, note 6) are taken as host variables.
- **L5** An edited item, and a DATE into a number: the message speaks of "the description of the input" in a run at a database (4-16; Table 4-9).
- **L6** `FOR :N SELECT ...`: the message names OpenESQL and not 7-13.

### Two pages which do not agree

- UPDATE without WHERE: 5-8 has W in SQLWARN(5), 8-9 says it is no longer in use. Cobaltite sets nothing and says nothing: needs a registered point.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 00:51 → 2026-12-29 02:02 procobol-engineer (71 min)

## Log
- 2026-12-29 00:51 procobol-engineer: started

- 2026-12-29 01:09 procobol-engineer: 113 programs with expected results written from the guide (numbers, characters, indicators, host tables, cursors, SQLCA, dynamic SQL), runner and an OCI probe ready; none run at the database yet. i-05e0c71f4d977f67c does not answer since 00:57 (load 958, 2 GB free at 00:59, a merge test in ~/t and ~/t-release)
- 2026-12-29 02:02 procobol-engineer: moved to i-066288a22ad88002b; all rows run (run, compiled, Java at the database), defects listed, tests and table committed; user T0870 dropped in both databases, folders on the machine deleted
- 2026-12-29 04:09 procobol-engineer: points 1 to 23 of Review 1 corrected on t0911-procobol-sqlca (20344cbcb); merges with T0911, time counted there

## Result

170 rows: 96 ok, 52 defect, 20 refused, 2 unsettled. The 52 rows are the 24 defects above (S1 to S9, R1 to R9, L1 to L6): several rows show the same one.
82 ok rows are held by nine new programs of `apps/cobaltite-cli/tests/oracle` (hostnum, hostchar, hosttabs, hostcurs, hostnull, hostmf, hostansi, hostselerr, hosteof); most had no test at a database. The refusals of FOR with 0 rows and of DATE_FORMAT had none: `for_of_zero_in_pro_cobol_7_13`, `date_format_of_pro_cobol_14_12`.
Tests: the nine programs run, compiled and in Java at the database, 2/2; precheck of ab2f0d1a5 ok. The other programs of tests/oracle were not run to the end.

Where else the same mistakes are likely (not run):
- Tests with answers give the flag or the row which the database path never makes (S2, S3, S4, R1, R5). Look at every field of the SQLCA and every form of bind which only `cases.rs` holds.
- What Oracle writes at the address of an item is put there by the rules of MOVE (S6, S7, S8): also RETURNING, OUT binds of blocks and CALL, and OpenESQL through ODBC.
- `to_bind` finds binds by name (R1, R2, R3): also groups and FOR in UPDATE, DELETE, MERGE, RETURNING and OPEN USING.
- Statements whose text ends in PL/SQL (S1): CREATE TYPE BODY and PACKAGE BODY.

## Notes for others
- 2026-12-29 01:09: i-05e0c71f4d977f67c times out during the ssh banner exchange (out of memory). T0870 waits for it or needs another machine with Oracle.

## Review 1 (RETURN, ab2f0d1a5, by reading)

PG = Pro*COBOL Programmer's Guide 10.2. Corrected on branch t0911-procobol-sqlca (made from this one); T0870 merges with it.

A. Before the code of T0911 for that row:
1. PHV096 (R8, more host variables than columns): PG 8-9 has SQLWARN3 and "the lesser of the two"; Sample Program 8 (9-17/9-18; also 8.0.5, 19, 26) says an Oracle error; ORA-01007 fits. Measure or unsettled; no W from this row. PHV095 is right.
2. PHV012 (R5, -5 into PIC 9(3)): "an error, or the number" is no expectation; 4-12 only lists the type. Measure (type 153) or unsettled. PHV010, 011, 013 are right.
3. PHV098 (UPDATE/DELETE without WHERE): 8-9 says SQLWARN4 is no longer in use, SQLWARN5 is the CREATE flag; "SQLWARN(5)" on 5-8 may count from 1 (8.1.6 8-12, 8-13 do; 8.0.5 9-25 gives this meaning to SQLWARN(4)). ORA-24348 too. Correct before registering. (The brief of T0911 repeats the mistake.)
4. S2, S3 in 8.0.x: 8.0.5 9-20 "not currently in use", Table 7-4 no warning; 9-25 describes both. A row for 8.0.
5. S2: PHV170 (EXECUTE IMMEDIATE) is wider than 8-9. No S2/S3 row states SQLCODE (6-16 "a warning, not an error"; ORA-24344, ORA-24347). docs/using/input/sqlca.md:44 is against 8-9.
6. S3: PHV149 has to cite 7-7 (cut text without indicators: SQLWARN(2), SQLERRD(3) counts the row).
7. S4, S9 right (7-6, 8-8; 5-10).
B. Before T0912:
8. PHV165 "as moved" has no evidence: only "as fetched"; MOVE is not changed.
9. PHV005 and PHV119 contradict each other for COMP-1 of 0.1: name IEEE or hexadecimal; the measurement covers IEEE.
10. PHV137: 4-12, 4-17 do not mention JUSTIFIED; basis is 4-4, 4-24: inferred, or measure.
11. PHV146: cite 5-4 ("undefined" with UNSAFE_NULL=YES).
12. PHV067: "the tables are full" is not on 7-5 or 14-27. S7, R4, R6, R7, R9 right.
C. S1, R1 to R3, L1 to L6: nothing wrong found.
D. Other rows:
13. PHV049 "the number stays": 4-18 says indeterminate; the test shows only the indicators. 14. PHV054: 5-11 indeterminate. 15. PHV051: 4-19 says this DELETE is an error at run time, the test expects 1403: tell the conflict and the measurement. 16. PHV159: blanks stripped is on 4-30, against 4-23; an all-blank value has no row. 17. PHV134: the source is the readme of 8.0.5 (w28.htm). 18. PHV128 (DELETE not tested), PHV063 (exactly one row not tested). 19. PHV158: state against its columns. 20. PHV017: 4-8 settles 6 characters; only narrower is refused. 21. PHV060, 161, 022: no search record; FOR 0 has no code.
E. Method: 22. "through OCI" (22 rows): probe and output with the file. 23. A `defect` row that holds must fail a test; design page missing.
F. Cases without a row, for T0911 first: error in a row of the second FETCH (SQLERRD(3) running total, 7-6, 8-6); SQLWARN2 at FETCH, GROUP BY into tables, INSERT ... SELECT; SQLSTATE beside each (01003, 22003, 22012, Table 8-4); too large a number in row 2 of a table; R8 with FETCH, method 3, groups, tables; S9 with ORDER BY or an aggregate.
- 2026-12-29 16:55 pm: audit finished; its table is in the joined tree of 296.
