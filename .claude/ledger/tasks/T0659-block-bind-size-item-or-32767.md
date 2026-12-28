---
id: T0659
title: Pro*COBOL - size of OUT and IN OUT binds in a block, the item's or 32767 (text and RAW)
short: 绑定变量长度
state: ready-to-merge
worktree: ../koopa-rs-t0570-plsql-bind-sizes
branch: t0570-plsql-bind-sizes
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.5
depends: [T0526]
updated: 2026-12-29 02:34
actual_min: 40
progress: 100
---

## Brief

Text binds (T0551, T0571) and RAW binds (T0526) of a PL/SQL block are declared with 32767 bytes, not the item's size. Inside the block a value longer than the item can then be assigned and read back, where a bind of the item's size may give ORA-06502. The end result is refused if too long, but what the block does in between can differ. No page found yet.

- Take the answers of the probe of T0526 (both sizes) and search the pages (Pro*COBOL chapter on PL/SQL, OCI bind of maximum size, readmes).
- If they differ and no page settles it: a registered point. If the item's size is right: change the binds, run, compiled, Java.

## Cases

For T0659 and T0570. "RN" is the Pro\*COBOL release notes 12.1 to 23, "Bugs Fixed in Pro\*COBOL Release 12.1": "Pro\*COBOL no longer returns ORA-6502 with PL/SQL bind (9905110)". "Cut" is the Programmer's Guide 26, 6.1.3.2 and 6.5.2: "PL/SQL does not raise an exception when a truncated string value is assigned to a host variable", the indicator gets the original length. Measured on Oracle Database Free 23.26.4: P1 is `the_sizes_of_binds_by_the_interpreter_as_by_the_database_t0570`, P2 is `a_raw_bind_of_a_block_t0526`, P3 a probe of values over 32767 bytes (not kept), all in cobaltite-description `sql/oracle.rs`. Client bind = bytes with which the text goes; "db" and "interp" are the values of `plsql`.

| # | Case | Expected | Rests on |
| --- | --- | --- | --- |
| 1 | A bind of the item's size, OUT, value one byte longer (text in the set of the database; RAW) | ORA-06502: so the item's size is not used | P2; contradicts RN and Cut |
| 2 | Text OUT, value below or at the item's size | the value whole | Guide 10.2, 4-7, 4-8 |
| 3 | Text OUT longer than the item, up to the bind | cut, no error; with an indicator its length is the whole one | Cut, RN |
| 4 | The same, and the block reads the variable back (LENGTHB), then gives a shorter one | reads the whole value; no error; the last value comes back | RN, P1, P2 |
| 5 | Text IN OUT (`:T := :T \|\| ...`, UPPER) | as 2 to 4 | RN, P1 |
| 6 | Text IN only | as it came; not changed after the block | Guide 10.2, 6-1 |
| 7 | RAW OUT, IN OUT, IN; below and at the item | whole | T0526, P2 |
| 8 | RAW longer than the item, read back, then a shorter one | reads whole, no error | RN, P2 |
| 9 | RAW longer than the item at the end of the block | refused after the block (Cut speaks of strings only) | T0526, unchanged |
| 10 | National text (PIC N) | 8191 characters or a LONG, `USQ068`; not changed by either task | T0535, T0551 |
| 11 | CHARF (PIC X, PICX=CHARF) | CHAR of the item's bytes, `USQ051`; not changed | 19c, 4.1.2.2 GUID-C6E97CC3 |
| 12 | Interp, client bind of 8191 characters: 32764 / 32765 bytes (AL32UTF8 to AL32UTF8), 16382 / 16383 (JA16SJIS to JA16SJIS) | whole / ORA-06502 | P1 |
| 13 | Interp, declared 9000 to 32767, US7ASCII at AL32UTF8: 24573, 24574, 32767 bytes | whole, at a bind of 32767; ORA-06502 at 24574 only with the bind of 8191 | P1 |
| 14 | Interp, declared over 16382, JA16SJIS at JA16SJIS: 16383, 24573, 32766 / 32767 bytes, and kanji X'8341' x 16383 | whole / ORA-06502 | P1 |
| 15 | Interp, another set: value longer than the client bind | cut to its whole characters, `USQ056` | P1 |
| 16 | VARCHAR (length field), PIC X with PICX=VARCHAR2 | the VARCHAR by the length field, the PIC X by its declared length | Guide 10.2, 4-8, 6-1, 6-8 |
| 17 | Host table of VARCHAR2: 8000 characters, or 32767 bytes where an element or the declared length needs more; cut in another set | interp the same as db | Guide 10.2, 6-10 to 6-13; P1 |
| 18 | Host table, element of more bytes than the largest bind | refused before the block, the text of db | PL/SQL LR 19, VARCHAR2; T0569 |
| 19 | Interp, a text whose client bind is over 32767 bytes (a LONG in db): LENGTHB is ORA-22998, a DATE or number into it PLS-00382, `:T \|\| 'x'` may be longer than 32767 | refused before the block, "not supported yet"; db runs it | P3; design.md |
| 20 | Interp, CALL (binds in another order), a nested block of EXECUTE IMMEDIATE | each bind its own size; the nested block its own | P1 for CALL sizes; description unit tests |
| 21 | Interp at a database in a set which is not measured | refused as today, only if the block may give a text | T0455 |
| 22 | run, compiled, Java with db: rows 2 to 9 | the same output | cross-check in tests/oracle.rs |
| 23 | Java with `plsql = "interpreter"` | refused as today, the interpreter is not in Java | T0007 |
| 24 | Programs which run on main and would stop | only 18 and 19 with the interpreter; `plsql = "database"` runs 19 | to the user guide |
| 25 | Programs which end with ORA-06502 on main and would run | interp, 12 to 14 and 17 with larger binds | P1 |

