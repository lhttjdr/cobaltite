---
id: T1177
title: Tests: graph yes without items compares nothing; three_ways with a selection is red for cases of tables
short: 测试：图的比较是空的；选部分比对时误红
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1177-fix
branch: t1177-fix
depends: []
claims: []
progress: 85
actual_min: 26
batch: 301
---

## Brief

Two faults of the test harness. (1) each_in_every_way marks 'graph yes' as soon as graph.ndjson exists when a case has no '--- items': 723 of 1079 cases (table_cases 606, structure_cases 98, data_cases 19). First find what table_cases does with it; then let rows_and_programs refuse 'graph yes' without items, and fill the items from the pictures or write 'read' (a tool may propose them, but every expected value is checked by the row, not taken over from our output). A wrong graph found on the way is a finding, listed, not adapted. (2) three_ways: cases of tables take part only in a selection (three_ways.rs, if let Some(s) = &selection), where 'status stops' refused by run too, and 'java stops', are not known: PGA-029, mlf-087-item are red though right (found.md).

## Log
- 2026-12-30 12:06 runtime-engineer: started; no selfcheck/T1177-points.md is there, the brief has the points

- 2026-12-30 12:32 runtime-engineer: both parts committed; whole precheck once on a4f168ee4 (one red test, from 825c41fcb of batch 300), that test corrected and run again
- 2026-12-30 13:06 runtime-engineer: second review's five points begun, worktree ../koopa-rs-t1177-fix, branch t1177-fix from batch301

## Time
- 2026-12-30 12:06 → 2026-12-30 12:32 runtime-engineer (26 min)
- 2026-12-30 13:06 → (open) runtime-engineer

## Result

Commits eff216890 (part 2), a4f168ee4 (part 1), and the last one (red test of batch 300).
186 cases of data_cases (19), structure_cases (98), program_address_cases (69, not in the brief) and 710 of table_cases have items; 4 have `graph read`.

Findings, not adapted:
1. PGA-052, PGA-098, PGA-134: program:S is not in the graph, as the statement before it in M is not parsed (HRLHLHPDF60E, HRLHLHPDF804, HRLHLHPDF90B); the manifest says incomplete. Marked graph no.
2. TABLE-480: data:M/L.T.E has 1 byte (PIC X, HRLHLHPDF40F), the graph has unknown layout: OCCURS UNBOUNDED in a table, not yet. Marked graph wrong.
3. calls-909 in three_ways with platform unix: Java refuses at translation (1 is passed BY VALUE, but is not described as the parameter A), run does not refuse it before it shows something. Without a platform all refuse alike (UCA066). Left red in a selection.
4. main is red since 825c41fcb: no_other_program_of_the_tests_has_text_before_it. Corrected here.

## Notes for others
- 2026-12-30 13:20 pm: second review returned it: selfcheck/T1177-review.md, 5 points; corrected as a follow-up commit before batch 301 is closed.
