---
id: T0927
title: Micro Focus - recursive PERFORM, NOT in abbreviated conditions, SET TO TRUE with JUSTIFIED, class of a zero-length group, OLDNEXTSENTENCE in Java
short: MF 控制流错误结果
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0927-control-flow
branch: t0927-control-flow
depends: [T0899]
claims: []
size: M
estimate_h: 5
progress: 88
---

## Brief
Defects of the audit T0899, by number in its task file ("## Defects", with pages and programs); rows in design/cases/control-flow.tsv. Defects 1, 2 (also in EVALUATE WHEN), 3, 5 and 11. Not 4: two pages contradict each other ("Review 1" of T0899, point 1): rows unsettled, a registered point.
Every corrected row changes from `defect` to `ok` in run, compiled programs and Java, with neighbour rows. Micro Focus only, unless another dialect's manual says the same.

## Cases
design/cases/control-flow.tsv in the worktree, 179 rows: 147 to 179 are new. Expected results come from the pages; the old binary (before the change) gives another result in 026, 027, 038, 039, 056, 057, 059, 125, 126, 147, 148, 151 to 154, 157 to 164, 166 and 171.

## Time
- 2026-12-29 03:34 → (open) runtime-engineer
- 2026-12-29 02:36 → 03:04 runtime-engineer: 28 min (code, rows, tests and docs written; nothing built)

## Log
Uncommitted in the worktree, not built, not tested; copy in ~/.cobaltite/patches/batch292/t0927.
- 2 decided: `A NOT >= B OR C` is logical too (60Q has the rule for the whole condition; 60A speaks of one relation, same truth). New rule `run.abbreviated-not`: MF and IBM before-simple-operators, RM and GC (measured, PROBE64) before-any-operator.
- 1: new rule `run.performs-left`; MF a pure stack (HRLHLHPDFB01, HRLHLHDRMF01U919, error 154). Behaviour change: a PERFORM left by GO TO stays active also when it is executed again (rows 147, 148). TIMES within itself has its own count. Limit 10,000,000 with the text of error 154.
- 3: new rule `run.set-condition`: MF, IBM, RM as-value, GC as-move (measured, PROBE65).
- 4: UDT060, refused at run time where the group has the length 0. UDT061 for SET with the literal 0 and BLANK WHEN ZERO.
- 5: OLDNEXTSENTENCE by statement (`Program::old_next_sentences`), so `$SET` between statements works, which was refused; in run, compiled, Java and the flow analysis; also SEARCH WHEN.
- 11: Java, subscripted items of VARYING.
- Also: check took PIC 9(3) BLANK WHEN ZERO for numeric (HRLHLHPDF404), row 039.
- Review points 7 to 9 and 11 to 14 of T0899 are in the table and in control_cases.rs. 13 lacks a row for a binary value beyond its PICTURE, 14 is in the known limits.
To do on a machine: check, write hashes.tsv and Unspecified.java (env variables of their tests), control_cases, the new tests, then the marks of rows 039, 164, 176 and 177, which are assumed. Split into two commits.
- 2026-12-29 03:48 builds without warnings (merge of 247fa695b and the work, not committed on the branch). First tests: rules, semantics, ir and runtime pass but for 3 tests, corrected (scope from the registry in place of a question for the dialect; a line of PROBE64; an expectation of mine in flow.rs). Generated files written. User guide docs/using/control-flow.md in three languages with a test. Now on i-0df59ad9d056aa3b5.
- 2026-12-29 04:43 performs_left_w... ran 24 min: not endless but quadratic. The interpreter searched the whole stack at each PERFORM although it stays (`position(.. && !again)`, interp lib.rs); compiled programs did not. No longer searched: 1.95 s for 10,000,000. Rows CTL-178 (without end) and CTL-179 (left 299,999 times, valid) added. My output was not seen because `cut` buffered; logs are whole now.
- 2026-12-29 04:43 control_cases: 179 of 179 in run, compiled and Java. Found by it and corrected in Java: the subscript of VARYING T(I) was taken for a variable of the loop (CTL-111, did not compile); PERFORMs within themselves overflowed the stack of the main thread (CTL-149 at 4,999, 178, 179): such programs run in a thread with 512 MB (`Cobol.nesting`), a full one gives the text of error 154. UDT061 named the condition, not the item: corrected.
- 2026-12-29 04:43 Java micro_focus of 04:26: 135 passed, 2 failed (external_files_shared_in_two_ways, close_puts_changes_beside): the cause of T0875, whose fix is not in this base.

## Result
