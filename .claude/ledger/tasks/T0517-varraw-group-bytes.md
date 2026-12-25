---
id: T0517
title: "A VARRAW / LONG VARRAW group (length + data) cannot take bytes"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0516-raw-followups
branch: t0516-raw-followups
depends: T0516 (same branch, after it)
claims: crates/cobaltite-description/src/sql (host value conversion), Java sql runtime
---

## Brief

Valid code refused: a VARRAW or LONG VARRAW group (length item plus data, Pro*COBOL 4.1.2.22) fed bytes fails with 'needs a text' (also with answers). Make the group take bytes: set the length item and the data as the manual says; Rust and Java; varmf.cbl back to a VARRAW group.

Source: tasks/T0501-raw-fetch-into-varraw.md (Result, Open). Done: per the code checklist in the ledger README (tests naming the page at the place, Java same or refused before running, docs en/zh/ja, compatibility table, 0 warnings, committed green).

## Time
- 2026-12-25 14:46 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from T0501 report.

## Result

## Notes for others
- 2026-12-25 14:46 pm: dispatched (main dc4fe1c8c, user approved box round 14:47).
