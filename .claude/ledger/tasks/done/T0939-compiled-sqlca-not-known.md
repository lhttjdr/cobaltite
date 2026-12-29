---
id: T0939
title: Compiled programs stop at a failing statement if they look anywhere at a field of the SQLCA that is not known
short: 编译版 SQLCA 其余字段
state: merged
priority: high
size: M
estimate_h: 3
owner: docs-writer
worktree: ../koopa-rs-t0939-compiled-sqlca
branch: t0939-compiled-sqlca
depends: [T0909, T0911]
claims: []
progress: 100
actual_min: 20
---

## Brief

A compiled program that looks anywhere at SQLSTATE, SQLWARN, SQLERRD(5), SQLERRM or a field of the ORACA stops at the first statement which leaves that field unknown, although it may look only after `IF SQLCODE = 0`; `run` stops where it looks. T0909 did it right for SQLERRD(3) (a mark, checked at the look): the same for these fields, with the rows T0909 has. Also UKC-051: STRING, UNSTRING, INSPECT and functions on bytes not known end a compiled program, where `run` moves them on.

## Cases

G = Pro*COBOL Programmer's Guide 10.2. "Goes on / ends" is for run, compiled and Java alike, unless said.

- C01 A block cuts a text (G 26, 6.1.3.2); the program looks at SQLSTATE or SQLWARN only in a branch it does not take | goes on (compiled: stopped at the block)
- C02 The same, and it looks | ends at the look, what was displayed before it stays
- C03 SQLERRD(5) after COMMIT (USQ076; G 19, 8.3.3.4) | C01 and C02; 0 at `unguaranteed`
- C04 SQLERRMC, SQLERRML after ORA-01405 with a release whose text is not known (USQ017) | C01 and C02
- C05 ORASTXTL/C, ORASFNML/C (G 8-20, 19, 8.4.5.8) not known; ORAHOC ... ORANEX after COMMIT (G 8-20) | C01 and C02
- C06 OpenESQL -19701, no SQLSTATE (hqm1742952528237) | C01 and C02
- C07 The SQLCA is moved or passed, then the field of the copy is looked at | ends there (compiled: went on with the old value, silent)
- C08 The next statement sets the field, or the program does | goes on
- C09 MOVE of SQLERRD(5), SQLERRML, ORASTXTL, ORASFNML, ORASLNR or a statistic, by its own name, to a number, edited item or text | carried as SQLERRD(3) is (UKC-056); ends at the look
- C10 WHENEVER SQLWARNING after C01 | ends with the text of run (compiled: "internal error")
- C11 STRING without delimiter, UNSTRING, INSPECT CONVERTING, TRIM, UPPER-CASE, LOWER-CASE, REVERSE of characters not known | moved on (compiled: stopped, UKC-051)
- C12 The same where a delimiter, a phrase or the end of TRIM has to compare one of them; UNSTRING into a number | ends, with the same words
- C13 INSPECT REPLACING CHARACTERS over them | known after it
- C14 Db2, a field not told by the answer, SQLCA moved | as C07
- C15 The program names a field and the answer does not tell it (`sqlstate`, `row-count`, `parse-offset`) | stays an error of the description at the statement: no change
- C16 Host variables not known (UNSAFE_NULL, USQ034, VARRAW rest) in compiled programs | stay refused at the statement: not this task
- C17 Flags of SQLWARN in doubt one by one (USQ115) | T0911; same marks, at the merge

## Time
- 2026-12-29 07:29 → 2026-12-29 07:35 docs-writer: 6 min (interrupted by the return of T0909)

- 2026-12-29 07:42 → 07:52, docs-writer: 4 min (the rest for T0909)
- 2026-12-29 07:58 → 08:08, docs-writer: 10 min (corrections of review 1)

