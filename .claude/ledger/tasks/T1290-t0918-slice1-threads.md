---
id: T1290
title: T0918 slice 1: threads (THREAD-LOCAL-STORAGE, pointers, START/WAIT)
short: 线程审计第 1 片：线程本地存储与指针
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
updated: 2026-12-31 09:05
worktree: /home/demo/Workspaces/koopa-rs-t1290
branch: t1290
depends: [T0918]
commits: [d4a3651a0, d0a7e9617, 27d1c3cf8, a04de4c0c]
claims: []
progress: 100
batch: 306
---

## Brief

First slice of T0918 (defects-only audit, threads): THR 001-040; study studies/T0918.md slices and selfcheck/T0918-points.md P1-P12: pointer sizes via ED 7.0 en pages and evidence record, THREAD-POINTER 4/8 with P64, THREAD-LOCAL-STORAGE as working storage in three ways, START/WAIT/OPEN lowering places (START T goes to files.rs:2104 IR bug), SET rows, CBL_* library rows, check/lint/graph cells, docs told; T1125 first.

## Log
- 2026-12-31 09:05 runtime-engineer: code loop started on branch t1290, merged origin/main (b02c5a3e7, product base 9cce96ffc; ledger only after merge base); wrote thread_cases.txt (50 cases), harness pair/trim, library cases/Several expectations, p64 thread-pointer layout, uses/lint WAIT defect pins, DAT-067..070 policy refused; local binary validation 50/50 run/check/graph; pool test running.
- 2026-12-31 08:50 internal-designer: third design return (3 small items) answered in commit a04de4c0c on t1290: THR-014 SET format 16 only, THR-016 format 17; matrix THR-016 cell added; log heading THR-010b for monitor copy; proof cause line; docs 11/11, every_form 5/5; gate.py submit T1290 design accepted (returns 3).
- 2026-12-31 08:48 internal-designer: second design return (5 items + minor) answered in commit 27d1c3cf8 on t1290: threads.tsv split THR-004 (OPEN T), THR-006 (OPEN refmod), THR-011 (START T), THR-024 (START N/PP), merged THR-005 (OPEN repeat/q/s) and THR-010 (monitor 12/13), library test lint_rule_cal003, THR-013 node data:ACCOUNT/OBJECT/show()/V=1; threads.md states the rows_of trim_end_matches change (thread_cases), corrected graph items/read reasons and graph n/a sentence (THR-022 parse probe), THR-001e V+ADD 5 and graph at MF:VC-2.1, library SEVERAL extension and lint_rule_cal003; log 883 lines 31 graph probes; matrix and proof renewed (cause line); docs 11/11, every_form 5/5; gate.py submit T1290 design accepted (returns 2).
- 2026-12-31 08:37 internal-designer: design return (12 findings) answered in commit d0a7e9617 on t1290: threads.tsv 40 rows (merged THR-006/012/024 programmes, new THR-007 uses/lint/flow WAIT, THR-013 class/method TLS, THR-040 START classes without phrase; MF:VC-2.1 cases in THR-001/003/008/018/023; THR-039 MF/IBM/GC file START; SET ours sources; graph cells/read reasons; test name data_cases.rs::thread_cases); threads.md updated; data_cases.rs gets the thread_cases guard; log regenerated (856 lines, 28 graph probes) with lint/uses/flow and class/START-class probes; matrix and proof renewed; docs 11/11, every_form 5/5; gate.py submit T1290 design accepted (returns 1).
- 2026-12-31 08:17 internal-designer: PM recorded the study gate; gate.py submit T1290 design accepted (returns 0, proof whole), commit d4a3651a0 on t1290; design review next.
- 2026-12-31 08:17 internal-designer: gate.py submit T1290 design first refused: "design cannot be submited, study is open" (the slice-1 study gate is on T0918, which passed; T1290 has no study record of its own; PM to record or direct). Design committed d4a3651a0, proof whole, docs and every_form green.
- 2026-12-31 08:17 internal-designer: design of slice 1 written in design/threads.md and design/cases/threads.tsv (40 rows THR-001..THR-040, all 108 open forms assigned); evidence search for the four synchronization pointer sizes recorded in docs/evidence/README.md (gap kept; ED 7.0 en HRCLRHCALL pages give cblt-pointer usage pointer only); open-forms/threads.txt emptied because every form now has rows; probes run against the base binary with log selfcheck/T1290-logs/rule-against-rows.log; matrix T1290-matrix.tsv and proof T1290-design.tsv written; docs tests pass; open points in design Defects (DAT-067..070 stale, docs execution.md/oo-micro-focus stale, WAIT uses role missing), no product code changed.

