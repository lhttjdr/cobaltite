---
id: T0979
title: Tables: SEARCH before the first paragraph in Java, INITIALIZE of a group with OCCURS DEPENDING ON
short: 表：3 处静默错误结果
state: review
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t0893-audit-tables-sort
branch: t0893-audit-tables-sort
depends: [T0893]
claims: [crates/cobaltite-java, crates/cobaltite-interp, crates/cobaltite-llvm (INITIALIZE)]
progress: 100
commits: [a632f396f]
actual_min: 59
updated: 2026-12-29
started: 2026-12-29 06:11
batch: 294
---

## Brief

Rows TABLE-073, 088, 043, 054 of design/cases/tables-sort.tsv (branch t0893-audit-tables-sort): the page and the expected result are there. 043 depends on the version (from 7.0 the maximum, 2.1 to 6.0 the older rule), so it goes through the rule files.

## Log

## Cases

TABLE-043, 054, 073, 088, 224 to 228, 247 to 249 of design/cases/tables-sort.tsv.

## Time

- 2026-12-29 06:18 → 07:10 runtime-engineer (the rule key, tests on i-02ce7c4a7bf3fb690)
- 2026-12-29 06:11 → 06:18 runtime-engineer (code, tests and docs written, nothing compiled)

## Result

- Java: `flow_of` (procedures.rs) takes the statements of every phrase, not only of those in a list, which lacked WHEN of SEARCH.
- INITIALIZE: the key `run.initialize-depending`, `as-receiver` or `all`. Micro Focus has `all` from VC-7.0 on (`since`), GnuCOBOL is measured (PROBE65, cobc 3.2, eight values of -std), RM/COBOL has it from its manual (LRM p. 335), IBM and ISO 1985 have `open` with what was done before. A rule file can set it back.
- Guide: docs/using/initialize-depending.md, with a test.

- Precheck of a632f396f against bbe682b59: ok (708 s), all six steps; 40, 6, 21, 4, 6, 176 passed, 0 failed.
- The whole suites ran on d4b165909, which differs from a632f396f only in one test: java 951 passed, 0 failed; interp 1701 passed, 1 failed (`initialize_hrlhlhpdf90b`, which expected the older refusal; corrected, passes in the precheck).
- INITIALIZE of a group of variable length with bit items runs from 7.0 on; up to 6.0 it stays refused.
- `check` does not tell the refusal with ODOSLIDE (TABLE-054, 226, 248: `no`).

## Notes for others
