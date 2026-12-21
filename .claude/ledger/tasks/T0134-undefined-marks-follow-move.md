---
id: T0134
title: Undefined-byte marks follow a MOVE; only a later read is an error (all three back ends)
owner: runtime-engineer
priority: 2
size: M
estimate_h: 0.8
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0134-undefined-follow-move
branch: t0134-undefined-follow-move
depends: [T0110]
claims: [as listed]
evidence: [IBM 6.4 LR p.403 "Elementary moves", p.405 "Group moves"; docs/evidence.md#ibm-rest-of-area]
commits: []
updated: 2026-12-22 02:08
---

## Brief

From T0110 (tasks/T0110-ibm-rest-of-area-followups.md, Result and Open). IX217A and SQ224A copy a whole record, including undefined rest-of-area bytes, into a WS item of the same length and never look at the copied rest; today the copy itself stops them. More exact rule: a MOVE carries the undefined marks to its receiver, and only a later read of marked bytes is refused. Implement it in the interpreter, Java and LLVM alike (cross-check tests byte for byte), with tests naming the pages; NIST IX217A and SQ224A should then run for IBM (update failures.tsv). Keep the refusal for any real read of undefined bytes. Estimate raw 3 h × 0.26.

Added 2026-12-22 01:58 from the T0110 review (Log 01:58): a group sender moved to a numeric, edited or JUSTIFIED elementary receiver is also a group move (6.4 LR p.405, treated as alphanumeric to alphanumeric) but is not cut by undefined::used; cover it too, with a test. The p.188 REWRITE claim in the options.rs test comment should be pinned by its own case.

## Time
- 2026-12-22 02:07 → (open) runtime-engineer

## Log

- 2026-12-22 01:52 pm: created from T0110

- 2026-12-22 02:06 pm: dispatched (user: finish high priority quickly); worktree from T0110 tip b9e66a3f8
- 2026-12-22 02:08 runtime-engineer: started; worktree at b9e66a3f8

## Result

## Notes for others
