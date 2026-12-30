---
id: T1127
title: Root 6: the question whether two items share storage is answered in one place (ir shared.rs of T1045)
short: 根源：重叠判断分散在 8 处
state: ready-to-merge
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1127-shared-storage
branch: t1127-shared-storage-code
depends: [T1045, T1126, T1017]
claims: [design/shared-storage.md, design/cases/shared-storage.tsv, design/probes/shared-storage]
progress: 100
batch: 301
---

## Brief

Root and place: ~/.cobaltite/patches/roots.md, no. 6.

## Log
- 2026-12-30 13:56 runtime-engineer: **handed in c9de6c91d**, on 28fa02412. No engine code changed. A reply to each point of selfcheck/T1127-unit-review-2.md:
  - R1, C3: SHS-069 is the row of the refusal, "has CALL; do it in the program", compared in run, compile and Java, for Micro Focus (IBM refuses the function itself). "Function" is out of the list of section 4, and was never in the guide.
  - R2: other-results.md, en, zh, ja: a row for 1b and one for 1a, each with before, now and what to do.
  - R3: SHS-020 has GnuCOBOL, 101 the receiver behind the sender (BYTE-MODE-MOVE), 105 the pointer which nothing takes; 070 is cut to the routine which the table has.
  - R4, C1: LINK and XCTL are out of the sentence of the guide; it says that they go on, and that an address given back leads to the item. SHS-132 LINK and 136 XCTL to itself go on, 133 the address (back.cbl) stops, also with the point accepted.
  - R5: the whole table on c9de6c91d with --nocapture: 167 programs, green, nothing skipped.
  - R6: head of the design. Words of the self-check: SHS-130 proves nothing there; SHS-124, 125 named for b7ad01d3f.
  - C2: SHS-067 has `no` for compiled; LINK to itself is run and its refusal compared. XCTL runs compiled.
  - C4: p. 327 in all titles but those with STRING or UNSTRING; the comment at the LINK test cites CICS TS 5.3, SC34-7402, p. 391.
  - C5: NOTFOUND runs compiled; the copybook is narrowed to run and compiled; the row names tests/sql.rs of cobaltite-java, which includes the test of the interpreter. The precheck still asks about that `yes`: it does not see the include.
  - Rows for CANCEL (SHS-134) and ENTRY (135; Java refuses ENTRY with USING, not yet), both for Micro Focus.
  - Tests: docs tests by local-run.sh 11 of 11; precheck of c9de6c91d against 28fa02412 ok (600 s). Affected: nothing new; other-results.md tells what 1a and 1b changed.
- 2026-12-30 13:23 runtime-engineer: **handed in 28fa02412**, on 1b cfc25d30f: case 83 of it/B301.md. A parameter of WHENEVER ... DO CALL is given away (`given::reachable`).
  - SHS-131: stops with URR061 in run, compiled and Java, for MF and IBM; NOTFOUND, which does not call, and another item go on; accepted: CDEFGHGH and a warning. Its column compiled is settled by a run of the program (`no` was wrong), KEPT from a copybook.
  - Other embedded text: LINK, XCTL and ADDRESS OF were counted; DO PERFORM, GOTO, EXEC SQL CALL and HANDLE give no item. Said in section 4.
  - Tests: storage_given_by_do_call_... in cobaltite-interp and in Java (tests/sql.rs includes that file), the compiled one in compile.rs; precheck of 28fa02412 against cfc25d30f ok (291 s). It asks to look at java `yes` of SHS-131: that is this included test.
  - Affected: as for 1b, now also Pro*COBOL programs whose item comes back by DO CALL; the guide names it (en, zh, ja).
  - Open: remarks and the graph of Micro Focus (`find`) do not have DO CALL, as before.
