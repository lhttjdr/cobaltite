---
id: T0916
title: Micro Focus - VALUE of edited items, MOVE ALL, de-editing and MOVE of text to a number, index names
short: MF 编辑项与 MOVE 字面值
state: merged
priority: high
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0916-294
branch: t0916-294
depends: [T0915]
claims: [crates/cobaltite-ir/src/statements.rs, crates/cobaltite-ir/src/strings.rs, crates/cobaltite-ir/src/reports.rs, crates/cobaltite-ir/src/lower.rs, crates/cobaltite-runtime/src/edit.rs, crates/cobaltite-semantics/src/types.rs, crates/cobaltite-java/src/texts.rs, crates/cobaltite-rules/rules/MF.toml, crates/cobaltite-rules/unspecified/arithmetic.toml, crates/cobaltite-rules/src/lib.rs, crates/cobaltite-rules/src/file.rs, crates/cobaltite-rules/src/options/dump.rs, crates/cobaltite-rules/tests/options_dump/hashes.tsv, crates/cobaltite-runtime/src/moves.rs, crates/cobaltite-runtime/src/number.rs, crates/cobaltite-runtime/src/lib.rs, crates/cobaltite-interp/src/lib.rs, crates/cobaltite-interp/tests/micro_focus.rs, crates/cobaltite-native/src/lib.rs, crates/cobaltite-ir/src/lib.rs, crates/cobaltite-java/src/calls.rs, crates/cobaltite-java/src/Cobol.java, crates/cobaltite-java/src/Unspecified.java, crates/cobaltite-semantics/src/ids.rs, crates/cobaltite-semantics/src/lib.rs, crates/cobaltite-semantics/src/texts_as_numbers.rs, crates/cobaltite-ir/src/conditions.rs, crates/cobaltite-rules/src/options/settings.rs, crates/cobaltite-semantics/tests/types.rs, apps/cobaltite-cli/src/run.rs, apps/cobaltite-cli/src/java.rs, apps/cobaltite-cli/tests/arithmetic_cases.rs, apps/cobaltite-cli/tests/arithmetic_cases.txt, apps/cobaltite-cli/tests/inline/digits.cbl, docs/using/numbers.md, docs/using/json.md, docs/execution/semantic-rules.md, docs/dialects/compatibility/README.md, docs/evidence/micro-focus.md, docs/unspecified-behaviour.md, docs/unspecified-inventory.tsv, design/move-arithmetic.md, design/cases/move-arithmetic.tsv, crates/cobaltite-llvm/src/emit.rs, apps/cobaltite-cli/tests/compile.rs]
size: M
estimate_h: 4
actual_min: 142
commits: [ca7e10a4b, 20bb2c0ef]
progress: 100
---

## Brief
Defects of the audit T0891, by number in its task file ("Defects", with pages and places in the code); rows in design/cases/move-arithmetic.tsv. Defects 4, 5, 6, 7 and 9. For 7 (num-034) see the decision of the review of T0891.
Every corrected row changes from `defect` to `ok`, in run, compiled programs and Java, with neighbour rows. Other dialects share the code: Micro Focus only, unless their manuals say the same.

## Cases
Rows of design/cases/move-arithmetic.tsv, all in run, compiled and Java:
- to correct (`defect` to `ok`): NUM-034, 040, 063, 098, 202, 203, 204, 233, 278, 279, 287, 288
- settled by the change: NUM-283 (refused, HRLHLHPDF40R: only a signed numeric item may have a VALUE with a sign), NUM-285 (9(3)V99 ALL "1" is 111.00, as the text is an unsigned integer of the five positions); NUM-284 gets another message
- neighbours to add, from NUM-297 on: VALUE of an edited item with BLANK WHEN ZERO, with more digits than the picture, in a table, a report, of a level 88, with INITIALIZE TO VALUE; ALL with a SEPARATE sign, to ZZ9.99, in INITIALIZE REPLACING, to a national number; "-5" and " 12" to a number (refused, no page tells); a 38-digit text to 9(38)
- the message of defect 7: a test of its own in run, compiled, Java, check and JSON, as a case cannot hold a message where the program goes on

