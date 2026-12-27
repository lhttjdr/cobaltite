---
id: T0784
title: Pro*COBOL - Java's refusal of a NULL element beside a handler, and FETCH without INTO - rest of the review of T0752/T0769
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 1.2
actual_min: 14
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-sql
branch: r284-sql
depends: [T0752, T0769]
claims: [CobolDatabase.java (handled), sql.rs FETCH without INTO, docs translation/java.md]
commits: [4ea287cda]
---

## Brief

Findings 1 to 5 of the review of 51d8efcdb (section Review in T0752 and T0769):

1. `CobolDatabase.java:4551` looks for the word EXCEPTION: a declaration `E EXCEPTION;` without a handler is refused too, with a misleading message. Ask for a handler.
2. The refusal is tested with CHARF only: add RAW, VARCHAR2 and number tables (not refused, as the docs say).
3. FETCH without INTO on a cursor with no rows says "has rows" (`sql.rs:3571`, `CobolSql.java:7418`): settle NOT FOUND or a right message from the manual; test; the docs name the refusal.
4. `docs/translation/java.md` (en, zh, ja): list hosttab and rowidget-delete among the expectations which differ.

## Time

- 2026-12-27 03:14 → 03:26 procobol-engineer (3 min, share of one session with T0767)

- 2026-12-27 03:33 → 03:43 procobol-engineer (2 min, share of one session with T0767)

- 2026-12-27 04:16 → 04:41 procobol-engineer (5 min, share of one session with T0767)

- 2026-12-27 08:01 → 08:02 procobol-engineer (1 min, share of one session with T0767)

- 2026-12-27 08:02 → 08:10 procobol-engineer (3 min, share of one session with T0767, T0783, T0795)


## Log

- 2026-12-27 02:48 pm: created from the review of batch 283.

- 2026-12-27 03:13 pm: dispatched, code first (box off).

- 2026-12-27 03:26 procobol-engineer: written, not compiled or run: `patches/T0784.patch`, to apply after T0767.patch. Blocked: needs EC2.

- 2026-12-27 03:43 procobol-engineer: review findings written, not compiled or run; patch refreshed. Blocked: needs EC2.

- 2026-12-27 03:45 pm: review PASS; waits for the EC2 round, tools/odbc-test.sh included.

- 2026-12-27 04:16 pm: box up; test and commit.

- 2026-12-27 08:02 procobol-engineer: runs of the round in the Result of T0767. Of this task: the two FETCH tests are green (ODBC not skipped), `an_element_which_is_null_after_a_block_with_a_handler_in_java` is red, cause not known yet. Blocked: needs EC2.

- 2026-12-27 08:10 procobol-engineer: likely cause of the red test found by reading, test and docs corrected, not compiled or run. Blocked: needs EC2.

- 2026-12-27 10:03 procobol-engineer: committed 4ea287cda in r284-sql (with T0767, whose log has the runs). Its test is ok at both databases: `text-long` is the same in run and Java at AL32UTF8, so java.md stays.

- 2026-12-27 11:35 procobol-engineer: the full `cli --test oracle` on 4ea287cda: 64/64.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

1. A handler is EXCEPTION not followed by `;`; a declaration is none.
2. Oracle test `an_element_which_is_null_after_a_block_with_a_handler_in_java`: VARCHAR2, CHARF, RAW refused; numbers and blocks which only declare an exception equal run. Also in the unit test of T0767.
3. FETCH of Pro*COBOL without INTO or USING is refused when the program is lowered (run and Java), rows or not: Pro*COBOL Programmer's Guide 19c, 5-11 ("the INTO clause and list of output host variables are part of the FETCH statement"), E-37. Not refused before, so it stops programs which ran: with no rows (1403), or an answer without rows. The two checks at run time are removed, as no program reaches them. The drawing on E-37 was looked at in the review: no way around INTO and USING.
4. java.md lists hosttab and rowidget-delete.

To run: as T0767, and `-p cobaltite-interp --test sql` (or the name of the binary with tests/sql/cases.rs), `-p cobaltite-ir`, `-p cobaltite-description`; Oracle: the new test, `a_range_of_host_variables_plsql_example_12_28`, `the_interpreter_binds_a_charf_as_the_database_does_guid_c6e97cc3`.

After the review: `fetch_without_into_of_open_esql_hrdbrhesql0i` (answer, run and Java) and `fetch_without_into_through_odbc_hrdbrhesql0i` (rows of a database, run only: Java has no ODBC, so it is in NOT_YET). Run the second with tools/odbc-test.sh, else it skips. Figure 7-2 and DB2_ARRAY are in docs/evidence/sql.md (en, zh, ja).

### Review