- 2026-12-30 13:10 runtime-engineer: **code of 1b handed in: cfc25d30f**, on b7ad01d3f (1a after its return), branch t1127-shared-storage-code.
  - Done: what a program gives away (`given::reachable`, `given_storage`) is asked for in the run; Java's `can_touch` follows the arguments of PERFORM. Rows SHS-001 to 013, 020, 066 to 068, 070, 071, 086, 087, 091, 100 to 111, 128 to 130.
  - Tests: the table, 160 programs in three ways, green on cfc25d30f; three_ways of eight case files: 4133 programs, 0 differ, the same 5 refusals as told below; precheck against b7ad01d3f ok in 7 steps (421 s). No program of the tests changed its result by 1b. Controls in one build, two more of it for rows which did not stand at the edge. Golden not run. gate.py proof: whole.
  - Changed after the design pass: the question "one record" of can_touch is taken out, as no program needs it (can_overlap compares the bytes); SHS-130 has two occurrences of one item. Please look at that sentence of section 4.
  - Affected: a program of Micro Focus or IBM which gets its own item back as a parameter or by an address, and has a statement between both, ran on without a word and stops now with URR061. Guide: docs/using/overlapping-operands.md, "An own item which comes back as a parameter" (en, zh, ja), with the remedy, tested; or URR061=unguaranteed.
  - Not run: SHS-055, 056 (graph, unchanged by 1b) stay no-test; EXEC CICS LINK is held by the pair alone (SHS-067), not by a run.
  - Needs: the reviews of b7ad01d3f and cfc25d30f; is compiled SHS-061 (and 125, 127) a task of its own?
- 2026-12-30 12:49 runtime-engineer: **1a after its return handed in: b7ad01d3f** (on the merge 7fb69481d). Points: (1) subscripts of a pair are fields, SHS-124 with VARYING, index-name, AFTER, late pair; (2) two parts of a record at an address ask for it, SHS-125, 126; (3) comment at cbl_ask; U1 reason in design and rows, U2 name compared, U3 guide and today's words pinned (mark `stops`), U4 section 13, SHS-127 (function in a subscript, compiled: defect), sha in tests.log. Tests: 92 programs of the table; call, table and arithmetic cases in three ways: 2269 programs, 0 differ, 1657 in Java; that selection tells 5 refusals which not_yet.tsv lacks (calls-289, 774, 909: the cases expect them, a whole run leaves them out). Precheck b7ad01d3f against 7fb69481d ok (156 s); from b28258295 it would have tested batch 300. Affected: none but what b28258295 told. 1b goes on.
- 2026-12-30 12:39 runtime-engineer: main merged (7fb69481d). 1b written, not committed: stash e80fb394eabdb6f0130ce02341e35a53bb488bd6 (take back with git stash apply); generator of its cases: ~/.cobaltite/scratch-moved/T1127/cases1b.py. The return of 1a goes first.
- 2026-12-30 12:33 runtime-engineer: **code of 1a handed in b28258295**, on design 35fbdc237 (can_touch by record, CALL and pointer; SHS-109 to 111). Rows SHS-058 to 065, 092, 093, 112 to 123, 76 programs in MF and IBM, three ways. CALLS-1225 was a defect of run and is ok. Left as defects: STRING and UNSTRING in Java, COMPUTE of compiled programs after a division by zero (SHS-061).
- 2026-12-30 11:01 runtime-engineer: **design handed in f7890f307** after the return: can_touch follows the arguments of PERFORM (SHS-066, 106 to 108, tried in the three ways), nothing refused; SHS-068 has inv, ivn, ivo; SHS-058 to 060, 065 stay defects of Java. Found: COMPUTE of compiled programs looks for the address of an operand after a division by zero, also without a pair (`cbl_based` does not ask `Ctx::skips`): SHS-061 stays a defect there, not of 1a. No code of 1a yet.
- 2026-12-30 10:46 runtime-engineer: **design handed in 3dabedd48** on t1127-shared-storage-code, no code. That branch is main 01f642d1e with the five design commits: the old branch stands on a join of batch 297 which is not in main. Slices 1 and 2 are five rules: 1a, 1b, 2a, 2b, 2c (section 12). Tried on main with every own item kept for given away: Java stops as run does, but for a section parameter (SHS-066). Logs: ~/.cobaltite/scratch-moved/T1127/.
- 2026-12-30 09:32 runtime-engineer: code of slices 1 and 2 begun: main merged, the design compared with batches 297 and 298. selfcheck/T1127-points.md is not there yet: no code before it.
- 2026-12-30 00:28 Round 4 of the design: slice 1 in 8f1fc9b37 (a pair with a place which is not there is dropped; no turns), slice 2 in 3857a3d90 (SHS-098, 099: LEADING of GnuCOBOL without shared storage).
- 2026-12-30 00:25 Round 3 of the design, commit 554b1a9db: a pair whose places are found is asked at the start, others wait; LEADING measured (10,000 statements with cobc 3.2), a phrase behind LEADING refused where it reads a changed counter. SHS-062, 063 corrected, 092 to 097 new.
- 2026-12-30 00:14 Round 2 of the design: the nine points and the PM's decisions are in the page and the table (SHS-058 to 091). Commit 073bd4e2e. Tried with cobaltite.296 (run, check) and cobc 3.2; Java and compiled only read.
- 2026-12-30 PM: returned; slices 1 and 2 are coded after T1126 and T1017, so the task moves to batch 298.
- 2026-12-29 PM: this task is slices 1 and 2 of design/shared-storage.md; 3 to 8 are T1156. `gives_away` becomes one function for all dialects, made here, used by T1017. DFL-279 is changed in slice 4.
- 2026-12-29 23:59 Loop 1 written: design/shared-storage.md, 57 rows SHS-001 to 057, probes. Commit 1c134e09d. Tried with target/debug/cobaltite.296 (run, Java, check, some graphs) and cobc 3.2; compiled programs and batch 297 only read.

