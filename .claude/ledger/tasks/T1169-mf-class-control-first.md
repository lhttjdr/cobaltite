---
id: T1169
title: MF: a program with CLASS-CONTROL before IDENTIFICATION DIVISION is not executed and nothing tells it
short: CLASS-CONTROL 在最前：什么都不执行也不报
state: ready-to-merge
priority: high
size: S
estimate_h: 1.5
owner: grammar-engineer
worktree: ../koopa-rs-t1169-class-control
branch: t1169-class-control
depends: []
claims: []
progress: 100
actual_min: 357
started: 2026-12-30 04:15
commits: [ba0627211, de08a8063, 1766bea15, bfba8759c, 55cb6a0b5, 832f63a26, 0c6a28f02, 4b495bd54, 15d32687e]
updated: 2026-12-30 07:01
batch: 299
---

## Brief

Micro Focus, `run` and `check` end with 0, show nothing and execute no statement. Smallest program: `class-control. k is class "k". identification division. program-id. M. procedure division. display "A" goback.` (found by T1001). Find whether the pages allow CLASS-CONTROL there (HRLHLHPDF page of the paragraph, object-oriented examples); valid: it runs; not valid: refused with its page. And the root: a source in which no program is found must never end with 0 without a word, in run, check, compile and java, for every dialect.

## Log

- 2026-12-30 04:16 pm: small task: study, design rows and code by one agent, reviewed by another.

- 2026-12-30 04:24 grammar-engineer: pages: HRLHLHOOXT04 (CLASS-CONTROL belongs to the Environment Division), HRLHLHPDF101 (the four divisions in one order; diagram HRLHLHPDZ113IMG: contained programs only behind the PROCEDURE DIVISION), HRLHLHPDF102 (every source unit which precedes, contains or is contained has an end marker), HRLHLHPDF201 (the header ENVIRONMENT DIVISION can be left out only where it is the first division), HRLHLHPDF601 and X01 (no Procedure Division, no Identification Division: valid). Class-library and OO examples of all editions here: none has CLASS-CONTROL before a program header. So the order is not valid.
- 2026-12-30 04:24 cause: the text before IDENTIFICATION DIVISION is parsed as a program of its own (name of the file, no Procedure Division, which is allowed), so it is the first program, runs and does nothing; the real program is contained in it or follows. The same for any environment or data division there, and for PROGRAM-ID. A. without END PROGRAM before another program.
- 2026-12-30 04:24 today, by command and dialect: ~/.cobaltite/scratch-moved/T1169/today.log (run, check, lint, java, compile, ir, format, flow; 10 dialects, 26 sources), today-analyze.log. Silent with 0: (1) MF run/compile/java/check of the sources above; other dialects refuse in run, silent in check; (2) sentences behind the last END PROGRAM: refused in run, silent in check, lint, analyze, every dialect; (3) no program at all (empty, blank, comments, directives, copybook text): refused in run/compile/java, silent in check, lint, analyze, every dialect. Other text before or behind a program is a parse error everywhere, status 1.

- 2026-12-30 04:57 grammar-engineer: points P1 to P14 answered: rows STR-206 to STR-245 (design/cases/program-structure.tsv), design/program-structure.md "Units which do nothing", selfcheck/T1169-design.tsv whole. Code written, no grammar change. First run in the pool: own tests found ACU (rules of MF stand in for it) told with a page of MF: corrected; everything else of tests-for.py green (83 results, two red, both corrected). A base worktree koopa-rs-t1169-base is made to compare results_of_run, as the list is older than the joined tree; it is removed afterwards.

- 2026-12-30 07:01 grammar-engineer: P15, P16 and cases 56, 57 of it/B298.md answered; precheck of 1766bea15 against d7647f1db ok. Controls: 22 conditions dropped alone, the rest by reading; two conditions which no source reaches, and one of two double ones, removed.

- 2026-12-30 07:46 grammar-engineer: round 2: design 1 to 9 and P17 to P19 answered; a later source keeps its tree, the unit is marked (`is_not_the_start`); the earlier taking out of the text is gone. Wide run 108 binaries, 2111 passed; precheck of 55cb6a0b5 against 7690be59b ok; controls2.log, w2.log.

- 2026-12-30 08:47 grammar-engineer: round 3: a PROGRAM-ID which the text takes in is one refusal with the other text (`taken_in`); rows STR-257 (108 sources), STR-259, STR-260; sections-main.log, sections.log, controls3.log, controls4.log. Wide run 108 binaries, 2113 passed; precheck of 832f63a26 against 7690be59b ok. main has batch 298 since: not merged here, no conflict by git merge-tree.

