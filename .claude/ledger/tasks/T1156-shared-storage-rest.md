---
id: T1156
title: One answer for shared storage: slices 3 to 8 of design/shared-storage.md
short: 根源：重叠判断统一（其余步骤）
state: running
priority: high
size: S
estimate_h: 6
actual_min: 16
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1156
branch: t1156
depends: [T1127, T1126]
claims: []
progress: 15
started: 2026-12-31 05:57
updated: 2026-12-31 06:13
---

## Brief

Design passes with T1127. Slice 3 Java READ INTO of a GLOBAL record (SHS-021, 022); slice 4 check and graph with SAME AREA (SHS-026, 033; DFL-279 is changed there: it contradicts the run and HRLHLHPDF20A); slice 6 after T1126 (held.rs). SHS-036 stays unsettled (IBM p. 184).

## Log
- 2026-12-31 06:12 task-investigator: loop 0 study: studies/T1156.md. Scope is slices 2a–2c (from T1127 notes) and 3–8 (title + design §12; 5, 7, 8 not in the brief, D1). Trials with the 12-30 12:41 binary (run, compiled, Java, check, lint, analyze) in `/tmp/claude-1000/s/880630107846/scratchpad/T1156`. Size S / 6 h is too small: ~20–24 h, size L, cut into 7 tasks (D2). Assumptions A1–A13 for feasibility-checker; decisions D1–D6. Progress 15%: study written, gates not yet passed.

## Time
- 2026-12-31 05:57 → 06:13 task-investigator (16 min)

## Result

## Notes for others

- 2026-12-30 10:48 pm: takes over the rules 2a (INSPECT of MF and IBM), 2b (SET), 2c (INSPECT of GnuCOBOL with LEADING) of design/shared-storage.md from T1127.
- 2026-12-30 pm: takes the GnuCOBOL rule of LEADING from studies/T1085.md (never missed in 5470 cases of fixed shape); SHS-096, 097 may lose their refusal.
