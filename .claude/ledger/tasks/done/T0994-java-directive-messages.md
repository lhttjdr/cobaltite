---
id: T0994
title: Java - a stop by division by zero or a subscript has the message of run
short: Java 报错文字与 run 一致
state: merged
priority: high
size: S
estimate_h: 2
owner: java-engineer
worktree: ../koopa-rs-t0994-java-error-texts
branch: t0994-java-error-texts
depends: [T0968]
claims: [crates/cobaltite-java]
progress: 100
batch: 295
---

## Brief

Defect 19 of T0896 (MDR-056 to 061, 131): division by zero and a subscript outside its table stop Java with the text of the Java library ("Division by zero", "Index 4 out of bounds for length 3"); place and status are right. The message of run in Java too, with a test which compares the ways. T0960 (place of errors in Java) is beside it.

## Log

- 2026-12-29 11:34 java-engineer: code, cases TABLE-500 to 504 and docs written; never compiled. Joined with T1058, T1077, T1097.

- 2026-12-29 11:40 java-engineer: the two doubts corrected in the joined tree (only there): numbers above an int, and a table in an area. Not compiled.

- 2026-12-29 11:45 java-engineer: the four points of the review corrected in the joined tree, staged, patch renewed. Not compiled.
  - areas.rs:613 (`as_deref().unwrap_or("FILLER")`); `Cobol.position(long)` returns an `int` at once.
  - Rows TABLE-500 to 517 are now TABLE-520 to 537 (table and cases); read the older numbers in this file so.
  - An argument which leaves its row: by reading, Java also stops for `C(1 I)` alone, as it passes a copy by `path`, which is strict. So the old TABLE-515 would have failed. Only shared storage goes through `area_of`. TABLE-535 now passes the table too (shared), TABLE-538 (alone) and TABLE-539 (S changes I) are `java wrong`, and table-bounds.md (en, zh, ja) names the exception.

## Time

- 2026-12-29 11:13 → 2026-12-29 11:34 java-engineer
- 2026-12-29 11:35 → 2026-12-29 11:40 java-engineer
- 2026-12-29 11:43 → 2026-12-29 11:46 java-engineer

## Result

Committed: dc3210928 on main ee25a9b97, in /home/demo/Workspaces/koopa-rs-join-java-294 (branch join-java-294), one commit for T1058, T1077, T1097 and T0994. What is below about "not committed", "never run" and 569d9b11d is out of date.

- Tests on it: table_cases 1 (474 cases), call_cases 2, strings_cases 3, with_data 23, analyze_sources 14, graph_cases 8, file_cases of the guides 10, design_cases 4, files_and_calls 30, gnucobol 40 (Java), objects 113; check without warnings. On f8c6d4dc7, with T1116: directive_cases 2, manual_pages 3, every_form 5.
- Not run, as told: golden, whole three_ways, arithmetic_cases, compile, lint, check_for, whole crates.

Written, never compiled or run. In /home/demo/Workspaces/koopa-rs-join-java-294 (branch join-java-294 on 569d9b11d, staged, not committed); alone: /home/demo/.cobaltite/patches/batch294/t0994-java-error-texts-on-569d9b11d.patch.

- A field COBOL_SUBSCRIPTS of each class has the items with a subscript or a part of each statement; Cobol.told makes the words of run of the exception of the Java library: division by zero, a subscript outside its table, a part outside its item.
- Where a statement has several tables of one size with different subscripts, Java names all of them ("a subscript of A or B is 4").
- Tests: TABLE-500 to 504 compare the three ways; the texts of Java's own are gone from the cases of directives and strings and from messages.tsv.

### The common run of T1058, T1077, T1097 and T0994

One command, about 25 to 30 minutes, most of it three_ways (629 s) (cargo check first; it stops there on an error):

    bash /home/demo/.cobaltite/scratch-moved/join-java-294.sh <machine>

Logs in /home/demo/.cobaltite/scratch-moved/join-java-294/. It runs, each with --locked --no-fail-fast and KOOPA_JAVA=$HOME/koopa, in the tree join-java-294:

