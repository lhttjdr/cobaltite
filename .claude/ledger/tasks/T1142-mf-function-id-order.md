---
id: T1142
title: MF user functions, slice 2: order of evaluation and points looked at in the run
short: MF 自定义函数：求值顺序
state: review
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1142-functions
branch: t1142-functions
depends: [T0966]
claims: []
progress: 95
actual_min: 108
batch: 302
---

## Brief

Slice 2 (41 rows) of design/mf-user-functions.md, whose design passes with T0966. Code and tests of the rows which the page lists for the slice; its gate is opened.

## Log

- 2026-12-30 13:04 task-investigator: study written, studies/T1142.md; points of slice 1, selfcheck/T1142-points.md. No code.
- 2026-12-30 13:59 internal-designer: design handed in, 062280cef in t1142-functions: slice 1b of design/mf-user-functions.md, 31 rows (MUF-078, 103, 104, 330 to 357). docs tests 11/11. New beside the study: a unit with RECURSIVE or LOCAL-STORAGE changes its own items when it is called again (rule 4, MUF-356); the question "given away" has its answer already, Program::gives_away. Affected: none; the text of UCA081 gets the way out. T1127: MUF-357 and SHS-069 expect URR061.
- 2026-12-30 14:30 internal-designer: design after review 1 handed in, f9c791a5f: missing dimension = kind of operand (registers, index); rules 2 and 3 by gives_away of the function; RETURN-CODE asked at the look, exit status included; new: STICKY-LINKAGE"2" with an argument left out (MUF-358, runs today with a silent value, refused then). Rows 330 to 365.
- 2026-12-30 14:37 internal-designer: P19 answered, 86cc6cea8: one scope, the family, for rules 3, 4 and STICKY-LINKAGE.
- 2026-12-30 14:38 runtime-engineer: code begins; base batch301 98724459f merged into t1142-functions.
- 2026-12-30 15:12 runtime-engineer: pool run of T1142 with controls behind MUT (selfcheck/T1142-logs/controls-1230.log): user_function_cases 30/31 (the one red: EXTINDEX is no directive at the current level; the program now runs at level 12), shs-068 and 069 ok; controls 1 to 22: 3, 11, 16 stayed green. 3: the question was superfluous and went out; 11 and 16: a program and a unit case added.
- 2026-12-30 16:10 runtime-engineer: since then not built with tests. All is staged and NOT committed in ../koopa-rs-t1142-functions (branch at the merge of batch301, 049761606). Proof selfcheck/T1142-code.tsv.
- 2026-12-30 16:52 runtime-engineer: local-run.sh green on both worktrees: check without warnings (T1142: ir, semantics, runtime, native, interp, llvm; T1143: semantics, llvm, the three test files of cobaltite-cli), docs 11/11 each. Waits for a pool machine; nothing committed.
- 2026-12-30 17:10 runtime-engineer: review 1 of the code answered (selfcheck/T1142-code.tsv, P20 and cause): registers are given away in every way of items (`registers_given`, given.rs), COMMAREA too; MUF-366 to 368, MLB-080, guide and other-results. CALL ... RETURNING RETURN-CODE is not closed: with RTNCODE-SIZE"2" main takes PIC S9(4) COMP, so it is covered (MUF-368). tomorrow.sh renewed.
- 2026-12-30 17:18 runtime-engineer: review 2 of the code: indexes of tables are given away too (`others_given`, by program and number), all kinds of names without an item listed there; MUF-369.
- 2026-12-30 17:56 runtime-engineer: joined into batch302-try2 ("Merge side-t1143 (trial)"); NUM-725 is NUM-731 now, in both worktrees too. Commands for the joined tree: ~/.cobaltite/scratch-moved/T1143/joined-tests.sh, all by tests-for.py: joined-commands.txt there.
- 2026-12-30 23:21 runtime-engineer: took over after the pause. The reds of batch 302 trial 6fa19ec44 fixed in ../koopa-rs-t1143-forms and committed on t1142-functions as 5fedc2370: user_function_cases all four tests green (expected outputs; COMP-1 bytes; IBMCOMP for SYNC; NCHAR"2" own rules; class of the class library for INVOKE); arithmetic NUM-724/727 java refused and rows java no, guide note; run end-of-run RETURN-CODE position as compiled (STOP RUN), three_ways selected 283 programs green, five differences.tsv lines removed.

## Time