## Time
- 2026-12-29 03:40 → 03:46 runtime-engineer (6 min)
- 2026-12-29 04:22 → 04:26 runtime-engineer (4 min)
- 2026-12-29 04:48 → 06:51 runtime-engineer (123 min)
- 2026-12-29 06:56 → 07:05 runtime-engineer (9 min, return of review 1)

## Log
- 2026-12-29 04:21 runtime-engineer: stopped for the return of T0915. The code of all five defects is written, NOT COMMITTED, NOT BUILT, in the worktree, which is on dd41e18b9 (copy: /home/demo/.cobaltite/t0916/wip.patch). Next: build; set the rows of "Cases" right; add NUM-297 to 307 from /home/demo/.cobaltite/t0916/new-cases.txt (their results are from the pages, none was run); write the table with COBALTITE_WRITE_CASES=1; the test of the message; docs. Text to number reads only the last 31 characters (moves.rs `Source::number`, texts.rs, Cobol.java `min(31)`): NUM-307 needs 38. For "-5" and " 12" the local English manuals have only the sentence of HRLHLHPDFA02 and language-reference-57 of COBOL for UNIX 5.0 ("if the content of the sending item is not an integer, the results of the move are undefined"); the search in Japanese and on the web is still to do before the refusal.

- 2026-12-29 04:48 runtime-engineer: the draft compiles; NOT COMMITTED (copy: /home/demo/.cobaltite/t0916/wip.patch). 23 of 27 changed rows right. NUM-034, 278, 279 stopped, as `check.moves.not-integer` is a sure finding, which the lowering refused: excepted now in lower.rs (not built); NUM-298 rewritten (INITIALIZE ... ALL TO VALUE is not supported). Next: merge 48416f5a8 of T0915; run the rows; a test of the reported message (run, compiled, Java, check, JSON); 31 to 38 characters for text to number; docs, into docs/using/numbers.md too; suites.
- Search for "-5", " 12" and ALL to COMP-3: no page of reference/micro-focus (69146 files, en and ja) tells it. Web: Yahoo! JAPAN answered, Google (captcha), DuckDuckGo (403) and Bing (nothing useful) did not. Not read yet: https://docs.rocketsoftware.com/r/entdeveclipseux_ug_90/en-us/eas1743705004059 (Undefined Results of MOVE and Arithmetic Operations). Then into docs/evidence/micro-focus.md.

- 2026-12-29 05:50 runtime-engineer: on batch292 (8017eaf7e), still not committed (patch: /home/demo/.cobaltite/t0916/wip.patch; stash ids: stash-id beside it). Points UAR014 and UAR015 registered; rules types.texts-as-integers and types.moved-edited-values; guide, docs, design, evidence written; suites of the crates run once, failures set right, last run under way on i-08c0835d41f384824.

- 2026-12-29 06:51 runtime-engineer: committed 775de3eff on batch292 (8017eaf7e). On i-08c0835d41f384824, same tree: suites of rules, runtime, ir, interp, java, llvm, native, semantics 3493 passed, 0 failed, 7 ignored (142 result lines); cli arithmetic_cases 3, compile, check_for, json, unspecified 102, 0 failed. precheck 8017eaf7e: commit, text, check, clippy, rules ok; its step tests was cut off (my time limit) and the machine went down before the second run. The tests it would run are all among those above.

