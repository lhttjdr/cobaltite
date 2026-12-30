---
id: T1221
title: "coverage jacoco tells branches, paragraphs and copies wrongly"
short: "JaCoCo 覆盖率：已执行的分支、段落被报成未执行"
state: running
priority: high
size: S
estimate_h: 2.5
depends: [T1189]
claims: []
branch: t1221-jacoco
worktree: /home/demo/Workspaces/koopa-rs-t1221-jacoco
progress: 5
batch: 303
updated: 2026-12-30 13:48
---

## Brief

Split off T1189 (review 1, points 1 to 4). (1) A PERFORM not covered although its procedure was executed (STOP RUN, GOBACK, ABEND): unknown, not 0, with everything derived from it (branch, WHEN, loop, paragraph). (2) Copies keyed by class: COV-005, 013 told exactly; a class in the folder of another source. (3) What is not known is told by `coverage jacoco` and `coverage report` (number, places); the 0 stays where every copy has Java code. (4) Guide with an example before and after. Doubt: is_copied for parameterized sections.
- 2026-12-30 pm: COV-023: yes, each copy its own statement (P2). Points are written; first the table of all combinations (selfcheck/T1221-matrix.tsv).

## Time

- 2026-12-30 14:27 → (open) T1189 author (design)

## Log
