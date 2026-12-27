---
id: T0725
title: Java - JSON and XML statements
state: merged
priority: medium
owner: java-engineer
size: L
estimate_h: 3
actual_min: 89
progress: 100
started: 2026-12-26 19:12
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0725-java-json-xml
branch: t0725-java-json-xml
commits: [1a8daf5fb, 517285009]
claims: crates/cobaltite-java/src (new markup.rs, CobolMarkup.java; lib.rs, statements.rs, data.rs, places.rs, calls.rs, nest.rs, areas.rs, Cobol.java, CobolSql.java, CobolDescription.java), tests of markup in cobaltite-interp and cobaltite-java, tests/sql.rs, tests/gnucobol.rs, tests/common/mod.rs, apps/cobaltite-cli/tests/nist.rs, cobaltite-ir calls.rs and lib.rs (misplaced made pub)
updated: 2026-12-27 01:17
depends: []
---

## Brief

Row ✘ in `docs/dialects/compatibility/README.md` (Java). `run` executes them; Java refuses at translation. Pure Java, cross-checked with run. Research which dialects and forms run has; split if more than 3 h.

## Time

- 2026-12-26 19:12 → 2026-12-26 19:41 java-engineer (29 min)
- 2026-12-26 19:42 → 2026-12-26 20:23 java-engineer (41 min)
- 2026-12-27 00:58 → 2026-12-27 01:17 java-engineer (19 min)

## Log

- 2026-12-26 18:40 pm: created.
- 2026-12-26 19:25 java-engineer: what `run` has: IBM all four statements; GnuCOBOL JSON GENERATE and XML GENERATE; Micro Focus all four with the refusals `UXJ`; other dialects refused at lowering. About 5 h for Java, so split:
  - piece 1 (this task): JSON GENERATE, XML GENERATE, JSON PARSE with JSON-CODE, JSON-STATUS, XML-CODE; new `CobolMarkup.java` and `markup.rs`.
  - piece 2 (a new task is needed): XML PARSE (port of the reader `xml.rs`, registers with varying text, the control flow of the processing procedure). Until then it stays refused at translation, with a message of its own.
- 2026-12-26 20:23 java-engineer: EC2 round. Workspace check 0 warnings (before the last change, a regenerated `Unspecified.java` and docs). cobaltite-java all green but `unspecified.rs` 0/2; cause: 27fbc5d67 (T0677) added UCA030 to UCA037 to the registry without generating `Unspecified.java`. Generated it; then unspecified 2/2, markup 44/44, sql 322/322, manual_pages 3/3. Interpreter: markup 24/24, unspecified_markup 5/5, micro_focus 187 passed, 4 ignored. Not run: NIST Java, golden.
- 2026-12-27 01:17 java-engineer: 517285009 in batch283: rule `run.json-and-xml` in place of is_exact() in the JSON and XML code of ir, interp, native and java. Tests: 998/0 (rules, semantics, interp markup, unspecified_markup, micro_focus_probes, gnucobol; java markup, sql, unspecified, gnucobol), cli compile 26/26, workspace check 0 warnings.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

- State: review; commit 1a8daf5fb on ad5b73d12, not pushed.
- Runtime: `CobolMarkup.java`, the rules of `cobaltite_description::markup` and `json.rs`. Translation: `src/markup.rs`; registers are fields of the outermost program, records of the statements are areas.
- Tests: the cases of `cobaltite-interp/tests/markup.rs`, `unspecified_markup.rs` and the JSON and XML ones of `micro_focus.rs` are in `tests/markup/{cases,unspecified,micro_focus}.rs`; `cobaltite-java/tests/markup.rs` includes them and compares each program with the interpreter.
- Refused in Java where run executes: XML PARSE (T0750); items after an OCCURS DEPENDING ON which is not at the end; a part of a group of variable length.
- Refused newly, wrong or not compilable before: NOT ON EXCEPTION of a DISPLAY for GnuCOBOL (T0751); MOVE to a national-edited item; a number with USAGE NATIONAL by itself. MOVE of figurative constants to a national group put single-byte characters and is corrected.
- Differs from run: storage which is not known is not seen if only a copy outside of a `Cobol.Area` is left (told in java.md).

Answers to the review:

1. The run ends while anything is not known (`Cobol.anyUnknown`), also for counts, subscripts and storage the statement does not use. Test `json_of_parameters_which_are_not_known`.
2. The text of the statement is given in chunks and joined at run time. Test `records_with_many_items` (300 items).
3. `CobolMarkup.occurrences` checks the number before the area is made. Test `occurrences_beyond_the_maximum`.
4. `has_other_name` is an internal error now; the claim is out of the docs.
5. Test `part_of_a_group_of_variable_length_is_refused`, and the tables name it. A DEPENDING ON item with a sign is executed now, not refused, so there is nothing to tell. Test `occurrences_with_a_sign`.
6. The Micro Focus cases run in Java too (`tests/markup/micro_focus.rs`).

## Notes for others

- EXEC SQL statements are one string literal each as well and have the same limit of 65535 bytes; not changed here.
- Conflicts possible with branches which edit `cobaltite-interp/tests/micro_focus.rs`: four tests moved out of it.
- T0007 claims `crates/cobaltite-java/**` and T0686 `CobolDatabase.java` and the SQL cases: this changes lib.rs, data.rs, CobolSql.java and CobolDescription.java (visibility and small methods) and adds a test to tests/sql.rs, so expect small conflicts.

## Review

