---
id: T0841
title: Embedded SQL - uses of SQLERRD, SQLERRM, the ORACA, and of SQLSTATE outside Pro*COBOL, are found by name only (88-levels, items below, REDEFINES are missed)
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.4
actual_min: 43
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: [T0824]
claims: [cobaltite-ir/src/sql.rs]
commits: [b6b7f1cdd]
---

## Brief

From T0824: the rule that stops a program which looks at a value the run cannot give works by storage for SQLSTATE and SQLWARN under Pro*COBOL only. The same for the other fields and for OpenESQL and the other SQL systems; a stale value must not be read in silence. Tests in run, compile and Java.

## Time

- 2026-12-27 15:04 → 15:08 procobol-engineer (share of one session with T0824, T0840)
- 2026-12-27 15:08 → 15:32 procobol-engineer
- 2026-12-27 15:43 → 15:58 procobol-engineer (counted in T0846)
- 2026-12-27 16:11 → 17:12 procobol-engineer (box, shared T0824 T0840 T0841 T0846)

## Log

- 2026-12-27 14:45 pm: created.
- 2026-12-27 15:37 procobol-engineer: warning and the return worked in, `patches/T0841.patch` saved again (38 files); blocked, needs EC2. Touched since the review: cobaltite-semantics (new sqlca.rs, uses.rs, ids.rs, lib.rs), ir/src/sql.rs, runtime/src/sql.rs, description (lib.rs, sql.rs, sql/to_odbc.rs), java (Cobol.java, CobolDescription.java, CobolSql.java, calls.rs, pointers.rs, sharing.rs, statements.rs, unknown.rs), cli (run.rs, java.rs), tests (interp sql/cases.rs, java sql.rs, cli compile.rs and json.rs), docs sql.md, openesql.md, json.md, unspecified-behaviour.md, compatibility/README.md in three languages.

- 2026-12-27 15:58 procobol-engineer: second review worked in, `patches/T0841.patch` saved again with T0846 in it (65 files); blocked, needs EC2.
- 2026-12-27 17:12 Committed with T0846 (b6b7f1cdd). Box: workspace check 0 warnings; semantics, description, rules, java, interp, cli json/compile, Oracle 67/67, sjis 9/9, ODBC green.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

After the second review (its point 1 and INVOKE are in T0846); this replaces what is said below on the same points:

- Warning: it ends with what to do: nothing if the copy is only asked for SQLCODE and what is always known, otherwise `sqlstate` and `row-count` (Pro*COBOL also `parse-offset` and indicators).
- An SQLCA is a group with SQLCODE which is named SQLCA or has another field of it.
- PROCEDURE DIVISION USING and ENTRY of the SQLCA count as passing, without a warning: the program which calls stops at its own names. Java: the record of the caller is shared then.
- Not done: the optional wish to leave the warning out where no program of the run looks at such a field.
- Tests: the_sqlca_of_the_program_which_calls_8_9 (run and Java), more in the_sqlca_as_a_whole_warns_of_fields_not_filled_8_3_4_5.

Code first, not compiled or run, needs EC2: `patches/T0841.patch`, on top of `patches/T0824-3.patch`. This part replaces what is said below on the SQLCA as a whole.

- A program which only moves or passes the SQLCA goes on. SQLSTATE, SQLERRD(3), SQLERRD(5), SQLWARN and SQLERRM are marked where a statement leaves them not known; run and Java stop where something looks at them, also in the copy or the called program. A compiled program goes on.
- DISPLAY SQLCA and the like are a look at all of it.
- Warning `check.sql.sqlca-not-filled`, once per program, in check, run, compile and Java, text and JSON: the SQLERRD fields not filled, and those which can be not known. Pro*COBOL, OpenESQL, Db2. Not for HiRDB, whose preprocessor adds its own SQLCA (docs: not yet).
- `bytes_seen`: only the parentheses of the name itself; none for a condition name. LENGTH OF and INITIALIZE are no look, also with GEN-SQLCA.
- Java: MOVE and CALL carry the marks. In a program which passes the SQLCA, the parameter for it is shared storage, so the generated code of such programs changes.
- Limit, in the docs: while something is marked, statements which can use any storage (screen DISPLAY and ACCEPT, EXEC CICS, INVOKE, MCS, XML, JSON) stop run. In Java, INVOKE does not carry marks, and those of the ORACA still stop at the MOVE.
- Tests: the_sqlca_as_a_whole_goes_on_until_a_look_8_9, the_sqlca_as_a_whole_after_an_own_error_of_open_esql_hqm1742952528237, the_sqlca_of_gen_sqlca_as_a_whole_guid_f3afccf2, the_sqlca_as_a_whole_warns_of_fields_not_filled_8_3_4_5, fields_of_the_sqlca_by_other_names_of_their_storage (interp); the_sqlca_as_a_whole_goes_on_in_a_compiled_program_8_9_hqm1742952528237 (compile); a_copy_of_the_sqlca_is_a_warning_of_each_command_8_3_4_5 (json). In Java the OpenESQL and GEN-SQLCA ones are listed as not yet.
- Unsure until it runs: the compile test of OpenESQL has `kind = "postgresql"` without a driver.
- To run: check --workspace --tests; cobaltite-semantics; interp --test sql, --test cobsql; cobaltite-java; cli --test compile, --test json, --test input; description lib; lint; rules manual_pages; golden (new check issue); tools/odbc-test.sh; cli oracle in the round.