### Reviewer's look at the table, 2026-12-29 00:37 (rows to add or change)

1. Rows 2, 3 against 12: PICX=VARCHAR2, X(32767), AL32UTF8: 32765 to 32767 bytes fit the item, the bind has 32764 -> ORA-06502; JA16SJIS likewise at 32767 (bind 32766). Pages: whole (10.2, 4-8; 26, 6.1.3.2). Limit the rows, add this one for db and interp, tell it in the guide.
   - Answer: taken. db, interp and Java alike: PLB011, `a_text_at_the_most_of_a_varchar2_of_plsql_guid_2a4c92cd`; told in interpreters.md. A bind by bytes could give the last 3: open.
2. Row 20, nested dynamic block: `EXECUTE IMMEDIATE 'BEGIN :a := RPAD(''x'',20000); END;' USING OUT :T`, T 32000, JA16SJIS: the diff clears bind_sizes, falls back to 16382. T0626 measured the size of the own bind for a dynamic statement (evidence/sql.md:1081); a nested block is to be measured.
   - Answer: measured: the size is that of the variable (a parameter: of its argument; CHAR only OUT 2000 bytes, NCHAR 1000 characters; a host variable: of its bind), not 32767. PLB019 to PLB021.
3. Rows 5, 8, 9: the readme line (9905110) names no type and speaks of a string; it does not settle RAW. RAW: a registered point or another source.
   - Answer: another source: "RAW data is like CHAR data, except that Oracle assumes nothing about the meaning ... and does no character set conversions" (Guide 10.2, 4-6; 19c, 4.1.2.15; 8.0.5 to 26). No point: the database path cannot see a longer value within the block, so a point would have no place. Row 9 stays refused.
4. Row 19: boundaries of IN text 32764/32765 (AL32UTF8), 32766/32767 (JA16SJIS), 32767/32768 (US7ASCII); RAW over 32767 (refused by the diff, no row): measure.
   - Answer: measured as you wrote them, UTF8 and JA16EUC 32766/32767, RAW 32767/32768: `a_long_is_refused_from_the_length_at_which_oracle_has_one_t0570`, PLB016.
5. NLS_LANG UTF8, JA16EUC, JA16EUCTILDE with declared lengths over 24573 (bind 32766): measure at both databases.
   - Answer: measured, the formula holds: PLB012.
