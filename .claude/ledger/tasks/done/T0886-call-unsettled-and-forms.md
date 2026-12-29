---
id: T0886
title: CALL - same name twice, parameter that redefines another, RETURN-CODE of a contained program; ENTRY USING, CHAIN, SET TO FALSE
short: CALL 同名参数、CHAIN
batch: 297
state: merged
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0886-call-forms
branch: t0886-call-forms
depends: [T0885]
claims: []
size: M
estimate_h: 5
actual_min: 269
progress: 100
updated: 2026-12-30 05:28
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
- 2026-12-29 21:16 → 21:36 runtime-engineer (20 min, corrections of review 1, onto main; nothing compiled)
- 2026-12-29 21:39 → 21:42 runtime-engineer (3 min, the two points of review 2; nothing compiled)
- 2026-12-29 23:07 → 23:13 runtime-engineer (6 min, design and table after review 3, no code)
- 2026-12-29 23:17 → 23:22 runtime-engineer (5 min, design and table after review 4, no code)
- 2026-12-29 23:24 → 23:28 runtime-engineer (4 min, design and table after review 5, no code)
- 2026-12-29 23:30 → 23:32 runtime-engineer (2 min, design and table after review 6, no code)
- 2026-12-29 23:36 → 23:38 runtime-engineer (2 min, design and table after review 7, no code)
- 2026-12-29 23:40 → 00:10 runtime-engineer (30 min, loop 2: code, tests, docs; nothing compiled)
- 2026-12-30 00:17 → 00:19 runtime-engineer (2 min, design for STICKY-LINKAGE after the code review)
- 2026-12-30 00:22 → 00:36 runtime-engineer (14 min, points 1 and 2 of review 9, STICKY-LINKAGE; session ended)
- 2026-12-30 00:43 → 01:41 runtime-engineer (58 min, taken over: check against review 9 and the sticky design, row tests, corrections)
- 2026-12-30 00:21 → 00:22 runtime-engineer (1 min, design for STICKY-LINKAGE after its review)
- 2026-12-30 01:44 → 01:45 runtime-engineer (1 min, two rows of the design review of the late rows)
- 2026-12-30 01:46 → 02:00 runtime-engineer (14 min, code review 2, form of 11 rows, results of run, commit message)
- 2026-12-30 02:02 → 02:09 runtime-engineer (7 min, unit gate: tests of UCA066 and UCA067)
- 2026-12-30 02:11 → 02:22 runtime-engineer (11 min, questions for the dialect made rules)
- 2026-12-30 02:57 → 03:07 runtime-engineer (10 min, two reds of the join)

