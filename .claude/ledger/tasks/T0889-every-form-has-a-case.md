---
id: T0889
title: Every form of a syntax diagram has a row in the case tables
short: 语法形式全覆盖
state: running
priority: high
owner: docs-writer
worktree: ../koopa-rs-t0889-every-form
branch: t0889-every-form
depends: [T0873]
claims: [design/cases forms list, crates/cobaltite-rules/tests: a new test file]
size: M
estimate_h: 3
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

Cases were missed because the author lists them from memory. The forms are in the repository already: crates/cobaltite-parser/tests/diagrams (specs of the manuals' syntax diagrams).

- A test lists the forms of each statement and clause (each alternative, each optional phrase present and absent, each class of operand) and looks for a row in design/cases which names it. Missing ones stand in a list by area with a count that may only go down.
- Micro Focus and Pro*COBOL first.
- Each row says how it goes in run, compiled, Java, check and graph; `not looked at` is a state which counts as open, never as right.
- When an area has been audited, its forms leave the list; from then on a new form without a row fails.

## Time
- 2026-12-29 01:45 → (open) docs-writer

## Cases

## Log

## Result