6. The larger values used in SQL inside the block: INSERT into VARCHAR2(4000) and CLOB: interp against db.
   - Answer: measured the same (4000 and 4001 into VARCHAR2(4000): ORA-12899 from 4001; CLOB whole): PLB022.
7. Row 17: tables of CHAR (2000/2001 characters, and a larger declared length).
   - Answer: measured the same: PLB013.
8. Rows 12 to 15: assert the byte limits, not only that interp equals Oracle.
   - Answer: done: the byte limits are written in the test, for both databases.

## Time
- 2026-12-29 00:11 → 2026-12-29 01:50 procobol-engineer (T0659 and T0570 in one session of 99 min: 40 here)

## Log

- 2026-12-26 11:16 pm: created from the review of T0526.
- 2026-12-26 15:13 procobol-engineer: procobol-engineer (T0526, Oracle Database Free 23.26.4): answers of the probe a_raw_bind_of_a_block_t0526. A bind of the item's 4 bytes which the block gives 5: RAW is ORA-06502 (raw variable length too long), also when the block replaces the value by one of 4 afterwards; RAW(32767) reads 5 back, no error. Text VARCHAR2(4) with NLS_LANG=JA16SJIS at AL32UTF8: no error, reads 5 (PL/SQL has more room, USQ056). VARCHAR2(8191): reads 5. So the two sizes differ, and the item's size contradicts 'PL/SQL does not raise an exception' (26, 6.1.3.2).
- 2026-12-26 15:28 procobol-engineer: correction to the text part of the line above (VARCHAR2(4) of the probe is 4 characters, so 5 bytes fitted): a text of one byte more than the bind has is ORA-06502 (character string buffer too small) where NLS_LANG is the set of the database (17 bytes into 16, AL32UTF8), as for RAW; with NLS_LANG=JA16SJIS at AL32UTF8 (9 bytes into 8) no error, the block reads 9. Pinned by a_raw_bind_of_a_block_t0526; docs/evidence/sql.md#procobol-raw-bind-of-a-block-t0526.
- 2026-12-29 00:32 procobol-engineer: evidence settles it, no point needed: release notes 12.1 to 23, "Pro*COBOL no longer returns ORA-6502 with PL/SQL bind (9905110)", and Guide 6.1.3.2. The larger binds stay; docs, evidence and tests to follow.
- 2026-12-29 00:32 procobol-engineer: case table stands (## Cases, T0659 and T0570 together). Product code of T0570 was partly written before it (sizes.rs, interpreted.rs), adjusted to the table.
- 2026-12-29 01:24 procobol-engineer: the reviewer's 8 points measured and answered (## Cases); the final table is design/cases/plsql-binds.tsv. The machine i-05e0c71f4d977f67c died at 00:59 (memory), going on on i-066288a22ad88002b.
- 2026-12-29 01:50 procobol-engineer: to review. precheck of efce98b1c (the same tree as f4a2f1632) ok; Oracle: 16/16 of oracle.rs, 4/4 of oracle_sjis.rs, by_oracle in both sets, the T0570 tests.
- 2026-12-29 01:53 rules-reviewer: RETURN (first review, a762258d7): the pages say what is claimed and the larger binds stand; returned with T0570 for the case table (PLB014, PLB015, PLB022) and the missing design page.
- 2026-12-29 02:34 procobol-engineer: points 6 and 7 answered in T0570 (## Review 1): design/plsql-binds.md, PLB-014, PLB-015, PLB-022; commit e5514dcee.

## Result

The larger binds stay: no change of code in run, compiled programs or Java. Release Notes 12.1 (9905110), Guide 26, 6.1.3.2, and for RAW "like CHAR data" (10.2, 4-6) settle it. Test `a_longer_value_read_back_in_a_block_6_1_3_2`. Commit a762258d7, with T0570 (evidence, cases and the test share files).

## Notes for others

- A RAW still longer than its item at the end of the block is refused (T0526); "RAW data is like CHAR data" suggests a cut. Not decided here.
- A PIC X(32767) with PICX=VARCHAR2 loses the last 3 bytes (AL32UTF8) or 1 (JA16SJIS): ORA-06502, in run, compiled and Java. A bind sized in bytes could give them.
