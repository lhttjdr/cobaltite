---
id: T0838
title: "Micro Focus levels 11 and 12: later syntax which strict mode still takes there (XML PARSE phrases, level 78, expressions in CALL and INVOKE)"
owner: grammar-engineer
priority: medium
size: M
estimate_h: 1.0
actual_min: 46
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0487-mf-gaps
branch: t0487-mf-gaps
depends: [T0441]
claims: [crates/cobaltite-grammars/kg/Cobol.kg, crates/cobaltite-parser/tests/dialects.rs]
---

## Brief

Pictures of Net Express 3.0 and 4.0 (mf-ne30-ja-reading.tsv, mf-ne40-ja-reading.tsv, rows "differs") lack these forms, and the grammar takes them at levels 11 and 12. Find the first product whose book has each (text of the books in reference/micro-focus, not the pictures alone), mark it, and add it to the test micro_focus_syntax_by_the_books_of_levels_11_and_12 and to the table "Books of levels 11 and 12" of diagrams.md (en, zh, ja).

- XML PARSE: ENCODING, RETURNING NATIONAL, VALIDATING (level 12; the books of Net Express 5.1 WP1 and Server Express 5.1 WP2 have ENCODING in the text).
- Level 78: SIZE OF, parentheses, B-NOT, EXCLUSIVE OR.
- Level 88: VALUES ARE ... FROM (table format).
- Arithmetic expressions in CALL (BY CONTENT, BY VALUE), INVOKE and subscripts, at NE 3.0 and 4.0. For CALL see format 2 of lhpdf804 (lhpdf829), which has them at 5.1.
- Several classes after INHERITS at level 11 (one in CLASS-ID of NE 3.0, 3.1 and SX 2.2; several in NE 4.0).

Where no book settles the date, leave the form taken and say so.

## Time

- 2026-12-27 14:33 → 14:49 grammar-engineer (code, tests, docs; nothing compiled)
- 2026-12-27 14:49 → 14:51 grammar-engineer (level 78 forms before level 20; nothing compiled)
- 2026-12-27 14:55 → 15:00 grammar-engineer (the three points of the review; nothing compiled)
- 2026-12-27 15:02 → 15:04 grammar-engineer (second review: guide and its test; nothing compiled)
- 2026-12-27 16:12 → 16:33 grammar-engineer (runs, corrections, commit)

## Log

- 2026-12-27 14:08 grammar-engineer: created on request of the PM, from the open list of T0441.

- 2026-12-27 14:49 grammar-engineer: patch `C:/Users/lhttjdr/.cobaltite/patches/T0838.patch` on 3006ef938 (worktree has it uncommitted). Nothing compiled or run. Needs EC2.
  - Tests to run: check --workspace --tests (0 warnings); --no-fail-fast for cobaltite-grammars, -kg, -parser, -semantics, -interp, -graph, -rules; golden full; overview regenerated (COBALTITE_WRITE_OVERVIEW=1). NIST and Java in the batch.
  - To measure: sentences of MF:SX4.0SP1 in READINGS of tests/diagrams.rs and in diagrams.md (en, zh, ja). The row lhpdfc48 names lrpdfc48 alone, so 402 specs; 3009 is the old number of sentences and will fail. Check also whether the other two readings (NE3.0, NE4.0) refuse a sentence now.
  - Not checked by a run: the parse of each new row in micro_focus_syntax_by_the_books_of_levels_11_and_12, above all the words objected to for subscripts.
- 2026-12-27 14:51 grammar-engineer: by decision of the PM the level 78 forms (SIZE OF, LENGTH OF a literal, parentheses, EXCLUSIVE OR, NOT) are reported before level 20 (MF<20), new test micro_focus_level_78_expressions_from_5_0_hrlhlhpdf40r. No page of 2.1 to 4.0 in reference/ uses one in an example (values are literals, NEXT, START), and neither Cumulative Changes (10.0, 12.0) names them. Patch saved again.
  - From the run: the known lines of mf/GUID-B76959B4-…ebnf (5.0-11.0) for MF:2.1 to MF:19, as its "before: accepted" fails for these sentences; then the strict and coverage counts of diagrams.rs and the overview.
