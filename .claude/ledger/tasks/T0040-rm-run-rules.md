---
id: T0040
title: "RM/COBOL group R: rules of execution"
owner: runtime-engineer
state: running
priority: medium
size: M
estimate_h: 2.0
actual_min: 0
progress: 5
started: 2026-12-24 04:26
finished:
worktree: ../koopa-rs-t0040-rm-group-r
branch: t0040-rm-group-r
depends: []
claims:
  - crates/cobaltite-rules/rules/RM-run.toml
  - crates/cobaltite-rules/src/run.rs
  - crates/cobaltite-ir/src (needs() guards for RM)
  - crates/cobaltite-rules/tests/rm_cobol.rs
  - crates/cobaltite-interp/tests/rm_cobol.rs
  - docs/{,zh/,ja/}{todo,evidence,compatibility}.md (RM group R)
evidence: []
commits: []
updated: 2026-12-24 04:32
---

## Brief

todo.md "Execute more of COBOL" 2, group R: while one rule that all programs need is unknown, every RM program is refused. Rules not told, rules needing another value or a split (run.return-code, data-without-value, comp-5, display-numbers, accept, files.*, pointers…), rules needing `none`, SYNCHRONIZED padding, BINARY(n) size errors. Each with its LRM/UG page. After Micro Focus and Pro*COBOL.

## Time
- 2026-12-24 04:26 → (open) runtime-engineer

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-24 04:26 runtime-engineer: started in worktree koopa-rs-t0040-rm-group-r from 84d7f25b8

- 2026-12-24 04:32 runtime-engineer: RM missing = 22 rules outside SELDOM_NEEDED (+6 seldom). arithmetic is unknown in all RM manuals (7.5, 8.0, 9, 12; only 36 digits guaranteed, UG p. 448), so it cannot be settled: to let RM programs run it must be refused per statement (needs() in cobaltite-ir), as must the rules RM lacks (functions, debug, table SORT). Size is L, not M: remaining estimate 5 h. Claims extended to cobaltite-ir (needs guards), rules/interp tests, docs (none claimed by others).

## Result

## Notes for others
- 2026-12-24 04:25 pm: dispatched from main 84d7f25b8 (user asked for more parallel work; box up).