## Log
- 2026-12-29 07:41 docs-writer: half written, NOT compiled, NOT committed; the worktree has it, copy: /tmp/claude-1000/s/124976812947/scratchpad/t0939/t0939-wip.patch. There: rules (`cobaltite_ir::unknown`), runtime, interpreter, Java, sql.rs, native and LLVM for the SQLCA, ORACA, STRING, UNSTRING, INSPECT and functions. Missing: Java `sqlcaNotKnown` (still `marksUnknown`), the text of `copied` in sqlca.rs of cobaltite-semantics, comments, all tests, docs (en, zh, ja), design pages and rows.

- 07:52 The rest of Java, the text of the warning, tests, docs (en, zh, ja) and design rows written; checked by reading only. Blocked: needs a pool machine.

- 08:08 Review 1 corrected (three points, four minor ones), by reading only. Found on the way: `run` and `cbl_store` cleared the mark also when ON SIZE ERROR stored nothing; corrected. Blocked: needs a pool machine.
- Review 2 corrected: the guide names the dynamic statement with +1, tells to look at SQLCODE first, TESTSQLSTATE and the rollback, with an example (en, zh, ja) run by `dynamic_sql_through_odbc_jmt1742952515913`. By reading only.
- 2026-12-29 12:48 PM: closed, in main with 5e69a0ea0. Left: compiled programs still stop at the statement for host variables which are not known (its C16) (now in found.md).

## Result

- Written, nothing compiled, nothing committed. Patch on 99ca27a8b: ~/.cobaltite/patches/batch294/t0909/t0939.patch.
- `area_not_known` marks SQLSTATE, SQLWARN, SQLERRD(3) and (5), SQLERRM and the ORACA in `run`, compiled and Java; the end is at the look. STRING, UNSTRING, INSPECT and four functions move marks on in `run` and compiled programs (UKC-051). A MOVE of a number of these areas by its own name is no look, in all three.
- OpenESQL: SQLSTATE after an error of its own and after +1 of discarded rows, and SQLERRMC (USQ059, USQ083), are marked too. With TESTSQLSTATE the statement goes by SQLSTATE and stays refused, for a result set before the driver executes.
- Arithmetic stays inlined; `knows` after each inlined store. After ON SIZE ERROR without a store the mark stays (`keeps_after_size_error`).
- **Affected** (docs/using/input/sql.md "The SQLCA as a whole", with an example, en, zh, ja; test `the_example_of_the_sqlca_as_a_whole_8_3_3_4_usq076`):
  - stopped at the SQL statement, now go on: compiled programs of Pro*COBOL which name such a field but do not come to the look; programs of OpenESQL which name SQLSTATE or SQLERRMC, compiled and in `run`. One which looks ends later, at the look, and with OpenESQL the statement (also one with a result set, +1) has then been executed.
  - went on, now end: compiled programs which look at the field in a copy of the SQLCA or in a called program (they had the old value), and those of `run` too which look at an item which was not known before a size error.
  - What to do: look only where the field is known, tell it in the description, or accept the point.
- To run: `cargo check --locked --workspace --tests`; interp and java `sql`; cli `compile` (whole), `json`, `guide_sqlerrd`; ir, runtime, native, llvm, description, semantics; rules `design_cases`, `manual_pages`; `docs_contents`; precheck; the Oracle suite; the ODBC tests with COBALTITE_ODBC. Search the output for `Skipped`.
- Overlap with T0911 at the merge: it calls `marks_unknown()`, which is removed here, so its marking branch must hold for compiled programs too; its `not_known_part` always refuses in crates/cobaltite-native/src/sql.rs and needs a `mark_not_known_part` in `Memory`. Also `tell` and `Session::flags_not_known` in description/sql.rs, `oraca` (now `area_not_known`), `null_without_indicator`, the same places of CobolSql.java. PHV-098, 172, 177, 184, 189, 195, 196 and "Flags which are not known" of sqlca.md say "stops at the statement" and change then (C17).
- Overlap with T0909's patch: `oracle_count`, `stopped`, rows PCR-090 to 094, `docs/using/input/sql.md`. New rows here: PCR-095 to 100, UKC-057 to 064. T1028 has PCR-101 to 103.
- Open: C16 (host variables not known, still refused at the statement in compiled programs); a byte not known in dynamic text ends a compiled program, `run` and Java go on (told in the guide); Java ends at STRING, UNSTRING, INSPECT and the functions (told in the guide, tested); the marks of undefined bytes (`Marks`) still go after a size error without a store.

