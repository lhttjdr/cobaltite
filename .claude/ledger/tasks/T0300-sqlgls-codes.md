---
id: T0300
title: "SQLGLS returns the statement text with its own codes"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0300-sqlgls-codes
branch: t0300-sqlgls-codes
depends: T0279, T0291
claims: runtime last_statement type, interp/native SQLGLS, java CobolSql (SQLGLS)
evidence: Pro*COBOL Programmer's Guide (SQLGLS); see T0279 Result
commits:
updated: 2026-12-23 10:16
---

## Brief

From T0279 Open: `CALL "SQLGLS"` gives the last statement text with the NLS_LANG set's own codes, not the codes of the source (e.g. X'81E0' for a source X'8790'). Keep the codes: last_statement carries `Codes`, and interp, native and Java return the source's bytes. Tests with Shift_JIS ≒, docs en/zh/ja.

## Time
- 2026-12-23 10:16 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from T0279 Open.

## Result

## Notes for others
- 2026-12-23 10:15 pm: dispatched from t0301-sql-text 88fa4f5cd (contains T0291). CobolSql.java is shared with T0292 (binds/fetch/log) and T0301 (textInNlsLang): edit only your own region.
