---
id: T1142
title: MF user functions, slice 2: order of evaluation and points looked at in the run
short: MF 自定义函数：求值顺序
state: blocked
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1142-functions
branch: t1142-functions
depends: [T0966]
claims: []
progress: 85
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

## Time

- 2026-12-30 13:16 → 13:59 internal-designer (43 min, T1143 included)
- 2026-12-30 14:11 → 14:30 internal-designer (both tasks together)
- 2026-12-30 14:38 → 15:22 runtime-engineer (code; usage limit until 15:58)
- 2026-12-30 15:58 → 16:52 runtime-engineer (T1143 included)
- 2026-12-30 17:00 → 17:15 runtime-engineer (answers to review 1 of the code, both tasks)
- 2026-12-30 17:16 → 17:19 runtime-engineer (answers to review 2 of the code, both tasks; local checks until 17:50)

## Result

## Notes for others

**When a machine is up, one command:** `~/.cobaltite/scratch-moved/T1143/tomorrow.sh test` builds T1142 and T1143 together (worktree ../koopa-rs-t1143-forms: index = T1142 + slice 1c, working tree = slice 1d), runs the tests, then the controls; log ~/.cobaltite/scratch-moved/T1143/test.log. Green: `tomorrow.sh commit` commits T1142 on t1142-functions and runs its precheck; then `gate.py submit T1142 code`; `tomorrow.sh commit2` commits 1c and 1d and runs their precheck. A correction for T1142 has to go into both worktrees. If the precheck names changed results, add the lines `Changed-results:` (SHS-069 is expected).
`CALL "S" RETURNING RETURN-CODE`: closed by MUF-368 (covered as every other way).

## Cut and decisions (PM, 2026-12-30)

This task: slice 1. Decision 1: until slice 2 the run stops at the end of a function that set another RETURN-CODE than the caller has. MUF-246 is settled by the page: design and row are corrected here. Rest: T1200.
- 2026-12-30 pm: decisions after the feasibility: R by reference before it has a value: refused at the CALL as today, with the remedy (MOVE to R first). MUF-104: refused only in the run, as MUF-103. The points P11 to P15 of selfcheck/T1142-points.md correct the study.
- 2026-12-30 pm: with CALL in a function, its argument is given away: row SHS-069 of design/shared-storage.md becomes a stop then (T1127).
- 2026-12-30 14:36 pm: MUF-347 (exit status is a look at RETURN-CODE) and MUF-358 (refused, told) accepted; T1200 slice 2 settles the first.