2026-12-27 03:33 cobaltite-reviewer, by reading only, on top of T0767.patch; nothing compiled or run. **RETURNED**, for one missing test; the code is right.

1. **A refusal which can be reached lost its only test**: "the database has rows, but this statement does not get any" (sql.rs 6253, CobolSql.java 51). It must stay: OpenESQL draws INTO and USING of FETCH as optional (HRDBRHESQL0I, Enterprise Developer 10.0 and 11.0), and the lowering refuses only Pro*COBOL. Test `FETCH C1` of OpenESQL without INTO, with rows of a database (ODBC) and with an answer, in run and Java.
2. **FETCH without INTO in Pro*COBOL: the refusal is certain.** No valid form is hit:
   - "the INTO clause and list of output host variables are part of the FETCH statement": Precompilers 1.8 ch. 4, Pro*COBOL 8.0.5, 19c. The drawing for E-37 looked at as a picture (fetcho.png of the 19 guide): USING DESCRIPTOR or INTO, no way around them; FETCH DESCRIPTOR (fetcha.png) always has INTO. FOR :n changes nothing. The SELECT of DECLARE cannot have INTO. A cursor variable has its own check before.
   - One drawing has INTO as optional: Figure 7-2, "Additional Fetch Syntax" (19c, 7-20; in the guides from 11.1 to 26; fetch2.png). It holds only with DB2_ARRAY=YES (7-21), which is refused as an option. Record it in docs/evidence/sql.md, as whoever adds DB2_ARRAY must lift this refusal for it.
   - OpenESQL and Db2 are not hit (`self.oracle`); BEFORE and AFTER keep their message.
3. `EXCEPTION WHEN` (CobolDatabase.java 4715): comments, quoted text and handlers of inner blocks are right (`pieces`). Not blocking: `EXCEPTION $IF ... $THEN WHEN` (conditional compilation) was refused and is now taken without a message. "EXCEPTION not followed by `;`" covers both.

Docs equal in en, zh and ja, conclusions only, no new task ids. The refusal of a NULL element is tested at its place for VARCHAR2, CHARF and RAW, numbers and declarations as accepted.

### Review, second round

2026-12-27 03:45 cobaltite-reviewer, the rework only, by reading; nothing compiled or run. **PASS**, on condition of the runs listed in Result, `fetch_without_into_through_odbc_hrdbrhesql0i` with tools/odbc-test.sh and not skipped.

- The message has its tests: by an answer (run and Java) and by rows of a database (run; in NOT_YET with the reason).
- `EXCEPTION` not followed by `;`: right, also with `$IF`, which is in the unit test.
- Figure 7-2 and DB2_ARRAY=YES are in docs/evidence/sql.md, equal in en, zh and ja.
- Result, point 3, still says that the drawing on E-37 was read as text only: it was looked at in the first review.

### The red test, by reading

`an_element_which_is_null_after_a_block_with_a_handler_in_java`: the case text-null expected a refusal at both databases. At AL32UTF8 a table of VARCHAR2 whose only place gets a value is bound by the driver itself (`asLocal` is false, kind "Kept"), so there is no local table and no refusal; at JA16SJIS it is a local table. Likely, not proven: the output is lost, other cases may be red too.

- The case is refused at JA16SJIS only; new text-two (two places, a local table: refused at both), number-two (a local table of numbers).
- New text-long: a value too long for the table of the driver, with a handler. Expected equal to run at AL32UTF8, never measured. If it is red, Java gives NULL where run keeps the value: a wrong result, to be refused too.
- docs/translation/java.md (en, zh, ja) name the exception.

### Review, third round

2026-12-27 08:14 cobaltite-reviewer, only the changed test and docs, by reading; nothing compiled or run. **PASS**, on condition of the run of the test.

- text-null is corrected by a reason, not made to fit: `asLocal` is false for a VARCHAR2 table with one place which only gets a value, so the kind is "Kept", no local table and no "NullGiven"; at JA16SJIS the route by hexadecimal makes it a "TextTable", which is refused. text-two pins the other side at both sets. That this was the only red case is not proven, as the output is lost.
- **text-long decides whether there is a wrong result in Java.** By reading it cannot be told: the bind has 32000 bytes, so 32767 is ORA-06502 in both, but whether the driver then gives NULL or the old value for the element is not known. If it is red at AL32UTF8, do not change the expectation: Java gives NULL where run keeps the value, and "Kept" needs the refusal too; java.md (en, zh, ja), which excepts "one which the driver binds itself", then has to change.
- The removed `FETCH C--R` part of `a_range_of_host_variables_plsql_example_12_28` tested a message which Pro*COBOL no longer reaches; the refusal is in `two_hyphens_inside_the_name_of_a_cursor_2_2_6`.

## Notes for others