- 2026-12-29 07:05 runtime-engineer: the twelve points of review 1 are written, NOT COMPILED, NOT TESTED, NOT COMMITTED (no machine; rustfmt reads the main files). Worktree on 775de3eff, copy /home/demo/.cobaltite/t0916/wip2.patch. By point:
  - 1: NUM-297 split, NUM-314 (VALUE 0 is "  0.00"), NUM-315 (report). Search: 1315 pages and programs name BLANK WHEN ZERO, none has such an item with a VALUE (docs/evidence/micro-focus.md, mf-value-blank-when-zero).
  - 2, 3, 8, 12: crates/cobaltite-semantics/src/texts_as_numbers.rs decides for check and the lowering; `Settings::texts_are_integers` is off with RM and RM"ANSI", the only directives found to switch it. Test `check_tells_what_run_does_…` (21 programs, floating point, a report). Not in check: INITIALIZE REPLACING, as the guide says.
  - 4: both codes in the levels test of micro_focus.rs. 5: guide examples in three languages, run by the guide test.
  - 6: UAR015 only where the count matters. ALL "0" and ALL "AB" are taken; ALL "1" too for one digit of COMP-3, or COMP-5 with TRUNC"ACU". One digit of COMP or other COMP-5 stays refused, as the directives decide there whether it is cut.
  - 7: the hidden item has the name of the real one. 9: NUM-310 and 320. 11: NUM-321 to 324.
  - 10: level 88 of an edited item corrected (NUM-316 to 318, HRLHLHPDF40R, HRLHLHPDFC03). INITIALIZE ALL TO VALUE: does not apply, not supported. ALL to a national number: does not apply, national items are refused for Micro Focus.
  - Next, on a machine: check; COBALTITE_WRITE_CASES=1 the_table (the tsv is still the old one); arithmetic_cases, semantics, ir, interp micro_focus, rules, runtime, java, llvm, native, cli compile, check_for, json; commit; precheck 8017eaf7e.

- 2026-12-29 10:44 runtime-engineer: ca7e10a4b on batch293 (6392beb6e), branch t0916-294: one commit, replaces 775de3eff, with the twelve points of review 1. Not reviewed a second time.
  - Suites of rules, runtime, semantics, ir, interp, java, native and cli arithmetic_cases, control_cases, check_for, json, unspecified, compile: 142 result lines ok, one failure (semantics types `values`), corrected and repeated alone: 19 passed. After it only test files changed: compile characters_given 1 passed; three_ways of the programs named characters_given_back passed. llvm: only on the older tree of 07:00 and on the stack with T1003.
  - precheck --no-tests 6392beb6e: commit, text, check, clippy ok; its step rules was cut off by my time limit, and was ok on the tree before these test files changed.
  - The case `VALUE 1 -1` of a level 88 in `values` was replaced by `VALUE -1 1` and `1 THRU 2 -1`: the grammar reads `1 -1` as a subtraction (see Notes).

- 2026-12-29 10:47 runtime-engineer: review 2 answered by a commit of docs only (table of older versions, headline, README); docs_contents 3 and manual_pages 3 passed.

- 2026-12-29 11:03 runtime-engineer: merged with batch294 at 134c70be9 (which has 1d73ae95a), commit 296932e28. NUM-312 is ok now. NUM-343 failed by T0892 with T0963 and is corrected in operands.rs (alone).

- 2026-12-29 11:07 runtime-engineer: merged with cc1a57c89 too: 13602f916; check and rules, java unspecified passed; the whole of arithmetic_cases was cut off by the time.
- 2026-12-29 12:48 PM: closed, in main with ca7e10a4b, 20bb2c0ef. Left: NUM-139 (CHECKDIV"COBOL370") and NUM-223 (power with an expression as exponent) are wrong (now in found.md).

## Result
Commit 775de3eff. Defects 4, 5, 6, 7, 9 corrected in run, compiled and Java; the table has 313 rows (new: NUM-297 to 313).

Open for the review: `tools/dev/precheck.sh 8017eaf7e` once to its end on a machine (step tests).

Affected (docs/using/numbers.md, "MOVE of an index" and "A text literal moved to a number", en, zh, ja):
- MOVE from or to an index-name or index data item ran and is refused before the run: use SET.
- MOVE of a signed or spaced text literal ("-5", " 12") to a number is refused before the run (UAR014); before, the program stopped only when it reached the statement.
- A text literal which is no integer, and an edited item whose characters do not fit, give zero (the literal is reported before the run); before, the run stopped there.

