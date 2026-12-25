---
id: T0526
title: "VAR RAW host variable in a PL/SQL block is refused (valid code)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0533 T0535 T0541
claims: description sql/to_database.rs block binds (~277), Java CobolSql (~6841)
---

## Brief

Valid code refused: any EXEC SQL VAR ... IS RAW/VARRAW host variable used in a PL/SQL block is refused (now tested by tests/oracle-refused/raw-block). Support IN and IN OUT as a RAW bind with the item's size (Pro*COBOL 10.2 Table 4-9, 4.1.2.15/4.1.2.22; the PL/SQL chapter on host variables in blocks); measure on Oracle Free what comes back for a shorter/longer value and register a point where no page settles it.

Source: tasks/T0519-ansi-descriptor-raw-fetch.md and T0516-returning-raw-varraw.md (Result, Open). Done: code checklist of the ledger README (refusals at their place, Java same or refused before running, docs en/zh/ja, compatibility table, Oracle Free on the task slot).

## Time

## Log

- 2026-12-25 pm: created from the T0516/T0517/T0519 report.

## Result

## Notes for others
- 2026-12-25 17:17 pm: now depends on T0533/T0535 (same block-bind code in to_database.rs).
- 2026-12-25 19:43 pm: now also waits for T0541 (RAW/VARRAW binds, Java CobolSql overlap).
