---
id: T0188
title: Undefined bytes - check data sent by EXEC CICS / DLI / EXEC SQL before forgetting
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0188-undefined-cics-send
branch: t0188-undefined-cics-send
depends: [T0183, T0184]
claims: [crates/cobaltite-interp/src/undefined*, crates/cobaltite-interp/src/lib.rs]
evidence: SC34-7402 (CICS options), Pro*COBOL host input variables
commits: []
updated: 2026-12-22
---
## Brief
Leak found by the T0183/T0184 review (tasks/T0184-undefined-invoke-cics-link-args.md, Log 12:20): at the end of EXEC CICS blocks lib.rs next() only forget_own()s, without checking sent data. Affected: WRITEQ TS/TD FROM, START FROM, SEND FROM, PUT CONTAINER FROM, WRITE/REWRITE FILE FROM, RETURN COMMAREA, End::Dli I/O area, EXEC SQL input host variables. Example: short READ, then WRITEQ TS FROM(R), then DISPLAY R prints undefined bytes. Fix: check the sending options and SQL input hosts first (like called()), then forget only receiving options (INTO, SET). Branched from t0184 tip 9e3e05784 (contains T0181, T0183, T0184). Tests on EC2 may run alongside batch 198; box goes down right after the batch, so finish by ~13:15 or stop and leave it uncommitted-green. Tests per backend name the manual page.
## Time
## Log
## Result
## Notes for others