- 2026-12-27 15:00 grammar-engineer: review points corrected, patch saved again (new files included), nothing compiled.
  - 1: LENGTH OF an alphanumeric literal in a level 78 is taken at every level; LENGTH OF a number, SIZE OF, parentheses, EXCLUSIVE OR and NOT stay MF<20. Both sentences read in the books which the review names.
  - 2: ENCODING and VALIDATING MF<16, RETURNING NATIONAL MF<14; new test micro_focus_xml_parse_phrases_by_level_hrlhlhclanu020 pins the message at each level 12 to 20. No book of level 13 was found; it is taken as level 12.
  - 3: new page docs/using/strict.md (en, zh, ja), in docs/README.md, test apps/cobaltite-cli/tests/guide_strict.rs.
  - The sentence of lrglos is in evidence/micro-focus.md; it is in Net Express 4.0 too.
  - Only strict mode reads the marks. Of the tests of interp, java and backend only interp managed_words_as_names.rs turns it on, and it has none of the changed forms. Forms used there are read at every level as before.
  - More to run on the box: cobaltite-cli --test guide_strict; cobaltite-rules --test docs_contents.
- 2026-12-27 15:04 grammar-engineer: second review corrected in docs/using/strict.md (en, zh, ja) and guide_strict.rs, patch saved again, nothing compiled. The guide has a table of --strict and of strict = true in a project for check, lint, run, compile and java, and a section on versions whose storage rules are not known (rules, --rules, what the choice means). Its cobaltite.toml has rules = ["MF"]. Four tests in place of one, with lint, java, compile --emit-llvm (no clang needed) and the project.
- 2026-12-27 16:33 grammar-engineer: run on EC2, committed d2151a177. check --workspace --tests 0 warnings; grammars, kg, parser, semantics, interp, graph, rules 127 of 127 binaries ok; guide_strict 4/4; golden full 0 differ (koopa 1, free 1, cobol85 510, cobol85_pp 459). Not run: NIST, Java.
  - The runs found: a data item named B-SHIFT-L (-LC, -R, -RC) after an operand was taken for the operator (moreArithmeticOp, now marked as in shifted), and expression_subscripts read such names as operators (names left out). Test words_which_are_names_elsewhere.
  - Changed after the review: these two; the word reported for E (J + J) is J, not E (test row); AS and NESTED out of names_elsewhere.tsv at 15 levels before 12; 7 known: lines of GUID-B76959B4; SX4.0SP1 2993 sentences (one spec less); strict and coverage counts unchanged.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

Marked by the books: from Net Express 4.0 several classes after INHERITS, VALUE ... FROM, CALL AS NESTED or a prototype, expressions in CALL and INVOKE, OMITTED in INVOKE; from Server Express 4.0 SP1 expressions as subscripts (dialects.rs, expression_subscripts); RETURNING NATIONAL of XML PARSE from level 14, ENCODING and VALIDATING from level 16; from 5.0 (level 20) the later forms of a level 78, but LENGTH OF an alphanumeric literal at every level. Review of 3006ef938 done: ASSEMBLY-ATTRIBUTES from 5.0, rows for CLASS-ATTRIBUTES, CONSTRAINTS, ASSEMBLY-ATTRIBUTES and ITERATOR-ID, both comments.

