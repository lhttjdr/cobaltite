---
id: T0205
title: MF directives batch 2 - refuse at run time instead of up front
owner: runtime-engineer
priority: high
size: M
estimate_h: 2
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0205-mf-runtime-refusals
branch: t0205-mf-runtime-refusals
depends: [T0204]
claims: [crates/cobaltite-rules/src/options.rs and the runtime files named in the evidence]
evidence: tasks/T0198-audit-mf-directives-1.md (B3), tasks/T0199-audit-mf-directives-2.md
commits: []
updated: 2026-12-22
---
## Brief
NOCHECKDIV (refuse only division by zero, VC 12.0 Z6vC1BSsRIsd7rmAXRBZ4A), COMP no value (overflow at run time, 1Z), NOPARAMCOUNTCHECK (fewer arguments / main with Linkage, 51), SWITCH-TYPE"2" (6V), NOKEYCHECK (defer OPEN 39 to keyed I/O, 3Z), COMP"PACKED" unsigned only, NOPRESERVECASE XML upper-case (C9); then T0199 V* items SYMBSTART"0", RWHARDPAGE, STICKY-LINKAGE"2", DIRECTIVES-IN-COMMENTS, SPZERO, DBSPACE"MIXED" (after T0193). Split if larger than M. Starts after its dependency merges (same file options.rs).
## Time
## Log
## Result
## Notes for others

- PM: also CHECKDIV"ANSI"/"ISO2002"/plain CHECKDIV: division by zero result undefined (VC 12.0 Z6vC1BSsRIsd7rmAXRBZ4A) -> refuse at run time, same mechanism as NOCHECKDIV (from T0204 Open).

## Notes for others (pm 15:11)
- From T0204 review (tasks/T0204-mf-directives-batch-options.md): add page to LITVAL-SIZE "not before a program" refusal; late "Initial" directives that change nothing still pass (general gap, options.rs ~1293).
- From T0204 delta review: compatibility.md (en/zh/ja) CURRENCY-SIGN refusal line should mention lower-case non-symbol letters (only evidence.md does).

- 2026-12-22 15:40 pm: dispatched (code only, box down; tests in the next approved round).
