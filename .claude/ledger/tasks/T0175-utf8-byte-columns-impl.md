---
id: T0175
title: "UTF-8 sources in MF/IBM/GC: count columns in bytes (implementation of T0172)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.2
started: 2026-12-22 06:44
actual_min: 0
progress: 55
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0175-utf8-bytes
branch: t0175-utf8-bytes
depends: [T0169]
claims: [crates/cobaltite-cobol/src/{util,program_area}.rs, crates/cobaltite-core dialect counts_bytes, apps/cobaltite-cli/src/format.rs, apps/cobaltite-cli/tests/{input,format}.rs, crates/cobaltite-parser/tests/issues.rs github_30, docs input.md formatter.md evidence.md compatibility.md]
evidence: [SC28-3117-01 p. 648, SC28-3118-01 pp. 201/205, VC 12 en qEqyn_rdUHZxTI1S~ofKyA, HRLHLHINTR01U008, glossary UlZubuEfG3a7MzmmzMWEYg, cobc 3.2 measurements]
commits: []
updated: 2026-12-22 07:06
---

## Brief

Implement the decision in tasks/done/T0172-utf8-byte-columns-mf-ibm.md (Result: brief, tests to write with pages, drafted evidence.md text; "PM decision"). Dialect::counts_bytes becomes true for MF/IBM/GC with UTF-8 too; T0169's refusals then cover split UTF-8 characters; formatter and LSP follow counts_bytes (T0168). Apply tasks/T0172-reference-registration.patch in the branch. Edge inputs to test up front: fixed and variable, 6|7, 7|8, 72|73, comment lines, continuation literals, copybooks, D lines, check vs run, formatter columns, LSP positions, github_30 under MF/IBM/GC. Compatibility cells MF ◐ with reason. Start after T0169 is merged (same files).

## Time
- 2026-12-22 06:44 → (open) runtime-engineer

## Log
- 2026-12-22 06:44 runtime-engineer: started; read T0172 Result + PM decision; worktree at c6207c2c0

- 2026-12-22 07:05 runtime-engineer: f23c7bd61 reference registration (README hunk re-applied by hand after the T0169 row). Code: util::byte_encoding gives UTF-8 too (counts_bytes unchanged: MF/IBM/GC + Pro*COBOL); program_area per-dialect UTF-8 evidence (MF indirect; IBM SC28-3117-01 pp. 12/48/648; GC 72|73 keeps lead byte), UTF-8 unknown-bytes text, problems_but merges across/bytes with Pro*COBOL 'unicode'; compiler_directives refusal text named by file like AreaProblem. Tests written (input x3, format, lsp, github_30, util). EC2 round 1: check 0 warnings; cobol/grammars/issues ok; 4 failures fixed (layout case, LSP order, file-name prefix expectation). Found: Pro*COBOL line rules skip all copybook/INCLUDE lines (compiler_directives.rs replaced() early return), see Notes. Progress 55% (code+tests, round 2 running; docs open).

## Result

## Notes for others
- From T0169 review 06:36 (tasks/done/T0169-…md): in a copybook, the Pro*COBOL refusal shown by `check` starts "line n:" without the copybook file name; fix it here (same code path).
