---
id: T1390
title: "Micro Focus: PROCEDURE DIVISION behind PROGRAM-ID (or REPLACE behind AUTHOR) on one line: the program runs, does nothing and says nothing"
short: "Micro Focus：PROCEDURE DIVISION 与 PROGRAM-ID 写在同一行时整段程序悄悄不执行"
state: blocked
updated: 2027-01-01 12:53
owner: runtime-engineer
worktree: koopa-rs-t1390
branch: t1390
priority: high
size: S
estimate_h: 5
batch: 312
depends: [T1323, T1306]
claims: [crates/cobaltite-cobol/, crates/cobaltite-semantics/]
sprint: 2027-01-01
---

## Brief

- `PROGRAM-ID. A. PROCEDURE DIVISION.` on one line: `run` shows nothing, status 0, no message (Micro Focus). IBM and GnuCOBOL refuse it here with "A has no PROCEDURE DIVISION"; cobc 3.2 runs it. The same behind a REPLACE which follows `AUTHOR. ME.`. Found by the code review of T1323; older than it.
- Wanted: by the page (area A, what may stand on a line in Micro Focus fixed and free format) it runs or is refused; never silent. Ask the same for the other division and section headers and the other dialects (GnuCOBOL runs it by measurement).

## Log

- 2027-01-01 12:53 grammar-engineer: P23 implemented in the tree, UNCOMMITTED, because no pool machine was running after b311 ended (pool list empty 12:49-12:52; its machines had been reserved for b311). Files changed on 321bf28059: crates/cobaltite-core/src/parse.rs (Comments.options_paragraph, default false), crates/cobaltite-grammars/src/dialects.rs (comments sets GC and ISO!=1985), crates/cobaltite-grammars/src/headers.rs (OPTIONS paragraph; header_at(words, options_paragraph) + test), crates/cobaltite-grammars/src/base.rs (optionsParagraphHere native rule; next_header passes comment flag), crates/cobaltite-semantics/src/source_units.rs (header_at false), crates/cobaltite-grammars/kg/Cobol.kg (optionsParagraph mark MF, bare form gated by followers; metadata loop and anyPart use optionsParagraphHere), apps/cobaltite-cli/tests/program_headers_cases.txt (STR-419..426 cases), apps/cobaltite-cli/tests/program_headers.rs (strict test + ACU/NonStop/ILE check test), apps/cobaltite-cli/tests/program_headers_sweep.tsv (six OPTIONS cells), design/cases/program-structure.tsv (rows 419..426 test/state/ways). Local checks done: precheck.py text ok; docs_contents, manual_pages, design_cases ok; cargo check --locked --tests -p cobaltite-grammars and -p cobaltite-semantics ok (fixed anyPart choice wrapping at Cobol.kg:1221). Still to do: pool tests (program_headers, guide_source_units, parser, rules, golden, semantics/interp), adjust exact Incomplete parse columns/messages if needed, commit on t1390 (trailer), precheck --no-tests, proof, submit. Needs a pool machine.

- 2027-01-01 12:04 design-reviewer: pass on 321bf28059 (read from 710e4e12b4): the bare form is gated by what may follow the OPTIONS paragraph (metadata entry with period, replace/copy/include, paragraph/section/division/typeBody starts, PROGRAM-ID, endMarker, eof); `OPTIONS. NONE.` and `OPTIONS. FOO.` behind AUTHOR are refused at that word by the parse, not as textBehindComment; STR-419/421 and guide corrected; the earlier points stay answered.

