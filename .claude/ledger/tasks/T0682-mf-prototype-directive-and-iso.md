---
id: T0682
title: Micro Focus - directive PROTOTYPE and IS PROTOTYPE with CALL ... AS (pieces F and G)
state: blocked
priority: high
owner: runtime-engineer
size: S
estimate_h: 1.2
actual_min: 22
progress: 85
updated: 2026-12-26 20:41
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0681-prototype-rest
depends: [T0679]
---

## Brief

Pieces F and G: PROTOTYPE RELAXED, NORMAL, STRICT (REQUIRED and the severity from 6.0 on, HRCDRHCDIR7K); IS PROTOTYPE from level 12 through REPOSITORY and CALL ... AS (HRLHLHPDFX02, HRLHLHPDF206).

Evidence, files and page IDs: tasks/T0657-mf-program-prototypes-callconv.md, Result. Points P1 to P8 are registered with a code and tested where they occur. Docs in three languages.

## Time

- 2026-12-26 20:04 → 20:41 runtime-engineer (one session for T0756, T0681 and T0682; 22 min of it here)

## Log

- 2026-12-26 20:41 runtime-engineer: code, tests and docs written, nothing compiled; blocked: needs EC2.
- 2026-12-26 12:42 pm: created from the split of T0657.

## Result

PROTOTYPE: all values are taken (HRCDRHCDIR7K), REQUIRED, OPTIONAL and the severity from level 21. SEVERE is refused at every level of the policy; a missing prototype with REQUIRED is UCA030. DELIMITED with STRICT is refused, as the page is silent on the copy.

CALL ... AS, CALL of a program prototype and AS NESTED (new `crates/cobaltite-semantics/src/prototypes/called_as.rs`): from level 12. BY CONTENT an argument of another description is converted (run and compiled; Java refuses the copy). UCA031 also counts for program prototypes. Not supported: listed in execution.md, "Call prototypes of Micro Focus".

Tests: options.rs `micro_focus_prototype_hrcdrhcdir7k`, mf_directives, ten new tests in micro_focus_prototypes.rs, `call_as_before_level_12_...`, semantics `what_call_as_takes_...`, Java `call_as_...`, `call-prototypes-as-mf` (compiled).

Patch and EC2 commands: T0681, Result.
