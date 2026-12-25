---
id: T0499
title: "MF file-name mapping fixes from T0495 (path lists, COBCONFIG_, COBDATA, $x), Rust and Java"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0499-mf-file-mapping-23
branch: t0499-mf-file-mapping-23
depends: T0243
claims: crates/cobaltite-runtime files.rs + configuration.rs mapping, cobaltite-java runtime CobolFile.java/Cobol.java mapping, tests, docs/execution.md (en/zh/ja), compatibility README
---

## Brief

Implement changes A-G of tasks/T0495-mf23-file-mapping-check.md (Result), with tests 1-9 listed there (page IDs given). Rust and Java together, kept equal by cross-check tests. Priority high: valid MF code refused (path lists) and wrong file found (COBCONFIG_/COBDATA at 2.1-5.0 on Windows).
PM decision on F: follow BKFHFHNAMEU002 / HHFLCHNAME06: keep an unmapped last `$x` element instead of refusing it, at all levels from 13.
Start after T0243 merges (same files.rs code). Standard checklist: refusals tested at their place; nothing runs before a refusal; docs en/zh/ja; compile before committing.

## Time

## Log

- 2026-12-25 pm: created from T0495 Result.

## Result

## Notes for others
- 2026-12-25 12:56 pm: dispatched (deps merged in batch 257, main d2e1916dd).
- 2026-12-25 12:56 pm: T0502/T0503 now depend on T0499 (same files: Java CobolFile, configuration.rs).