## Notes for others

## Review 1 (RETURN)

T0939, uncommitted diff on 99ca27a8b, by reading only. I compiled and ran nothing.
**Verdict: RETURN, 3 must-fix points.** The marking itself is right for Pro*COBOL. I found no way there by which an unknown field of the SQLCA or ORACA is taken as known in a compiled program.

**Must-fix**
1. OpenESQL is not done (case C06), and the new test will fail.
   - `own_code` (crates/cobaltite-description/src/sql/to_odbc.rs:1833, unchanged) still refuses at the statement if any program names SQLSTATE. `run` and compiled programs share this code.
   - Input: MF with `--sql openesql`, `DELETE` without a connection (-19701), SQLSTATE looked at only in a branch not taken. Expected by C06: goes on. Now: stops at the DELETE.
   - The same "stop if named" is at :1848 (SQLERRMC, USQ059), :1916 (result set of a dynamic statement; here it is before the driver executes, so decide it on its own) and :2230 (USQ083).
   - In apps/cobaltite-cli/tests/compile.rs:1235-1273, `own-error` fails three times, in run and compiled. `looks` gets the refusal without "SQLSTATE is used, ...". `copy` and `callee` get "SQLSTATE after DELETE FROM T, which ended with SQLCODE -19701, ..." (sql.rs:6412), not "not supported: SQLSTATE after SQLCODE -19701".
   - The table "Compiled programs" of docs/using/input/sql.md (en, zh, ja) says "goes on" for all fields. Mark the field instead of refusing, or limit C06, PCR-100 and the guide.
2. "Affected" is missing in the Result. Programs change in both directions: those which stopped at the statement and now go on, and those which went on with an old value in a copy and now end. The guide has both in a table, but no example to copy with a test. Add one in en, zh and ja.
3. Arithmetic: remove the loss of inlining (next part), or measure it and tell it in the guide. Now only design/unknown-contents.md tells it.

**Arithmetic no longer inlined**
- Cause: `!can_arise(programs)` in `inlines` (crates/cobaltite-llvm/src/emit/inline.rs:98). It holds for the whole run unit.
- Hit: each run unit with SQL where any program looks at SQLSTATE, SQLWARN, SQLERRD(3) or (5), SQLERRM or the ORACA, or moves or passes the SQLCA. That includes OpenESQL, and Db2 where the SQLCA is moved, passed or looked at as a whole; the design page names only Pro*COBOL. Before, SQLERRD(3), a moved or passed SQLCA and blocks with host variables did it, for Pro*COBOL only.
- It looks like a small change, without an analysis of items. Operands are already checked before each operation and condition (`check_known_in`, `before_condition`). What is missing is only that an inlined store clears the mark.
- Proposal: drop `can_arise` from `inlines`, and call `self.knows(ptr, len)` after each store in `store_integer`, on the ON SIZE ERROR path only where it stores. The one call per store returns at once without marks.
- Tests: COMPUTE into an item with a mark, then DISPLAY; ON SIZE ERROR keeps the mark; an operand and a subscript with a mark; each compared with `COBALTITE_NO_INLINE`.

**Ways to look or copy (question 1)**
- Right by reading: MOVE of the group, REDEFINES and level 88, CALL by reference and by content, STRING, UNSTRING, INSPECT, the four functions, conditions, arithmetic, WRITE, EXEC SQL input. JUSTIFIED items are a kind of their own and end the program.
- Known ones refused: only point 1. A byte not known in dynamic text ends a compiled program where `run` goes on; the design page says so, the guide should too.

