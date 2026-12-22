---
id: T0204
title: MF directives batch 1 - options.rs-only fixes from audits T0198/T0199
owner: runtime-engineer
priority: high (audit 2026-12-22)
size: M
estimate_h: 1.2
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0204-mf-directives-b1
branch: t0204-mf-directives-b1
depends: [T0198, T0199]
claims: [crates/cobaltite-rules/src/options.rs (MF part; not HOSTARITHMETIC/NATIVE-FLOATING-POINT lines, T0196), crates/cobaltite-rules/tests/mf_directives.rs, crates/cobaltite-rules/rules/MF-run.toml]
evidence: tasks/T0198-audit-mf-directives-1.md and tasks/T0199-audit-mf-directives-2.md (Result tables, batch B1 of each)
commits: []
updated: 2026-12-22
---
## Brief
Implement the options-only items of both audits (their batch B1): INITIAL"1" default accepted (GUID-757FB533); SSRANGE"3" via existing EmptyParts (HRCDRHCDIR6Q); COMP"DISPLAY" (HRCDRHCDIR1Z); ANALYZE/EANIM/GANIM/RNIM/XNIM/EDITOR/STRUCT/LOGICOPT as OnlyOutside (refused in $SET only; OC 4.1 cyadir); LITVAL-SIZE 1-3 default (HRCDRHCDIR47; P64 stays refused with reason); stale/empty reasons fixed with page IDs (BS2000, CHECKDIV"ILZERO", CURRENCY-SIGN, SWITCH-TYPE"3", DEFAULTBYTE, FDCLEAR, NOPRESERVECASE reason, the empty-message row of T0199); defects: CHECKDIV"ANSI" must not be "ignored" (VC 12.0: undefined result → refuse the undefined case), CURRENCY-SIGN must refuse PICTURE symbols. NOCANCEL: keep refused, reason "reserved for internal use" with page. Record the audits' searched-without-result lists in docs/evidence.md (en/zh/ja); add the VC 12.0 CHECKDIV page to reference/ with README row and SHA256SUMS line. Tests: mf_directives.rs rows + a behaviour test per accepted value, naming pages. Docs en/zh/ja, compatibility table. Run-time refusal items (NOCHECKDIV, COMP overflow, PARAMCOUNT, SWITCH-TYPE"2", NOKEYCHECK, COMP"PACKED" unsigned) are NOT in this task (next batch). Box down: write only, no build/commit; report "ready for EC2" with commands.
## Time
## Log
## Result
## Notes for others