1. cargo check --locked --workspace --tests
2. cargo test -p cobaltite-cli --test table_cases --test directive_cases --test strings_cases --test file_cases --test call_cases --test arithmetic_cases --test with_data --test check_for --test lint --test analyze_sources --test graph --test graph_cases --test compile
3. cargo test -p cobaltite-java
4. cargo test -p cobaltite-semantics -p cobaltite-ir -p cobaltite-graph -p cobaltite-lint -p cobaltite-interp -p cobaltite-rules
5. COBALTITE_GOLDEN=full cargo test -p cobaltite-cli --test three_ways

Then three commits (T1058; T1077 with T1097; T0994), and on the committed branch:

    /home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh <machine> /home/demo/Workspaces/koopa-rs-join-java-294 'tools/dev/precheck.sh 569d9b11d'

To expect: cases with `java wrong` which are right now have to become `yes`; lines of messages.tsv which no program needs any more.

### The two doubts, corrected in join-java-294 (not in the single patch of T0994)

- places.rs: `occurrence`, `checked_occurrence`, `reaching_occurrence`, `as_int`. A subscript which can be more than an int goes through `Cobol.occurrence` with the words of run, a position or length through `Cobol.position` with words of its own. Numbers of occurrences for JSON, XML and ALL are no longer cast either (markup.rs, functions.rs).
- areas.rs `area_of`: a table with one subscript is checked by itself. [MF] In a table of tables, and with NOBOUND and NOBOUNDOPT, a subscript may still leave its row within what the item is in (as before, right by HRCDRHCDIR1H); `Cobol.reachingOccurrence` keeps the place from overflowing an int.
- calls.rs `held_place`: a part before a CALL is told as `X(s:l) is not within its N characters`. `checkPart` and `checkPartOrNone` cannot overflow.
- Rows and tests: TABLE-510 to 517, STF-310 and 311; guide table-bounds.md, "In translated Java", with its example in file_cases.rs (`subscripts_outside_as_the_guide_tells_hrcdrhcdir1i`).

## Notes for others

- 2026-12-29 java-engineer: 13 rows marked `java wrong` for the words alone came right; TABLE-442 did not, as Java refuses the mainframe DIALECT. TABLE-535: the graph rightly tells `alias` (the case expects `unknown`). The Java way of the guide test for `table-bounds.md` had never started a class: the helper of file_cases.rs refuses that now.

- Batch 294, tip 569d9b11d: check_for json_after_a_variable_table_hrlhlhpdf40f fails (check_for.rs:566). It expects MOVE G TO D to be refused where items follow an OCCURS DEPENDING ON with NOODOSLIDE; `slides` in ir/src/lower.rs takes such a group whole now. By reading, not run: micro_focus.rs:465 and 469 of cobaltite-interp/tests/markup expect the same refusal, and the comment on `place_by_items` still tells it.

## Review 1 (RETURN)

join-java-294 on 569d9b11d: **T0994 RETURN** (one compile error; the rest is right by reading). **T1058, T1077, T1097 PASS**: their review points are in.

By reading only: nothing was compiled and no test was run. Paths are below /home/demo/Workspaces/koopa-rs-join-java-294.

T0994: RETURN

**Holds up**
1. **Does not compile:** `crates/cobaltite-java/src/areas.rs:613`, in `clearing_up_to_count`.
   - `format!("the number of occurrences in {} is ", self.program.items[group].name)`: `items` is `Rc<Vec<DataItem>>`, and `DataItem::name` is `Option<String>`, which has no `Display` (E0277).
   - Fix: `.name.as_deref().unwrap_or("FILLER")`.
   - `cargo check` stops there, so errors which only a later step finds may still follow. I found no other in the diff.

**What you asked for, by reading**
- **`index_by`, `as_int`:**
  - A number which always fits an `int` gives the same code as before.
  - Others go through `Cobol.occurrence` with the whole expression, so TABLE-512 (10 to 20 digits, `j + 1`, `k - 2`) still runs.
  - Offsets above 1,000,000,000 stay in the expression.
- **`area_of`:**
  - TABLE-515 still runs: with two subscripts, `reachingOccurrence` lets 4 through, and `Area.part` checks what the item is in.
  - With one subscript, the strict check equals the end of the outermost table (`Reach::Table`, `Reach::Assumed`). `Reach::Record` still reaches further.
  - A number too large for the place cannot wrap to a valid one.