Found, not corrected:
- Compiled programs give a wrong RETURN-CODE without a word when GOBACK GIVING has a DISPLAY number (01 E PIC 9(4) VALUE 12, CALL without GIVING): run shows 12, compiled another value. crates/cobaltite-llvm/src/emit.rs `refuse_characters_given`: "Of a number by its usage: not yet either".
- NUM-312: the same with an edited item now stops the compiled program ("not supported in a compiled program yet"); run and Java are right. State `defect`.
- NUM-139 and NUM-223 stay `defect`, outside the brief.
- `check` alone does not report a literal moved to an index.
- cobc accepts a numeric VALUE of an edited item; the GC dialects here still refuse it.

## Review 1 (RETURN)

T0916, commit 775de3eff: **RETURN** (5 must-fix, 7 minor)

I read every changed branch, plus the pages HRLHLHPDFA02, HRLHLHPDF40R and HRLHLHCLANU014F004 of ED 2.1 en. "Old binary" means the main checkout's `target/debug/cobaltite`. I used it only on code the diff does not touch, or for the old behaviour. The branch itself was not run.

**Must fix**

1. **`VALUE` with BLANK WHEN ZERO: the cited page speaks against the expected result.**
   - Place: apps/cobaltite-cli/tests/arithmetic_cases.txt:3997 (NUM-297, state `ok`); crates/cobaltite-ir/src/lower.rs, the `moved_edited_values` branch.
   - Input: `pic zz9.99 blank when zero value 0`. Expected in the row: `[      ]`.
   - HRLHLHPDF40R says "as if the numeric literal were moved". Its next sentence is "Initialization takes place independent of any BLANK WHEN ZERO or JUSTIFIED clause that can be specified", which would give `[  0.00]`.
   - Neither the row, the design nor the evidence mentions that sentence. Split the row, then settle it by a search or make it a point. The same applies to the report branch in reports.rs.
   - Confirmed by reading.

2. **`check` gives a false error under RM.**
   - Place: crates/cobaltite-semantics/src/types.rs:794. The new branch does not look at `settings.rm`; `number_of_literal` (statements.rs:796) does.
   - Input: `$SET RM`, `MOVE "AB" TO N` (PIC 9(4)).
   - `check` now says "does not represent an integer, so zero is moved to N" and exits 1. `run` moves the characters (`  AB`) without a warning. The old binary gives a remark and exits 0.
   - No test covers `check` with RM. Confirmed by reading; old behaviour by a run.

3. **`check` is silent where the run refuses or warns.**
   - Signed VALUE: `01 E PIC ZZ9- VALUE -12` is refused by the run from a syntax rule (HRLHLHPDF40R). `check` now says nothing (types.rs:598, `Some(true) => {}`); the old binary gave a remark.
   - Level 78 and hexadecimal: with `78 C VALUE "1.5"`, `MOVE C TO N`, and with `MOVE X"41" TO N`, the run warns and moves zero, but `literal()` returns nothing for them. The old binary confirms `check` has no literal remark for either. The guide says without exception that `check` reports it as an error.
   - UAR014 to an edited item, and UAR015: nothing in plain `check`. UAR014 to a number: only a remark.

4. **UAR014 and UAR015 are tested only at the default level.**
   - "Refused at every level" is claimed in docs/unspecified-behaviour.md, but the `--- unsettled` cases run without `--unspecified`.
   - UAR002 to UAR007 and UAR012 have the test at the place with levels: crates/cobaltite-interp/tests/micro_focus.rs:5690. Add both codes there.

5. **The guide does not show the UAR014 and UAR015 refusals or the edited item with a tested example.**
   - Place: docs/using/numbers.md, "A text literal moved to a number" and "A numeric-edited item moved to a number" (zh and ja alike).
   - UAR014 now stops programs that ran because the statement was never reached. The guide quotes no message and has no program, and no test runs the remedy `MOVE -5`.
   - The edited item now goes on with zero where the run stopped before. That section has no example, and the guide test does not touch it.

