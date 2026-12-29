---
id: T0886
title: CALL - same name twice, parameter that redefines another, RETURN-CODE of a contained program; ENTRY USING, CHAIN, SET TO FALSE
short: CALL 同名参数、CHAIN
batch: 297
state: review
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0886-call-forms
branch: t0886-call-forms
depends: [T0885]
claims: []
size: M
estimate_h: 5
actual_min: 79
progress: 80
updated: 2026-12-29 20:45
---

## Brief

Defects 8, 9 and 10 of T0869 (`tasks/T0869-audit-calls.md`, "## Defects": program, output, expected result and page of each).

- 8 to 10: search the manuals first (skill `evidence-search`), then a registered point; run, compiled and Java the same.
- ENTRY USING, CHAIN and SET ... TO FALSE are refused though pages allow them (T0869, Open): say which and implement them; split if large.
- Done for a defect: its rows of design/cases/calls.tsv are `ok` and its programs in apps/cobaltite-cli/tests/call_cases.txt run (`wrong` becomes `yes`), with the neighbour cases added; docs in three languages where they say something of it.
- One commit for each defect.

## Cases

design/cases/calls.tsv; new rows there.

**Replaced by CALLS-850 to 1015 of design/cases/calls.tsv**: the ids 412 to 428 below now belong to other rows there. Written before the code; expected results from the pages. All rows in run, compiled and Java.

| Row | Case | Expected | Page |
|---|---|---|---|
| 073 | header USING A A, two different arguments | new point (MF): refused at the default before the run; at `unguaranteed` runs with a warning | HRLHLHDPF602, HRERRHSERRSI 0345 |
| 412 | USING A A in a program that no CALL reaches | warned by check, run not stopped by it (decide with the reviewer if the point is in the header) | same |
| 413 | ENTRY "E" USING A A | same point | HRLHLHPDF902 |
| 414 | CALL USING X X (argument twice) | runs, both parameters share X | HRLHLHPDF804 |
| 072 | A and B REDEFINES A both parameters, two arguments | new point: refused at the default | HRLHLHDPF602; FIPS 21-2 p. 765 |
| 415 | only B (REDEFINES A) is a parameter; A read | A shows the argument of B | HRLHLHDPF602 |
| 416 | only A is a parameter, B redefines it | B shows the argument of A (already so) | HRLHLHDPF602 |
| 417 | A and B both parameters, the same argument for both | same storage, no doubt: runs | HRLHLHDPF602 |
| 012 | RETURN-CODE of a contained program at first entry | I+0, M+4 | HRLHLHCLANU020 |
| 418 | second CALL of the contained program | page tells only of the first entry: as for a separate program now | HRLHLHCLANU020 |
| 419 | the same with a GC dialect | shared: I+9 (cobc 3.2, measured) | none, measured |
| 420 | the same with an IBM dialect | shared, implicitly GLOBAL | Enterprise COBOL 6.5 LR p. 50 |
| 260 | RETURN-CODE as argument, callee S9(9) COMP | +3, back to the caller | HRLHLHCLANU020 |
| 103 | ENTRY USING in another order than the header | ab ba | HRLHLHPDF902 |
| 105 | ENTRY USING BY VALUE | +7+8 | HRLHLHPDF902 |
| 109 | ENTRY USING an item of WORKING-STORAGE | a copy: caller keeps abc | HRLHLHPDF902 |
| 421 | the same in an INITIAL program | the value is overwritten by the initialization | HRLHLHPDF902 |
| 422 | parameter of the header read after ENTRY without it, NOSTICKY-LINKAGE | refused where it is read | HRLHLHPDF902 |
| 423 | the same with STICKY-LINKAGE | value of the call before, as the directive says | HRLHLHPDF902 |
| 145 | CHAIN USING: value moved, EXIT PROGRAM without effect | abc after | HRLHLHPDF806 |
| 146 | CHAIN cancels the chaining program and those it called | 1 1 | HRLHLHPDF806 |
| 147 | CHAIN of a missing program | fatal error, the run stops | HRLHLHPDF806 |
| 424 | CHAIN of itself | refused ("any program except itself") | HRLHLHPDF806 |
| 425 | CHAIN of a contained program | refused | HRLHLHPDF806 |
| 426 | CHAIN USING with INTLEVEL"1" | refused | HRLHLHPDF806 |
| 216 | SET condition-name TO FALSE with WHEN SET TO FALSE | off | HRLHLHPDFC03 |
| 427 | the same without a FALSE phrase in VALUE | refused before the run | HRLHLHPDFC03 |
| 428 | SET C1 C2 TO FALSE C3 TO TRUE | each phrase for the names before it | HRLHLHPDFC03 |