First version, as reviewed:

- `Lowerer::look_at` (cobaltite-ir/src/sql.rs) finds a look by the bytes: a group, an item or level 88 below, REDEFINES, one element of a table, a reference modification with numbers. Only giving a value, and a REDEFINES clause itself, is no look. It replaces the `looks_at` of T0824-3, which took any item of a redefinition for all of it.
- Used for SQLSTATE and SQLERRD(3) in each kind of embedded SQL, SQLERRM, SQLERRD(1), (2), (4), (5), (6), SQLWARN and the ORACA.
- New effect: `MOVE SQLCA` and `CALL ... USING SQLCA` need `sqlstate` and `row-count` in the description. In OpenESQL through ODBC they meet the refusals for a SQLSTATE which no page gives (own_code, rows_allowed). In Pro*COBOL a NULL without an indicator is refused with them (USQ032).
- Left out, and said in the docs: the SQLCA as a whole does not count for SQLERRD(1) and (2) of OpenESQL and SQLERRD(1), (2), (4), (6) of Pro*COBOL (USQ057), nor for SQLERRD(1) and (2) of Db2. Otherwise nearly every OpenESQL program with `CALL ... USING SQLCA` would be refused at compile. A copy then holds values which no statement set.
- Tests: fields_of_the_sqlca_by_other_names_of_their_storage (run and Java), fields_by_other_names_of_their_storage_stop_a_compiled_program_8_20 (compiled). Docs in three languages: sql.md, openesql.md, unspecified-behaviour.md.
- To run: check --workspace --tests; interp --test sql; java --test sql; cli --test compile; description lib; rules manual_pages; cli oracle in the round.

### Review of T0841.patch with T0824-3.patch (2026-12-27 15:09): RETURNED

By reading only, on 0104b7374; nothing was built or run.

1. **Valid programs which run today with a real Oracle would stop.** `MOVE SQLCA` or `CALL ... USING SQLCA` now sets `uses_count` (`element(3, true)`), and `null_without_indicator` (description sql.rs:5497) refuses then with USQ032. Case: a SELECT INTO gets a NULL without an indicator, and the error routine is called with SQLCA. Oracle gives -1405 and goes on; so does Cobaltite today. The routine may never look at SQLERRD(3).
   - The same with OpenESQL over ODBC, whose SQLCA has a SQLSTATE: `own_code` (to_odbc.rs:1832: -19701, -19702, -19707, -19957, -10000, -1) and `rows_allowed` (:1911) refuse the statement in a program which only passes the SQLCA to its error routine.
   - Wanted: where the SQLCA is only moved or passed as a whole, mark the bytes as not known, as is done for SQLERRD(5) and SQLWARN (`oraca_not_known`). Then run and Java stop only where the program looks at them, also in the copy or in the called program. A compiled program cannot mark, so there the statement stops. Keep the refusal before the statement for a look at the field itself.
   - Tests: -1405 with `CALL ... USING SQLCA` where the called program shows SQLCODE only (goes on) and where it shows SQLERRD(3) (stops), and one ODBC case with -19701. The guide does not name these two effects now.
2. **A look can be missed (confirmed by reading).** `bytes_seen` (ir sql.rs:3410) takes the first parentheses in any node around whose text begins with the name, and a `condition` node holds the whole condition. So parentheses of another item count as those of this one.
   - `IF SQL-OK AND NAME(6:1) = 'X'`, SQL-OK a level 88 of SQLSTATE: read as bytes 6 to 6 of SQLSTATE, which is outside, so no look.
   - `IF V = SAVED(1:4)`, V redefining the SQLCA: only bytes 1 to 4 count.
   - The old value is then read in silence, the defect of this task. Go up only as far as the node of the identifier, and take no parentheses for a condition name without a table. Test both.
3. Uses which are no look but count:
   - `LENGTH OF SQLCA` (`Access::Length`) passes the test `!= Write`. Leave it out, with a test.
   - With GEN-SQLCA `whole_of_generated` goes by the name, so `INITIALIZE SQLCA` counts, against the guide.

