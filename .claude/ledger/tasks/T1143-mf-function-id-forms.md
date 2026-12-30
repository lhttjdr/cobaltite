---
id: T1143
title: MF user functions, slice 3: remaining forms
short: MF 自定义函数：其余写法
state: blocked
priority: high
size: M
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-t1143-forms
branch: t1142-functions
depends: [T0966]
claims: []
progress: 75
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

## Time

- 2026-12-30 13:16 → 13:59 internal-designer (in the time of T1142)
- 2026-12-30 14:11 → 14:30 internal-designer (both tasks together)
- 2026-12-30 15:00 → 16:52 runtime-engineer (in the time of T1142)
- 2026-12-30 17:00 → 17:15 runtime-engineer (answers to review 1 of the code, both tasks)
- 2026-12-30 17:16 → 17:19 runtime-engineer (answers to review 2 of the code, both tasks; local checks until 17:50)

## Result

## Notes for others

## Cut and decisions (PM, 2026-12-30)

This task: slices 1 to 4, after T1142, in the same worktree. Decision 2: BINARY-LONG against PIC S9(9) COMP-5 is refused with the remedy (X + 0). Rest: T1201.
