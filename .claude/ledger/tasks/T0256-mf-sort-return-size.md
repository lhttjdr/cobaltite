---
id: T0256
title: "MF SORT-RETURN as S9(4) COMP (HRLHLHCLANU020), independent of RTNCODE-SIZE"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0256-mf-sort-return
branch: t0256-mf-sort-return
depends: [T0246]
claims: [crates/cobaltite-ir/src/rules.rs (sort_return), crates/cobaltite-rules/rules/MF-run.toml, interp/Java SORT-RETURN tests]
evidence: [HRLHLHCLANU020 (special registers: SORT-RETURN PIC S9(4) COMP; note 5 is about RETURN-CODE only)]
commits: []
updated: 2026-12-23
---

## Brief

From the T0246 pre-review (tasks/T0246-…, Result > Review, item 3): HRLHLHCLANU020 lists SORT-RETURN as S9(4) COMP; Cobaltite gives it the 4-byte size of RETURN-CODE (MF-run.toml:23, ir rules.rs sort_return), and the note it cites (note 5) speaks only of RETURN-CODE. Check the page and its versions (VC/ED, SE 4.0, OC 4.1), set SORT-RETURN's size and picture per the manual in interpreter, native and Java, with tests citing the page; docs en/zh/ja.

## Time

## Log

- 2026-12-23 pm: created from the T0246 pre-review.

## Result

## Notes for others
