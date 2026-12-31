---
id: T0918
title: Audit of finished work - XML and JSON, threads, JVM COBOL
short: 补查：XML/JSON、线程、JVM
state: blocked
wait_reason: "等 T1125 推送，否则会重复找出同样的原因"
priority: medium
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0918
branch: t0918
sprint: 306
depends: [T0889]
claims: []
size: M
estimate_h: 4
actual_min: 17
progress: 100
updated: 2026-12-31 13:05
kind: audit
phases: [study, report]
---

## Brief
Method: tasks/T0872-audit-other-areas.md, "How an audit is done". Lists design/open-forms/xml-json.txt (about 380), threads.txt (75) and jvm-cobol.txt (about 1,130). JVM COBOL: first whether its forms are refused as a whole, and by one row for each kind. Forms go off the list when rows name them (design/README.md, "Forms").

## Cases

## Time
- 2026-12-31 07:12 → 07:26 task-investigator (14 min)
- 2026-12-31 07:38 → 07:41 task-investigator (3 min)

## Log

- 2026-12-29 pm: waits for T1122 and T1125, else it finds the same causes again.
- 2026-12-31 07:26 task-investigator: study done (`studies/T0918.md`): 1,707 forms in 169 diagrams (XML/JSON 378, threads 108, JVM 1,221); probed with binary 2026-12-30 12:41; JVM/managed not refused as a whole (native OO and DECLARE run, managed headers/statements refused at lowering); XML PARSE runs in run/compiled, Java refuses; thread pointers refused/misread except THREAD-LOCAL-STORAGE as working storage; 7 slices, 10-14 h (estimate_h 4 too low); gate submitted for study review.

## Result
Study only (`studies/T0918.md`, 90 lines): pages/contradictions/unsettled points; today's behaviour and code places; neighbours (T1125 first, T1244, T1093, T1214, T0046, T0750, T1193); affected programs; 8 assumptions; 6 slices 14-20 h (1: 2-3, 2: 2.5-3.5, 3: 2.5-3.5 incl. XML files, 4: 2.5-3.5, 5: 2.5-3.5, 6: 2-3; size L, estimate_h 4 wrong); row estimates 4-10 forms/row with design rule for grouping, within registered ranges XJO/XMLF/THR/JVM; remaining decisions in §8. No product code, no commits in worktree; probes in ~/.cobaltite/scratch/T0918.
- 2026-12-31 07:39 feasibility-checker: study RETURNED; Checked in studies/T0918.md §9: A1-A7 proved (count 127 JVM diagrams not 129), A8 partly refuted (CBL_EVENT_*/CBL_MUTEX_* pages are in ED 7.0 en, handles cblt-pointer usage pointer); 36 probes re-run on fresh 00b081d2e build in pool (run/compile/java), managed forms refused before running and told; row estimates 5-35 forms/row vs repo 0.42-1.03; slice 4 1 h, lows below 2 h; row-ids.md has no T0918 range; design pages not named.
- 2026-12-31 07:41 task-investigator: study revised after return and PM decisions: counts 127 JVM diagrams/167 total, JVM 379 class + 842 non-class forms; CBL_* pages in ED 7.0 en and pointer-size gap in §2/§3/A5/A8; `START T` routed to files.rs:2104, START WORKER/SYNC pinned by tests/objects.rs:1125-1134; XML file slice merged into slice 3; 6 slices 2-3.5 h totaling 14-20 h, row ranges XJO/XMLF/THR/JVM within limits, row-grouping rule stated and design pages named; A1-A7 proved in §9; gate resubmitted.
- 2026-12-31 07:47 feasibility-checker: study PASSED (round 2); §10 in studies/T0918.md; selfcheck/T0918-points.md P1-P12 for slice 1 (threads, THR 001-040). Residue for later JVM slices: row arithmetic (13-23 forms/row vs stated 4-10).
- 2026-12-31 13:05 pm: wake.py: umbrella; slice 1 (T1290 threads) passed and in next; remaining slices 2-6: PM to create tasks.
