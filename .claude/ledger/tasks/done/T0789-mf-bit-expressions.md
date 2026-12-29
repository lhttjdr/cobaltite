---
id: T0789
title: Micro Focus - USAGE BIT at level 14, part 3: boolean expressions, COMPUTE, EVALUATE, INSPECT, functions
short: USAGE BIT 其余部分
batch: 295
state: merged
priority: high
owner: java-engineer
size: M
estimate_h: 2.0
progress: 100
depends: [T0788]
claims: []
commits: [5da091bc8]
---

## Brief

Part 3 of the split in the Result of T0774.

Worktree /home/demo/Workspaces/koopa-rs-t0789-mf-bit-expressions, branch t0789-mf-bit-expressions on 569d9b11d. First, as a commit of its own: the two boolean functions from level 14 (STF-370 to 376 of 65213ccc4).

## Cases

- `design/cases/mf-boolean-items.tsv`: STF-370 to 376, 379, 382, 386; BIT-001 to BIT-016.
- `design/cases/strings-functions.tsv` with `apps/cobaltite-cli/tests/strings_cases.txt` (three ways): STF-377, 378, 380, 381, 383, 384, 385, 387 to 396. STF-377 and 383 have a bit item: compiled and Java refuse.

## Time

- 2026-12-29 11:41 → 12:09 java-engineer (11:43 to 11:46 for T0994)
- 2026-12-29 12:10 → 13:09 java-engineer, one span for T0789, T0994 and T1116 (T1116 has its own line for it)

## Log

- 2026-12-29 pm: takes over T0587 (brief: tasks/done/T0587-mf-functions-13-15-chm.md); its points are part of this task.

- 2026-12-27 03:11 pm: created from the report of T0781 and T0774.
- 2026-12-29 12:09 java-engineer: code, tests, docs written; not compiled (no machine today). Blocked on a pool machine.
- 2026-12-29 12:33 java-engineer: first run, 13 failures. Real: the interpreter gave a function the packed bytes of a bit item instead of its 0 and 1 (`Machine::characters`). The rest: lists and tests; STF-036, 232, 250 stale on 569d9b11d, right on main.
- 2026-12-29 13:03 java-engineer: moved onto main ee25a9b97 without conflicts; named tests green; disk of the machine full in between.
- 2026-12-29 13:09 java-engineer: committed 5da091bc8 (one commit, not two); precheck green.

## Result

5da091bc8 on main ee25a9b97, one commit (the levels of the two functions are in it).

- Review 1 answered: `classCondition` is as on main; IBM:6.4 with CLASS B-AND, B-OR, B-XOR, B-EXOR and MF before level 12 with `IF B-AND = 1`, `EVALUATE B-AND`, `WHEN B-NOT` are in `dialects.rs`; counts of UDT 66/60; `has_not` does not look into the arguments of functions, with a test; the ISO drafts are the basis of `zeros` in UDT070.
- Tests: micro_focus_bits 28, programs 94, micro_focus 221 (5 ignored), micro_focus_dbcs 62, dialects 198, unspecified (Java) 2, strings_cases 3, design_cases 4, dialect_questions 2, manual_pages 3; check without warnings. precheck of 141b4e17a: all ok but two line numbers in the inventory; corrected in 5da091bc8, whose text step is ok (no code changed).
- Not run, as told: golden (the grammar changed: the batch needs COBALTITE_GOLDEN=full), three_ways, semantics.
- INSPECT of a bit item is refused with its page (needs USAGE DISPLAY, HRLHLHPDF90C). Bit items in Java are T0790, compiled T0804.

## Notes for others
- 2026-12-27 pm: add the test missing from T0788: BINLIT"BOOLEAN" inside a program without PICTURE 1 (literal before it a number, after it boolean).
- 2026-12-29 java-engineer: the BINLIT test is written (BIT-016). STF-370 to 387 also stand in design/cases/rules-to-code.tsv of 65213ccc4: drop them there at the merge. The web search for UDT070 and UDT071 is not complete: Bing without a browser gave nothing, DuckDuckGo a captcha, Google and Yahoo! JAPAN not asked.

### Web search for UDT070 and UDT071 (manual-researcher, 2026-12-29)

Searched with WebSearch, no browser, in English, Japanese and Chinese. No Micro Focus page settles either; both points stay, with the value `zeros` for each.

**UDT070** (operands of different lengths): `zeros`, on the right, has a better basis than MOVE. The standard has the rule, and the Micro Focus text on the length of the result is that of the standard.
- ISO/IEC FCD 1989:2001, boolean expressions, page 127 (PDF 149): "If the operands are of unequal length, the operation shall proceed as though the shorter operand were extended on the low-order end by a sufficient number of boolean zeros". The FCD of 2010 (N4561), page 141 (PDF 164): "extended on the right by a sufficient number of boolean zeros to make the operands of equal length". Both: the result has the positions "of the larger item referenced in that operation".
- COMPUTE of the FCD of 2001, page 438 (PDF 460), general rule 3: "the number of boolean positions in the largest boolean item referenced in the expression". HRLHLHPDF809 has the same words, but not the rule on unequal lengths. So this says what is usual, not what Micro Focus does.

**UDT071** (argument-1 of 0): the standard does not settle it either.
- FCD of 2001, 15.11.2, page 585 (PDF 607), and of 2010, 15.12.2, page 631 (PDF 654): "Argument-1 shall be a positive integer. Argument-2 shall be a positive nonzero integer", the words of HRLHLHPDF910.
- For 0 as allowed: "nonzero" stands at argument-2 only. Against it: the same draft has "zero or a positive integer" for RANDOM (15.62.2, PDF 660), where 0 is meant. No definition of "positive" was found in the two drafts.

Not read: HHPTCHPTIP05 of Visual COBOL 3.0 and of a REUZE help (www.microfocus.com/documentation/visual-cobol/VC30/DevHub/HHPTCHPTIP05.html), which is not in `reference/`; www.microfocus.com answers 403. By the summaries of the searches it has an example with a result: BOOLEAN-OF-INTEGER (integer-item, 6) moved to a longer bit item, "padding on the right with 0's". That is MOVE, not an operator, and not 0. So the line "Examples: none with a result" in the evidence holds for the books here only.

The other results: Bitwise Operators (HRLHLPDF603S002), the CBL_ logic routines, both functions, manuals of Fujitsu, Hitachi and IBM by title only. No forum post.

## Review 1 (RETURN)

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

## Review 2 (PASS)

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
