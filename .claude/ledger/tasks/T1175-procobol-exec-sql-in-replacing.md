---
id: T1175
title: Pro*COBOL: EXEC SQL in the text of COPY REPLACING or REPLACE is accepted
short: Pro*COBOL：REPLACING 文本里的 EXEC SQL 未报错
state: running
priority: high
size: S
estimate_h: 1.5
owner: procobol-engineer
worktree: ../koopa-rs-t1175-sql-replacing
branch: t1175-sql-replacing
depends: [T1165]
claims: []
progress: 0
batch: 300
---

## Brief

Found in T1165: EXEC SQL brought in by the text of REPLACING runs, though in a copybook it is refused; the precompiler does not see what COPY brings. Pages in design/procobol-copybooks.md (branch batch299). First: what the Pro*COBOL Programmer's Guide says of COPY, REPLACING and REPLACE; which forms run today; one rule, as the one of T1165.

## Log

## Time

## Result

## Notes for others
