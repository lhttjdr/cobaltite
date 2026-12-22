---
id: T0196
title: MF: accept HOSTARITHMETIC and NATIVE-FLOATING-POINT
owner: runtime-engineer
priority: high (downstream production directives, 2026-12-22)
size: S
estimate_h: 1.2
actual_min: 0
progress: 25
started: 2026-12-22 13:57
state: running
worktree: ../koopa-rs-t0196-mf-hostarith-nfp
branch: t0196-mf-hostarith-nfp
depends: [T0195]
claims: [directive rules for HOSTARITHMETIC/NATIVE-FLOATING-POINT, MAINFRAME_FLOATING_POINT start-up check]
evidence: tasks/T0195-mf-production-directives-support.md (Result table, candidates)
commits: []
updated: 2026-12-22 14:10
---
## Brief
T0195 candidates A and C: HOSTARITHMETIC (HRCDRHCDIR8C; SE 4.0 SP2 cyadir) results cut as decimals for DISPLAY/COMP-3/COMP-6 targets without ON SIZE ERROR (runtime already does, number.rs:558) — accept and test each target kind; NATIVE-FLOATING-POINT (HRCDRHCDIRBD, HRRTRHRTCF1I) = IEEE, accept; programs compiled with it skip the MAINFRAME_FLOATING_POINT start-up refusal. Anything not exactly covered stays refused with its page. Box down: write code/tests/docs (en/zh/ja, compatibility table), do not build or commit; report "ready for EC2" with exact commands.
## Time
- 2026-12-22 13:57 → (open) runtime-engineer
## Log
- 2026-12-22 13:57 runtime-engineer: started; read brief, T0195 Result; worktree at bb3aa4898 exists.
- 2026-12-22 14:10 runtime-engineer: contradiction found: NATIVE-FLOATING-POINT default is NATIVE in the Japanese cyadir of SE 4.0 SP2, 5.0, 5.1 (amc), NONATIVE in VC 4.0/6.0/8.0/11.0 ja and ED 3.0 ja. Third party per user (2026-12-22 "查第三方/勘误"): the English originals on docs-be.rocketsoftware.com, SE 5.1 WP2 rhcdirbd.htm, NE 5.1 WP1 rhcdirbd.htm, VC 8.0 en HRCDRHCDIRBD, all say "Default: NONATIVE-FLOATING-POINT" -> the Japanese SE pages are a translation slip (NO dropped); Cobaltite's NONATIVE default (MF_DEFAULTS) stands. 9 pages saved to main reference/ (SHA256 to add to SHA256SUMS in the branch). HCOMCMFLTPS002/007 (ED 11.0) and SE 5.1 WP2 chflpt.htm: NATIVE overrides the variable. Wayback offline again.
- 2026-12-22 14:10 runtime-engineer: design: HOSTARITHMETIC -> Effect::None (run already cuts decimal targets; COMP-6 items refused for MF anyway); NATIVE-FLOATING-POINT -> Settings flag -> ir::Program.native_floating_point -> interp/native skip the MAINFRAME_FLOATING_POINT start-up refusal when every program has it (a mix stays refused). Chose a Settings flag over a new run.* rule key to avoid touching all run files and rule counts. progress 25% (research done, 0/3 code parts).
## Result
## Notes for others