- 2026-12-30 13:16 → 13:59 internal-designer (43 min, T1143 included)
- 2026-12-30 14:11 → 14:30 internal-designer (both tasks together)
- 2026-12-30 14:38 → 15:22 runtime-engineer (code; usage limit until 15:58)
- 2026-12-30 15:58 → 16:52 runtime-engineer (T1143 included)
- 2026-12-30 17:00 → 17:15 runtime-engineer (answers to review 1 of the code, both tasks)
- 2026-12-30 17:16 → 17:19 runtime-engineer (answers to review 2 of the code, both tasks; local checks until 17:50)

- 2026-12-30 21:43 → 23:31 runtime-engineer (108 min)

## Result

- Commit: 5fedc2370 on t1142-functions, parent 049761606. Content is the joined T1142 (slice 1b) and T1143 (slices 1c and 1d) work plus the fixes after the batch 302 trial (6fa19ec44): the trial commit f6ea0f3bb has the same content without the fixes and the NUM-731 rename. Worktrees ../koopa-rs-t1142-functions (branch) and ../koopa-rs-t1143-forms (detached at 5fedc2370) are clean.
- Tests run on the pool (i-0092a60435f5f4496 and i-027d94ad73c766d36): user_function_cases groups_as_results, groups_in_statements, numbers_not_taken, registers_beside_a_function green; arithmetic_cases NUM-724, NUM-727, the_table_has_the_cases, the_guide_on_numbers_hrlhlhpdfa02 green; COBALTITE_THREE_WAYS selection of 5 tests (283 programs) green; results_of_run 50703 programs, 42 changed and all told in the commit (Changed-results). Precheck of 5fedc2370 against 049761606: ok (542 s), commit, text, check, clippy, rules, results, tests green; changed tests 84 passed, 1 ignored; rules 45 passed; results 42 changed told.
- Docs: docs/using/functions.md and numbers.md (en, zh, ja), design/mf-user-functions.md, design/cases/mf-user-functions.tsv, design/cases/move-arithmetic.tsv, apps/cobaltite-cli/tests/three_ways/differences.tsv (five lines gone, the run position now matches compiled).
- Changes after the trial: tests corrected where the trial's expectation was wrong (the space of PIC X(5), padding of a shorter move to PIC X(4), COMP-1 compared by bytes as arithmetic with it is UAR001, IBMCOMP for SYNCHRONIZED, NCHAR"2" is not DBCS but has its own length and MOVE rules, INVOKE of a class of the class library so compiled programs emit it); Java refuses NUM-724 and NUM-727 by design (case rows java refused, table java no, guide notes); run gives the end-of-run RETURN-CODE refusal the STOP RUN position as compiled does.
- Open: none for T1142. The extra batch red for compiled_programs_do_what_run_does (undefined-call-dli-ibm, undefined-call-passed-on-dli-ibm) is from T1141's f9e78bfc1 (asks_for_dli in is_routine), not this work; T1141's b0102110b on batch302-dli-answers-fix corrects its .shows, rows and guides, as the coordinator confirmed.

## Notes for others

**When a machine is up, one command:** `~/.cobaltite/scratch-moved/T1143/tomorrow.sh test` builds T1142 and T1143 together (worktree ../koopa-rs-t1143-forms: index = T1142 + slice 1c, working tree = slice 1d), runs the tests, then the controls; log ~/.cobaltite/scratch-moved/T1143/test.log. Green: `tomorrow.sh commit` commits T1142 on t1142-functions and runs its precheck; then `gate.py submit T1142 code`; `tomorrow.sh commit2` commits 1c and 1d and runs their precheck. A correction for T1142 has to go into both worktrees. If the precheck names changed results, add the lines `Changed-results:` (SHS-069 is expected).
`CALL "S" RETURNING RETURN-CODE`: closed by MUF-368 (covered as every other way).

## Cut and decisions (PM, 2026-12-30)

This task: slice 1. Decision 1: until slice 2 the run stops at the end of a function that set another RETURN-CODE than the caller has. MUF-246 is settled by the page: design and row are corrected here. Rest: T1200.
- 2026-12-30 pm: decisions after the feasibility: R by reference before it has a value: refused at the CALL as today, with the remedy (MOVE to R first). MUF-104: refused only in the run, as MUF-103. The points P11 to P15 of selfcheck/T1142-points.md correct the study.
- 2026-12-30 pm: with CALL in a function, its argument is given away: row SHS-069 of design/shared-storage.md becomes a stop then (T1127).
- 2026-12-30 14:36 pm: MUF-347 (exit status is a look at RETURN-CODE) and MUF-358 (refused, told) accepted; T1200 slice 2 settles the first.
