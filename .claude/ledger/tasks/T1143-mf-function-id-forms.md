---
id: T1143
title: MF user functions, slice 3: remaining forms
short: MF 自定义函数：其余写法
state: review
priority: high
size: M
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-t1143-forms
branch: t1142-functions
depends: [T0966]
claims: []
progress: 95
batch: 302
---

## Brief

Slice 3 (76 rows) of design/mf-user-functions.md, whose design passes with T0966. Code and tests of the rows which the page lists for the slice; its gate is opened. Cut it again if it is more than one implementer can hold.

## Log

- 2026-12-30 13:04 task-investigator: study written, studies/T1143.md; points of slice 1, selfcheck/T1143-points.md. No code.
- 2026-12-30 13:59 internal-designer: design handed in, 375c9fda9 in t1142-functions: slices 1c and 1d, 33 rows (MUF-068, 134, 139, 237, 238, 370 to 397) and the cases NUM-720 to 722. docs tests 11/11. Found: ADD and SUBTRACT CORRESPONDING leave out BINARY-LONG and PIC X COMP-X items without a word, in run, compiled and Java, all dialects; INITIALIZE clears the marks of FILLER in compiled programs only; the remedy (X + 0) is told for PIC X arguments, where it is refused. All three are in the design. Affected: IF F (X) = N1 with a PIC X result and a DBCS item stops; CORRESPONDING gives the right sum.
- 2026-12-30 14:30 internal-designer: design after review 1 handed in, 95809af6a: missing dimension = every reader of "is it a group"; DBSPACE"MIXED" goes on; group result to a CALL; uses and graph of CORRESPONDING. Rows 370 to 400, NUM-720 to 723.
- 2026-12-30 16:10 runtime-engineer: slices 1c and 1d written with tests, rows, guide (en, zh, ja) and design words, in ../koopa-rs-t1143-forms, NOT committed and not run; RM/COBOL got a row of its own, NUM-724. Command and state: "Notes for others" of T1142. Proof selfcheck/T1143-code.tsv, whole; its lines "to be run" wait for the pool.
- 2026-12-30 16:52 runtime-engineer: local-run.sh green on both worktrees: check without warnings (T1142: ir, semantics, runtime, native, interp, llvm; T1143: semantics, llvm, the three test files of cobaltite-cli), docs 11/11 each. Waits for a pool machine; nothing committed.
- 2026-12-30 17:10 runtime-engineer: review 1 of the code answered (P19 and cause): `Program::is_number` by dialect, asked by the lowering too; GnuCOBOL PIC X(n) COMP-5 stays left out, NUM-725 `defect` (PM: task); NUM-726, 727 for the overflow; six kinds of groups; INITIALIZE REPLACING corrected (MUF-401). Patches 1c.patch and 1d.patch renewed.
- 2026-12-30 17:18 runtime-engineer: review 2 of the code: the digits of the way out for GnuCOBOL corrected and measured (NUM-728, 729); plain INITIALIZE told and tested in three dialects (MUF-401). 1c.patch, 1d.patch and tomorrow.sh renewed; after a further change of T1142: ~/.cobaltite/scratch-moved/T1143/rebase.sh.
- 2026-12-30 17:56 runtime-engineer: joined into batch302-try2 ("Merge side-t1143 (trial)"); NUM-725 is NUM-731 now, in both worktrees too. Commands for the joined tree: ~/.cobaltite/scratch-moved/T1143/joined-tests.sh, all by tests-for.py: joined-commands.txt there.
- 2026-12-30 23:21 runtime-engineer: took over after the pause. The reds of batch 302 trial 6fa19ec44 fixed in ../koopa-rs-t1143-forms and committed on t1142-functions as 5fedc2370: user_function_cases all four tests green (expected outputs; COMP-1 bytes; IBMCOMP for SYNC; NCHAR"2" own rules; class of the class library for INVOKE); arithmetic NUM-724/727 java refused and rows java no, guide note; run end-of-run RETURN-CODE position as compiled (STOP RUN), three_ways selected 283 programs green, five differences.tsv lines removed.

## Time

- 2026-12-30 13:16 → 13:59 internal-designer (in the time of T1142)
- 2026-12-30 14:11 → 14:30 internal-designer (both tasks together)
- 2026-12-30 15:00 → 16:52 runtime-engineer (in the time of T1142)
- 2026-12-30 17:00 → 17:15 runtime-engineer (answers to review 1 of the code, both tasks)
- 2026-12-30 17:16 → 17:19 runtime-engineer (answers to review 2 of the code, both tasks; local checks until 17:50)

- 2026-12-30 21:43 → 23:31 runtime-engineer (in the time of T1142, 108 min)

## Result

- Commit: 5fedc2370 on t1142-functions, parent 049761606. Content is the joined T1142 (slice 1b) and T1143 (slices 1c and 1d) work plus the fixes after the batch 302 trial (6fa19ec44): the trial commit f6ea0f3bb has the same content without the fixes and the NUM-731 rename. Worktrees ../koopa-rs-t1142-functions (branch) and ../koopa-rs-t1143-forms (detached at 5fedc2370) are clean.
- Tests run on the pool (i-0092a60435f5f4496 and i-027d94ad73c766d36): user_function_cases groups_as_results, groups_in_statements, numbers_not_taken, registers_beside_a_function green; arithmetic_cases NUM-724, NUM-727, the_table_has_the_cases, the_guide_on_numbers_hrlhlhpdfa02 green; COBALTITE_THREE_WAYS selection of 5 tests (283 programs) green; results_of_run 50703 programs, 42 changed and all told in the commit (Changed-results). Precheck of 5fedc2370 against 049761606: ok (542 s), commit, text, check, clippy, rules, results, tests green; changed tests 84 passed, 1 ignored; rules 45 passed; results 42 changed told.
- Docs: docs/using/functions.md and numbers.md (en, zh, ja), design/mf-user-functions.md, design/cases/mf-user-functions.tsv, design/cases/move-arithmetic.tsv, apps/cobaltite-cli/tests/three_ways/differences.tsv (five lines gone, the run position now matches compiled).
- Changes after the trial: tests corrected where the trial's expectation was wrong (the space of PIC X(5), padding of a shorter move to PIC X(4), COMP-1 compared by bytes as arithmetic with it is UAR001, IBMCOMP for SYNCHRONIZED, NCHAR"2" is not DBCS but has its own length and MOVE rules, INVOKE of a class of the class library so compiled programs emit it); Java refuses NUM-724 and NUM-727 by design (case rows java refused, table java no, guide notes); run gives the end-of-run RETURN-CODE refusal the STOP RUN position as compiled does.
- Open: none for T1142. The extra batch red for compiled_programs_do_what_run_does (undefined-call-dli-ibm, undefined-call-passed-on-dli-ibm) is from T1141's f9e78bfc1 (asks_for_dli in is_routine), not this work; T1141's b0102110b on batch302-dli-answers-fix corrects its .shows, rows and guides, as the coordinator confirmed.

## Notes for others

## Cut and decisions (PM, 2026-12-30)

This task: slices 1 to 4, after T1142, in the same worktree. Decision 2: BINARY-LONG against PIC S9(9) COMP-5 is refused with the remedy (X + 0). Rest: T1201.
