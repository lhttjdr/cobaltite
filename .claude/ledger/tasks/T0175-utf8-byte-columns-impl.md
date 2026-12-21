---
id: T0175
title: "UTF-8 sources in MF/IBM/GC: count columns in bytes (implementation of T0172)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.2
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0169]
claims: [crates/cobaltite-cobol/src/{util,program_area}.rs, crates/cobaltite-core dialect counts_bytes, apps/cobaltite-cli/src/format.rs, apps/cobaltite-cli/tests/{input,format}.rs, crates/cobaltite-parser/tests/issues.rs github_30, docs input.md formatter.md evidence.md compatibility.md]
evidence: [SC28-3117-01 p. 648, SC28-3118-01 pp. 201/205, VC 12 en qEqyn_rdUHZxTI1S~ofKyA, HRLHLHINTR01U008, glossary UlZubuEfG3a7MzmmzMWEYg, cobc 3.2 measurements]
commits: []
updated: 2026-12-22
---

## Brief

Implement the decision in tasks/done/T0172-utf8-byte-columns-mf-ibm.md (Result: brief, tests to write with pages, drafted evidence.md text; "PM decision"). Dialect::counts_bytes becomes true for MF/IBM/GC with UTF-8 too; T0169's refusals then cover split UTF-8 characters; formatter and LSP follow counts_bytes (T0168). Apply tasks/T0172-reference-registration.patch in the branch. Edge inputs to test up front: fixed and variable, 6|7, 7|8, 72|73, comment lines, continuation literals, copybooks, D lines, check vs run, formatter columns, LSP positions, github_30 under MF/IBM/GC. Compatibility cells MF ◐ with reason. Start after T0169 is merged (same files).

## Time

## Log

## Result

## Notes for others
- From T0169 review 06:36 (tasks/done/T0169-…md): in a copybook, the Pro*COBOL refusal shown by `check` starts "line n:" without the copybook file name; fix it here (same code path).
