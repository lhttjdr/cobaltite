---
id: T0533
title: "plsql=database: incoming text over 8191 chars ends with an unclear 'Oracle client failed: DPI-1019' refusal"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0506
claims: description sql/to_database.rs bind sizing, messages
---

## Brief

From T0506 (tasks/T0506-db-path-text-bind-cut.md, Notes for others): On the database path a host value longer than the client bind limit is rejected by ODPI-C (DPI-1019, exit 3, before the block) with a message that does not say what the program did wrong. Give a clear refusal before anything runs that names the limit and the page, or bind it as the pages say if they allow it. Tests name the page IDs; Java equal or refused before running; docs en/zh/ja. Points: ask the PM for a USQ code. Start after T0506 is merged.

## Time

## Log

- 2026-12-25 pm: created from T0506 report.

## Result

## Notes for others
- 2026-12-25 16:54 pm: from T0506 fix: a CALL returning more than the PL/SQL bind (30000 bytes) ends with DPI-1037/ORA-01406, refused as "the Oracle client failed" (exit 3) in run and Java. Same kind of unclear refusal: cover it here too.