**T0911 (0845060c4): no contradicting rule, but the merge needs work**
- It calls `marks_unknown()` (its sql.rs:6691), which is removed here, so the merge does not compile. Its marking branch must hold for compiled programs too.
- That branch calls `not_known_part`, which in crates/cobaltite-native/src/sql.rs always refuses. Add `mark_not_known_part`, as the Result says; without it a look at SQLWARN1 alone still stops.
- Its rows (PHV-098 and others), design page and guide say "stops at the statement" for compiled programs. The author merged second changes them, in three languages.
- Row ids do not clash: PCR-095 and UKC-057 on are free in both, and T0909 uses PCR-090 to 094.

**Minor**
1. crates/cobaltite-native/src/calls.rs, `cbl_text_function`: the early return of `skips()` and the fault path leave `undefined.argument` set, so a later function could take it. I found no program that reaches it; clear it there.
2. crates/cobaltite-ir/src/sql.rs:3142: the comment "a compiled program refuses" is out of date.
3. No test for WRITE, CALL BY CONTENT or EXEC SQL input of a marked field other than SQLERRD(3) in a compiled program. One row each would do.
4. UKC-051, 057, 058 and PCR-095, 098 to 100 have Java only as `read`. STRING and the functions should run in Java too.

**Before a commit**: `cargo check --workspace --tests`, then the list in the Result, with the output searched for `Skipped`: the compile tests pass without native options.
**For cases.md**: "A rule moved from the statement to the look: search every early refusal by `uses.<field>`, also in the ODBC and database files, not only in `tell`."

## Review 2 (RETURN)

T0939 (second review) and T1028 (first review), by reading only. I compiled and ran nothing.

**T0939: RETURN, one point, only docs (en, zh, ja).**
1. docs/using/input/sql.md:153 (and zh, ja) says that the change is then committed, but gives no remedy that avoids it; "What to do" has none for OpenESQL either. It also does not name the statement concerned: a dynamic one that returns rows, SQLCODE +1, as `EXECUTE IMMEDIATE` of `INSERT ... RETURNING`. Say: after a dynamic statement look at SQLCODE first, and not at SQLSTATE where it is +1. If the program must stop before the change, use `TESTSQLSTATE` (refused before the driver executes); without AUTOCOMMIT the change is rolled back when the run fails. Give a short example with a test: `IF SQLCODE = 1` before the look at SQLSTATE goes on.

Checked and right:
- The three points and four minor ones are done. Java still ends at STRING, UNSTRING, INSPECT and the functions; that is told in the guide and has a test.
- The decision on 1916 is sound: only with TESTSQLSTATE does the statement itself go by SQLSTATE. Both ways have tests, and the rows left in the table are counted.
- `knows` is in `write_integer`, which every inlined store passes. The ON SIZE ERROR branch without a store goes to `cbl_store`, which keeps the mark; `run` does the same.
- In Java the store stands inside the test whether the value fits, so the mark should stay. The new case in cases.rs has to show it.

**T1028: PASS by reading.**
- The page (10.2, 7-13, 5-12) supports the last row returned. Rust and Java are the same, after a full, a partly filled and a stopped FETCH, and after one of no row.
- PCR-101 to 103 agree with the test, which runs all three ways.
- Minor 1: 5-12 tells of SQL-02118 only where "no fetch has been done" or the cursor is not open. For PCR-103 (a FETCH which found no row) add "ours: not positioned on a row", or measure it.
- Minor 2, doubt, not from this patch: 7-13 calls `FOR :n UPDATE ... WHERE CURRENT OF` invalid. With scalar host variables to_database.rs seems to drop the FOR and execute once (`without_for`). I did not check whether it is refused earlier. For the PM: a row, or a task.

**Before the commits**: neither patch is tested. T0939 needs the list in its Result, with the ODBC tests (COBALTITE_ODBC) and the output searched for `Skipped`. T1028 needs its Oracle test, which is `#[ignore]`.