## Time
- 2026-12-29 06:36 → 06:52 runtime-engineer (16 min, beside the tests of T0885)
- 2026-12-29 19:32 → 19:51 runtime-engineer (19 min, case table)
- 2026-12-29 20:01 → 20:35 runtime-engineer (34 min, code, tests, guide; nothing compiled)
- 2026-12-29 20:35 → 20:45 runtime-engineer (10 min, cargo check and call_cases on i-09b3a4dcb258c93d6, guide)

## Log

- 2026-12-29 05:45 runtime-engineer: pages read, no code yet. The worktree is at 6408a0c6c (T0885 with batch 292).
  - 8 and 9: HRLHLHDPF602 (ED 2.1 en to 12.0, lrpdf6 of MFE 3.0 and NE 3.1/4.0): "A particular user-defined word must not appear more than once as data-name-1. It may appear more than once" and "must not contain a REDEFINES clause. It may contain a REDEFINES clause": the second of each is the Micro Focus extension, so both forms are valid. "The correspondence between the two lists of names is established on a positional basis"; by reference "as if the formal parameter occupies the same storage area as the argument". Which argument a name given twice has is not told there. A search of the HTML of reference/micro-focus for a header with a name twice found no example. Still to do: PDF books, the web, the evidence record, then the point.
  - 10: HRLHLHCLANU020 calls JSON-CODE and JSON-STATUS implicitly GLOBAL in the outermost program, and says nothing like it of RETURN-CODE, which is zero "when that program is first entered": each contained program has its own.
  - ENTRY USING: HRLHLHPDF902; CHAIN: HRLHLHPDF806. Both pages tell enough to implement them.

- 2026-12-29 runtime-engineer: search, second part (paused for the third round of T0885).
  - Books: IBM Enterprise COBOL 3.1 to 6.5: a name twice is allowed and "the last value passed to it by a CALL" is used; ILE 7.3/7.5: "results are unpredictable"; ISO/ANSI 1985, Fujitsu, ACUCOBOL-GT, RM/COBOL (0460), BS2000 forbid it; cobc 3.2 refuses it with every -std. A parameter with REDEFINES: IBM allows it; ANSI X3.23-1985 (fips-21-2 p. 765): two different arguments gave undefined results.
  - RETURN-CODE of a contained program: IBM LR says implicitly GLOBAL in the outermost program (Enterprise 6.5 p. 50, 3.1 p. 29); cobc 3.2 shares it; HRLHLHCLANU020 does not say so.
  - Name twice, Micro Focus has a syntax message for it: 0345 "the same data-name twice in USING of the parameter list"; explanation in server-express-4.0-sp2/classic/emsynt.htm: "names cannot be repeated in USING", remedy "remove the extra reference". COBCH0345 is in the lists of Visual COBOL 5.0 to 11.0 ja and Enterprise Developer 5.0 to 11.0 ja (mf-toc.html), by title only. The Language Reference (HRLHLHDPF602) marks the repeated name as an extension (OSVS, VSC2, MF). The two pages do not agree, and none tells which argument counts: a point of its own, refused at the default before the run.
  - Still to search: vendor examples (personal-cobol-1.1, copybooks), books of Object COBOL 4.1/4.2 and level-ii, the web.

- 2026-12-29 06:46 runtime-engineer: search finished, no code yet.
  - Record in docs/evidence/README.md of the worktree (not committed: untested): #mf-parameter-named-twice, #mf-parameter-which-redefines, #mf-return-code-of-a-contained-program.
  - 0345 is explained in Server Express 4.0 / 4.0 SP2 and Visual COBOL 11.0: names cannot be repeated in USING. HRLHLHDPF602 allows it from Object COBOL 4.1 on. No page, example or hit on the web tells which argument counts. Google and DuckDuckGo asked for a CAPTCHA.
  - Two points of their own: a name twice; two parameters of which one redefines the other, with different arguments.
  - Next: the code, one commit for each defect; needs a machine.