- **`held_place`:** the limits are the same as before (`1..=max`, and the part within its item). Only the words are new.
- **`told`:** it changes an index message only when the code of a program found the error, so arrays of the runtime keep their own text.
- **Speed:**
  - A subscript that fits an `int` costs nothing more. A longer one costs a static call with two comparisons, without an allocation.
  - `Cobol.position(long)` makes a `BigDecimal` on each call. That hits `X(I:1)` in a loop when `I` can be more than an `int`. Before, it was a cast or `Math.toIntExact`. Add `if (n == (int) n) return (int) n;` in front.

**Notes**
- **Still stops in Java, as before:** `CALL "S" USING C(1 I)` with `I` = 4, where S can change `I`. It goes through `held_place`, which is strict, while TABLE-515 without that change passes the item. `docs/using/table-bounds.md` says without exception that for Micro Focus "what is still in the outermost table is passed, as before". Name this exception there, or use `reaching_occurrence` with a case.
- **A wrong item can be named for a part:** `subscripted` finds the item by its size alone. If `Area.part` fails for a subscript, and another item of the same statement has a reference modification and that same size, the message names the other item. The run stops rightly; only the name is wrong.
- **Row numbers clash with other worktrees:** TABLE-500 to 505 are also in T1069, and CALLS-615 to 619 in T1061 (615 to 618) and in T1065 and T1103 (619). None of CALLS-615 to 619 is in batch294.

T1058: PASS
- `is_read_again` leaves out only subscripts and reference modification. Run, compiled and Java all ask it, and find place and length again.
- The case with the count above the maximum is there (CALLS-619, three ways), with its sentence in the English `move.md`. The subscripted sender has CALLS-618.

T1077: PASS
- `in_header` gives nothing for a class, and the operator is a unit.
- The refusal is tested with `run`, `compile` and `java`.
- An item in LINKAGE with AS too is one item (MFC-022). `design/mf-classes.md` says that LINKAGE wins where the two differ.

T1097: PASS
- Operators in a VALUETYPE-ID, in a nested class and alone in a file have a test (`operators_in_other_places_hrlhlhpdfx11`, MFC-023).
- `below` in `inherited.rs` now has the property and the iterator too.

After the fix T0994 needs no further review by reading, only the compile and the counts of the common run. As TABLE-500 to 517 and STF-310 and 311 have never run, their `yes` in the Java column is still only what is expected.

## Review 2 (PASS)

Reviewed by reading: no cargo, nothing changed. I ran only small trials with main's older binary, and `javac`/`java` 17 on T1069's runtime sources.

**T1069 (third round): PASS by reading.** Compile and the named tests are still to come.
- **Points of the last review:** all six are answered. The types behind the two `any` in `lib.rs` (`Vec<Argument>`, `Vec<Sent>`) fit. The Java runtime sources compile.
- **Edge of a piece:** run and Java compute the same end for a parameter, an address, a record passed on from SET ADDRESS OF, and an EXTERNAL view.
  - Trials with the old interpreter gave the values expected by TABLE-513 and TABLE-515, and by the address part of TABLE-514 (its UNBOUNDED part not tried).
  - The programs of 513 and 514, as translated by the old binary, give the same result on the new runtime.
- **Ordinary tables:** I found no program without UNBOUNDED that can now stop. `shareWith` keeps a parameter within its argument, the argument is within its piece, and an address of an EXTERNAL record now reaches all of it.

Notes, none holds it up:
1. `docs/{,zh/,ja/}dialects/compatibility/README.md`, row `OCCURS UNBOUNDED`: the list of what Java lacks omits the subscript `ALL` in a function of characters. The guide and `execution.md` have it.
2. With SSRANGE"3", Java refuses a part of such a group or of its occurrence whose length can be 0, before the run and with a true message. The guide does not list it.
3. Outside this task, on main: `01 Y REDEFINES X PIC X(12)` over `01 X PIC X(6) EXTERNAL` panics the interpreter (`crates/cobaltite-interp/src/lib.rs:1763`, "range end index 16 out of range"). It needs a task.