- 2027-01-01 11:59 design-reviewer: correction 710e4e12b4 read (diff to 22cf1b5034): the four earlier points are answered (gate, manual-only INTERMEDIATE ROUNDING and evidence, dialects named in guide, STR-426 free format, Fujitsu/Hitachi stated) but one remains in the new gate: the bare form is allowed whenever the next word is not ARITHMETIC/DEFAULT/ENTRY-CONVENTION/INTERMEDIATE. So `AUTHOR. ME.` then `OPTIONS. NONE.` (or `OPTIONS. FOO.`) in area A of the next line in GnuCOBOL/ISO 2002+ matches bare `OPTIONS.` and the next word, already in area B, becomes `textBehindComment` with the area-A message and remedy 'begin it in column 12' (it is already there; cobc refuses OPTIONS. NONE. per evidence); the design line 'it does not backtrack to bare OPTIONS. with the rest left as text behind the comment' and the guide 'a clause which is none of OPTIONS ... stops by the parse at that word' are not true for a word which is not one of the four clause starts; also free format `OPTIONS. NONE.` after AUTHOR gets the free-format message at NONE. Gate the bare form by what can follow (metadata entry/division/END/eof/area-A line start) or make textBehindComment only area A, and add `OPTIONS. NONE.` to STR-419/421.

