---
id: T0206
title: IBM/GnuCOBOL option defects - MDECK in PROCESS, CURRENCY(A), CBL DEFINE (cobc ignores), NUMCHECK reason, NOJAVAIOP default
owner: runtime-engineer
priority: medium
size: M
estimate_h: 0.8
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0206-ibm-gc-option-defects
branch: t0206-ibm-gc-option-defects
depends: [T0204]
claims: [crates/cobaltite-rules/src/options.rs and the runtime files named in the evidence]
evidence: tasks/T0200-audit-ibm-gc-esql-directives.md (batches A-F, Notes)
commits: []
updated: 2026-12-22
---
## Brief
First the defects: MDECK over-accepted (not allowed in PROCESS, PG 6.4), CURRENCY(A), CBL DEFINE counted although cobc ignores it (conditional_compilation.rs:94), wrong NUMCHECK reason (+ compatibility.md:4497), NOJAVAIOP default rejected; then OpenESQL (MF, priority 2) narrower refusals and GEN-SQLCA; CICS NOLENGTH/CICSECM per command; evidence.md records from T0200 Notes. Starts after its dependency merges (same file options.rs).
## Time
## Log
## Result
## Notes for others
- 2026-12-22 21:55 pm: split (brief had 7+ items): this task keeps the IBM/GC defects; OpenESQL narrower refusals, GEN-SQLCA and CICS NOLENGTH/CICSECM moved to T0229. Dispatched. Overlap: T0226 adds one directive entry to options.rs.
