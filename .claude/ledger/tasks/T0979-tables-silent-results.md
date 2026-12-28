---
id: T0979
title: Tables: SEARCH before the first paragraph in Java, INITIALIZE of a group with OCCURS DEPENDING ON
short: 表：3 处静默错误结果
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t0893-audit-tables-sort
branch: t0893-audit-tables-sort
depends: [T0893]
claims: [crates/cobaltite-java, crates/cobaltite-interp, crates/cobaltite-llvm (INITIALIZE)]
progress: 70
started: 2026-12-29 06:11
batch: 294
---

## Brief

Rows TABLE-073, 088, 043, 054 of design/cases/tables-sort.tsv (branch t0893-audit-tables-sort): the page and the expected result are there. 043 depends on the version (from 7.0 the maximum, 2.1 to 6.0 the older rule), so it goes through the rule files.

## Log

## Cases

TABLE-043, 054, 073, 088, 224 to 228, 247 to 249 of design/cases/tables-sort.tsv.

## Time

- 2026-12-29 06:11 → 06:18 runtime-engineer (code, tests and docs written, nothing compiled)

## Result

Written, not committed, not compiled: it needs a machine. What to run: `-p cobaltite-cli --test table_cases --test file_cases`, `-p cobaltite-rules --test releases --test design_cases --test docs_contents --test manual_pages`, `-p cobaltite-interp`, `-p cobaltite-java`.

- Java: `flow_of` (procedures.rs) takes the statements of every phrase, not only of those in a list, which lacked WHEN of SEARCH.
- INITIALIZE: `mf_initialize_sets_all_occurrences` (cobaltite-rules lib.rs) asks for the release, as 6.0 and 7.0 have the same level. It is no key of the rule files: ANSI 85 forbids such an INITIALIZE and IBM says nothing, so a key would claim something for every dialect.
- Guide: docs/using/initialize-depending.md, with a test.

## Notes for others
