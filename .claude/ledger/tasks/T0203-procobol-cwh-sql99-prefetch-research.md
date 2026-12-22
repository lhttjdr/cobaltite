---
id: T0203
title: Research - CWH_SQL99 (WITH HOLD on ROLLBACK), PREFETCH 10000-65535, options in both P(cobsql) and --precompiler-option
owner: manual-researcher
priority: high (audit 2026-12-22)
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: running
worktree: none
branch: none
depends: []
claims: []
evidence: tasks/T0201-audit-procobol-cobsql-options.md (rows 20, 28a, U items); description/src/sql.rs:301 ROLLBACK handling of WITH HOLD cursors may contradict CWH_SQL99=YES from 11.2
commits: []
updated: 2026-12-22 14:16
started: 2026-12-22 14:16
---
## Brief
Settle the 3 U items of T0201 with page IDs per Pro*COBOL version: CWH_SQL99 semantics and default by release, and whether today's ROLLBACK handling (sql.rs:301) is a defect; PREFETCH value range by release; precedence when an option is given both in PREPROCESS(cobsql) and --precompiler-option (MF COBSQL docs). Propose exact behaviour and tests. No code, no EC2.
## Time
- 2026-12-22 14:16 → (open) manual-researcher
## Log
## Result
## Notes for others