**T0789: RETURN, one point.**
1. **Valid code refused in other dialects:** `crates/cobaltite-grammars/kg/Cobol.kg`, `classCondition`, now has `%not (relop | moreArithmeticOp)`.
   - The first alternative of `moreArithmeticOp` takes `B-AND`, `B-OR`, `B-XOR` and `B-EXOR` in every dialect but MF below 12. That includes IBM, where they are ordinary names.
   - Scenario: `CLASS B-AND IS "A" THRU "C"` and `IF X B-AND DISPLAY …` with `--dialect IBM:6.4`. Main shows `yes`. By the new rule the class condition cannot match, so the program no longer parses.
   - Fix: except the same dialects there as `bitwiseConjunction` does, and add this program as an IBM case in `dialects.rs`.

What you asked about:
- **Numeric `B-AND`/`B-OR`:** they keep their result. `boolean_in` gives nothing unless an operand is surely boolean, and `ZERO` alone is not. A range object (`WHEN C B-AND 3 THRU 5`) is still tried first.
- **Names before level 12:** unchanged, as both helpers leave out MF below 12. The test has them only in ADD and COMPUTE; add `IF B-AND = 1` and `EVALUATE B-AND`.
- **Run only:** programs with a bit item are expected to be refused by `compile` and `java` before anything runs (STF-377, 383). Expressions of literals and functions run in all three ways, as the design says.

Notes:
- `docs/unspecified-behaviour.md` (three languages), count table: `UDT` still says 64 rows, 58 unknown. The inventory now has 66, so 60 unknown.
- UDT070 and UDT071 are registered, but their web search is not finished (no real browser; Google and Yahoo! JAPAN not asked). The evidence page says so. `evidence.md` wants the search done before a refusal, so finish it or give it a task.
- Doubt: `has_not` also looks into the arguments of functions. `BOOLEAN-OF-INTEGER(FUNCTION INTEGER-OF-BOOLEAN(B-NOT A) N)` is then refused because `N` is no literal, though the outer expression has no `B-NOT`.

**T0994, the four corrections: all answered.**
- **Compile error:** `areas.rs:613` uses `as_deref().unwrap_or("FILLER")`.
- **Speed:** `Cobol.position(long)` returns early for a number that fits an `int`.
- **Exception for `CALL` with such an element:** it is in `table-bounds.md` in en, zh and ja, with TABLE-538 and 539 as defects of Java.
- **Wrong name:** a reference modification has its own key, and where two items fit, the message names both ("X or Y").
- **Row numbers:** its rows are now TABLE-520 to 524 and 530 to 539, so they do not clash with TABLE-500 to 515 of T1069.

**Not checked:** anything that needs the new Rust code compiled, such as the generated Java of T1069 and all of T0789. I also did not open the manual pages again for T0789.

**Proposed line for `cases.md`:** "A guard (`%not`) added to a grammar rule: which words does the helper take in the dialects where they are ordinary names? One case with such a name for IBM."

## Review 3 (PASS)

Verdicts: **T1116 (a96bbfacc) RETURN**, 3 points. **T0994 (dc3210928) PASS**. **T0789 (5da091bc8) PASS**.
By reading: no new code was compiled or run. I ran only small trials with main's old binary. "By reading" marks have C lowered by 2, as `priority.md` says. Marks are C/M/R/G/U.

T1116: RETURN
The worktree has uncommitted work on top (TABLE-546 to 550). Everything below is about the commit.

1. **Java goes on and changes data where run ends (new with this commit).** `crates/cobaltite-java/src/calls.rs`, `give_returning`: `held_place(.., true)`.
   - Program: NOBOUND NOBOUNDOPT, `01 g. 03 e pic x occurs 3. 03 z pic x(3)`, `i` = 5, `CALL "S" RETURNING e(i)`, where S has `PROCEDURE DIVISION RETURNING l`.
   - Run looks at each subscript strictly: `held_subscripts`, `cobaltite-interp/src/lib.rs:2303`, calls `statements::occurrence`. The old binary ends with "a subscript of E is 5, and has to be from 1 to 3"; that function is not in this commit.
   - Java now passes `at` = 5 on and writes into `z` without a word. The two other RETURNING places in `calls.rs` pass `false`.
   - Fix: `false` here too, with a case in the three ways. By HRCDRHCDIR1I run and compiled should rather reach the item as well; that is a task of its own.
   - Marks: 8/1/6/0/6.
