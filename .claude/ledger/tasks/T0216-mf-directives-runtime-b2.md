---
id: T0216
title: MF run-time directives B2: COMP without value (overflow), NOKEYCHECK, SWITCH-TYPE"2", STICKY-LINKAGE"2"
owner: runtime-engineer
priority: 1
size: M
estimate_h: 1.2
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0216-mf-directives-runtime-b2
branch: t0216-mf-directives-runtime-b2
depends: [T0205]
claims: [crates/cobaltite-rules/src/options.rs, runtime files named in the evidence]
evidence: [tasks/T0198-audit-mf-directives-1.md and tasks/T0199-audit-mf-directives-2.md (rows and pages), tasks/T0205-mf-directives-runtime-refusals.md Result]
commits: []
updated: 2026-12-22
---

## Brief
Split from T0205 (its Result lists what is left). Implement each directive per its audit row and page in T0198/T0199: accept and execute what the page defines, refuse at run time or compile time what it leaves undefined, with reason + page. Tests name pages; docs en/zh/ja, compatibility counts and tables. Serial with T0206 and the other options.rs tasks.

## Time

## Log

## Result

## Notes for others

- 2026-12-22 17:45 pm: dispatched (code only, box down).
