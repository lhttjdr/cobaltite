---
id: T1221
title: "coverage jacoco tells branches, paragraphs and copies wrongly"
short: "JaCoCo 覆盖率：已执行的分支、段落被报成未执行"
state: open
priority: high
size: S
estimate_h: 2.5
depends: [T1189]
claims: []
progress: 0
updated: 2026-12-30 13:48
---

## Brief

Split off T1189 (review 1, points 1 to 4). (1) A PERFORM not covered although its procedure was executed (STOP RUN, GOBACK, ABEND): unknown, not 0, with everything derived from it (branch, WHEN, loop, paragraph). (2) Copies keyed by class: COV-005, 013 told exactly; a class in the folder of another source. (3) What is not known is told by `coverage jacoco` and `coverage report` (number, places); the 0 stays where every copy has Java code. (4) Guide with an example before and after. Doubt: is_copied for parameterized sections.