- 2026-12-29 19:51 runtime-engineer: step 1 (case table) done, no code. In the worktree, not committed: design/cases/calls.tsv (166 new rows, CALLS-850 to 1015: 123 defect, 39 no-test, 4 unsettled; 12 old rows with a new expected result: 012 072 073 436 440 441 443 444 451 452 453 455), design/calls.md (names twice, ENTRY, CHAIN, list of valid programs), docs/evidence/micro-focus.md (4 records). Checked with a script for format, editions and row ids; design_cases itself not run.
  - "Today" is by reading the code and by the built command of 2026-12-29 00:53, which is older than the branch.
  - RETURN-CODE: own register for Micro Focus, one register for IBM and GnuCOBOL. New points: UCA066 name twice, UCA067 with REDEFINES, UCA068 EXTERNAL after CHAIN.

- 2026-12-29 20:01 runtime-engineer: table reviewed (~/.cobaltite/patches/batch297/t0886-review-table.md), decisions of the PM: point before the run where known, own RETURN-CODE as a separate program, CHAIN to T1134. Now table, code, tests, guide; no pool yet.

- 2026-12-29 20:35 runtime-engineer: code, tests, Java and guide (en, zh, ja) written in the worktree. NOTHING COMPILED, RUN OR COMMITTED (no pool). The marks `yes` and `ok` in the new rows of design/cases/calls.tsv are what the cases expect, not a result.
  - Code: crates/cobaltite-ir/src/taking.rs (which parameter gets which argument, UCA066, UCA067, names of ENTRY), crates/cobaltite-java/src/repeated.rs, entries.rs of ir, interp and llvm, return_code.rs.
  - Rows CALLS-900 to 1033: 113 ok, 19 no-test, 2 defect (933 no warning of `check` at the header; 1006 the grammar does not take the name of a call convention with USING in ENTRY).
  - Java refuses ENTRY USING, an item beside the one it redefines, and what only the run tells; compiled programs and Java refuse the level unguaranteed of both points.
  - To look at, not of this task: with STICKY-LINKAGE"2" a compiled program keeps the link for an OMITTED argument (`tell_addresses` of crates/cobaltite-llvm/src/emit.rs), the interpreter gives NULL. Read, not run.
  - Next, on a machine: cargo check, the commands of `tools/dev/tests-for.py cf24bf574`, COBALTITE_WRITE_UNSPECIFIED=1 for Unspecified.java, the results of run for the lines `Changed-results`; then one commit for each defect.

- 2026-12-29 20:45 runtime-engineer: on i-09b3a4dcb258c93d6 `cargo check --locked --workspace --tests` has no error and no warning; call_cases with the 128 cases of this task: 128 as expected, table_and_cases ok. First run: 119 of 128; 8 were wrong expectations of the cases, one a defect.
  - The defect: in Java an elementary parameter which redefines an unused item gave a class javac refuses (the command built before this branch makes the same code); corrected in `interface` of crates/cobaltite-java/src/calls.rs, CALLS-937.
  - The guide tells that the IBM result is new and that one argument for A and B stops at B (en, zh, ja), with a test. STICKY-LINKAGE"2" and the convention name of ENTRY are in found.md.
  - STOPPED HERE. Not run: the other commands of `tools/dev/tests-for.py cf24bf574` (guide tests, interp entries, unspecified, Java micro_focus and files_and_calls, graph, reads, docs_contents, manual_pages, design_cases), three_ways, precheck, Changed-results, COBALTITE_WRITE_UNSPECIFIED=1 for Unspecified.java. Nothing committed. One commit for the task (PM).

## Result

Compiles; the 128 cases of the task pass. The other tests, precheck and the commit wait for a machine.

## Added by the review of T0869

Defect 10 is a defect (review B). Rows 009 010 103 105 109 145 146 147 are allowed by the pages. The callee that reads RETURN-CODE as argument (review F).
- 2026-12-29 16:55 pm: no code yet; after T0885 is in main.

- 2026-12-29 20:02 pm: table reviewed, go with changes (batch297/t0886-review-table.md). Decided: a name twice is refused before the run where the two storages are known to differ, else at the CALL; a contained MF program has its own RETURN-CODE with the rules which hold for a separate program (HRLHLHCLANU020 speaks of a program, and a contained one is a program), told in the guide; CHAIN is T1134.
- 2026-12-29 21:15 pm: for 2026-12-30: base is main 6ca964923; patch of the work batch297/t0886/work-2045.patch (on cf24bf574). Then the remaining tests of tests-for.py, one commit, review.
