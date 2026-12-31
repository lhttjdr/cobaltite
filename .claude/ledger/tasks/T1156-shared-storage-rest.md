---
id: T1156
title: One answer for shared storage: slices 3 to 8 of design/shared-storage.md
short: 根源：重叠判断统一（其余步骤）
state: blocked
priority: high
size: S
estimate_h: 6
actual_min: 26
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1156
branch: t1156
sprint: 306
depends: [T1127, T1126]
claims: []
progress: 20
started: 2026-12-31 05:57
updated: 2026-12-31 13:05
kind: code
phases: [study, design, code, unit]
---

## Brief

Design passes with T1127. Slice 3 Java READ INTO of a GLOBAL record (SHS-021, 022); slice 4 check and graph with SAME AREA (SHS-026, 033; DFL-279 is changed there: it contradicts the run and HRLHLHPDF20A); slice 6 after T1126 (held.rs). SHS-036 stays unsettled (IBM p. 184).

## Log
- 2026-12-31 06:12 task-investigator: loop 0 study: studies/T1156.md. Scope is slices 2a–2c (from T1127 notes) and 3–8 (title + design §12; 5, 7, 8 not in the brief, D1). Trials with the 12-30 12:41 binary (run, compiled, Java, check, lint, analyze) in `/tmp/claude-1000/s/880630107846/scratchpad/T1156`. Size S / 6 h is too small: ~20–24 h, size L, cut into 7 tasks (D2). Assumptions A1–A13 for feasibility-checker; decisions D1–D6. Progress 15%: study written, gates not yet passed.
- 2026-12-31 06:23 feasibility-checker: study passed with corrections in studies/T1156.md §9 "Checked" and selfcheck/T1156-points.md P1-P15. A1, A2, A5-A9, A11 proved; A3 proved with the note that no engine calls shares_late on Point/PointBy/SetObject today; A4 rule proved but count 6816 fixed-shape cases (not 5470), LEAD-SECOND 9/98 the limit; A10 refuted as complete list (more range comparisons); A12 open and 5 h too low (sharing.rs 918 + nest.rs 649 + executed.rs 207 + 11 helpers); A13 scope wider (graph, sqlca, calls). gz2 with cobc 3.2: [1234    ]; cic with --input format=1 [cics] prints "ran". Cut: 7 tasks sum 25 h, chain 4→6→7 and 4→8, 2a/2b separate reviews per design §12; D6 already T1204; SHS 151+ free; T0048/T1242/T1203/T0948/T1070/T1196/T1211 claims on later-slice files named. Progress 20%: loop 0 passed, PM decides D1-D6 and D2.

## Time
- 2026-12-31 05:57 → 06:13 task-investigator (16 min)
- 2026-12-31 06:13 → 06:23 feasibility-checker (10 min)

## Result

## Notes for others

- 2026-12-30 10:48 pm: takes over the rules 2a (INSPECT of MF and IBM), 2b (SET), 2c (INSPECT of GnuCOBOL with LEADING) of design/shared-storage.md from T1127.
- 2026-12-30 pm: takes the GnuCOBOL rule of LEADING from studies/T1085.md (never missed in 5470 cases of fixed shape); SHS-096, 097 may lose their refusal.
- 2026-12-31 13:05 pm: wake.py: umbrella; slice 2a (T1287) passed and in next; remaining slices 2b/3: PM to create tasks.