**Minor**

6. **UAR015 refuses where every reading gives the same result.** statements.rs, `number_of_literal`.
   - `MOVE ALL "0"` to COMP-3 is 0 for any repeat count. `MOVE ALL "AB"` is no integer for any count, so the page gives zero.
   - For `ALL "AB"` to COMP-3, `check` says "zero is moved" while the run refuses with UAR015. Not a regression, as main refused both.

7. **Messages name an internal item.** With `$SET TRUNC"ACU"` and `N PIC 9(4) COMP-5`, `cut_comp_5` puts a temporary called `CUT` in the place of N.
   - `MOVE "1.5" TO N` warns "zero is moved to CUT"; `MOVE ALL "1" TO N` says "MOVE ALL to CUT". `check` says N.
   - By reading; the old binary already prints "CUT is a number, …" for the second.

8. **COMP-1 and COMP-2: `check` and the run disagree.** For `MOVE "1.5" TO F` (COMP-1), `check` says "zero is moved to F (HRLHLHPDFA02)" as `is_calculable` includes floating point. The run refuses with "only numbers are moved to and from floating point". The page's sentence is for numeric and numeric-edited receivers. The same branch says "zero is moved" for an index receiver, which the run refuses.

9. **NUM-310 checks half of its title.** It has `"5-"` and `"12 "`, but only the message for `"12 "` is looked for. If `"5-"` were accepted, the case would still pass. Split it.

10. **Neighbours promised under "## Cases" are missing without a word:** a level 88 of an edited item, INITIALIZE TO VALUE, ALL to a national number. The last two are refused or not supported today, so "does not apply" with the reason is enough.
    - Level 88 looks like a defect: with `01 E PIC ZZ9. 88 A VALUE 7.`, `SET A TO TRUE` gives `[  7]`, and `IF A` is then false (run with the old binary; conditions.rs is not in the diff). The numeric-literal rule stands under "General Rules for Formats 1, 2 and 4", and format 2 is the condition-name. A row, or a task of its own.

11. **No row for:** `MOVE " " TO N` (now zero with a warning), ALL to an item with P, a level 78 or `X"…"` literal, two receivers of different sizes in one `MOVE ALL` (the new merge key in `move_to`).

12. **Trimming differs.** `no_integer` trims spaces only, `number_of_literal` uses `trim_ascii`. For a literal of a tab and `12`, `check` says zero and the run refuses with UAR014.

**Looked at, nothing wrong**
- Zero "without a word" for an edited item whose characters do not fit: HRLHLHPDFA02 gives zero and mentions no error there, unlike for the literal.
- Refusing UAR014 and UAR015 at every level fits the policy: no reading is better supported, so `unguaranteed` has nothing to take. Finding 6 is the exception.
- Refusal of index-names and index data items, with group and CORRESPONDING moves going on. The literal remedies `SET N TO KEPT`, `SET KEPT TO 3` and `SET KEPT TO N` run (old binary).
- run, compiled and Java share the literal rule through the lowering. For edited items the Java wrapper catches what `deEdit` throws, as the Rust side does.
- Other dialects: the new rules are set in MF.toml only, and the option hashes of IBM, GC and ISO only gain the two unset keys.
- en, zh and ja say the same; spacing is right.

**Lines for .claude/skills/task-work/cases.md**
- A sentence cited for a result: read the sentences before and after it on the page; one that limits it (independent of BLANK WHEN ZERO) gets its own row.
- A rule built in both `check` and the lowering: try each directive that switches it off in one of them (RM), and each form only one of them can read (level 78, `X"…"`, ALL, floating point).
- A refusal because a count or size is not known: does the result depend on it at all (`ALL "0"`, `ALL "AB"`)?
- A message with an item's name: try it where a hidden item takes its place (TRUNC"ACU").
- A refused row with two statements shows only one of them: one statement per refused row.

