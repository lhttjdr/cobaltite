---
id: T0577
title: "OpenESQL SQL{CALL P(:NAMES)} with kind=postgresql and no connection ends Ok(0) with no -19701 and no refusal"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.7
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0577-openesql-call
branch: t0577-openesql-call
depends: T0512 T0576
claims: OpenESQL CALL path (cobaltite-description sql/odbc, to_odbc.rs, cobaltite-interp sql), docs/using/input/openesql.md; not CobolDatabase.java (T0605); new points from USQ091
---

## Brief

From T0512 (tasks/T0512-openesql-host-tables-types.md, Result "Open"/Notes). Seen but not investigated by T0512. A statement without a connection must give the documented error (-19701 or the page's code) or be refused; find why CALL with host tables slips through, fix at the source, test. Tests naming the page; Java equal to run or refusing "not yet" before running; docs en/zh/ja (openesql.md, compatibility README).

## Time

## Log

- 2026-12-25 pm: created from the T0512 report.

## Result

## Notes for others
- 2026-12-25 22:15 pm: T0512 used USQ081–USQ088; next free USQ089 (T0575 keeps USQ080).
- 2026-12-26 01:22 pm: note (T0580): host tables in CALL through ODBC wait on this task (CALL through ODBC is refused as a whole).
- 2026-12-26 02:41 pm: dispatched from main after batch 277 (t0577-openesql-call); estimate now 0.7 h.