Stay accepted, no book settles them (searched: docs/evidence/micro-focus.md#mf-later-syntax-levels-11-12): XML PARSE without PROCESSING PROCEDURE; an expression in CALL without AS at level 12; six forms which only the pictures of Net Express 4.0 J lack.

### Review

Verdict: **RETURNED** (patch T0838.patch on 3006ef938; read only, nothing compiled or run).

1. **`78 K VALUE LENGTH OF "ABC"` is reported wrongly before level 20** (confirmed). The section on special registers says "The LENGTH OF special register may be followed by an alphanumeric literal when using the Micro Focus dialect", and of `LENGTH OF data-name-2` "It can also be used to set the value of a level 78 item". It is in `lrclan.htm` of Object COBOL 4.1, Net Express 3.0 to 4.0, Server Express 1.0 to 4.0; `lhclan.htm` of 5.0, 5.1, 6.0; `HRLHLHCLANU020.html` of Enterprise Developer 2.1 and 2.2. Together they carry the form for an alphanumeric literal. Take the mark off that form, correct `docs/evidence/micro-focus.md` (three languages) and the test. The numeric literal is not covered by that sentence.
2. **XML PARSE, `%except(MF<13)`: "which came with 13" is a claim without a source** (confirmed), and there are sources for later levels:
   - ENCODING, VALIDATING: `visual-cobol-2.0-en/Upgrading_to_VC_for_VS_20.pdf` p. 5 lists them as reserved words added at MFLEVEL"16". Use `MF<16`.
   - RETURNING NATIONAL: `studio-enterprise-edition-6.0-unix/HRLHLHCLANU020.html` names the phrase; 6.0 is level 14 in `MF.toml`. Use `MF<14`. Evidence.md's "first in HRLHLHPDFC0F of 2.1", and that no book covers 13 to 15, are wrong.
   - Pin the message of each phrase, and the levels on both sides of the mark. No test does so now.
   - If a level stays unsure, the message says that no book up to level 12 has the phrase, and names no version.
3. **The user guide says nothing** (confirmed). The patch has no change under `docs/using/`. Strict checks of existing programs change, so en, zh and ja need: who is affected (level or product), the message, what to set; with a tested example.

Carried: the boundary at level 20 for the other level 78 forms (SIZE OF, parentheses, EXCLUSIVE OR, NOT). HRLHLHPDF40R of 2.1, 2.3 U2, 3.0 and 4.0 forbids parentheses and names only AND and OR; 5.0 has all of them. No example against it was found.
The points on 3006ef938 (T0441) are closed.

Doubt, for the evidence only: `lrglos` of NE 3.0, 3.1, SX 2.0, 2.2 says "A subclass inherits from one or more superclasses", while the syntax there shows one class after INHERITS. The syntax supports the mark; record the sentence.
Not checked: the pinned counts, `known:` lines and overview (open until the box), and whether Java or interpreter tests use the changed forms at old levels.


### Second review

Verdict: **RETURNED**, only for the guide and its test (read only, nothing compiled or run). Points 1 and 2 of the first review are closed: marks, messages, tests, evidence and tables agree. Point 3: the page is there; two statements on it are missing or wrong.

1. **`strict = true` in a project does not stop `run`, `compile` or `java`** (confirmed by reading). `Reader::read` in `apps/cobaltite-cli/src/run.rs` returns nothing for `--strict` when something was found (`if !strict.is_empty()`), but the branch `Reader::Project` prints the same messages as warnings (from `crates/cobaltite-backend/src/parser.rs`, `opts.strict`) and goes on. `--strict` together with `--project` is refused (`READING` in `main.rs`), so in a project only `check` and `lint` fail. The page hints at it ("on the command line") without saying it. State it in en, zh and ja: `run --project .` tells the messages as warnings and executes; run `check --project .` first. Test: project with `MF:2.3` and `strict = true`, `run --project . SIZES.cbl` gives exit 0, "20 4", and the message among the errors.
2. **The project file which the page recommends makes `run` refuse** (confirmed by reading). `dialect = "MF:5.0"` is not in `STORAGE_CHECKED` (`crates/cobaltite-rules/src/lib.rs`), so `run`, `compile` and `java` stop with "The storage rules of ... are not known", with or without strict mode; `check` only warns. The sentence "Without it they take the form at every version" is therefore wrong for 5.0 and most versions. The test does not show it: it only checks with the project, and runs with `MF:2.3 --rules MF` or without a version. Say that a version whose storage rules are not known also needs `rules` (`--rules`), as README.md does, and what choosing them means; run the example of the page with it.
3. Small: the page says `compile` and `java` stop with `--strict`, and that `lint` counts the messages; the test runs only `check` and `run`. Add `java` and `lint`.

Not checked: the exact counts of warnings and the pinned numbers (box).

- 2026-12-27 15:08 pm: guide page read (zh), the three points are done: patch PASS, waits only for the runs of the next box round.