In order: level 88, items below, REDEFINES, group moves, CALL USING, a linkage item over it (by the CALL of the caller, or by PROCEDURE DIVISION USING), one element of SQLERRD, and writing alone. INCLUDE, COPY and written out are the same tree. A linkage item in another program needs nothing of its own, as the uses of all programs of a run are joined. Leaving out SQLERRD(1), (2), (4) and (6) for the SQLCA as a whole is right and said in the docs. Run, Java and compiled share the flags, so they agree. The three languages agree.

### Review of T0841.patch, second round (2026-12-27 15:39): RETURNED, for the statements which stop without a look

By reading only, on 0104b7374 with T0824-3.patch; nothing was built or run.

1. **Programs which run today would stop at a statement which does not touch a marked field.** `check_known_at_end` (interp unknown.rs:133) refuses each EXEC CICS, EXEC DLI and INVOKE, and `ir::unknown::places` (unknown.rs:115-116) returns `None` for DISPLAY and ACCEPT of a screen, MCS, XML and JSON, whenever anything at all is marked. It never asks which items the statement has.
   - **New with this patch, also after success:** Db2 or OpenESQL with a description. An UPDATE, INSERT, DELETE or MERGE which ends well, whose answer has no `row-count`, marks SQLERRD(3) as soon as the program has `CALL ... USING SQLCA` or `MOVE SQLCA` anywhere (description sql.rs, the `None` of `count`). The next EXEC CICS SEND or RETURN stops the run. At 0104b7374 nothing was marked there. An error without `sqlstate` does the same.
   - **New after errors:** -1405 of Pro*COBOL (SQLERRD(3)), and the own errors of OpenESQL over ODBC, as -19701.
   - **Already so at 0104b7374:** Pro*COBOL with the name SQLCA. After each CONNECT, FETCH, COMMIT, ROLLBACK and CLOSE which ends well, SQLERRD(5) is marked (USQ076), so a program with an error routine and a screen stops at its first screen after CONNECT. The same correction covers it.
   - A copy (`MOVE SQLCA TO SAVED`) keeps its marks until it is overwritten, while the next statement clears those of the SQLCA. One such move can stop every later screen.
   - Wanted: such a statement stops only if an item which it names (screen fields, options of the EXEC CICS command as FROM and COMMAREA, arguments of INVOKE, the source and target of XML and JSON) holds marked bytes. Keep the general stop only for a statement whose storage really cannot be told, and name those in the guide.
   - Tests: after a marked field, a screen DISPLAY and ACCEPT, EXEC CICS SEND and RETURN COMMAREA, INVOKE and JSON GENERATE of other items go on; each with the SQLCA or its copy stops. The existing test in java tests/sql.rs (about 942) expects the stop for items which hold no unknown bytes, so it has to change for those.
2. **Run and Java differ for INVOKE.** Run stops there while anything is marked; Java goes on and loses the marks, so the method can read an old value in silence. JSON and XML stop in both (CobolMarkup.java); screens and EXEC CICS are not translated to Java. The guide says "in run too" without saying what Java does. Say it, or carry the marks.
3. **The warning does not say what to do.** One per program is right, and it has an ID. But nearly every program with an error routine gets it, and most need nothing. Put the sentence of the guide into the text: nothing to do if the copy is only asked for SQLCODE and what is always known, otherwise give `sqlstate`, `row-count` and indicators. Suggestion, no condition: leave it out where the copy and the called programs are in the same run and none looks at such a field.
4. Small, by reading:
   - `sqlcas` takes any group with an item SQLCODE for an SQLCA. A log record `01 ERR-LOG. 05 SQLCODE ...` which is moved gets the warning. Ask for another field of the SQLCA too.
   - A called program which gets the SQLCA in LINKAGE and executes SQL, where the caller passes an area with names of its own: PROCEDURE DIVISION USING is `Nothing`, so nothing is marked and the caller reads the old value in silence. Count it as passing.

Closed from 15:09: a program which only moves or passes the SQLCA goes on; parentheses of other items no longer count, with tests; LENGTH OF and INITIALIZE are no look, also with GEN-SQLCA. In order: marks go with MOVE, BY REFERENCE and BY CONTENT in run and Java, with tests for a look and for none; a compiled program goes on, warned; the three languages name the same fields; the sentences added to T0824-3 in the evidence files are right for SQLWARN and SQLSTATE looked at by name.

### Review of T0846 (2026-12-27 16:03), for the rest of T0841: no new point

By reading only; the points on the statements are in T0846, whose patch is the same file, so T0841 waits for them.

- Closed from 15:39: the warning says what to do; a record with only an SQLCODE is no SQLCA; PROCEDURE DIVISION USING and ENTRY count as passing, with a test in run and Java; INVOKE stops in both for its own arguments.
- A program which only moves or passes the SQLCA goes on, also through a screen or EXEC CICS of other items; a look stops run and Java, and a compiled program goes on, as the guide says in the three languages.
- Leaving the warning in where no program looks at such a field stays as it is (it was a suggestion).

## Notes for others