- 2026-12-26 19:48 reviewer (read only, nothing compiled or run; findings are by reading): **RETURN**.
  1. Storage not known, wrong result (`CobolMarkup.java` `needsKnown`; `unknown.rs:121`, `places` is None -> `continue`). Only into, from, count, text and names are checked. The numbers which find them are not: the DEPENDING ON item of a table, subscripts, reference modification. `LINKAGE 01 P. 05 K PIC X. 05 N PIC 9(4) COMP.` with `rest = 'unknown'`, `JSON GENERATE d FROM T`, T in WORKING-STORAGE with `E OCCURS 0 TO 3 DEPENDING ON N`: `Cobol.fromBytes` takes `c & 255` of U+E000, so N is 0, Java writes `"E":[]` and goes on; run ends with "the statement can use storage of which part is not known". A zoned N is 0 too where the low four bits count, else the text is "is not a number". Fix: end the run while anything is not known, as run does (then the stated difference and its line in java.md go), or check these places too. Tests: this case; and, if the difference stays, a statement which runs while something else is not known (no test has it now).
  2. A long record does not compile (`markup.rs:315`). The statement is one string literal; javac takes at most 65535 bytes ("constant string too long"), also when joined by `+`. An item is about 290 to 390 bytes of JSON and the texts of the UXJ points about 5 KB, so a record of some 160 to 200 items gives Java which javac refuses, while the translation reports no error. Give the text in several constants which are joined at run time (not a constant expression), with a test of a record of about 300 items.
  3. Number of occurrences beyond the maximum (`markup.rs` `shape_area`, `markup_area`; `Cobol.Area.within`). run ends with "the number of occurrences in T is 9, and has to be from 0 to 3". Java never says that: "(1:10) is not within 4 characters", or "... of E is 9" from `occurrences`. Where the root is longer (T REDEFINES a PIC X(100)) `within` passes: `JSON GENERATE d FROM T SUPPRESS E` executes, and INTO such a group writes behind its longest size. Check the number before the area is made, with the text of `statements::occurrences`; tests for from and into.
  4. A refusal no program reaches (`markup.rs` `has_other_name`): `name_of_namespace` of cobaltite-ir lets only literals and items through, so run refuses a function as NAMESPACE or its prefix as well. Remove it (or make it an internal error) and take the claim out of java.md and compatibility/README.md in en, zh and ja.
  5. Refusals without a test at their place, or not told: a part of a group of variable length (`markup_area`) has no test. A DEPENDING ON item with a sign (`count_in`), as the usual `PIC S9(4) COMP`, is refused by Java and executed by run: not in the Result, java.md or the version tables, and no test here. The tables also leave out the part of a group.
  6. Micro Focus is ✔ in the tables, but Java runs only its refusals (unspecified.rs) and the one parameter test. What it does otherwise is in `cobaltite-interp/tests/micro_focus.rs:1978-2134` and runs only in the interpreter: code 105, SUPPRESS in JSON PARSE, SUPPRESS which leaves nothing, DPC-IN-DATA, hexadecimal digits of LOW-VALUES, NOPRESERVECASE. Run these in Java too.
  - Same as the Rust, read rule by rule: escaping of JSON and XML in both dialects, numbers and signs, floating point, spaces and JUSTIFIED, truncation, COUNT and its half for national receivers, JSON-CODE, JSON-STATUS, XML-CODE, 417 as no exception for GnuCOBOL only, the JSON reader, the order of refusals, the UXJ texts (they come with the statement, so each level has its own).
  - Printing before a refusal: none found; what is displayed before the statement is the same in both, and nothing of the statement is stored before `needsKnown`.
  - Moved tests: 20 of 20 and 5 of 5 `#[test]` names kept; only the helpers changed.
  - Docs: three languages changed together, spacing right, no new task ids (T0461 in the runtime paragraph was there before).
- 2026-12-26 20:23 pm: 1a8daf5fb to the re-review. Merge of batch 283: 18 files overlap with batch 282; compare the fn lists (4 tests moved to tests/markup/micro_focus.rs).
- 2026-12-26 20:26 pm: re-review PASS. Three minor points for the author later (reason of several unknown records, 'both files' in java.md, REFUSED check in markup.rs). NIST Java and golden: in the batch.
- 2026-12-27 00:58 pm: markup.rs:295, :311 to become a rule (dialect_questions red in the batch).
- 2026-12-27 01:17 pm: 517285009, short review started.
- 2026-12-27 01:18 reviewer: 517285009 **PASS** (by reading; not compiled, not run).
  - Built-in dialects unchanged: GC, its seven -std files and ISO1985 were `exact` and are `gnucobol`; IBM (limited) and MF (40-digits) are `ibm`; no option or directive sets `exact`. RM still stops at run.arithmetic first, FUJITSU and HITACHI refuse the whole run. All `is_exact()` of the JSON/XML code in ir, interp, native and Java are replaced; the rest are arithmetic.
  - Rule missing: "it is not known how X executes this: there is no rule for run.json-and-xml", for each of the four statements, before anything runs; the stand-in is not reached. Tested in the interpreter; Java and compile use the same lowering.
  - Docs: en, zh, ja agree (69 rules, 66 in MF, 23 in RM, 47 measured + 22 listed).
  - Changed on purpose, for own rule files only: one which has `arithmetic` but extends no built-in run rules is now refused for these statements; one which extends MF or IBM with `arithmetic = "exact"` now gets IBM's JSON and XML, not those of cobc.
  - Minor, not from this commit: unspecified-behaviour.md says "20 stand-ins of SELDOM_NEEDED"; the list has more.
- 2026-12-27 01:19 pm: 517285009 PASS.
