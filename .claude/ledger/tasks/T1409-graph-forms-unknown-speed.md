---
id: T1409
title: "Graph: `analyze` is 24x slower on a large program since T1268's forms_unknown (in delivery 309)"
short: "流程图：大程序生成慢 24 倍（T1268 的 forms_unknown，已在 309）"
state: running
updated: 2027-01-01 11:14
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: koopa-rs-b310speed
branch: b310-analyze
depends: []
after: []
claims:
  - crates/cobaltite-graph/src/data.rs
kind: code
batch: 310
phases: [code, unit]
sprint: 2027-01-01
---

## Brief

- The speed row of delivery 310: `analyze big.cbl` (45,505 lines) 308 21.7 s, 310 547 s, +2422 % (nine rounds before: analyze 21.6–21.8 s on 308, 500–644 s on 310; log ~/.cobaltite/logs/b310-speed.log).
- Bisected (2027-01-01 11:14): 0a86b7730b 21.78 s; 1433704a5f (Join T1268, in delivery 309) > 90 s; all later (309 and 310) slow. So the fault is already on main since 309 was pushed at 07:48.
- Cause: `forms_unknown` in crates/cobaltite-graph/src/data.rs: for each statement of `p.flow.steps` it scans ALL `p.references` and calls `inside_statement` (a parent walk): O(statements × references). 15,000 statements × ~46,000 references.
- Done: linear (references grouped by their nearest enclosing `statement` node once; embedded exec SQL/CICS/HTML skip kept), same output (compare graph JSON before/after on big.cbl and on the graph cases), `analyze big.cbl` within 1 % of 308 (21.7 s, debug build, same measurement: it/logs/B310-it/programs/time310/time10.py analyze row), a test or timing log that would catch it again (e.g. a case with many statements, or a note in design/reads.md), joined into batch310 and then batch311.

## Log
- 2027-01-01 11:14 pm: found by the 310 speed row; bisect: 0a86b7730b (21.78 s) vs 1433704a5f (SLOW >90 s). Dispatched.

## Time

## Result

## Notes for others

- 2027-01-01 11:15 runtime-engineer: starting speed fix; local check + pool build/measure planned