- 2026-12-30 09:50 grammar-engineer: round 4, A to F done: `taken_in` by the place of the word, one remedy, C included (STR-262), valid programs STR-261, tests start the programs. Beyond rule A: not in the Identification Division (REMARKS. … PROGRAM-ID. X runs on main); the period behind the word is not asked for. Logs: selfcheck/T1169-logs/.

- 2026-12-30 10:20 grammar-engineer: round 5: P22, json.md and the design table done; REPLACE with the word behind a period was wrong too, corrected (STR-263). precheck of 15d32687e against 99cedb3e6 ok.

## Cases

The rows as they are now stand in design/cases/program-structure.tsv; this was the draft before the points. A is what stands first, M the program meant. All ways: run, compiled, java, check, lint, analyze, language server.

| Row | Situation | Expected | Page |
| --- | --- | --- | --- |
| STR-206 | MF: CLASS-CONTROL before IDENTIFICATION DIVISION | refused, nothing runs; check and lint 1; analyze has the error in `warnings` | HRLHLHPDF101, HRLHLHOOXT04 |
| STR-207 | the same with OBJECT SECTION before it, ENVIRONMENT DIVISION alone, SPECIAL-NAMES, DATA DIVISION | the same | HRLHLHPDF101 |
| STR-208 | the same before CLASS-ID, and before PROGRAM-ID without a division header | the same | HRLHLHPDF101 |
| STR-209 | the remedy of the message: OBJECT SECTION and CLASS-CONTROL behind PROGRAM-ID under ENVIRONMENT DIVISION | runs: A | HRLHLHOOXT04 |
| STR-210 | PROGRAM-ID. A. without Procedure Division and END PROGRAM before M | refused | HRLHLHPDF102 |
| STR-211 | the same as the second program of a source whose first one runs | refused (runs today: affected) | HRLHLHPDF102 |
| STR-212 | A without Procedure Division contains M and has its END PROGRAM | refused | HRLHLHPDF101 |
| STR-213 | valid: A with END PROGRAM and no Procedure Division before M | status 0, nothing shown: A starts | HRLHLHPDF601, HRLHLHPDF102 |
| STR-214 | valid: CLASS-CONTROL first, no Identification Division, then PROCEDURE DIVISION | runs | HRLHLHPDFX01, HRLHLHPDF201 |
| STR-215 | valid: only A, without a Procedure Division | status 0 (STR-039) | HRLHLHPDF601 |
| STR-216 | sentences behind the last END PROGRAM, each dialect | run refuses as today; check and lint tell it as uncertain, analyze in `warnings` | HRLHLHPDFX01 |
| STR-217 | IBM, GnuCOBOL, RM and others: STR-206 and 207 | run refuses as today, without the page of Micro Focus; check, lint, analyze tell it | |
| STR-218 | IBM: a contained program in A without a Procedure Division | as today, no new word | Enterprise COBOL 6.4 LR p. 84 |
| STR-219 | empty file, blank lines, comments, directives alone, copybook text in a .cbl, each dialect | run, compile, java refuse as today; check, lint, analyze: a warning, status 0 | HRLHLHPDF101 (a group can have no source unit) |
| STR-220 | copybooks by name (.cpy) beside programs | no word | |
| STR-221 | only copybooks by name given to check or lint; analyze of a project without a source | one warning, status 0 | |
| STR-222 | COPY or REPLACE between two programs, not read | as today (CPL-016), nothing twice | |
| STR-223 | format of all these | formats the text, as today: it asks for no program | |

## Time
- 2026-12-30 09:52 → 2026-12-30 10:20 grammar-engineer (28 min)
- 2026-12-30 08:49 → 2026-12-30 09:50 grammar-engineer (62 min)
- 2026-12-30 07:47 → 2026-12-30 08:47 grammar-engineer (60 min)
- 2026-12-30 07:07 → 2026-12-30 07:46 grammar-engineer (40 min)
- 2026-12-30 04:15 → 2026-12-30 07:01 grammar-engineer (167 min)

## Result

- Rule: `crates/cobaltite-semantics/src/source_units.rs`, asked by the lowering, check, lint, analyze and the editor; another source of a run: `model_of` in `apps/cobaltite-cli/src/run.rs`. No grammar change, so no golden run.
- Rows STR-206 to STR-263 (ids taken after the last one; no range was given). Tests: `source_units.rs`, `guide_source_units.rs`, `structure_cases.txt`, `three_ways.rs::no_other_program_...`, `server.rs`, `gui_texts.rs`.
- Logs: `~/.cobaltite/scratch-moved/T1169/` (precheck.log, final.log, source_units.log, controls.log, remedy-main.log, gui.log).
- results_of_run: 6 programs differ, each refused before and after; only words or places.


## Notes for others
