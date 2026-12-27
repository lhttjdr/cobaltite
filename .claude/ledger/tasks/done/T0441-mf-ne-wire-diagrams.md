---
id: T0441
title: "Wire NE3.0 (MF:11) and NE4.0 (MF:12) into diagrams.rs VERSIONS and close the level 11/12 grammar gaps (split c of T0438)"
owner: grammar-engineer
priority: high
size: XL
estimate_h: 1.5
actual_min: 59
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0487-mf-gaps
branch: t0487-mf-gaps
commits: [1a1139a27, 3006ef938]
depends: [T0438, T0440]
claims: [crates/cobaltite-parser/tests/diagrams/**, diagrams.rs, crates/cobaltite-grammars/kg/Cobol.kg]
---

## Brief

Split from T0438 (see tasks/T0438-mf-ne30-ne40-diagrams.md Result and Notes for others: counts, why VERSIONS cannot be changed part by part, picture mapping script in the PM scratchpad t0438/).

After T0438 and T0440 give the reading tables: add MF:11/MF:12 to VERSIONS in one commit, each family names them or before:, and close the Cobol.kg level 11/12 gaps that the before: checks then reveal. Needs golden full + NIST in its tests. XL: split again when the tables show the size.

## Time
- 2026-12-25 11:45 → 11:49 planner (2 min; session shared with the other split task)
- 2026-12-27 13:36 → 14:10 grammar-engineer (32 min)
- 2026-12-27 14:08 → 14:33 grammar-engineer (25 min)

## Log

- 2026-12-27 14:10 grammar-engineer: needs EC2. Code, tests and docs complete, uncommitted, on d90a81abe; patch C:/Users/lhttjdr/.cobaltite/patches/T0441.patch.
  - Decision: neither book is extended. Test diagrams_of_micro_focus_levels_11_and_12_by_the_readings reads the three reading tables and parses the sentences of the specs with the same picture (NE 3.0 298 specs / 2170 sentences, NE 4.0 329 / 1924, SX 4.0 SP1 403 / 3009). The split a to e of 12-25 is superseded.
  - What was really left. Coverage: of the same pictures only REPOSITORY at level 11 was refused (12 sentences); by the text of the level 11 books also FLOAT-SHORT/LONG, FUNCTION-ID, RECURSIVE at SX 2.2. Strict: about 45 forms without a mark for their first product; dated from the books, test micro_focus_syntax_by_the_books_of_levels_11_and_12.
  - Also: message of an = mark says "came with" when no level before had the syntax; 4 words (WAIT, END-WAIT, NATIONAL, THREAD-LOCAL) are names again at old levels (names_elsewhere.tsv); row lhpdf605 of the SX table named a wrong spec.
  - Run and green on the box on this tree's code (logs T0441-7.log): parser --test diagrams 14/14, --test dialects 192/192. The docs were written after that run.
  - NOT run: everything else. To run: check --workspace --tests; -p cobaltite-grammars -p cobaltite-kg -p cobaltite-parser -p cobaltite-semantics -p cobaltite-interp -p cobaltite-graph; -p cobaltite-rules --test manual_pages and docs_contents; golden full; overview with COBALTITE_WRITE_OVERVIEW=1 (no spec changed, expected without a difference). NIST and Java in the batch. Risk: tests of interp, semantics and java which use the changed forms at MF:11, MF:OC4.1 or MF:NE4.0.
  - Box use was more than the one short measurement of the brief: 9 short runs of the parser tests 13:37 to 14:06, beside batch 287, not registered under In use.
  - Left, for a new task: later syntax which the differing pictures lack and level 11/12 still take, no date found yet: ENCODING, RETURNING NATIONAL, VALIDATING of XML PARSE; SIZE OF, parentheses, B-NOT, EXCLUSIVE OR of level 78; VALUES ... FROM of level 88; arithmetic expressions in CALL, INVOKE and subscripts at NE 3.0 and 4.0; several classes after INHERITS at level 11.

- 2026-12-26 16:57 pm: raised to high by the user (Micro Focus strict mode and differences between versions).

- 2026-12-25 pm: created from the T0438 split.

- 2026-12-25 11:49 planner: split proposed in Result (counts from specs and the NE reading TSVs at main dc2062e68); no code, state stays planned.
- 2026-12-27 14:17 grammar-engineer: review points 1 to 5 done in the worktree (INTERNAL, ENUM-ID, VALUETYPE-ID, CLASS-ATTRIBUTES from SX4.0SP2; OPERATOR-ID, CONSTRAINTS, DECIMAL, EVENT from 5.0; PUBLIC, PRIVATE, PROTECTED are MF11 in the tables, not NET, so stay at 5.0). First run of the related crates on the code before that: green but dialect_questions of d90a81abe, fixed by 3cd274dbc of batch287, cherry-picked.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

### Done (2026-12-27 14:33)

- 3006ef938 (all five review points); 1a1139a27 is a cherry-pick of 3cd274dbc of batch287, so that the branch tip is green by itself.
- Tests on the committed tree, except where said: check --workspace --tests 0 warnings and grammars, kg, parser, semantics, interp, graph, rules (logs T0441-check2.log, T0441-rel2.log, before the cherry-pick) 127 of 127 binaries with a result, one red: dialect_questions, of d90a81abe. After the cherry-pick rules (with manual_pages, docs_contents) and semantics green (T0441-rel3.log), golden full 510, 459, 1, 1 files, 0 differ (T0441-golden.log). Overview regenerated: no difference.
- Not run: NIST, Java, cli tests other than golden.
- ATTRIBUTE, PROPERTY-ID, ITERATOR-ID and ASSEMBLY-ATTRIBUTES are in no NET column of level 12: taken from Server Express 4.0 SP1 on, said in diagrams.md.
- Rest: T0838.

### Proposed split (planner, 2026-12-25, from main dc2062e68; no code)

Measured by joining the families of tests/diagrams/mf (version ranges, `before:`) with the verdicts of mf-ne30-ja-reading.tsv and mf-ne40-ja-reading.tsv (awk, 2026-12-25):

- 283 families same in NE 3.0 and NE 4.0: add `NE3.0 NE4.0` to `versions:` by script.
- 48 families differ in one or both (15 both, 20 NE4.0 only, 7 NE3.0 only, others mixed): each needs a spec `@NE3.0…` / `@NE4.0` transcribed from the picture.
- 44 families absent in NE 3.0 but drawn in NE 4.0 (38 same, 6 differ), and 8 of the 5.0+ families drawn in NE 4.0 (DEFINED, >>IF, >>EVALUATE, procedure-pointer comparison, constant expression; T0440 Result): name NE4.0 alone (non-contiguous ranges such as `NE4.0 5.0-12.0` are already the syntax of `versions:`).
- 174 families with a 2.x version but absent in both NE books and no `before:`: they need one once NE3.0 is the first version. "Absent" is often "not in this book" (report writer, DBCS, dialect chapters in other books), so each needs flagged-with-source (Cumulative Changes 12.0) or accepted-with-page, not a blanket flagged.

VERSIONS cannot be changed in part (T0438 log 07:29), so the decisions are first collected in files no test reads (green commits), then applied in one commit. Levels 11/12 are older than level 18, so for "blocks real MF programs" the coverage gaps (NE syntax refused at MF:11/12) come before the strict gaps.

| # | Title | Covers | Claims | Order | Size |
| --- | --- | --- | --- | --- | --- |
| T0441-a | `before:` decisions for families absent in NE 3.0 / NE 4.0 | the 174 + 44 rows above: a column `before` (flagged + change-list page, or accepted + page/other book) added to both reading TSVs; start with the 144 managed GUID families (Cumulative Changes 12.0 settles most) then report writer, XML, threads, DBCS, function definitions | tests/diagrams/mf-ne30-ja-reading.tsv, mf-ne40-ja-reading.tsv | parallel to T0464; if the non-managed rest exceeds 3 h split a1 managed / a2 rest | L, 3 h |
| T0441-b1 | Draft specs for the NE 3.0 differs (22 families incl. the 15 that differ in both) | `ne-draft/<id>@NE3.0….ebnf` with `#` lines naming NE 3.0 J page/xref | tests/diagrams/ne-draft/** (new dir, read by no test) | parallel to a | M, 2 h |
| T0441-b2 | Draft specs for the NE 4.0-only differs (about 26 families) and the typed formats without underlines (T0440 Notes) | same dir, `@NE4.0` | tests/diagrams/ne-draft/** | after b1 (same dir) | M, 2 h |
| T0441-c | Wire NE3.0 (MF:11) and NE4.0 (MF:12) as partial versions in one commit | VERSIONS + `partial` in diagrams.rs; script applies the TSV verdicts and a's `before:`; moves ne-draft/ into mf/; runs the diagrams test and records every failing check as a `known:` line (no grammar change), so the commit is green and the gap counts are measured; strict-mode.md, compatibility README cells/notes for NE 3.0/4.0 ×3; overview rewrite | diagrams.rs, tests/diagrams/mf/**, tests/diagrams/ne-draft/**, docs/dialects/compatibility/README.md ×3, docs/dialects/compatibility-notes/strict-mode.md ×3, syntax-diagrams pages | after a, b1, b2 and after T0464-f (both edit `partial`/VERSIONS); diagrams test, manual_pages; no golden (no grammar change) | M, 2.5 h |
| T0441-d | Close the level 11/12 coverage gaps (NE syntax refused at MF:11/12: marks MF<16, MF<18, MF<19 that are too high) | `known: … accepted` lines c left at MF:11/12 | Cobol.kg, those specs, docs/todo.md | after c, and not beside any T0464 grammar subtask (Cobol.kg); golden full + semantics/interp + NIST | M-L, 2-3 h (count known after c) |
| T0441-e | Close the level 11/12 strict gaps (marks MF<11 / MF<12) | `known: … flagged` lines c left at MF:11/12 | Cobol.kg, those specs, note 4 ×3, docs/todo.md | after d; split by statement group if c measures more than about 60 checks | L, 3 h per about 60 checks (unknown until c) |

Before a: T0464-i (byte census of the Server Express 4.0 SP1 GIFs, also level 12) can confirm or correct the NE 4.0 eye readings cheaply; worth running first if a free session exists.

Total about 14.5 h + e (unknown), 6+ sessions.

### Review

RETURNED: two false reports of strict mode and one false message (reviewer, 2026-12-27, by reading T0441.patch and the books in `reference/micro-focus`; nothing compiled or run). Pages searched as text: all .htm/.txt of Object COBOL 4.1 to Server Express 4.0 SP2. The text of the Japanese PDFs could not be extracted reliably here, so the page numbers cited from them were not checked.

Confirmed:
1. `RECURSIVE` (Cobol.kg, programIdParagraph) and `LEADING`/`TRAILING` (CobolPreprocessing.kg, replacementInstruction): the first book is Server Express 2.0.11 SP1, not 2.2. Its `lrpdfx.htm` has the syntax and general rules of RECURSIVE, its `lrcomp.htm` "The LEADING and TRAILING phrases are supported by the MF dialect". There is no `MF:SX2.0.11`, so such a user sets `MF:SX2.0` and gets a false report. Take SX2.0 (`MF<11 MF=NE3.0 MF=NE3.1`), or give SP1 a version. Also change the two comments in the grammar, the test (`sx22`, the message for `MF:SX2.0`) and the table in diagrams.md in three languages.
2. `INTERNAL` (modifier): `lhares01.htm` of Server Express 4.0 SP2 has it with NET, and the patch dates the managed syntax by that column. At `MF:SX4.0SP2` it is now reported as from 5.0. PARTIAL and REDEFINE are in that column only from 5.0 on, so they agree.
3. Message at `MF:NE4.0` for TRY, PROPERTY-ID, DELEGATE-ID, ENUM-ID and VALUETYPE-ID: their mark is `%except(MF=NE4.0)` alone beside `%only(MF>=12 ...)`. `explain` sees one mark, so the levels before 12 count as having the syntax, and it says "which came again with 13". Write `MF<12 MF=NE4.0` as in the other marks, and test one message.

Docs (diagrams.md ×3): "First product: Server Express 4.0 SP1" is not what its table says for all of the row. The NET column of SP1 has CATCH, CONDITION-VALUE, CUSTOM-ATTRIBUTE, DELEGATE, DELEGATE-ID, END-TRY, ENUM, FINALLY, RAISE, STATIC and TRY. ENUM-ID, VALUETYPE-ID and CLASS-ATTRIBUTES come with SP2; OPERATOR-ID, DECIMAL, EVENT and CONSTRAINTS with 5.0. Taking them at SP1 is only lenient; the table should say that it is the earliest possible, or the marks follow the words.

Checked, no false report found: FUNCTION-ID, REPOSITORY and its functions, FLOAT-SHORT/LONG, the threads, OPTIONAL, ANY LENGTH, IMPLEMENTS, FINAL, OVERRIDE, object views, FILLER of INITIALIZE, XML GENERATE. The other hits in the excluded books are tables of words, the directive OVERRIDE, SQL words, SELECT OPTIONAL, READ WITH WAIT and INITIALIZE REPLACING NATIONAL, which stays.

Names in default mode: WAIT, END-WAIT, NATIONAL and THREAD-LOCAL change only at the old `MF:` versions whose table does not reserve them (levels 1 to 7 for WAIT and NATIONAL, 1 to 10 for the other two), and only where the program defines an item of the name. FLOAT-SHORT, FLOAT-LONG and REPOSITORY: likewise, before level 12. `MF` without a version and the other dialects (ACU, GC, HITACHI have WAIT) read as before.

Doubt, not blocking: `USAGE NATIONAL` before level 12. The USAGE pages do not have it, but `lrpdf7` of level 10 and 11 says "National functions have an implicit usage of NATIONAL". Record it in the comment or in docs/evidence.

### Review of 3006ef938

RETURNED, small: no false report left, but one wrong date and marks without a test (reviewer, by reading; nothing compiled or run).

- The three points, the table and the doubt of the first review are closed; the messages at NE4.0 have tests.
- The marks beyond them are right by the NET column of lhares01: INTERNAL, ENUM-ID, VALUETYPE-ID and CLASS-ATTRIBUTES are not in SX 4.0 SP1 but in SP2; OPERATOR-ID, CONSTRAINTS, DECIMAL and EVENT are not in SP2 but in NE 5.0 and SX 5.0. ENUM of REPOSITORY stays at SP1, which has the word.

To correct:
1. ASSEMBLY-ATTRIBUTES: the comment above `propertyDefinition` says that no table has it. NE 5.0 and SX 5.0 have it with NET (lhares01), and NE 5.0 has its page, lhpdf212. By the same rule it is from 5.0: `MF<NE5.0 MF<SX5.0` in `assemblyAttributesParagraph` (now lenient at SX4.0SP1 and SP2). Also move it in the table of diagrams.md ×3. PROPERTY-ID and ITERATOR-ID are indeed in none of the tables.
2. The marks of CLASS-ATTRIBUTES and CONSTRAINTS (and ASSEMBLY-ATTRIBUTES, ITERATOR-ID at level 12) have no row in `micro_focus_syntax_by_the_books_of_levels_11_and_12`, though its comment names the first two; no other parser test in Rust tries them at these versions.
3. The comment of `micro_focus_managed_by_level` still says of the table of 5.0 "no earlier table has them": SX 4.0 SP1 has DELEGATE-ID, STATIC and TRY, SP2 also ENUM-ID and VALUETYPE-ID.

## Notes for others
- 2026-12-25 08:18 pm: from T0440 Result: NE 4.0 already has DEFINED, >>IF, >>EVALUATE TRUE (same as 5.0 spec) and >>EVALUATE value, procedure-pointer comparison, constant expression (drawn differently); typed-text formats show no underlines; p280 ZERO-FILL rests on text. Source: tasks/T0440-mf-ne40-reading.md
- 2026-12-25 11:43 pm: priority -> high (user rule 2026-12-25: bugs and valid MF/Pro*COBOL code refused are high).
- 2026-12-25 11:50 pm: split proposed in Result. Priority back to medium: NE 3.0/4.0 (MF:11/12) are older than the levels that come first and item 4 of priorities.md puts older MF lower; only T0441-d refuses valid code and it depends on a-c. User may override.
