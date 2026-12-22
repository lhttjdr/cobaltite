---
id: T0206
title: IBM/CICS/OpenESQL/GnuCOBOL options - over-acceptances and narrower refusals (audit T0200)
owner: runtime-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree: (create from main when dispatched)
branch: ibm-gc-esql-options-batch
depends: [T0204, T0217]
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