## Time
- 2026-12-30 13:29 → 2026-12-30 13:56 runtime-engineer (return of 28fa02412, 27 min; waits for the pool and the local queue are in it)
- 2026-12-30 13:10 → 2026-12-30 13:23 runtime-engineer (1b: DO CALL of WHENEVER, 13 min; waits for the pool are in it)
- 2026-12-30 12:34 → 2026-12-30 13:10 runtime-engineer (return of 1a, code of 1b, 36 min; waits for the pool are in it)
- 2026-12-30 11:01 → 2026-12-30 12:33 runtime-engineer (design corrected, code of 1a, 94 min; waits for the pool are in it)
- 2026-12-30 09:32 → 2026-12-30 10:46 runtime-engineer (design, round 5, 74 min; the return of T1108 and waits for the pool are in it)
- 2026-12-30 00:27 → 2026-12-30 00:28 runtime-engineer (design, round 4)
- 2026-12-30 00:17 → 2026-12-30 00:25 runtime-engineer (design, round 3)
- 2026-12-30 00:04 → 2026-12-30 00:14 runtime-engineer (design, round 2)
- 2026-12-29 23:26 → 2026-12-29 23:59 runtime-engineer (loop 1, design)

## Result
Loop 1, round 4, for the design review. 99 rows: 52 defect, 44 no-test, 2 ok, 1 unsettled. Slices: section 12 of design/shared-storage.md.

