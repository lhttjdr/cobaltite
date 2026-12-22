---
id: T0196
title: MF: accept HOSTARITHMETIC and NATIVE-FLOATING-POINT
owner: runtime-engineer
priority: high (downstream production directives, 2026-12-22)
size: S
estimate_h: 1.2
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0196-mf-hostarith-nfp
branch: t0196-mf-hostarith-nfp
depends: [T0195]
claims: [directive rules for HOSTARITHMETIC/NATIVE-FLOATING-POINT, MAINFRAME_FLOATING_POINT start-up check]
evidence: tasks/T0195-mf-production-directives-support.md (Result table, candidates)
commits: []
updated: 2026-12-22
---
## Brief
T0195 candidates A and C: HOSTARITHMETIC (HRCDRHCDIR8C; SE 4.0 SP2 cyadir) results cut as decimals for DISPLAY/COMP-3/COMP-6 targets without ON SIZE ERROR (runtime already does, number.rs:558) — accept and test each target kind; NATIVE-FLOATING-POINT (HRCDRHCDIRBD, HRRTRHRTCF1I) = IEEE, accept; programs compiled with it skip the MAINFRAME_FLOATING_POINT start-up refusal. Anything not exactly covered stays refused with its page. Box down: write code/tests/docs (en/zh/ja, compatibility table), do not build or commit; report "ready for EC2" with exact commands.
## Time
## Log
## Result
## Notes for others