- 2027-01-01 11:45 design-reviewer: return of design P23 (22cf1b5034). Findings: (1) the new rule `OPTIONS . [ [clauses] . ]` backtracks when a clause word is bad and matches bare `OPTIONS.`; behind AUTHOR in GC/ISO 2002+ the rest (`ARITHMETIC IS NONSENSE.`) then becomes `textBehindComment` at ARITHMETIC in area B with the false message 'this line begins in area A ... begin it in column 12', not `Incomplete parse` at NONSENSE as STR-419/421 state; make the bare form not fall back once a clause starts, and row the bad clause and the missing closing period. (2) The GnuCOBOL table says cobc 3.2 was measured compiling 'each clause': INTERMEDIATE ROUNDING is refused by cobc 3.2 for all four values (p23.log; evidence#the-options-paragraph); p. 55 of the GnuCOBOL grammar manual lists it, so keep it valid by the manual and correct the measurement claim and the evidence of STR-419. (3) The guide names only Micro Focus, IBM and ISO 1985 as refusing OPTIONS, but STR-420 also refuses RM/COBOL, ACUCOBOL-GT, NonStop and ILE; the guide's free-format OPTIONS claim (read in GC/ISO 2002+, the free-format message in MF/IBM/ISO 1985) has no row in STR-419 to 425 (fixed format only). (4) Bare `OPTIONS.` on its own line after PROGRAM-ID newly runs in every dialect, Fujitsu and Hitachi included, where no page gives the paragraph and strict tells nothing (unknown passes without a word).

- 2027-01-01 12:02 internal-designer: return 5 answered in 321bf28059 on t1390: bare OPTIONS. accepted only with a valid follower (metadata entry, headers, END, REPLACE/COPY/EXEC SQL INCLUDE, eof); OPTIONS. NONE./FOO. refused at the word with Incomplete parse; STR-419/421, design and guide en/zh/ja corrected; docs tests green; proof whole. Rows there for a4fd7f30.

- 2027-01-01 11:57 internal-designer: return of P23 answered in 710e4e12b4 on t1390: bare OPTIONS. gated by the next token (bad clause/missing closing period Incomplete parse at the clause, not textBehindComment); INTERMEDIATE ROUNDING by manual p. 55, cobc 3.2 refuses its four values; guide/rows list RM/ACU/NonStop/ILE and Fujitsu/Hitachi; STR-426 free format; bare OPTIONS. after PROGRAM-ID runs in every dialect (Fujitsu/Hitachi: no page read, strict silent, as clauses). Docs tests green; proof whole. Rows there for a4fd7f30.

- 2027-01-01 11:16 internal-designer: P23 rows are in 22cf1b5034 on t1390 (design only: design/program-structure.md, design/cases/program-structure.tsv STR-419 to STR-425, guide source-units.md en/zh/ja, evidence README#the-options-paragraph; docs tests green, selfcheck/T1390-logs/docs-p23.log; proof whole). OPTIONS is a header only in GnuCOBOL (grammar manual 5.3 p. 55; cobc 3.2 measured) and ISO 2002+: behind AUTHOR in area A the comment ends and the paragraph is read; MF, IBM, ISO 1985, RM/ACU/NonStop/ILE have no OPTIONS paragraph and refuse with the page as today. Bare OPTIONS. takes one period; behind the program name the same; SPECIAL-NAMES/SOURCE-COMPUTER/OBJECT-COMPUTER/REPOSITORY with clauses run as on a line of its own; REPORT. refused, REPORT SECTION. runs. Trials in selfcheck/T1390-logs/p23.log. For a4fd7f30 (grammar-engineer): the rows are there.

- 2027-01-01 10:42 grammar-engineer: P22 corrected and submitted for code review. 371dbddf04 on t1390: is_level_number takes 78, lowerLevel excludes 01, 1, 77, 78, so typeBodyStart/levelNumber match 78 in metadata anyPart; the two omitted...SectionHeader marks use levelNumber. Cases STR-404 for MF, GnuCOBOL, RM/COBOL and ACUCOBOL-GT with --rules GC show 5; 12 HIGH STREET and 77 HILL ROAD stay as STR-413. Row STR-404 and guide source-units.md (en, zh, ja) name level 78. Tests 756 passed 0 failed (44 binaries), golden full 3 passed, precheck 371dbddf0 against ade2e3756 ok (275 s, --no-tests); logs in selfcheck/T1390-logs/. P23 waits for the fresh internal-designer's rows (none in design/ at 371dbddf04); PM asked.

- 2027-01-01 10:13 grammar-engineer: correcting the code review points: P22 (level 78 behind AUTHOR is a part of the program, not text) and P23 when the design rows are there; WIP of the previous session read (`| 78` in metadata anyPart, case STR-404, row, docs), root cause in base.rs to finish; then precheck log and tests.

- 2027-01-01 09:14 runtime-engineer: about 90 %. Code, rows STR-371 to 418, guide, controls (45 rules switched off; 14 had no red row: 4 conditions without effect taken out, rows added for the others) done; t1306 joined at 4b57c47f28; EXEC SQL INCLUDE in area A behind AUTHOR is a statement, a missing one is refused as a COPY is. Golden full: cobol85 459 and 510 files, 0 differ; koopa_free 1 differs (free.CBL has text behind AUTHOR on a line of its own, which has its own node now): its row is being renewed. NIST 5/5. Left: the related tests in the pool (queue place 6), precheck, commit. 09:30 is not sure.

- 2027-01-01 07:58 runtime-engineer: t1306 joined (9a8c027ded); rule, messages, guide in three languages, rows STR-371 to 418 and the sweep of 72 kinds as tests are written; program_headers and guide_source_units green, uncommitted. Changed against the design: the table has every section of the grammar; REPLACE and further paragraphs may follow text or REPLACE in area A (metadata), found by the sweep; with PROGID-COMMENT only a lost PROCEDURE DIVISION is told; flow, layout and uses tell the text.

- 2027-01-01 06:19 internal-designer: return 3 answered, c6ec37afe6: STR-371 to 416; every rule in each source format (selfcheck/T1390-logs/fmt.log).

- 2027-01-01 06:13 internal-designer: return 2 answered, b3af403c49: STR-371 to 410. For T1306: has_no_copy_in_comment_entries asks OSVS alone; DOSVS does the COPY too (HRLHLHDDVS01, HRLHLHCOMP02; selfcheck/T1390-logs/flags.log).

- 2027-01-01 06:00 internal-designer: return 1 answered, 15fb2c0049: the comment-entry ends at each line in area A, the list of words only with OSVS; STR-371 to 407. All kinds of line tried (selfcheck/T1390-logs/sweep.log): three kinds stop; IDENTIFICATION taken out of the table, as the sweep found programs which would have stopped. For T1306: ISO 1985 has the same rule on COPY in a comment-entry (X3.23-1985, XII-2).

- 2027-01-01 04:49 internal-designer: design d0e0818ee3 in t1390, STR-371 to 402, proof whole. Point 6 of the feasibility check is refuted by the code: %only and %except are looked at when the parse is over; the parse is told of PROGID-COMMENT instead. Added: AUTHOR behind the name in Places, the paragraphs of the Environment Division, lost DATA headers in comments are told too, ID check.program.lost-header.

- 2027-01-01 04:31 pm: study passed with six binding points; A and B in one delivery; design given out

- 2027-01-01 04:30 feasibility-checker: study PASS, A then B, points 1 to 6 of studies/T1390.md "Feasibility" binding. No suite was run

- 2027-01-01 03:44 pm: decisions on the study: 1 yes (MF runs a header in area B behind the program name, by its pages); 2 yes (IBM and ISO 1985 run it too, as elsewhere; strict mode says area A); 3 warning; 4 stays a comment, told when the program has no PROCEDURE DIVISION. Cut A then B, one design

- 2027-01-01 03:44 task-investigator: studies/T1390.md. The header is taken as a comment behind the program name (`programIdComment`, base.rs:580) in fixed and variable format, in every dialect; MF lets a missing division pass without a word. Behind AUTHOR the text is a comment by the pages and for cobc, so the brief is not right there: only the silence is the defect. Also found: LOCAL-STORAGE behind PROGRAM-ID gives 2 3 for 2 2; AUTHOR and a header in column 11. Two slices, about 3.5 h. No web search (the browser server does not start).

## Time

- 2027-01-01 12:14 → 2027-01-01 12:53 grammar-engineer (39 min, P23 uncommitted; blocked: no pool machine)

- 2027-01-01 11:50 → 2027-01-01 11:57 internal-designer (15 min, design return P23)

- 2027-01-01 10:44 → 2027-01-01 11:16 internal-designer (32 min, design P23)

- 2027-01-01 10:13 → 2027-01-01 10:48 grammar-engineer (35 min, code P22)

- 2027-01-01 07:04 → (open) runtime-engineer (code)

- 2027-01-01 06:15 → 2027-01-01 06:19 internal-designer (design, return 3)

- 2027-01-01 06:04 → 2027-01-01 06:13 internal-designer (design, return 2)

- 2027-01-01 04:53 → 2027-01-01 06:00 internal-designer (design, return 1; stopped by the usage limit 05:02 to 05:50)

- 2027-01-01 04:31 → 2027-01-01 04:49 internal-designer (design)

- 2027-01-01 03:44 → 2027-01-01 04:30 feasibility-checker (about 40 min of it waiting for the pool)

- 2027-01-01 03:36 → 2027-01-01 03:44 task-investigator (study)

## Result

- P22 corrected in 371dbddf04 on t1390 (on ade2e37569; not batch311's tip): `is_level_number` takes 78; `lowerLevel` excludes 01, 1, 77 and 78; `typeBodyStart`/`levelNumber` matches 78 in `metadata` `anyPart`; `omittedWorkingStorageSectionHeader` and `omittedMethodWorkingStorageSectionHeader` use `levelNumber`. Cases STR-404 for MF, GnuCOBOL, RM/COBOL and ACUCOBOL-GT (with `--rules GC`) show 5; `12 HIGH STREET` is still text and `77 HILL ROAD` unchanged (STR-413). Design row STR-404 and guide `docs/using/source-units.md` (en, zh, ja) name level 78. Tests: 3346 passed, 0 failed, 7 ignored (131 binaries), golden full 3 passed (cobaltite-grammars, cobaltite-parser, cobaltite-cli selected tests, cobaltite-rules docs, cobaltite-semantics, cobaltite-interp); precheck 371dbddf0 against ade2e3756: ok (275 s, `--no-tests`). Logs: `selfcheck/T1390-logs/tests.log`, `precheck.log`, `probe-78.log`, `tests-for.log`. Submitted for code review; P23 waits for the fresh internal-designer's rows.

## Notes for others

- P23 (OPTIONS behind AUTHOR): the rows are in 321bf28059 on t1390 (design/program-structure.md "What is a header there", STR-419 to STR-426). For a4fd7f30 (grammar-engineer): implement from them; also update the six sweep cells of kind OPTIONS named in the design (`every_kind_of_line_behind_the_name_and_a_comment_entry_hrlhlhcpro01u984_hrlhlhpdfx01`), and flip the rows to ok with their cases in program_headers_cases.txt and the new strict test.
- P23 WIP is in the t1390 worktree at 12:53 (10 files modified, uncommitted; see the Log). It compiles (cargo check of cobaltite-grammars and cobaltite-semantics) and local docs/design/text checks pass; it still needs a pool machine for program_headers/parser/rules/golden/semantics/interp tests, then a commit on t1390, precheck --no-tests, proof and submit.