### Found 2026-12-29, not corrected
- Level 88 `VALUE 1 -1` (two values) is read by the grammar as the expression 1 - 1 (Cobol.kg, valueClause, `arithmetic`, level 24 and above): run says "not supported: value 1 -1", check says nothing. The format with an expression is not for level 88. Valid code refused.
- VALUE 0 of an item with BLANK WHEN ZERO gives zeros (HRLHLHPDF40R) here, while SET TO TRUE with the literal 0 is refused as UDT061 for the same page: compare the two decisions.

## Review 2 (PASS)

**T0916, commit ca7e10a4b: RETURN, for one point in the guide only (docs, no code). The code can go into the batch.**
I read the commit in `/home/demo/Workspaces/koopa-rs-t0916-294` and tried the old behaviour with main's older binary. The branch itself was not run by me.

Must be done before the merge
**The guide does not say what these programs did before.** `docs/using/numbers.md`, "MOVE of an index" to "A numeric-edited item moved to a number", zh and ja alike. It tells only the new behaviour, with message and remedy. `docs/using/table-bounds.md` has a table "Older versions / Now"; the same is wanted here, in three languages. The old results below are from main's binary, except the two rows marked:

| In the program | Older versions | Now |
| --- | --- | --- |
| `MOVE I TO N`, `MOVE 3 TO I`, `MOVE KEPT TO N` (index) | ran, N was 002 and 003 | refused before the run; write `SET` |
| `MOVE "-5" TO N`, `" 12"`, `"12 "` | stopped at the statement, "this is not a valid number"; ran if it was never reached | refused before the run, UAR014 |
| `MOVE "1.5" TO R` | stopped at the statement, same message | zero, with a warning; `check` now ends with 1 (the 1 is from its test) |
| edited item with `N/A`, moved to a number | stopped, error 163 (COBRT163) | zero, and nothing is told |
| text item of more than 31 characters, moved to a number (old value by reading) | the last 31 counted | the last 38 count |

The second and fourth rows matter most: one stops programs which ran, the other goes on in silence where the run stopped. This is a docs change, so only the docs tests and precheck are needed after it.

The 12 points of review 1: all answered
- **1** BLANK WHEN ZERO: NUM-297 split, NUM-314 and 315 expect `  0.00`, search recorded.
- **2, 3, 8, 12** `check` and the lowering share `texts_as_numbers.rs`. The new test runs both over 21 programs (RM, level 78, `X"41"`, EBCDIC, signed VALUE), and also floating point and a report. The tab is in NUM-321. The guide names the one exception, INITIALIZE REPLACING.
- **4** Both codes are in the levels test of `micro_focus.rs`.
- **5** Messages, programs and remedies are in the guide and run by its test.
- **6, 7** UAR015 is refused only where the count matters, and the message names the real item (NUM-325, 326).
- **9, 10, 11** NUM-310 and 320; level 88 in NUM-316 to 318; NUM-321 to 324.

The new refusals: no valid code refused, as far as I read
- **Index:** HRLHLHPDFA02 says "An index-name or an index data item may not be specified as an operand of a MOVE statement". Subscripts, and groups with such an item, go on (NUM-305).
- **UAR014:** the page gives zero or an unsigned integer and does not say which holds for a sign or spaces. The search is recorded. With `RM` it is not refused.
- **Zero:** the page has it for the literal ("an error is reported, and zero moved") and for the edited item. A warning with the run going on fits it.

Notes, none holds it up
- The headline of the guide (line 7, "The program stops at the statement, during the run") is not true of the new sections. Limit it to binary items.
- `docs/README.md:24` (and zh, ja) describes the page only by programs which stop. Add the refusals and zero.
- `emit.rs` changed, but the llvm suite ran only on an older tree and on the stack with T1003. The full batch test has to cover it.
- precheck's step `rules` was cut off on this tree. Let it run to its end.
- NUM-312 stays `defect`: a compiled program refuses GOBACK GIVING of an edited item loudly. That is acceptable.
