---
id: T0348
title: "analyze --program: measure the cost of the project-wide name scan (T0338) and keep drill fast (cache names per file hash)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0348-drill-name-scan
branch: t0348-drill-name-scan
depends: [T0338]
claims: [apps/cobaltite-cli/src/analyze.rs, docs/graph-export.md]
evidence: tasks/T0338-graph-duplicate-program-ids.md (Result, Open)
updated: 2026-12-23
---

## Brief

Since T0338 (ed800c5c4), drill (`analyze --program X`) parses every other program file of the project for its program names so `@<unit>` ids equal the full graph. The proj100 drill timing table in docs/graph-export.md predates this. Remeasure on EC2 (proj100 and a large project). If drill time grows notably, make the names come from the incremental cache (keyed by source/copybook/option hashes, as the indexer path does) so unchanged files are not reparsed; ids must stay equal to the full graph. Update the table in en/zh/ja; tests for cache hit/miss and id equality.

## Time

## Log

- 2026-12-23 pm: created from T0338 Open.

## Result

## Notes for others
