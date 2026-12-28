---
id: T0916
title: Micro Focus - VALUE of edited items, MOVE ALL, de-editing and MOVE of text to a number, index names
short: MF 编辑项与 MOVE 字面值
state: review
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0916-mf-edited-values
branch: t0916-mf-edited-values
depends: [T0915]
claims: [crates/cobaltite-ir/src/statements.rs, crates/cobaltite-ir/src/strings.rs, crates/cobaltite-ir/src/reports.rs, crates/cobaltite-ir/src/lower.rs, crates/cobaltite-runtime/src/edit.rs, crates/cobaltite-semantics/src/types.rs, crates/cobaltite-java/src/texts.rs, crates/cobaltite-rules/rules/MF.toml, crates/cobaltite-rules/unspecified/arithmetic.toml, crates/cobaltite-rules/src/lib.rs, crates/cobaltite-rules/src/file.rs, crates/cobaltite-rules/src/options/dump.rs, crates/cobaltite-rules/tests/options_dump/hashes.tsv, crates/cobaltite-runtime/src/moves.rs, crates/cobaltite-runtime/src/number.rs, crates/cobaltite-runtime/src/lib.rs, crates/cobaltite-interp/src/lib.rs, crates/cobaltite-interp/tests/micro_focus.rs, crates/cobaltite-native/src/lib.rs, crates/cobaltite-ir/src/lib.rs, crates/cobaltite-java/src/calls.rs, crates/cobaltite-java/src/Cobol.java, crates/cobaltite-java/src/Unspecified.java, crates/cobaltite-semantics/src/ids.rs, crates/cobaltite-semantics/tests/types.rs, apps/cobaltite-cli/src/run.rs, apps/cobaltite-cli/src/java.rs, apps/cobaltite-cli/tests/arithmetic_cases.rs, apps/cobaltite-cli/tests/arithmetic_cases.txt, apps/cobaltite-cli/tests/inline/digits.cbl, docs/using/numbers.md, docs/using/json.md, docs/execution/semantic-rules.md, docs/dialects/compatibility/README.md, docs/evidence/micro-focus.md, docs/unspecified-behaviour.md, docs/unspecified-inventory.tsv, design/move-arithmetic.md, design/cases/move-arithmetic.tsv, crates/cobaltite-llvm/src/emit.rs, apps/cobaltite-cli/tests/compile.rs]
size: M
estimate_h: 4
actual_min: 133
commits: [775de3eff]
progress: 95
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

## Log
- 2026-12-29 04:21 runtime-engineer: stopped for the return of T0915. The code of all five defects is written, NOT COMMITTED, NOT BUILT, in the worktree, which is on dd41e18b9 (copy: /home/demo/.cobaltite/t0916/wip.patch). Next: build; set the rows of "Cases" right; add NUM-297 to 307 from /home/demo/.cobaltite/t0916/new-cases.txt (their results are from the pages, none was run); write the table with COBALTITE_WRITE_CASES=1; the test of the message; docs. Text to number reads only the last 31 characters (moves.rs `Source::number`, texts.rs, Cobol.java `min(31)`): NUM-307 needs 38. For "-5" and " 12" the local English manuals have only the sentence of HRLHLHPDFA02 and language-reference-57 of COBOL for UNIX 5.0 ("if the content of the sending item is not an integer, the results of the move are undefined"); the search in Japanese and on the web is still to do before the refusal.

- 2026-12-29 04:48 runtime-engineer: the draft compiles; NOT COMMITTED (copy: /home/demo/.cobaltite/t0916/wip.patch). 23 of 27 changed rows right. NUM-034, 278, 279 stopped, as `check.moves.not-integer` is a sure finding, which the lowering refused: excepted now in lower.rs (not built); NUM-298 rewritten (INITIALIZE ... ALL TO VALUE is not supported). Next: merge 48416f5a8 of T0915; run the rows; a test of the reported message (run, compiled, Java, check, JSON); 31 to 38 characters for text to number; docs, into docs/using/numbers.md too; suites.
- Search for "-5", " 12" and ALL to COMP-3: no page of reference/micro-focus (69146 files, en and ja) tells it. Web: Yahoo! JAPAN answered, Google (captcha), DuckDuckGo (403) and Bing (nothing useful) did not. Not read yet: https://docs.rocketsoftware.com/r/entdeveclipseux_ug_90/en-us/eas1743705004059 (Undefined Results of MOVE and Arithmetic Operations). Then into docs/evidence/micro-focus.md.

- 2026-12-29 05:50 runtime-engineer: on batch292 (8017eaf7e), still not committed (patch: /home/demo/.cobaltite/t0916/wip.patch; stash ids: stash-id beside it). Points UAR014 and UAR015 registered; rules types.texts-as-integers and types.moved-edited-values; guide, docs, design, evidence written; suites of the crates run once, failures set right, last run under way on i-08c0835d41f384824.

- 2026-12-29 06:51 runtime-engineer: committed 775de3eff on batch292 (8017eaf7e). On i-08c0835d41f384824, same tree: suites of rules, runtime, ir, interp, java, llvm, native, semantics 3493 passed, 0 failed, 7 ignored (142 result lines); cli arithmetic_cases 3, compile, check_for, json, unspecified 102, 0 failed. precheck 8017eaf7e: commit, text, check, clippy, rules ok; its step tests was cut off (my time limit) and the machine went down before the second run. The tests it would run are all among those above.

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