2. **The guide says something false: "`java` does the same with NOBOUND and NOBOUNDOPT"** (`docs/using/table-bounds.md:11` and the paragraph under "In translated Java"; zh and ja too).
   - `find_reaching` (`areas.rs:423`) leaves out every record which has OCCURS itself or is elementary. Its comment, "a record which is a table itself has nothing behind it", is wrong for a table inside it and for a parameter.
   - `01 r occurs 2. 05 c pic x occurs 3`, `c(1 5)`: by `numbered` in `lower.rs`, run gives `c(2 2)`; Java ends the run.
   - `LINKAGE 01 e pic x occurs 1`, `e(i)`: run reads the storage which is passed; Java ends the run.
   - A fixed subscript beside `ALL` in a function (`every_path`) is strict in Java too, while the IR keeps its reach.
   - Fix: do them, or name them in the guide as "not yet", with cases marked as defects of Java.
   - Marks: 2/2/6/1/6.
3. **A refusal without a test at its place:** `Area.checkPassed` (`Cobol.java`), the branch for a record with an address ("there are only n bytes from the address of its record on").
   - No case has NOBOUND NOBOUNDOPT with SET ADDRESS OF, neither within the storage nor beyond it.
   - Marks: 2/2/6/0/6.

What you asked:
- **Receiver behind the table:** right by reading. The record is one area, items behind the table are read from its bytes, and an unused longer description is included (TABLE-421, 540, 542).
- **OCCURS DEPENDING ON:** as run. The limit is the maximum and the end is that of the record. A program with ODOSLIDE whose items move is refused before the run. There is no NOBOUND case with it.
- **LINKAGE:** a group is right, also BY CONTENT and passed on: the end is that of the argument, as in run. The exception is point 2.
- **Other dialects:** unchanged. The reach exists only with composite subscripts, which is Micro Focus.
- **Literals outside the table:** still refused before the run.

Notes:
- No case for FD, EXTERNAL, GLOBAL from a nested program, or LOCAL-STORAGE.
- A parameter which is reached and also has its address used, given a literal or a copy, gets only its described size (`give`). Java then ends the run with a wrong byte count in the message. Marks: 2/1/2/0/6.

T0994: PASS
- **Numbers over 2147483647:** `occurrence`, `position` and `reachingOccurrence` look at the whole number before it becomes an `int`. With an offset (`i + n`) no wrapped value can be a valid subscript.
- **Reference modification:** `checkPart` and `checkPartOrNone` no longer overflow for start plus length.
- **Counts for ALL, JSON and XML:** they go through `long` or `BigDecimal` and end the run.
- **Tests:** TABLE-530 to 537, STF-310 and STF-311 are at these places.
- **The four corrections of the last round** are in the commit.

T0789: PASS
- **classCondition:** as on main. IBM:6.4 with a class named B-AND, B-OR, B-XOR or B-EXOR has its test. With the new grammar in the old binary, data items `B-NOT` and `B-AND` in EVALUATE and IF give the same answer as before for IBM, ISO 1985, Fujitsu, Hitachi, RM and GC.
- **Names before level 12:** `IF B-AND = 1`, `EVALUATE B-AND` and `WHEN B-NOT` are tested.
- **Counts:** UDT is 66 rows, 60 unknown, in all three languages and in the inventory.
- **`has_not`:** stops at functions, with a test.
- **Web search:** recorded, with what could not be read.
- **Packed bytes:** `Machine::characters` gives the 0 and 1 of a bit item for every function argument. No other caller can get a bit item, because `bits_place` is the only way to one. The character set is right too. Tested with items of 1, 4 and 8 positions.

Note, on main already and not from this task: Fujitsu, Hitachi, RM and GC do not parse `WHEN B-NOT` where B-NOT is a data item (old binary, "Incomplete parse"). Whether the word is reserved there I did not look up. Marks if it is not: 6/1/2/0/4.

Proposed line for `cases.md`: "A strict check becomes a reaching one: go through every caller of the helper and compare it with the same place in run (RETURNING, ALL, records which are tables themselves)."
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
