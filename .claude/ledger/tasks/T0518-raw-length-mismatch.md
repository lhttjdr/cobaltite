---
id: T0518
title: "RAW longer or shorter than a fixed VAR RAW item or the VARRAW data: what Oracle does"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0501
claims: description sql raw fetch refusals, docs/unspecified-behaviour.md
---

## Brief

Now refused without a page. First search the Pro*COBOL/Pro*C guides and OCI guide for truncation/padding of RAW into a fixed or varying item (indicator, ORA-01406?); if the manual settles it, implement; if not, register a point (refuse default; measured = Oracle Free behaviour, measured on the task slot).

Source: tasks/T0501-raw-fetch-into-varraw.md (Result, Open). Done: per the code checklist in the ledger README (tests naming the page at the place, Java same or refused before running, docs en/zh/ja, compatibility table, 0 warnings, committed green).

## Time

## Log

- 2026-12-25 pm: created from T0501 report.

## Result

## Notes for others
