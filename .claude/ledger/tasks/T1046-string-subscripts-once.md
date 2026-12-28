---
id: T1046
title: STRING and UNSTRING: subscripts and reference modification are taken once at the start (IBM), run and compiled take them late
short: STRING/UNSTRING：下标取值时机
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1046-string-subscripts
branch: t1046-string-subscripts
depends: []
claims: [crates/cobaltite-ir, crates/cobaltite-interp, crates/cobaltite-llvm]
progress: 0
batch: 294
---

## Brief

IBM LR p. 487 (STRING) and p. 498 (UNSTRING): subscripts are evaluated once at the start of the statement. run and compiled evaluate them late: a silent wrong result where the statement changes the subscript. Rows A11 to A13 of tasks/T1030-*.md; Java is right in A11 and wrong in A13 (correct that too, apart from T1030's own places). What the pages of Micro Focus, ISO and the other dialects say decides for each. Rows, tests in three ways, guide.

## Log

## Time

## Result

## Notes for others