## Time
- 2026-12-31 08:52 → (open) runtime-engineer
- 2026-12-31 08:49 → 08:50 internal-designer (1 min)
- 2026-12-31 08:43 → 08:48 internal-designer (5 min)
- 2026-12-31 08:28 → 08:37 internal-designer (9 min)
- 2026-12-31 08:05 → 08:17 internal-designer (12 min)

## Result
Design of slice 1 (threads), commits d4a3651a0 and d0a7e9617 (return answered, 12 findings) on t1290:
- design/threads.md, design/cases/threads.tsv: 40 rows THR-001..THR-040, all 108 open forms of design/open-forms/threads.txt assigned with forms/check/graph columns; defects listed (valid START/WAIT/OPEN/SET refused or wrong message, parse of qualified/subscripted WAIT/START, LENGTH OF THREAD-POINTER item refused, WAIT has no uses role, existing DAT-067..070 and docs execution.md/oo-micro-focus stale); no product code.
- docs/evidence/README.md: search record for the size of USAGE EVENT/MONITOR/MUTEX/SEMAPHORE-POINTER (gap kept; ED 7.0 en HRCLRHCALL pages give cblt-pointer usage pointer only; web search nothing); THREAD-POINTER 4/8 with P64 from the library examples.
- design/open-forms/threads.txt emptied (every form answered).
- Tests: docs (docs_contents 3/3, manual_pages 3/3, design_cases 5/5) pass; every_form 5/5 pass (local-run).
- Row probe log: selfcheck/T1290-logs/rule-against-rows.log (all 40 rows run against the base binary; compiled/Java not run here, study's pool runs cited).
- Revised: harness wiring TABLE pair ("thread_cases","threads") + thread_cases.txt, test data_cases.rs::thread_cases (guard added in data_cases.rs); graph items/read reasons, THREAD-POINTER sizes only with a platform, class/method TLS Defect THR-013, library cases/tests, lint/uses row THR-007, MF:VC-2.1 cases THR-001/003/008/018/023, THR-039 MF/IBM/GC, START classes without phrase THR-040, SET ours sources, log with 28 graph probes.
- Selfcheck: selfcheck/T1290-matrix.tsv, selfcheck/T1290-design.tsv (gate.py proof whole). Open: selfcheck/T1290-points.md is a copy of T0918-points.md because gate.py proof asks for T####-points.md and the slice points live under T0918.
Affected: none (no product code changed; design lists the existing defects).

## Notes for others
- The slice-1 review points are in selfcheck/T0918-points.md; gate.py proof needs selfcheck/T1290-points.md, so an identical copy was placed there (PM may replace it).
- Existing rows DAT-067..070 in design/cases/data-descriptions.tsv expect the four synchronization usages to run; under the policy refusal (gap kept) they should become refused when corrected (design/threads.md Defects 7).
- Stale docs listed in design/threads.md Defects 6: docs/dialects/compatibility/execution.md:566-570 says the CBL_EVENT_OPEN etc. pages are not held (they are in reference/micro-focus/enterprise-developer-7.0-en); oo-micro-focus.md:127 omits the other CBL_* and OPEN/SET/WAIT; no doc changed (defects-only).
- WAIT has no role in crates/cobaltite-semantics/src/uses.rs, so lint DAT010 says an item used in WAIT is never referenced.
