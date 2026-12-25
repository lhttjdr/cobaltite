---
id: T0516
title: "RETURNING a RAW column into a VARRAW host variable arrives as hex text"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0501
claims: crates/cobaltite-description/src/sql (returning path), Java sql runtime
---

## Brief

Wrong data: after T0501, SELECT/FETCH of RAW into VAR ... IS RAW/VARRAW give bytes, but RETURNING ... INTO still gives hex characters. Same basis as T0501 (Pro*COBOL 10.2 Table 4-9 note 3, 4.1.2.15, 4.1.2.22). Make RETURNING follow the T0501 design (Cursor::raws / Value::Bytes); Rust and Java.

Source: tasks/T0501-raw-fetch-into-varraw.md (Result, Open). Done: per the code checklist in the ledger README (tests naming the page at the place, Java same or refused before running, docs en/zh/ja, compatibility table, 0 warnings, committed green).

## Time

## Log

- 2026-12-25 pm: created from T0501 report.

## Result

## Notes for others

- 2026-12-25 pm note (from T0501 review, tasks/T0501-raw-fetch-into-varraw.md): also fix the stale comment in oracle.rs cell() ~510 ("RAW ... defined as texts"), and add a test of a VAR RAW host variable IN OUT in a PL/SQL block (now bound as RAW, type 23).
