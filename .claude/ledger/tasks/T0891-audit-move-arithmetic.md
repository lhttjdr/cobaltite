---
id: T0891
title: Audit of finished work - MOVE, arithmetic, numeric formats, ROUNDED, SIZE ERROR, editing
short: 补查：MOVE 和算术
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0891-audit-move-arithmetic
branch: t0891-audit-move-arithmetic
depends: []
claims: [design/cases/move-arithmetic.tsv, design/move-arithmetic.md, apps/cobaltite-cli/tests/arithmetic_cases.rs, apps/cobaltite-cli/tests/arithmetic_cases.txt]
size: M
estimate_h: 2
actual_min: 0
progress: 25
started: 2026-12-29 01:24
updated: 2026-12-29
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: MOVE between all categories; ADD to COMPUTE with ROUNDED and SIZE ERROR, intermediate precision; DISPLAY, COMP, COMP-3, COMP-5, COMP-X, floating point; signs; TRUNC, NOTRUNC, IBMCOMP; numeric editing and de-editing; comparison of unlike items. Micro Focus first.

## Cases

## Time
- 2026-12-29 01:24 → (open) runtime-engineer

## Log
- 2026-12-29 01:24 runtime-engineer: started; reading the pages of MOVE, arithmetic, PICTURE, USAGE and TRUNC.

- 2026-12-29 01:35 runtime-engineer: table of 198 rows written from the pages, each with a program; first run on the pool machine.

## Result
