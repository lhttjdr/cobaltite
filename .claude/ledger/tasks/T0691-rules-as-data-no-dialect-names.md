---
id: T0691
title: Rules as data - questions for the dialect's name outside the rules become rules
short: 方言判断改成规则
state: planned
priority: high
owner: runtime-engineer
size: M
estimate_h: 2.1
actual_min: 0
progress: 0
depends: [T0688, T0853]
---

## Brief

About 40 places in cobaltite-ir, -semantics, -java, -parser and others ask whether the dialect is Micro Focus or its level. Each becomes a named rule in the rule files, and a test keeps new ones out. Look at T0375 and T0376 (medium), which go in the same direction. To be made precise by T0688.

Raised by the user on 2026-12-26: flaws of the design are fixed early, before more is built on them. No behaviour changes: every message, value and refusal stays the same, proved by the existing tests and by a comparison of the tables before and after.

## Time

## Log

- 2026-12-26 17:15 pm: created on the user's request.
- 2026-12-26 17:30 pm: scope: steps 9 to 12 of tasks/done/T0688-rules-as-data-design.md, section 6.

## Result
