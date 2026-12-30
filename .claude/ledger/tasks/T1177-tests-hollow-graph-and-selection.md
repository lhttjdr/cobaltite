---
id: T1177
title: Tests: graph yes without items compares nothing; three_ways with a selection is red for cases of tables
short: 测试：图的比较是空的；选部分比对时误红
state: ready-to-merge
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1177-fix
branch: t1177-fix
depends: []
claims: []
progress: 100
actual_min: 77
batch: 301
---

## Brief

Two faults of the test harness. (1) each_in_every_way marks 'graph yes' as soon as graph.ndjson exists when a case has no '--- items': 723 of 1079 cases (table_cases 606, structure_cases 98, data_cases 19). First find what table_cases does with it; then let rows_and_programs refuse 'graph yes' without items, and fill the items from the pictures or write 'read' (a tool may propose them, but every expected value is checked by the row, not taken over from our output). A wrong graph found on the way is a finding, listed, not adapted. (2) three_ways: cases of tables take part only in a selection (three_ways.rs, if let Some(s) = &selection), where 'status stops' refused by run too, and 'java stops', are not known: PGA-029, mlf-087-item are red though right (found.md).

## Log
- 2026-12-30 12:06 runtime-engineer: started; no selfcheck/T1177-points.md is there, the brief has the points

- 2026-12-30 12:32 runtime-engineer: both parts committed; whole precheck once on a4f168ee4 (one red test, from 825c41fcb of batch 300), that test corrected and run again
- 2026-12-30 13:06 runtime-engineer: second review's five points begun, worktree ../koopa-rs-t1177-fix, branch t1177-fix from batch301
- 2026-12-30 13:36 runtime-engineer: 78ff66fb0 and 9e9d19dde in t1177-fix, precheck ok against e486a8ef9; handed over for review

## Time
- 2026-12-30 12:06 → 2026-12-30 12:32 runtime-engineer (26 min)
- 2026-12-30 13:06 → 2026-12-30 13:36 runtime-engineer (30 min)
- 2026-12-30 13:40 → 2026-12-30 14:01 runtime-engineer (21 min, from the first run; reading before it not counted)

## Result

Commits eff216890 (part 2), a4f168ee4 (part 1), and the last one (red test of batch 300).
186 cases of data_cases (19), structure_cases (98), program_address_cases (69, not in the brief) and 710 of table_cases have items; 4 have `graph read`.

Findings, not adapted:
1. PGA-052, PGA-098, PGA-134: program:S is not in the graph, as the statement before it in M is not parsed (HRLHLHPDF60E, HRLHLHPDF804, HRLHLHPDF90B); the manifest says incomplete. Marked graph no.
2. TABLE-480: data:M/L.T.E has 1 byte (PIC X, HRLHLHPDF40F), the graph has unknown layout: OCCURS UNBOUNDED in a table, not yet. Marked graph wrong.
3. calls-909 in three_ways with platform unix: Java refuses at translation (1 is passed BY VALUE, but is not described as the parameter A), run does not refuse it before it shows something. Without a platform all refuse alike (UCA066). Left red in a selection.
4. main is red since 825c41fcb: no_other_program_of_the_tests_has_text_before_it. Corrected here.

Correction after the second review (t1177-fix: 78ff66fb0, 9e9d19dde):
- Points 1 to 5 corrected. No difference of Java in mdr-257, 450, 566. TABLE-223, 455, 472, 473, 492 are `graph no` and `defect` as TABLE-480 is; 217 to 221 have `=?`.
- `stops` holds for compiled programs and run in a selection, and every test which uses NotYet compares the output before the stop.
- Found: 586 cases with `--- not yet`, and 154 more with options or warnings, were empty programs in three_ways. The earlier control over 6281 programs did not compare them. Corrected; the affected ones which need no options ran: 596 programs, 0 differ.

Correction after the third review (d9c1e3693):
- Point 6: a selected case which says `run yes` and is refused by run is red; level, release, platform and the like are told as needing more. The guard named 69 more cases, which now run with the rules of their own test. All 5968 cases: 5005 compiled, 5005 in Java, 0 differ.
- calls-909 (finding 3 above) is none: it needs the addresses of 4 bytes of its own test. Its line in found.md is gone.

## Notes for others
- The programs of these cases have new hashes: results_of_run tells them as new until a batch writes three_ways/results.tsv.
- 2026-12-30 13:20 pm: second review returned it: selfcheck/T1177-review.md, 5 points; corrected as a follow-up commit before batch 301 is closed.
