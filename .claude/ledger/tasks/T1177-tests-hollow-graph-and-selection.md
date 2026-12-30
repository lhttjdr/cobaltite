---
id: T1177
title: Tests: graph yes without items compares nothing; three_ways with a selection is red for cases of tables
short: 测试：图的比较是空的；选部分比对时误红
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1177-harness
branch: t1177-harness
depends: []
claims: []
progress: 0
batch: 301
---

## Brief

Two faults of the test harness. (1) each_in_every_way marks 'graph yes' as soon as graph.ndjson exists when a case has no '--- items': 723 of 1079 cases (table_cases 606, structure_cases 98, data_cases 19). First find what table_cases does with it; then let rows_and_programs refuse 'graph yes' without items, and fill the items from the pictures or write 'read' (a tool may propose them, but every expected value is checked by the row, not taken over from our output). A wrong graph found on the way is a finding, listed, not adapted. (2) three_ways: cases of tables take part only in a selection (three_ways.rs, if let Some(s) = &selection), where 'status stops' refused by run too, and 'java stops', are not known: PGA-029, mlf-087-item are red though right (found.md).

## Log
- 2026-12-30 12:06 runtime-engineer: started; no selfcheck/T1177-points.md is there, the brief has the points

## Time
- 2026-12-30 12:06 → (open) runtime-engineer

## Result

## Notes for others