## Notes for others
- PM, for T1142 (I do not write into another task's file): "With CALL in a function, SHS-069 of design/cases/shared-storage.tsv becomes a program which stops with URR061; `function` goes back into the list of section 4 of design/shared-storage.md."
- PM, for found.md: IBM: a program with FUNCTION-ID is refused with "FUNCTION F, which IBM 6.4 does not have, as a function of the user", but the Language Reference of Enterprise COBOL 6.4 has them (chapter 20, FUNCTION-ID paragraph, p. 113): a misleading message at least.
- PM, for found.md: remarks and graph of Micro Focus do not count a parameter of EXEC SQL WHENEVER ... DO CALL as given away (crates/cobaltite-semantics/src/given.rs, `find` and `walk`).
- PM, for found.md: crates/cobaltite-java/src/functions.rs:274 writes an index into a lambda (`Functions.pickedAgain(() -> …)`); whether it can be the variable of a loop, which javac would refuse, is not tried. Found by reading, older than this task.
- PM: /tmp was full at 12:35 (5.9 GB in /tmp/claude-1000, 2.5 MB of it mine): commands lost their output. My scratch is now in ~/.cobaltite/scratch-moved/T1127. Whose the rest is I did not look up, and deleted nothing.
- DFL-279 (graph: SAME AREA of MF is not shared) contradicts the run and HRLHLHPDF20A; it changes with slice 4.
- T1017: `Program::gives_away` should be one function for all dialects, not for MF only; slice 1 needs it.
- T1126: slices 1, 2 and 6 wait for it, slices 2 and 6 change held.rs, and slice 1 needs the checks of Java by operation. Its refusal of GnuCOBOL INSPECT TALLYING stays until slice 2.

## Review 1 (RETURN)

T1127 round 3, diff 073bd4e2e..554b1a9db. Your three points are answered correctly. One new point is left in each slice, both small. Trials: `run` with `target/debug/cobaltite` and cobc 3.2, in `/tmp/claude-1000/s/124976812947/scratchpad/t1127r3`. Compiled and Java only read.
**Slice 1: RETURN, do not give it to a coder yet.** The rule is right: ask at the start what can be found, and `Shares` never reports a place. SHS-062, 063, 092 and 093 are right too.
1. **The waiting pair (`turn`) has no row, and I find no program that reaches it.** It only matters if a place that cannot be found at the start *can* be found at its turn.
   - STRING and UNSTRING hold their subscripts. READ INTO drops a pair whose subscript the record can change (`shared.rs:428`). A receiver numbered by an earlier one is already `Late`. User functions, which could change a place, are still refused.
   - In all rows 058 to 061, 064, 065, 092 and 093 the pair is never asked later. So the flags in `emit.rs`, the Java `boolean`s and the four `shares_late` calls would be code no test can hold (testing.md).
   - Either: "a pair with a place that cannot be found is dropped; the use of the operand reports it", as the page already says for a missing `first` of `Late`. That removes the turn table, the flags and the third exception in the guide. The second form of the place search stays.
   - Or: give a program where a pair is found only at its turn, as a row.
   - Nothing else is open in slice 1. With the first form, only that diff needs a look; coding still waits for T1126 and T1017.
**Slice 2: RETURN.**
2. **The LEADING change also alters programs without shared storage, and has no row for them.** `INSPECT S TALLYING A FOR ALL "aa" B FOR LEADING "a"` on "aaabbb": cobc 1 1, `run` 1 0. REPLACING changes too, which the page does not say: `ALL "aa" BY "xx" LEADING "a" BY "y"` gives xxybbb in cobc, xxabbb in `run`. Add both rows, say it in the text, and name the by-phrase search in `Cobol.java` beside `inspect_by_phrase`. It needs `Changed-results:` lines.
**The new step 3 itself is right:** 4,500 random two-phrase statements (TALLYING and REPLACING; ALL or CHARACTERS, then LEADING or TRAILING; patterns of one and two characters) all match cobc. Refusing a phrase behind LEADING (SHS-096, 097) is justified: `lea3.cbl` and `lead2.cbl` show no single rule.

## Decision of the PM, 2026-12-30 10:48
T1127 is the rules 1a and 1b, each its own commit; 2a, 2b, 2c go to T1156. Branch t1127-shared-storage-code.
- 2026-12-30 14:08 pm: 309255ec1: pages of LINK, XCTL, UNSTRING as asked in round 3; docs tests green.
