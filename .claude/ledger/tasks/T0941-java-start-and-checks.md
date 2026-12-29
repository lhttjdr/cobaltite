---
id: T0941
title: Java starts or goes on where run refuses: parameters of the first program, RETURNING, number checks, EXITPROGRAM, BY VALUE, USE FOR DEBUGGING
short: Java 该拒绝而没拒绝
state: review
priority: high
size: M
estimate_h: 5
owner: runtime-engineer
depends: [T0887]
claims: [crates/cobaltite-java/src/missing.rs, crates/cobaltite-java/src/procedures.rs, crates/cobaltite-java/src/statements.rs, crates/cobaltite-java/src/calls.rs]
worktree: /home/demo/Workspaces/koopa-rs-t0941-java-refusals
branch: t0941-java-refusals
progress: 65
---

## Brief

Defects 1, 2, 3, 7, 13, 14 of the list "## Defects" in `tasks/T0887-*.md` (programs, dialect, both outputs; the number after # finds the program). All of them end with 0 or with other data and say nothing.

Done: each has a row in the case table of its area (form: design/README.md) with a program run in every way that supports it; the line of T0887's list of known differences is removed with each correction; docs in en, zh and ja where they say otherwise.

## Cases

Base 2871c11e6. "expected" is what run says; the source is the page of its rule. Ways: run, compiled, Java.

| # | situation | expected | source |
|---|---|---|---|
| 1 | first program with USING, MOVE/DISPLAY/ADD of the parameter | ends there: "P is used, but the program was called without it"; what is before it is shown | HRLHLHPDF620S001 |
| 2 | the same, parameter in IF, in the second part of AND/OR, in EVALUATE | ends only if that part is evaluated | same |
| 3 | the same, parameter never used, or only in a branch not taken | runs to the end | same |
| 4 | the same, second of two parameters | names the second | same |
| 5 | the same, used where Java has no check (STRING, READ INTO, CALL argument, contained program) | ends as run, or refused before the first statement | same |
| 6 | the same with a description which gives the parameters | runs with them | docs/translation/java.md |
| 7 | the program is called by another one in the source, or by own Java code | unchanged | same |
| 8 | one source with two programs, the first with USING | as 1 | same |
| 9 | IF with nothing to do in both branches, item without a valid number | ends: no valid number | HRLHLHPDF90A |
| 10 | the same with a subscript out of range, and with a condition which cannot fail | ends / no code | same |
| 11 | EXIT PROGRAM alone in IF, first program | as 9 | same |
| 12 | IBM: CALL RETURNING, the called program never sets its item | ends at GOBACK: no valid number | Enterprise COBOL 6.5 LR p. 332 |
| 13 | LINAGE items without a valid number | message of the item, not status 48 | HRLHLHPDF40E |
| 14 | BY VALUE item not described as the parameter; BY VALUE for one BY REFERENCE and the reverse | ends at the CALL; what is before it is shown | HRLHLHPDF804 |
| 15 | the same in a CALL which is not executed, and with ON EXCEPTION | runs on / as run | same |
| 16 | USE FOR DEBUGGING which run refuses | same words, nothing executed | Enterprise COBOL 6.5 LR, DEBUGGING declarative |
| 17 | USE FOR DEBUGGING which run takes | left out, as run without --debugging | same |
| 18 | RETURNING of the first program; EXITPROGRAM | done (2649ae5f0, 247fa695b): check rows only | |

## Time

- 2026-12-29 09:57 → (open) runtime-engineer

## Log

- 10:35 Code, tests (`crates/cobaltite-java/tests/refused_when_run.rs`), rows CALLS-389 to 395 and CTL-190 to 192, docs in three languages are written, uncommitted in the worktree, which also has the uncommitted corrections of T0960. Tests of refused_when_run (7) and micro_focus (144), sql, programs green before RETURNING of an item which was not set was added; that part is not compiled yet. Machine stopped by the coordinator until about 11:40.
- To do then: refused_when_run, java suite, interp, llvm, compile; three_ways full; remove the corrected lines of differences.tsv (131 + 51 + 14 + 2) and give the rest a cause; precheck against the tip of T0960; commit after T0960 (`git reset --mixed <tip of T0960>` in the worktree keeps the files).

- 10:28 Case 18: rows are there with tests in the three ways, defect 2 = TLK-013, defect 7 = GIV-004, GIV-005, GIV-034, GIV-044. No code left to write before a compile. Rows CALLS-389 to 395 and CTL-190 to 192 say "not looked at" for compiled: look at them in the first run.

- 11:08 Review 1 answered, committed as 5185d8ada on 06c4c4e13.
  1, 2: `Step` in missing.rs lists what run does up to the use of a parameter; Java does it first where the argument is missing. The arguments of a CALL are looked at in their order, copies before all. Tests first_of_two_errors_*. CALLS-396, 397.
  3: compile case linage-without-numbers-ibm, CTL-191; guide tells the changed message.
  4: READ INTO, contained program, [[parameters]] (sql.rs), national digits (Java refuses), EXIT PROGRAM GIVING: tests and rows CALLS-391, 398, 399.
  5: the guide tells that the words differ. 6: moved.
  7, 8: rows CALLS-402, 401 and guide, not yet. 9: corrected, main refuses the start (CALLS-400, not yet in the guide's sense).
  Also: comparing two object references read the second one first in run; compiled and Java the first one. Run does now too.
- 11:10 three_ways full on the state before found 13 new lines and 195 which are gone; the lists are changed, and the programs concerned are green in a chosen run. Not run on the commit: three_ways full, the step "tests" of precheck (stopped at 11:10).

## Result

## Notes for others

- With T0942 and the calls tree: `call_one` (a block after `check_return_codes`, a block before "The same storage, which the CALL copies"), `fits`, `find_told` in calls.rs; Cobol.java is not changed.
- LINAGE: run and compiled read LINAGE before FOOTING now (files.rs of interp, emit.rs), as Java does; only the name in the message changes when both are no numbers.

## Review 1 (RETURN)

Verdicts: **T0960 corrections PASS** (all my points answered). **T0941 RETURN**: 1 to 3 are to be corrected, 4 to 6 are small, 7 to 9 are doubts.
Basis: I read both diffs and built nothing. I ran small programs with main's older `target/debug/cobaltite` where marked "ran". By the task files, T0960 still has its last test runs open and the RETURNING-not-set part of T0941 is not compiled, so both verdicts depend on green tests.

**T0960** (`git diff 2871c11e6`)
- No new finding. The tip 2871c11e6 alone is red (`every_row_has_its_program`), so do not batch it without the corrections.

**T0941** (paths under /home/demo/Workspaces/koopa-rs-t0941-java-refusals)
1. Order of two errors at a CALL: crates/cobaltite-java/src/calls.rs:1169 (`not_passed`) throws before any argument is evaluated. `run` takes the arguments in order, the place first, then `passed` (crates/cobaltite-interp/src/lib.rs, `parameters_for`).
   - `CALL "SUBP" USING E(I) BY VALUE B` with I = 0 and B not described as its parameter: run says "a subscript of E is 0" (ran, MF and IBM; the same with `BY CONTENT E(I)`). By reading, Java now says "B is passed BY VALUE, but …".
   - The reverse for IBM: `USING BY VALUE B T`, where T is a missing parameter. By reading, run names B; Java names T, as `given_before` comes first.
2. Order of two errors in the first program: crates/cobaltite-java/src/missing.rs:223 (`given_before`) and :241 (`given_condition`) check the parameter before the other operands are evaluated.
   - With I = 0: `MOVE E(I) TO T`, `IF E(I) = T`, `ADD E(I) TO Q`, `DISPLAY E(I) T`. Run says "a subscript of E is 0", Java "T (Q) is used, but the program was called without it".
   - Ran both ways, IBM, with a CALL which gives no arguments. So the defect is older, but `fewest[0] = Some(0)` brings it to every first program with USING.
   - docs/using/calls.md:227 (and zh, ja) promises "the same reason", which is not true here. Correct the order, or limit the sentence and add a row and a test.
3. The LINAGE order was changed for compiled programs too (crates/cobaltite-llvm/src/emit.rs, `page`), without a compiled test: CTL-191 says "not looked at". Add a compile case with LINES and FOOTING both without a number. calls.md:227 says "`run` and compiled programs are not affected", but the item named in their message changes when both are wrong. Say so in en, zh and ja.
4. Case-table lines with no test that I found:
   - 5: READ INTO, and a contained program (the guide names the latter).
   - 6: a description with `[[parameters]]` for a program with an unchecked use, so that `cannot_start_without` lets it run.
   - RETURNING of national digits.
   - EXIT PROGRAM GIVING of a parameter in the first program (`passed_over`).
5. calls.md:236: for LINAGE Java says "is not a number" and run "does not have a valid number in it". The test needs `ends_with_texts` for it. Use the words of run, or say in the guide that they differ.
6. crates/cobaltite-java/src/syntax.rs: `has_debugging_sections` stands between the doc comment of `all_named` and that function. Move it.

Doubts (not caused by this diff, or not proved):
7. A RETURNING which does not fit, in a CALL which is not executed: run goes on to "after", `cobaltite java` refuses the whole program (ran, MF and IBM). BY VALUE is now settled at the CALL, RETURNING is not. Say "not yet" in the guide and add a row, or do the same for it.
8. The first program is itself called. RECURSIVE R1 with USING which calls itself: run executes it up to `DISPLAY T`; `cobaltite java` writes no `main` and gives no message (ran). For P1 USING T followed by P2, which calls P1, run starts P1 and stops, while in Java only P2 has a `main` (ran). The guide's first row does not cover either.
9. `cannot_start_without` does not ask `world.calls_back`, as `cannot_miss` does. If an entryCallback calls the first program, `argumentsGiven` may still be 0, and Java would stop where run goes on. Not tried.

Checked without a finding: USE FOR DEBUGGING (run always lowers with the sections, so refusing the same is right); a description without `[[parameters]]` (`calledWithout` stops it); RETURNING not set for IBM (ran: run ends at the GOBACK).

Proposed line for cases.md: "Two errors in one statement: a new check put before the statement must not overtake an error which run finds earlier (subscript, argument order); test one pair in each order."

My test programs are in /tmp/claude-1000/s/124976812947/scratchpad/t0941 (a1, a2, c1, c3, c4, c5, d1 to d3 `.cbl`). No repository file was changed.
