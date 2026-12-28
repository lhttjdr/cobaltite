---
id: T0912
title: Pro*COBOL - values in host variables: NULL, floating point, STRING, JUSTIFIED, conversions
short: Pro*COBOL 变量取值与转换
state: planned
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0912-procobol-values
branch: t0912-procobol-values
depends: [T0870, T0911]
claims: [crates/cobaltite-description, crates/cobaltite-java/src/CobolDatabase.java, crates/cobaltite-java/src/CobolSql.java, crates/cobaltite-java/src/CobolDescription.java, crates/cobaltite-rules, crates/cobaltite-runtime/src/floating.rs, crates/cobaltite-interp/tests/sql, apps/cobaltite-cli/tests/oracle, apps/cobaltite-cli/tests/oracle-refused, apps/cobaltite-cli/tests/oracle-defects, apps/cobaltite-cli/tests/oracle.rs, design, docs]
size: M
estimate_h: 6
progress: 0
---

## Brief
Defects of the audit T0870, by number in its task file ("## Defects", with pages and programs); rows in design/cases/procobol-host-variables.tsv (branch t0870-audit-hostvars). S5, S6, S7, S8, R4, R6, R7, R9. What Oracle writes at the address of an item does not follow the rules of MOVE: also RETURNING, OUT binds of blocks and CALL, and OpenESQL through ODBC.
Every corrected row changes from `defect` to `ok` with its test at the database (run, compiled, Java). Neighbours named in the Result of T0870 ("Where else") get rows too.

## Cases
Pages: Programmer's Guide 10.2 unless named. "M" = measured at Oracle Database Free through OCI (oci-4.txt); "to measure" = before the row is `ok`. All rows: run, compiled, Java, and answers where the database is not needed.
- C01 PHV186 PIC N of blanks sent: one blank; also in a host table, UPDATE ... SET; PIC N with text loses its trailing blanks; a VARCHAR of PIC N keeps what its length says | 4-30
- C02 PICX=VARCHAR2 PIC X, VAR IS VARCHAR2, VAR IS LONG, VAR IS CHAR with PICX=VARCHAR2, NULL with an indicator: blanks; element of a host table; RETURNING; OUT of a block | 4-8, 4-5 (LONG like VARCHAR2), 4-4
- C03 CHARF PIC X, VAR IS CHARF, VARCHAR, number, COMP-2: NULL leaves them | 4-4, 4-18; M
- C04 VAR IS STRING, NULL with an indicator | 4-7 "like VARCHAR2" and always ended by LOW-VALUE: to measure, else not known
- C05 NULL without an indicator, UNSAFE_NULL=YES: SQLCODE 0; the item is not known, also with PICX=VARCHAR2 (5-4 "undefined" against 4-8 blanks): refused where it is used (PHV146) | 5-4, 14-30
- C06 the same compiled: goes on where the item is not used, ends where it is used, in a MOVE, IF, DISPLAY, as a bind, in CALL USING; MOVE to it first makes it known; tables; an item of LINKAGE, EXTERNAL or of an outer program: refused at the statement | 5-4
- C07 SELECT INTO of more rows than the tables have, compiled: SQL-02112 where SQLERRD(3) is not used | 14-27
- C08 COMP-2 and COMP-1 sent: at most 15 digits of the binary value; compared with NUMBER, BINARY_FLOAT, BINARY_DOUBLE; in a host table, in a block, VAR IS FLOAT; negative, 0, 1E15, 1E-20 | 4-5; M; 1E200, 1E-200: to measure
- C09 fetched into COMP-2 and COMP-1: the nearest binary number; from NUMBER, BINARY_DOUBLE, BINARY_FLOAT, a text; RETURNING, OUT; MOVE and VALUE unchanged; COMP-1 of 1E100: to measure | 4-5; M
- C10 COMP-1 and COMP-2 in hexadecimal: as today, not measurable here: a row `unsettled` | -
- C11 VAR IS STRING fetched: X'00' after the text; the rest of the item: to measure; text of exactly n-1; longer: cut to n-1 with SQLWARN1; CHARZ keeps blanks and X'00' at the end | 4-4, 4-7, 4-36
- C12 JUSTIFIED PIC X and PIC N fetched: at the left; in a table, RETURNING, OUT; sent as its bytes are | 4-4, 4-24, 4-30 (inferred)
- C13 text into COMP, COMP-3, DISPLAY, COMP-1, COMP-2, a scaled item: '1234', '-1.5', ' 12 ', '+5', '1E3', '.5': its number | 4-31; blanks, sign, exponent: to measure
- C14 '10F', '', '1,5', '0x10' into a number: error, SQLCODE and SQLSTATE by release (1722 before 23, 3400 from 23), item unchanged; in row 2 of a host table the rows before are kept, SQLERRD(3) 1 | 4-31, 7-6; code to measure
- C15 '65543' into S9(4) COMP, '1000' into S9(3) COMP-3: as a NUMBER too large | 4-31
- C16 DATE, TIMESTAMP, INTERVAL, RAW, ROWID, LONG, CLOB into a number: error of Oracle, also where the text would be digits (NLS_DATE_FORMAT YYYYMMDD, RAW 1234) | Table 4-9; codes to measure
- C17 .5, -.5, 0, 12.50, 100 into PIC X and VARCHAR: no 0 before the point; 1/3 into 8: refused as today | 4-8; M
- C18 1.999 into DISPLAY forms: cut; also by VAR IS DISPLAY | 4-5; M
- C19 a cut text in a host table without an indicator table, DBMS=V7/V8: cut, SQLWARN1, counted, the rows after it too (to measure); release 8.0: refused as today, 8.0.5 stops (10-6) | 7-4, 7-7; 8.0.5, 10-6
- C20 OpenESQL through ODBC: unchanged; floating point goes by its bytes already (to_odbc.rs); JUSTIFIED has no page | -
- C21 SQLWARN(5) of UPDATE/DELETE without WHERE (point of T0906): settled as USQ115, PHV098, with 8.0 SQLWARN4 | 5-8, 8-9, E-66; 8.0.5, 9-25

Places in the code: put_row, set_host, set_external_host, give_as, host_text, without_decimals, number_as_characters, cut_refused of sql.rs; given.rs; column_define of sql/oracle.rs (DATE and RAW come as text); cobaltite_ir::undefined and native/src/undefined.rs for C06.

## Time
- 2026-12-29 04:10 → 2026-12-29 04:14 procobol-engineer

## Log
- 2026-12-29 04:14 Cases written, code read, no code yet. Stopped for the review points of T0911

## Result

- From T0906: UPDATE or DELETE without WHERE sets SQLWARN(5) by chapter 5 of the guide; the table of chapters 8 and 9 calls SQLWARN4 "no longer in use". Settle which field it is (count from 0 or 1), correct or register it, with a row.

## Notes for others

- 2026-12-29 pm: web search for USQ115 to USQ119, FOR 0, P in PICTURE, PST084/096: `~/.cobaltite/patches/batch292/web-search-procobol.md`. FOR 0 processes no rows (Precompilers 21, 9.7), P entry lacks PCB-00209; the rest stays as registered. What T0911 does not take is done here.
