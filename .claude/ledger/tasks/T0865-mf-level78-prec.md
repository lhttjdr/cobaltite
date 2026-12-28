---
id: T0865
title: Micro Focus - LEVEL78-PREC (new in 11.0), precedence of operators in level 78 values
state: running
worktree: ../koopa-rs-t0854-copydir-level78
branch: t0854-copydir-level78
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.7
actual_min: 0
progress: 0
depends: [T0853]
---

## Brief

Page chq1747658133654 (11.0 and 12.0, in reference/): with LEVEL78-PREC the VALUE of a level 78 item follows normal precedence; the default NOLEVEL78-PREC evaluates strictly left to right. MF.toml has no entry, so a program that sets it is refused.

First check that the default is carried out as the page says at every level (an expression with + and *): if not, that is a wrong result and comes first. Then the directive from 11.0 on, reported before; run, compiled, Java. Together with T0854 (COPYDIR), as both change MF.toml and the options.

## Cases

## Time

- 2026-12-29 00:41 → (open) runtime-engineer

## Log

## Result

## Notes for others