## Log
- 2026-12-30 03:07 runtime-engineer: flow_trace was of T0886 (7a0f8e395): the RETURN-CODE of a class of Micro Focus was no longer shared by its methods in the graph, nor told as `register`. Corrected with DFL-821, docs in three languages: `code/since-join.patch`, on c570f07ff. coverage jacoco is of T1118 (03bbb9a65): `at_part` gives the head of a PERFORM loop in Java the place of UNTIL or VARYING, and coverage looks for the place of the statement. Logs s1 to s6.
- 2026-12-30 02:22 runtime-engineer: rules `repeated-parameters`, `most-parameters` and `call-program` in dialects/*.toml take the place of the questions in taking.rs and calls.rs. dialect_questions is red only for lines of 78df6b241 (T1017): graph/src/calls.rs, semantics/src/parts.rs and uses.rs. TABLE-504 and 508 are green on 7a0f8e395 (T0886 without T1017), so they are not of T0886; options_do_what_they_did differs only in checks_part_ends (T1017). Logs t12, t13, table-j.
- 2026-12-30 02:09 runtime-engineer: unit gate: the tests ask `cobaltite_interp::reached()` after the run, and `warnings` of cli unspecified.rs takes a warning without a place. entries 13/13, micro_focus_prototypes 43/43, cli unspecified 22/22 (t10, t11.log). CALLS-929: every user-defined function is refused as "F is not a program", so the words "or a function" in taking.rs were never reached and are gone; row and test follow. Fujitsu: no program is executed, the test says so.
- 2026-12-30 02:00 runtime-engineer: review 2 carried out: guide (en, zh, ja) and design/calls.md on STICKY-LINKAGE, four cases of CALLS-1271 (null, passed-b, two-null, two-passed-b), warning of UCA078 asserted for compile and java, "a record is used" only for java. CALLS-846, 850, 888 cited HRLHLHPDF60RU031, which is no page: it is HRLHLHDPF60RU031 (overlapping operands). design_cases: left are LKP-079 (corrected in the patch of T1017) and PHV-405. results_of_run: 80 programs differ from results.tsv, the same on b2e5eb195 with the four fixes; 22 of them come from the join of T0886 (7a0f8e395 against its parent). Logs t7, t8, res-*.log.
- 2026-12-30 01:45 runtime-engineer: design review of the late rows: calls-1264-mf passes two arguments with UCA067 accepted and still ends with "A is used, but it has no address"; compiled refuses that CALL. CALLS-1160 names the second refusal of Java. call_cases and address_cases with COBALTITE_CASES of the two rows ok (t6.log). Patches written again.
- 2026-12-30 01:41 runtime-engineer: the same tests fail on the base alone: linkage_part_cases (lkp-076, 085, 087, 098), semantics calls parts_beyond_a_parameter, table_cases (504, 508), arithmetic_cases, the_table_has_the_cases, the_guide_on_numbers, check_for groups_and_for, compile a_table_of_tables, java first_without_parameters (4), java unspecified (2: UAR020 and UAR027 are not generated), interp entries (4), cli unspecified two_storages, rules options_do_what_they_did, dialect_questions, design_cases, every_point_is_asked_for (UAR020). Not run on the base: micro_focus_prototypes examples_of_the_guide_on_calls, which stops at the missing warning of UCA066, as entries does. Logs: ~/.cobaltite/scratch-moved/t0886/logs (base*.log, t2 to t5.log).
- 2026-12-30 PM: STICKY-LINKAGE"1": the page (HRCDRHCDIR6S) holds, an item that is not in USING keeps its link. Where that puts two items of one storage at two addresses, the design decides between own links and the point, never a silent value.
- 2026-12-30 PM: the EXEC CICS halves of CALLS-1167 and 1263 leave the rows (no_repeated_names refuses such programs before). Whether STICKY-LINKAGE"1" may stop as it does now is for the code review: it is not in the design.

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

- 2026-12-29 21:36 runtime-engineer: corrections of review 1 written, on main 6ca964923. NOTHING COMPILED, RUN OR COMMITTED; the marks `yes` and `ok` of the rows are what the cases expect.
  - 1 CICS: the EIB is dropped first, names numbered in the order of `parameters`; CALLS-1034 to 1037 (IBM, MF). 2 ENTRY without USING takes no EIB: CALLS-1038, 1039. 3 records of one FD and SAME RECORD AREA: CALLS-1040 to 1046.
  - 4 `compile` refuses the level where the source shows it, else the program ends at the CALL (tests/unspecified.rs). 5 OMITTED beside a parameter which may be omitted: only at the CALL, CALLS-1047 to 1049. 6 CALL PROGRAM for IBM, GC, RM, name in an item: CALLS-1023, 1050 to 1052, guide section. 7 CALLS-1053, 929; the Java words were already in the `not yet` lines of calls-907 and 918.
  - Doubts: an ENTRY read twice is an internal error; CALLS-969 to 971 have tests. No row of the table is `no-test`.
  - Also new: `SET ADDRESS OF` an item which a parameter redefines is refused (CALLS-946; ran before, both moved). DFL-634 of the graph table expected the old shared RETURN-CODE and was corrected.
  - Defects left in the table, of this task: CALLS-933 (`check` does not warn at the header), 1031 (IBM `SET C1 TO FALSE C2 TO TRUE` runs), 1054 (`ENTRY "E" C0 USING A`: the grammar takes the C alone).
  - Files in ~/.cobaltite/patches/batch297/t0886: `after-review-1.patch` (the whole work, base 6ca964923), `case-ids.txt`, `tests-for.txt`.
  - On a machine M, each as `tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-t0886-call-forms '<command>'`, in this order:
    1. `cargo check --locked --workspace --tests` (read the warnings)
    2. `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified`, and copy crates/cobaltite-java/src/Unspecified.java back if it differs
    3. `COBALTITE_CASES=<content of case-ids.txt> cargo test --locked --no-fail-fast -p cobaltite-cli --test call_cases`
    4. `COBALTITE_CASES=cics-call-entry-mf,cics-call-headers-ibm,cics-call-headers-mf,sql-entry-mf cargo test --locked --no-fail-fast -p cobaltite-cli --test compile`
    5. `cargo test --locked --no-fail-fast -p cobaltite-interp --test entries --test micro_focus_prototypes --test cics` and `cargo test --locked --no-fail-fast -p cobaltite-cli --test unspecified --test graph_cases`
    6. the commands of tests-for.txt, the last one is three_ways with the programs named
    7. `COBALTITE_RUN_RESULTS=1 cargo test --locked -p cobaltite-cli --test three_ways results_of_run -- --nocapture`, for the lines `Changed-results`
    8. one commit, then `tools/dev/precheck.sh 6ca964923` on it. Its text step was red on main itself: docs/unspecified-inventory.tsv:771 names crates/cobaltite-ir/src/bits.rs:197, which is line 199.

- 2026-12-29 21:42 runtime-engineer: the two points of review 2. NOTHING COMPILED OR RUN. Patch `after-review-2.patch` (base 6ca964923) replaces after-review-1; case-ids.txt has 161 ids, tests-for.txt is new. The commands and their order stay as in the entry before.
  - SET ADDRESS OF an item which a parameter redefines: refused for Micro Focus only. Lifting the refusal alone would have shown the old argument in B for IBM, since a parameter has its own storage: `redefining_parameter` (taking.rs) makes the item and its only redefining parameter one based record (lower.rs, `storage`). CALLS-1059, 1060. Two such parameters for IBM stay refused, no page tells which goes with it: CALLS-1061 (batch 296 moved both).
  - CICS header with an item which redefines DFHCOMMAREA and not DFHCOMMAREA: refused, CALLS-1062 (interp entries.rs, IBM and MF); the remedy runs, CALLS-1063 (HDRE, HDRF of cics-call-headers-*; batch 296 shows the same lines).
  - Look at first on the machine: CALLS-1059 and 1060 in Java. Batch 296 wrote Java for adr2.cbl which javac refuses, and stopped at B before SET ADDRESS OF in run ("A is used, but it has no address").

- 2026-12-29 23:13 runtime-engineer: loop 1 again, no code. The branch was moved to refs/join297/3 (its uncommitted work was byte for byte after-review-2.patch, and is in the join). Not committed; patch round4/design.patch.
  - design/calls.md, "The address of an item which a parameter redefines": `Based.records` takes the place of `Based.record`, asked by `has` and `based_with`; the table names each place which looks up a record. Rows CALLS-1114 to 1148 and DFL-810.
  - Decided: a mere read of ADDRESS OF A does not make A usable (p. 264); its value is the address of B's argument, as records which redefine each other have one register (Enterprise COBOL 3.2 LR p. 11, not in 3.3 and later).
  - Found on the way: `USING A B`, B REDEFINES A, with SET ADDRESS OF A runs today and moves A alone, for MF and IBM (CALLS-1140, 1141; read, not run): to be refused. SET ADDRESS OF B is refused though p. 443 allows it (CALLS-1145, left as a defect).
  - Measured: cobc 3.2 refuses a record of an FD after USING with -std=default, ibm, ibm-strict, mf, cobol2014. Batch 296: the review programs g2 to g6 show in run what the rows expect; a pointer from a mere read of ADDRESS OF A is NULL there. The graph of 296 has the edges of DFL-810.
  - For loop 2 also: the guide (en, zh, ja) has to tell CALLS-1125, 1140 and 1141 as programs which ran before.

- 2026-12-29 23:22 runtime-engineer: loop 1 after review 4, no code, no cargo test. Patch round5/design.patch (base refs/join297/3), not committed. Rows up to CALLS-1164; the graph row is DFL-820.
  - UCA078, one point for IBM and MF, for the address of an item beside parameters of one storage. Rows 946, 1061, 1139 to 1143, 1154 to 1162, 1164. I put MF `USING B` alone (946, 1143) into it as well, since its refusal rested on pages which do not say it. 1144 has no parameter and is not of it.
  - `unguaranteed`: each its own argument, then all together after a SET. `BY REFERENCE ADDRESS OF` and the options of CICS stay refused there with several parameters (1161).
  - Points 1 and 4 to 7 of review 4: 1145 only a row; 6.4 pp. 225, 443 first; the three Java places and rows 1150, 1151; 1148 limited and 1149 for `--for`; 1152, 1153, exact message in 1133.
  - Run with 296: with `USING A B` SET, ALLOCATE and BY REFERENCE ADDRESS OF A move both; ADDRESS OF A = ADDRESS OF B also with two arguments (wrong there); `INVOKE ... BY REFERENCE` is refused.
  - For loop 2: registry entry, inventory, unspecified-behaviour docs, guide and compatibility (en, zh, ja), tests at both levels.

- 2026-12-29 23:28 runtime-engineer: loop 1 after review 5, no code, no cargo test. Patch round6/design.patch (base refs/join297/3), not committed. Rows CALLS-1165 to 1179 are new; the range is used up.
  - UCA078 is narrower: two or more parameters of one storage, the address of a record there used, and a record of another parameter used too (names after USING and lengths are no use). Each row of the point was asked against it: SET alone with B never named (1165, 1177), a read with B never named (1166), LENGTH (1168, 1170) run now.
  - MF with one redefining parameter runs as IBM: 946, 1143, 1160. MF twin of 1125 and 1127: refused by HRLHLHPDF307 (1176), as only SET is excepted there.
  - 1161 has the exact texts, the same at both levels, and not UCA078. If B is never named these forms run (1167).
  - 1164 (A in the header, B in an ENTRY) stays in the point: with STICKY-LINKAGE both can have an argument, and 949 has A unlinked after the ENTRY.
  - Run with 296: 1165, 1166, 1168, 1170, 1171, 1172, 1177 and BY REFERENCE of 1167 as expected in run. `LENGTH OF ADDRESS OF A` is refused for each item ("not supported: ADDRESS OF A").

- 2026-12-29 23:32 runtime-engineer: loop 1 after review 6, no code, no cargo test. Patch round7/design.patch (base refs/join297/3), not committed. New rows CALLS-1250 to 1264; the rule of UCA078 is as before.
  - CALL RETURNING or GIVING ADDRESS OF A counts as a SET (1250 to 1253; IBM refuses the form, 1254). MF INVOKE BY REFERENCE ADDRESS OF is refused today for each item, also without REDEFINES: own row, not yet (1255).
  - 1164 is MF only; ENTRY program with a certain result 1256, at `unguaranteed` 1257. Kinds refused though certain: 1256, 1258, 1259, and one argument for both (1142, 1154). "Address set and only that item used" is not one of them: it runs (1165, 1177).
  - 1260 and 1261 are 1166 with two arguments; 1262 and 1263 are 1167 for `USING B C` (BY REFERENCE refused, as T also gets the open address; ALLOCATE and GETMAIN run); 1264 is the second half of 1177.
  - Run with 296: RETURNING and GIVING with one and two parameters (MF: both items move; IBM: refused), 1258, 1260 and 1262 run there today.
  - For loop 2: the guide names the kinds of "Refused though the result is certain" and the affected programs.

- 2026-12-29 23:38 runtime-engineer: loop 1 after review 7 (~/.cobaltite/patches/batch297/t0886/round7/design-review.md), no code, no cargo test. Patch round8/design.patch (base refs/join297/3), not committed. No rule or result changed.
  - The table of `Based` records of the review holds against lower.rs `storage`; added: UCA078 has to be decided before `storage`, and A (`USING B C`) is met before its parameters, so `redefining_parameter(A)` gives the last one. `registers_of` serves SET, ALLOCATE and RETURNING; the others are set by a `Point` at the start of `then` of `End::Call`, where `call` already checks an object. `Returning` stays.
  - Text of UCA078, one for both headers, with `what`, `searched`, `value` and `why` of the registry; at the description of the item, once for each storage; the warning once for the program, as `decide` keeps one notice for each code.
  - New rows: 1265 (contained program at `unguaranteed`), 1266 (two storages). Nits: 1259 has one argument for A and B; BY REFERENCE and EXEC CICS are taken out of the way out by `unguaranteed`.
  - Checked: FREE and INITIALIZE of ADDRESS OF are refused, ALLOCATE ... RETURNING ADDRESS OF does not parse, so no further statement sets an address.

- 2026-12-29 23:47 runtime-engineer: loop 2 begun, nothing compiled. What the older code does otherwise than the design:
  - `Based` has a single `record`; interpreter, LLVM and Java compare one id each.
  - `redefining_parameter` leaves Micro Focus out; `addressed_beside_parameters` refuses it, and several parameters for IBM, with fixed texts and no point.
  - A mere read of the address makes A usable as data. There is no `addresses_given`, `registers_of`, UCA078, nor a text for BY REFERENCE / EXEC CICS.
  - `USING A B` with the address of A set moves A alone, without a word.
  - **Design wrong at one place, back to the design:** `no_repeated_names` (ir/src/taking.rs) refuses every program with EXEC CICS that has two parameters of one storage ("a name more than once after USING, or beside the item which it redefines, in a program for CICS"). So the EXEC CICS halves of CALLS-1167 and CALLS-1263 (status 0) cannot hold, and that of CALLS-1161 comes only beside this message. The code follows the design for 1161; the two halves stay without a test.
- 2026-12-30 00:10 runtime-engineer: loop 2 written, nothing compiled or run. `gives_address` is `receives_address` in code and design (K9).
  - The syntax of the generated programs was tried with `run` of 296: all parse; 296 differs where the design changes the behaviour.
  - Rows 1167 and 1263 are `defect`: their EXEC CICS halves contradict `no_repeated_names` (see 23:47). The guide has the change for STICKY-LINKAGE"1" (CALLS-1179), which design/calls.md does not list among the programs which change.
  - Integration case 17: Java refuses it on this tree ("not supported in Java: ADDRESS OF A", as CALLS-1135); T1009 is not in the tree.

- 2026-12-30 00:19 runtime-engineer: design for points 1 to 3 of code/review-1.md, design/ only; diff code/design-sticky.diff (against the design of the code patch). No code, no cargo test.
  - (b), and for "2" as well as "1": with "2" a second CALL USING X Y would also show A at X without a word (296: at Y). Point UCA078 where A and B are both used, or the address of A is read or passed BY REFERENCE. Only A used: a based record of its own, no change of the run time. Only B used: one record, as coded.
  - Rows 1267 to 1273 new; 1179 is now the program without STICKY-LINKAGE; 1167 and 1263 without EXEC CICS, `ok`.
  - For the coder: `decide_addresses`, `redefining_parameter`, `place_by_items`; texts `what`, `searched`, `why` of UCA078 change (guide, unspecified docs, Unspecified.java if it has them); the cases calls-1179-one and the one for "2" become refusals; the STICKY paragraph of docs/using/calls.md (en, zh, ja) follows design/calls.md, "With STICKY-LINKAGE".

- 2026-12-30 00:22 runtime-engineer: code/design-sticky.diff again, after code/design-review-sticky.md. Where a statement gives A an address and B is not used, A has a record of its own, also if its address is read or passed (rows 1274, 1275 new; 1271 corrected). The two certain kinds are named in design/calls.md; the guide has to take them over with the code.

## Result

**Loop 3 (2026-12-30 01:41), taken over:** `~/.cobaltite/patches/batch297/t0886/code/code.patch` and `design.patch`, both against b2e5eb195, uncommitted. They need the four fixes of the PM (semantics syntax.rs, ir statements.rs and unused_half.rs, java unused_half.rs), which are not in the patch.
- Compile check of the workspace: no error, no warning. `call_cases` 841/841, `address_cases` 128/128, `address_beside_parameters` 7/7, three_ways of the new programs 0 differ.
- Red before the corrections: 41 cases. Corrected in the code: the name in a REDEFINES or RENAMES clause counted as a use, so CALLS-1270 was refused; Java declared no area, or a second one, for a parameter which is not used (CALLS-1126, 1269, 1271, 1274; with STICKY-LINKAGE"2" also without REDEFINES, in 296 too); the register had the name of the parameter in messages (CALLS-1135, 1250); a private area (CALLS-947, 1043, red on the base).
- Corrected in the cases and rows: MF with two parameters which redefine A passes one argument for both (CALLS-1177, 1253, 1263; CALLS-1264 two with UCA067 accepted), else UCA067 comes first; Java refuses to pass on A or B for MF (CALLS-1160, HRLHLHPDF60L); Java runs CALLS-1138; new case calls-1166-second. In `call_cases.rs` a message of Java may say "a record" for the name.
- Red here and on the base b2e5eb195 with the same four fixes: see the log line.

**Loop 2 (2026-12-30 00:10):** in the worktree, uncommitted, NOT compiled, NOT run. `~/.cobaltite/patches/batch297/t0886/code/code.patch` (against HEAD b2e5eb195) and `design.patch` beside it (the passed design with the test columns, two names). New: `crates/cobaltite-ir/src/one_storage.rs`, `apps/cobaltite-cli/tests/address_beside_parameters.rs`, `address_cases.txt`. First to run: `cargo check --workspace --tests`, then cobaltite-cli `call_cases`, `address_beside_parameters`, `unspecified`, `graph_cases`, `compile` (cics-call-address-*), cobaltite-interp `cics_options`, `entries`, cobaltite-rules `unspecified`, `manual_pages`.

Before loop 2: on main 6ca964923 with the corrections of reviews 1 and 2, not committed. This state is NOT compiled and NOT run; the 128 cases passed only before the review, on cf24bf574. Waits for a machine.

## Added by the review of T0869

Defect 10 is a defect (review B). Rows 009 010 103 105 109 145 146 147 are allowed by the pages. The callee that reads RETURN-CODE as argument (review F).
- 2026-12-29 16:55 pm: no code yet; after T0885 is in main.

- 2026-12-29 20:02 pm: table reviewed, go with changes (batch297/t0886-review-table.md). Decided: a name twice is refused before the run where the two storages are known to differ, else at the CALL; a contained MF program has its own RETURN-CODE with the rules which hold for a separate program (HRLHLHCLANU020 speaks of a program, and a contained one is a program), told in the guide; CHAIN is T1134.
- 2026-12-29 21:15 pm: for 2026-12-30: base is main 6ca964923; patch of the work batch297/t0886/work-2045.patch (on cf24bf574). Then the remaining tests of tests-for.py, one commit, review.
- 2026-12-29 21:13 pm: code is reviewed by reading tonight, before the remaining tests.

## Review 1 (RETURN)

T0886 code review (reading only, uncommitted work on cf24bf574): **RETURN**. "296" = I ran the program with `cobaltite.296`. What the new code does is traced by reading, not run.

Confirmed (R = /home/demo/Workspaces/koopa-rs-t0886-call-forms, programs in /tmp/claude-1000/s/124976812947/scratchpad/t886r):
1. **Valid CICS programs stop (IBM and MF; run and compiled).** `cics_header` puts DFHCOMMAREA first in `parameters`, but `Takes.numbers` follows the written header. `taken` (R/crates/cobaltite-ir/src/taking.rs:113-125) therefore reorders the arguments before `without_eib` / `cics_called` drop the EIB.
   - `cics1.cbl`: callee has DFHCOMMAREA in LINKAGE and `USING A`; `CALL 'SUBC' USING DFHEIBLK DFHEIBLK X`. 296: `A=abc`, `BACK new`. New: argument 1 becomes OMITTED, so "has to be called with DFHEIBLK and DFHCOMMAREA first".
   - `USING A DFHCOMMAREA` fails the same way when the second argument is a real commarea. `USING DFHCOMMAREA A` and a header without USING are fine.
   - Neither header has a test. Correct it by numbering after the EIB is dropped, or by leaving CICS callees positional.
2. **ENTRY without USING in an MF CICS program stops in run** (`ce.cbl`; 296 shows S, E). `call_entry` (R/crates/cobaltite-interp/src/entries.rs:54) now goes through `parameters_for` and `without_eib`, which wants two arguments. Before, it passed none. No test.
3. **The same storage is not known as such: two records of one FD as parameters (MF).** `redefined_record` (taking.rs:241) follows only `.redefines`, but records of one file share storage through `file_records` (lower.rs, `storage`). `fd2.cbl`: `USING R1 R2`, `CALL "S" USING "abc" "123"`, 296 shows `123123`; the new code still does, without UCA067, so "abc" is lost without a word. Files sharing one record area go the same way (`areas`). Needs a row and a test.
4. **Compiled programs refuse `unguaranteed` only after earlier output.** `asks_for_storages` (R/crates/cobaltite-llvm/src/emit/entries.rs:38-48) uses `fail` at the CALL even if `is_known`. A DISPLAY before the CALL is printed first. UCA018 with a literal uses `self.refuse` when compiling (emit.rs:4134-4138); do the same here. docs/using/calls.md says "`compile` … refuse the level", but the test in unspecified.rs asserts that compile succeeds, and sees no output only because the CALL is the first statement.
5. **OMITTED counts as known to differ from any item** (taking.rs:70). `gdyn.cbl`: W got P OMITTED and does `CALL "S" USING P OMITTED`, S has `USING A A`. Both are omitted; 296 runs, new refuses before the run. An item of the linkage section has to give `None` there.
6. **CALL PROGRAM: effect not told and not tested outside MF.** 296 runs it as a plain CALL for IBM and GC (`cp.cbl`: `IN S`, `BACK`); now refused. The guide (en, zh, ja) has only the MF message, and does not say that it ran before. CALLS-1020 is `ok` for MF, IBM, GC and a name in an item, but calls-1020 has only MF with a literal. The IBM, GC and "does not come back" texts are in no test (CALLS-1023 is `no-test`).
7. **Other refusals whose words are in no test:** ENTRY with another call convention than the header (ir/src/entries.rs:69; mfunit.md claims it in three languages), and in java/src/repeated.rs the CALL by a name in an item and "only the run tells". CALLS-929 (IBM function) is `no-test` too, though its refusal is new.

Doubts:
- `entry_names.remove` (ir/src/entries.rs:72): a second lowering of the same ENTRY would drop it silently (`None => return Ok(())`). I found no case; an internal error would be safer.
- CALLS-969 to 971 (RETURN-CODE after a CBL_ routine, ENTCOBOL/OS390, graph with two registers) are `no-test`, though the review of the table asked for the first two and return_code.rs changed the graph.

No fault found: RETURN-CODE of contained programs in run, compiled and Java (read; GIVING, STOP RUN, CANCEL, INITIAL, GLOBAL declarative have cases), one name twice in CALL USING, A or B alone in USING, STICKY-LINKAGE, IBM last argument. en, zh and ja agree in what I read (guide, points, compatibility, mfunit). No comparison with vendor compilers.
Scores: none, all of 1 to 7 belong in this task. 1 to 3 first.
Not checked: tests not run, nothing compiled; the evidence text and the 2600 lines of call_cases.txt only by sample.
Proposed for `cases.md`: "A list reordered by parameter number: who else counts these arguments by position (EIB and COMMAREA, RETURNING first, OMITTED lists)?" and "Same storage: REDEFINES, records of one FD, SAME RECORD AREA."

## Review 2 (RETURN)

T0886 second review (by reading; "296" = I ran it with `cobaltite.296`; nothing compiled): **RETURN**, for two small effects of the corrections. All seven points and both doubts are met.
R = /home/demo/Workspaces/koopa-rs-t0886-call-forms; programs in /tmp/claude-1000/s/124976812947/scratchpad/t886r.
Met: 1 and 2 (names in the order of the parameters, EIB taken off before `taken`, an ENTRY gets neither), 3 (`first_with_storage`), 4 (`refuse` when compiling), 5 (`may_be_omitted`; run and compiled compare null alike), 6, 7; internal error for an unread ENTRY; CALLS-969 to 971 have cases.
1. **New refusal also stops IBM programs, with Micro Focus pages only.** `addressed_beside_parameters` (R/crates/cobaltite-ir/src/taking.rs:295, called at lower.rs:713) has no check of the dialect. `adr2.cbl` (`USING B C`, B REDEFINES A, `SET ADDRESS OF A TO ADDRESS OF C`) shows `A 123 B 123` with 296, for MF and for IBM; both are refused now. For MF it is row CALLS-946, tested and told in the guide.
   - For IBM there is no row, no test and no IBM page. The guide has it only in the Micro Focus list (docs/using/calls.md:412; zh and ja :423), and the message cites HRLHLHPDF307. Enterprise COBOL 6.4 LR p. 264 allows use of an operand of SET ADDRESS and of what redefines it.
   - Either limit it to MF, or add the IBM row, page, test and guide line.
2. **New CICS refusal, untold and untested.** `no_repeated_names` (taking.rs:256) now adds DFHCOMMAREA where the header does not name it. `cics5.cbl` (`01 A REDEFINES DFHCOMMAREA`, `USING A`, `CALL 'SUBC' USING DFHEIBLK X`) shows `A=abc`, `BACK new` with 296 for IBM and MF; refused now. The refusal can be right, as the translator puts DFHCOMMAREA before A. But no test reaches this branch (entries.rs has only `USING DFHCOMMAREA A A`), and the guide does not name who is affected or the remedy (`USING DFHCOMMAREA`, or no USING).
No third review needed: the PM can check these two in the diff. The first compile and run have to cover the CICS programs `cics-call-headers-*` and `cics-call-entry-mf`, CALLS-1047 to 1049 compiled, and CALLS-1043 in Java (`areas.with`), which I could only read.
- 2026-12-29 21:50 pm: both corrections of review 2 read in the diff: accepted. No more review; the compile and the cases of 2026-12-30 decide.
- 2026-12-29 22:20 pm: joined with the other written tasks of batch 297 in refs/join297/1 (../koopa-rs-join297); list ~/.cobaltite/patches/batch297.md. Corrections after the first compile go on that tree.

## Review 3 (RETURN)

T0886 round 3, refs/join297/3 (7a0f8e395) and the tip b2e5eb195. By reading only. Programs were tried only with `cobaltite.296`, which lacks the new code.

**(1) Design and case table: RETURN. (2) Code: RETURN.**

Both points of round 2 are met: IBM `SET ADDRESS OF A` (CALLS-1059 to 1061, p. 264) and the CICS refusal (CALLS-1062, 1063), each with test and guide. The joined commit has exactly the lines of after-review-2.patch. I found no fault in the run/compiled path of `redefining_parameter`, and no conflict with the later joins (t0913, t1017).

**Code**
1. Wrong result without a word: Java, IBM, `USING B C`, B REDEFINES A, **B a group**. Traced, not run.
   - Cause: crates/cobaltite-java/src/calls.rs:535-560 (`interface`) takes the first item only for an accessor, so for a group the field is the view `b`. `Based.record` is now B, so `tell_addresses` (~:2395-2465) emits `b.pointTo(..)`, which moves the view and not `aArea`.
   - Effect: before SET, A has no address (`run` shows the argument). After `SET ADDRESS OF A TO ADDRESS OF C`, B still shows the old argument. /tmp/claude-1000/s/124976812947/scratchpad/t886r/g2.cbl should give `123412`; Java would give `1234ab`. Java of 296 stopped with "a record is used, but it has no address".
   - CALLS-1059 and 1060 say java `yes`, but have only elementary items.
2. Java, `SET Q TO ADDRESS OF A` in the same program (g3.cbl, g5.cbl): pointers.rs:46-52 and 240-275 look for A, but `based_records()` has only B. It is refused with "the address of A, a parameter … which Java has as a copy", though `run` executes it. The same lookup is at pointers.rs:216 and :445, texts.rs:279, areas.rs:806. Remedy for both: map records to the first item everywhere, or refuse in Java with a row and its own text.
3. crates/cobaltite-ir/src/taking.rs `redefining_parameter` counts every use of ADDRESS OF A, also a mere read. Design and p. 264 name only the operand of SET ADDRESS OF (and ALLOCATE, BY REFERENCE ADDRESS OF). A program that only reads the address makes A usable, against CALLS-938. Decide it in the design, then align the code.

**Design and table**
4. Rows missing, each with run, compiled and Java: B a group (the usual redefinition); ADDRESS OF A only read; a further item D redefining A; A passed on by CALL after SET ADDRESS OF (g4.cbl, g6.cbl).
5. Missed before: design/calls.md, row `USING R1 R2` (two records of one FD), says "not looked at" for IBM and GnuCOBOL. 296 refuses both: "R1 is not in the LINKAGE SECTION" (fd2.cbl). Fill the cells with evidence, and add rows and tests.
6. Nit: design/calls.md "The EIB is dropped before `taken`" holds for run; compiled calls `taken` first. No effect on results.

**Outside the task, for found.md (I found neither there; scores C/M/R/G/U are my suggestion)**
- CALLS-1031, IBM `SET C1 TO FALSE C2 TO TRUE` is accepted and runs: 4/1/2/0/2.
- CALLS-933, `check` gives no warning: 2/1/6/0/6.

To pass: correct 1 to 3, add the rows of 4 and 5 with tests, and run the group case in Java.

## Cause of the returns (pm, 2026-12-29 23:07)

The table had one kind of data (elementary items), and Java finds the record of a parameter in at least five places, each for itself. So the design names ONE function that maps a parameter or any item to its record, used by every place, and the rows cross: kind of item (elementary, group, table) × use (SET ADDRESS OF, ADDRESS OF read, passed on, further redefinition) × run, compiled, Java.

## Review 4 (RETURN)

T0886 round 4, design and rows only (round4/design.patch). By reading; small programs tried with `cobaltite.296`, which lacks the new code.

**Verdict: RETURN.** `Based.records` with `gives_address` is the right design, and it answers my points 1 to 5 of round 3. To change:

1. **CALLS-1145 (your question): the design is not enough.** It has only a "Not yet" sentence and one row.
   - The refusal is crates/cobaltite-ir/src/pointers.rs:193, for every dialect. Micro Focus also allows any level 01 or 77 of the LINKAGE SECTION (HRLHLHPDFC03, format 3 and 4), with no word against REDEFINES, so MF needs its own decision and row. GnuCOBOL can be measured.
   - `redefining_parameter` leaves out the use of B itself (`i != only`), so the design must say when B alone makes the area based.
   - Rows needed for SET ADDRESS OF B: B the parameter; A the parameter; both; two redefining parameters; neither; then ALLOCATE B and BY REFERENCE ADDRESS OF B; run, compiled, Java; one graph row. With only B set, A itself stays refused (p. 264: B's object is not made usable by B).

2. **CALLS-1141 (MF): no page says so.** HRLHLHPDFC03 says only that the storage of identifier-1 is then at the new address. HRLHLHPDF307 does not bear on it, as A and B are both in USING. CALLS-1144 cites the same HRLHLHPDFC03 for "B is where A is".
   - Source must read "ours: no page tells it". Make it a point of the policy (default and non-default level tested), or say why it is a fixed refusal.
   - It stops a program that runs: `CALL "S" USING X X Y`, header `USING A B C`, shows `abcdabcd`, `12341234` in 296, for MF and IBM (/tmp/claude-1000/s/124976812947/scratchpad/t886r/m1.cbl). The design must name it as affected; docs/using (en, zh, ja) must follow with the code.

3. **CALLS-1140, 1142 (IBM) contradict the page they rest on.** If the 3.2 sentence (one register for records which redefine each other) settles 1123, 1124 and 1139, then SET ADDRESS OF A moves B too, at least with one argument for both. 1140 cites that page and says no page tells it. The table also gives A "its own argument" on a read, but 1142 has one argument only. Decide `USING A B` with two arguments and `IF ADDRESS OF A = ADDRESS OF B`: one register (p. 11) or two (p. 261), or refused as 1139. Add the row.

4. **May 3.2 LR p. 11 settle the mere read for 6.4? Yes, as support, not alone.** Our rule allows an older book where the later is silent, and 6.4 p. 19 is silent. Lead with 6.4 itself: REDEFINES describes "the same computer storage area" (p. 225), and ADDRESS OF identifier-7 is the address of the item, any LINKAGE item (p. 443). Cite the old book with number and year: SC27-1408-01, September 2002. This holds for one redefining parameter; see 3 for the rest.

5. **The table of places is not complete.** For run and compiled I found no lookup missing. Java:
   - `shared_parameter_area` (crates/cobaltite-java/src/pointers.rs:64-73) compares the parameter's item with the first item of the area. It does not use `Based`, so removing the field will not show it. Confirmed with 296: IBM, `USING B`, B a group redefining A, no address used in S, `CALL "T" USING B`, T takes ADDRESS OF its parameter. `run` works; Java refuses "the address of B, a parameter of the program, which Java has as a copy" (p1.cbl; without the REDEFINES, p2.cbl, it translates). Add the place and a row; CALLS-1130 does not say that T uses the address.
   - `tell_addresses` has a second lookup, by the record of the caller's argument (calls.rs:2459-2460), and `check_have_storage` one for the name (pointers.rs:218). The table names only the callee's side and the set. Add a row: S passes A on to a T which uses ADDRESS OF its parameter.

6. **CALLS-1148 and "check and lint do not lower a program" are wrong as written.** `check --json --for run,compile,java` does report such refusals (seen with m2.cbl; docs/using/json.md). Limit the sentence to check without `--for` and lint, and add the row with `--for`.

7. **Smaller rows:** SET ADDRESS OF A TO NULL, then B used; INVOKE BY REFERENCE ADDRESS OF A (in `gives_address`, no row); CALLS-1133 must give the exact message, with the name it shows for A and for B, as `Based.name` is one name for both.

The FD cells (CALLS-1146, 1147) and the EIB sentence are settled. I did not re-measure cobc for 1147. DFL-810 fits the graph code as read (`storage_root`).

## Cause of the returns (pm, 2026-12-29 23:17)

Two causes: the PM added SET ADDRESS OF B (CALLS-1145) to a design that was finished (now T1140), and new refusals rest on pages that do not say them. Decided:
- Two parameters that lie on one another by REDEFINES (`USING A B`), and the address of one is set or read: no page tells it for MF, and the IBM books contradict each other (one register, 3.2 LR p. 11; two arguments, 6.4 p. 261). ONE point of the policy for all of these (rows 1139 to 1144), refused by default, tested at the default and at `unguaranteed`; the guide names the programs that run today and stop.
- One redefining parameter alone: as designed; lead with 6.4 (pp. 225, 443), the 2002 book as support.

## Review 5 (RETURN)

T0886 round 5, design and rows only (round5/design.patch). By reading; programs tried with `cobaltite.296`, which lacks the new code. Programs are in /tmp/claude-1000/s/124976812947/scratchpad/t886r/.

**Verdict: RETURN**, for points 1 to 4. My seven points of round 4 are met (SET ADDRESS OF B by moving it to T1140).

**Your questions**
- **MF `USING B` alone in UCA078: no.** See 1.
- **BY REFERENCE ADDRESS OF A and the CICS options refused at `unguaranteed` (1161): acceptable.** It is loud, named as "not yet" with its reason, and the affected programs are named. Its message is not settled, see 3.
- **Are the programs that stop named?** Yes for the groups I could think of, except the one in 2 (LENGTH).
- **Does the refusal ask what is certain?** Programs which use no address still run (CALLS-1163). Two kinds of certain programs would still stop, see 2.

**To change**
1. **CALLS-946, 1143, 1160: Micro Focus settles this as IBM does** (missed before: I let 946 pass in earlier rounds).
   - The design takes the IBM case as settled by two facts: REDEFINES describes one storage area (p. 225), and ADDRESS OF is the address of the item (p. 443). Micro Focus says both. HRLHLHPDF40K: "allows the same computer storage area to be described by different data description entries". HRLHLHPDFC03: after SET, "the area of storage referenced by identifier-1 is located at the address".
   - CALLS-1144 already uses these two pages to say, for MF, that B is where A is. HRLHLHPDF307 begins with "Except as described in the topic The SET Statement", so it does not forbid A after a SET.
   - So MF with one redefining parameter should run as IBM does, and UCA078 is only for two or more parameters. Otherwise the design must name the page that makes MF differ. The evidence paragraph ("Neither tells whether the parameter goes with it") needs HRLHLHPDF40K. For MF, decide also A used as data where its address is only read (the MF twin of CALLS-1125).

2. **UCA078 also refuses programs whose result is certain, and which run in 296:**
   - q4.cbl, IBM and MF: `USING A B C`, `SET ADDRESS OF A TO ADDRESS OF C`, `DISPLAY A`, B never named after the header. It shows `1234`, whichever reading holds. For a SET, count the point only if another record of that storage, or its address, is used too.
   - q2.cbl, IBM: `FUNCTION LENGTH(ADDRESS OF A)` shows `04`. It needs no address, so it should not count.
   - Add a row for each, or say in the design why they are refused and name them as affected.

3. **CALLS-1161 against the table.** The table and the first "affected" bullet give the point UCA078 for BY REFERENCE ADDRESS OF A and EXEC CICS; row 1161 says "refused at each level: not yet". At the default a message with UCA078 would send the user to `unguaranteed`, where the program is refused again. Give these forms their own text at both levels, put the exact text in the row, and correct the table and the advice "Accept the point".

4. **Rows missing**
   - The commonest valid look-alike: `USING A C`, B REDEFINES A is no parameter, `SET ADDRESS OF A`, A and B shown. q6.cbl shows `12341234` for IBM and MF in 296. The same for CICS with `ADDRESS OF DFHCOMMAREA` read and an item which redefines it. The table of uses has no column for it either.
   - A contained program which uses the address of a GLOBAL A of the outer one: `addressed` counts uses in any program, while the text says "a program sets or reads".

**Nit:** CALLS-1163 has `read` for Java though Java refuses the header; CALLS-935 has `no` there.

**Checked, no fault found:** the table of places (all three Java lookups added); the IBM conflict for two parameters (3.2 p. 11 against 6.4 p. 261) as reason for a point; the values at `unguaranteed` in 1155 to 1159; UCA067 and UCA078 asked each for itself (1162); "Java refuses the header", also for `USING B C` (crates/cobaltite-java/src/repeated.rs:29); 1148 and 1149. UCA078 is free: T1009 has 069 to 077.

## Cause of the third return (pm, 2026-12-29 23:24)

The PM's own decision ("one point for all of these") was too wide. Now: UCA078 counts only where the readings of the pages give different results: two or more parameters of one storage AND another record of that storage, or its address, is used too. One redefining parameter runs for Micro Focus as for IBM (HRLHLHPDF40K, HRLHLHPDFC03). LENGTH OF or FUNCTION LENGTH of an address does not count.

## Review 6 (RETURN)

T0886 round 6, design and rows only (round6/design.patch). By reading; programs tried with `cobaltite.296`, which lacks the new code. They are in /tmp/claude-1000/s/124976812947/scratchpad/t886r/.

**Verdict: RETURN**, for points 1 to 4. The four points of round 5 are answered, and the narrower UCA078 is right.

**Your questions**
- **CALLS-1176 (MF): right.** HRLHLHPDF307 lets only operands of USING, and what is below them, be referenced. The design quotes the page wrongly, see 5.
- **CALLS-1164 (ENTRY): keeping it in the point is right for MF**, as the design has no flow by entry point. The row is not right yet, see 2.
- **Certain programs still refused: yes, three kinds**, see 2 and 3. All come from not looking at the order. That is acceptable if the design and the guide name them.

**To change**
1. **A form that sets the address is missing (missed before): MF `CALL "T" RETURNING ADDRESS OF A`, or GIVING** (HRLHLHPDF804, CALLS-096; crates/cobaltite-ir/src/calls.rs:972).
   - `gives_address` names for CALL only BY REFERENCE ADDRESS OF. Built like that, A counts as only read, and its use as data is refused.
   - r1.cbl (`USING B`, B REDEFINES A, `CALL "T" RETURNING ADDRESS OF A`, `DISPLAY A B`) runs today and shows `wwwwwwww`.
   - Add it to `gives_address` and to the table of uses, with rows for one parameter and for two. One address comes back, so it can behave as SET does and belong to UCA078, not to the text of CALLS-1161.
   - MF INVOKE with BY REFERENCE ADDRESS OF A is valid too (HRLHLHPDF90D), but only the IBM refusal has a row (CALLS-1153). Add the MF row: runs, or refused with its text.

2. **CALLS-1164**
   - It says "IBM, MF", but ENTRY with USING is refused for IBM in any case (CALLS-1018, design/calls.md "IBM and GnuCOBOL: `ENTRY` is not executed"). IBM would not show UCA078 there. Make the row MF only.
   - The usual program has a certain result and is refused: after the header only A is used and set; after `ENTRY "E" USING B C` only B is used (e1.cbl). Without STICKY-LINKAGE each call gives its own argument. 296 refuses ENTRY with USING, so nothing that runs today stops, but the design and the guide must name it.
   - The advice "take one of them out of USING" does not help there; "accept the point" does. Add a row for this program at `unguaranteed` (both calls, with and without STICKY-LINKAGE"1").

3. **Affected programs are not all named**
   - The first bullet says "and another of the parameters used". CALLS-1139 is refused with none used: `USING B C`, both redefine A, ADDRESS OF A only read.
   - By the same rule e2.cbl is refused: `SET ADDRESS OF A TO ADDRESS OF W`, then `SET Q TO ADDRESS OF A`, B and C never named. It is certain and shows `wwwwwwww` today, for IBM and MF. Do not count a read of A where only A is set and used, or name it as affected; add the row.
   - Name also the program whose B is used only before the SET.

4. **CALLS-1166, 1167 and 1177: "each reading gives the same" is not shown**
   - CALLS-1166 has one argument for A and B. For IBM, `USING A B C` with two arguments and only A named is accepted without a warning too. Under one register (3.2, p. 11) ADDRESS OF A could be at B's argument. Add the case with two arguments; the reason is 6.4 p. 443, the address of the item itself.
   - CALLS-1167 has only `USING A B C`. With `USING B C`, both redefining A, BY REFERENCE ADDRESS OF A also hands T the present address, which is open as in CALLS-1139. Decide it and add the row.
   - CALLS-1177, second half (DISPLAY A before the SET): the readings differ, since A is at one argument or the other. Ending the run is acceptable, but the source has to say that it is open.

5. **Quote of HRLHLHPDF307, in the design and in the evidence.** "Except as described in the topic The SET Statement" belongs to the sentence which says when the Linkage Section is meaningful. The sentence on which items may be referenced has no exception. The conclusion can stay, resting on HRLHLHPDFC03 for the item that SET names; quote the two sentences apart. My round 5 report had the same error.

**Checked, no fault found:** the rows for one parameter (946, 1143, 1160, 1171, 1172, 1175, 1179); lengths (1168 to 1170); GLOBAL (1174); what counts as used (1178); to which parameter a further item D belongs (1142); the text of 1161; the CICS row 1173.

## Decision after the fourth return (pm, 2026-12-29 23:30)

Two or more parameters of one storage are rare, and each round finds a finer case. The rule of UCA078 is NOT made finer any more: it does not look at the order of statements. What it refuses although the result is certain is named in the design and the guide by kind (address set and only that item used; a read of the address after a SET of the same item; another parameter used only before the SET; ENTRY), with `unguaranteed` as the way out, one row for each kind. To correct are only: CALL RETURNING or GIVING ADDRESS OF and INVOKE (new uses, one and two parameters), the row 1164 (MF only), 1166, 1167 and 1177, and the quotation of HRLHLHPDF307.

## Review 7 (RETURN)

T0886 round 7, design review (round7/design.patch; the worktree has the same). By reading; error texts tried with `cobaltite.296`.

**Verdict: RETURN**, only for two gaps which would make the coder ask or guess. The rules, pages and results are settled. I ask for no finer rule.

**To change (both in design/calls.md, section UCA078)**

1. **It is not said which records share which `Based` when two or more parameters have one storage, nor how one SET reaches all of them.** `Based.records` is described for one parameter only. Open for the coder:
   - `storage` (crates/cobaltite-ir/src/lower.rs:1580-1620) makes a parameter a based record only if its own address is used. With `USING A B` and only `SET ADDRESS OF A`, B stays `Area::Parameter` and has no pointer to move, but CALLS-1156 needs it to move.
   - A which is no parameter (`USING B C`) needs two places. Where the point does not count, it has a record of its own without a number (CALLS-1177, 1253, 1263, 1264: "A is used, but it has no address"). Where UCA078 is accepted, it shares that of C (CALLS-1159, 1258).
   - `Operation::Point` and `Allocate` have a list `to`, but `Returning::Item` (crates/cobaltite-ir/src/lib.rs:964) has one place. CALLS-1252 needs the address in every pointer after the CALL.

   A table like this would do; the author should check it against the code:

   | Case | Based records | A statement which gives an address |
   | --- | --- | --- |
   | One parameter | one, with all records of the storage and its number | sets its pointer |
   | Several, the point does not count | each parameter with what belongs to it; A which belongs to none: its own, without a number | sets the pointer of the item named |
   | Several, UCA078 accepted | each parameter based, also if its own address is not used; A which belongs to none: in that of the last parameter | sets all pointers: list `to`; for CALL RETURNING the pointer which comes back, then a `Point` to the others |

   Say also that the SET in a contained program (CALLS-1174 at `unguaranteed`) sets all pointers of the outer one.

2. **The text of UCA078 is missing.** The rows say only "names the item and the parameters". Tests compare messages and the guide quotes them. Give the exact text which goes to `decide`, as CALLS-1161 has it, for `USING A B` and for `USING B C`, and the warning at `unguaranteed`. Say where it points (the statement or the item), and that it comes once for each storage.

**Nits, no new round needed for them**
- CALLS-1259 for MF: with two different arguments at `unguaranteed`, UCA067 is asked too. Say "one argument for A and B", or accept both points.
- "Refused though the result is certain ... `unguaranteed` as the way out" does not hold for BY REFERENCE ADDRESS OF A and EXEC CICS (CALLS-1161). Add half a sentence.

**Read and in order**
- CALLS-1250 to 1264, 1164 (now MF only), 1166, 1167, 1177, 1264 as a row of its own, and the four kinds of certain programs.
- CALLS-1254: the text for RETURNING and GIVING is what 296 says for IBM; p. 323 names identifier-5 as a data item of the DATA DIVISION.
- CALLS-1255: "not yet" is told openly. I did not confirm its exact text, as my MF test program stopped earlier.
- HRLHLHPDF307: the two sentences are now quoted apart, in the design and in the evidence.
- The table of uses agrees with the rows; no row id is there twice.
- The table of places for Java can be coded from as it stands.

## Review 8 (PASS)

T0886 round 8, design review of what changed since round 7 (round8/design.patch; the worktree has the same). By reading; a few statements tried with `cobaltite.296`.

**Verdict: PASS.** Both gaps and both nits of round 7 are closed. The code can be written from these pages.

**Checked against the code**
- **One warning for the program: true, and the rows say it.** `decide_telling` (crates/cobaltite-ir/src/lower.rs:1273-1284) keeps one notice for each code, for each lowered program. CALLS-1266 has two refusals at the default and one warning at `unguaranteed`; the design says the same.
- **Texts:** the registry part and the warning have the form of `refusal_text` and `notice_text` (crates/cobaltite-rules/src/unspecified.rs:472-496).
- **Order:** `storage` runs after the names of the header and of ENTRY are known (lower.rs:708-712), so the point can be decided just before it.
- **Based records:** the table answers my three questions: B based though its own address is not used, A in two places, and all pointers set. That A comes before its parameters fits the loop of `storage`.
- **One address for all pointers:** `run` and compiled programs find it once for a `Point` and then set the list (crates/cobaltite-interp/src/pointers.rs:195, crates/cobaltite-llvm/src/emit.rs:2605).
- **`registers_of` in three places is enough.** The other ways to set ADDRESS OF an item stop before the run in 296, for IBM and Micro Focus: SET ... UP BY, MOVE, INITIALIZE, and ALLOCATE ... RETURNING ADDRESS OF.
- **CALL RETURNING:** the block `then` is where `call` puts its check today (crates/cobaltite-ir/src/calls.rs:925-931).
- **CALLS-1265 and 1266:** the results follow from the rules. No row id is there twice.

**Notes for the coder, no new round**
1. `call` has one slot, `returned`, which can already hold the store of a prototyped RETURNING (calls.rs:907-918). If both can occur, the `Point` to the other pointers must come after that store, not first in the block; otherwise it copies the old address.
2. "Else it stays `Area::Parameter`" leaves out STICKY-LINKAGE: today it makes parameters based as well (`keeps_all_links`, `keeps_at_entries` in `storage`). Keep that condition.

## Review 9 (RETURN)

T0886 code review, by reading; old behaviour tried with `cobaltite.296`. Paths are in /home/demo/Workspaces/koopa-rs-t0886-call-forms.
**Verdict: RETURN.** Point 1 goes to the design, points 2 and 3 are small. I found no compile error.
1. **STICKY-LINKAGE"1" (your question 1): the page does not demand the stop. The code follows the design, and the design is wrong.** HRCDRHCDIR6S: with "1" only the items in the USING of the program called lose their link, "other linkage items keep the previous link". A is not in USING. One pointer with B's number (`crates/cobaltite-ir/src/lower.rs:1590-1613`, `crates/cobaltite-interp/src/pointers.rs:123`) drops A's link.
   - Second CALL without arguments, `DISPLAY A`: 296 shows 1234 as the page says; by the code it now stops with "B is used, but it has no address".
   - Worse: second CALL `USING X Y`, no new SET, `DISPLAY A`: 296 shows 1234; by the code it shows abcd without a word.
   - For B alone the stop is right (296 showed 1234 there). CALLS-1179 does list the stop, but its cases show `A B` together, so B hides A. CALLS-991 already keeps an item that is not in USING.
   - The design must decide between this page and "one storage" (HRLHLHPDF40K): A keeps its link, or a refusal or point; not a silent value. It needs rows for A alone, B alone, and a second CALL with and without arguments, then the STICKY paragraph of docs/using/calls.md (en, zh, ja) and the list of affected programs in design/calls.md.
2. **`crates/cobaltite-ir/src/lower.rs:3261` (`place_by_items`) does not ask `is_only_asked_for`;** lines 3247 and 3385 do. Micro Focus with NOODOSLIDE: `USING B`, ADDRESS OF A only read, A a group with items after an OCCURS DEPENDING ON, `JSON GENERATE ... FROM A` (`markup.rs:1025`, `1259`). A is taken as data, where CALLS-1176 refuses it. The design names only "the two places", so correct it there too, with a case.
3. **design/cases/calls.tsv:994 and 1020 (CALLS-1167, 1263) still have the EXEC CICS halves and `defect`.** Your decision is not carried out. Take them out also at design/calls.md:105 and 154, then mark the rows `ok`.

**Your question 2, `one_storage.rs`:** SET, ALLOCATE and CALL RETURNING/GIVING set all pointers through `registers_of`. BY REFERENCE ADDRESS OF, also to library routines, and EXEC CICS options are refused at each level where they count. A POINTER in a group only reads. INVOKE keeps its own refusal. SET UP BY, FREE and CHAIN set nothing here. No place is missing except point 2.
**Compile errors (question 3):** I checked imports, moves, borrows, match arms, the removed `record` field and the new test files. Only the compiler can confirm this.
**Doubt, no change asked:** the CICS text of CALLS-1161 always comes beside "a name more than once after USING ... in a program for CICS", so a user sees two messages.
**In order:** each row except 1145 (not yet) names a test, and each case id fits its row. UCA078 is tested at the default and at `unguaranteed` in its place, before anything runs. CALLS-1161/1262 are tested at both levels. Run, compiled and Java use the same `records`. The guide agrees in en, zh and ja, and its example is tested. No comparison with vendor compilers. Apart from point 1, I found no program right today that stops without the guide naming it.
**Proposed line for cases.md:** "Two items made one storage: does a directive or page treat them differently (in USING or not), and does a test use each one alone?"

## Review 10 (RETURN)

T0886 code review, round 2, by reading. Old behaviour tried with `cobaltite.296`; the new behaviour comes from the code and the logs. Tree: /home/demo/Workspaces/koopa-rs-t0886-call-forms
**Verdict: RETURN.** Point 1 is docs only, point 2 is test only. I found no defect in the product code.
1. **The guide on STICKY-LINKAGE is false for the usual idiom** (docs/using/calls.md:499-504; zh and ja have the same rows and paragraph). The row "gives A an address, and uses only B" says the program runs. The code (`used_but_set`, crates/cobaltite-ir/src/one_storage.rs:298) and design/calls.md ("its address is read or passed BY REFERENCE") count reading or passing the address of A as a use of A.
   - These two run in 296 and get UCA078 now: `IF ADDRESS OF A = NULL SET ADDRESS OF A TO ADDRESS OF C END-IF DISPLAY B`, and `CALL "T" USING BY REFERENCE ADDRESS OF A DISPLAY B`.
   - Line 504 says that the NULL test "is false in the first CALL already". By default the program is refused; the sentence holds only with the point accepted.
   - To correct: row 1 "uses B, and A too: as data, or its address is read or passed BY REFERENCE"; row 4 "A is named only where it is set"; line 504 "with the point accepted". Add both programs as cases of CALLS-1271: 1271-used and 1271-passed also show A, so none has B alone as data.
2. **Missed before: the warning of an accepted UCA078 is tested only for `run`.** Rows 1155-1159, 1268 and 1271 promise it, with compiled `yes` (Java too in 1268 and 1271). `fits` in call_cases.rs does not look for it, and address_beside_parameters.rs calls `accepted()` only on `run`. Assert it for `compile` (guide test) and `java` (sticky test).
**The three points of round 1 are closed:** A alone keeps its link (1269, 1274), B alone follows its argument (1270), both used is UCA078 (1267); `place_by_items` asks `is_only_asked_for` (1273); 1167 and 1263 are without EXEC CICS and `ok`.
**Corrections after the takeover: in order.** Names in REDEFINES, RENAMES and OCCURS are no use, DEPENDING ON still is; Java's areas, the field that is no longer private, and the register names are right.
**Loosened checks: neither hides a difference today.** Only Java's runtime has the text "a record is used", but `fits` allows it for all three ways; limiting it to Java is better (no condition). Status 3 is `run` refusing a CALL; MAIN shows "M" first and stdout must be empty, so nothing ran.
**UCA078:** default and `unguaranteed` are reached at its place in all three ways, with nothing printed before the refusal. Unspecified.java differs from the registry only in UAR020/027. I ran the row programs with 296: apart from point 1, the guide names every kind that changed.
**Logs:** call_cases, address_cases and address_beside_parameters are green. The other reds are also in the base logs, except `examples_of_the_guide_on_calls`: not run on the base, it stops at the UCA066 warning you listed. No vendor comparison.
**Proposed line for cases.md:** "A guide table that says 'uses only B': is reading, testing or passing the address of A a use of A? Try the first-CALL test with NULL."

## Review 11 (RETURN)

T0886 unit gate: **RETURN (code, its own tests).** Rows CALLS-1114 to 1179 and 1250 to 1275 are fine: each `yes` is green after its last change (address_cases 128/128 in t4, then the 34 selected of 132 in t7; address_beside_parameters 7/7). Only 1145 has no test (`defect`). No skip shows; passing tests hide "Skipped".
1. **UCA066 and UCA067 are not of the base: T0886 made them** (first in 7a0f8e395 "join297: t0886", absent from main 4df51b4d7). So six reds are its own: four in interp entries.rs, `a_parameter_with_two_storages…` (cli unspecified.rs) and `examples_of_the_guide_on_calls`.
2. **Five of them look for the warning in the wrong place** (by reading). The point is decided at the CALL while the program runs. entries.rs:221 and `accepted` (micro_focus_prototypes.rs:67) ask `cobaltite_rules::unspecified::take_reached()`; ask `cobaltite_interp::reached()` after the run. cli `warnings` (:125) wants `: warning: `, but run prints `warning: UCA066 …` at the start of the line, and does give it.
3. **`names_after_using_which_are_refused` (entries.rs:270):** a FUNCTION-ID with `USING A A` gives "F is not a program", not the text of the test. Compare with the row and decide: the message, or the test.
4. **Run again:** these three files. The guide test stops at its first UCA066, so what follows in it has not run since the change.
**For the join:** four tests of java first_without_parameters are red here and on the base, two with a panic at cobaltite-java/src/numbers.rs:605. Your list lacks them, and they need an owner (the file came with T1118).
- 2026-12-30 05:28 pm: pushed with the second part of batch 297 (cd678f834).
