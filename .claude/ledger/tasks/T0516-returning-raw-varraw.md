---
id: T0516
title: "RETURNING a RAW column into a VARRAW host variable arrives as hex text"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 60
started: 2026-12-25 14:46
state: running
worktree: ../koopa-rs-t0516-raw-followups
branch: t0516-raw-followups
depends: T0501
claims: crates/cobaltite-description/src/sql (returning path), Java sql runtime
---

## Brief

Wrong data: after T0501, SELECT/FETCH of RAW into VAR ... IS RAW/VARRAW give bytes, but RETURNING ... INTO still gives hex characters. Same basis as T0501 (Pro*COBOL 10.2 Table 4-9 note 3, 4.1.2.15, 4.1.2.22). Make RETURNING follow the T0501 design (Cursor::raws / Value::Bytes); Rust and Java.

Source: tasks/T0501-raw-fetch-into-varraw.md (Result, Open). Done: per the code checklist in the ledger README (tests naming the page at the place, Java same or refused before running, docs en/zh/ja, compatibility table, 0 warnings, committed green).

## Time
- 2026-12-25 14:46 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from T0501 report.
- 2026-12-25 14:59 procobol-engineer: code done: Returning::Raw (database.rs, oracle.rs bind RAW 32767 + bytes, to_database.rs Value::Bytes, interpreted.rs rows_out passes raw), Java Returning "Raw" (VARBINARY + getBytes); stale cell() comment fixed; block VAR RAW is refused (to_database.rs 274, CobolSql 6841) and was untested -> new tests/oracle-refused/raw-block (run, compiled, Java); varmf RETURNING case; docs en/zh/ja. Oracle run 1 started.

## Result

## Notes for others

- 2026-12-25 pm note (from T0501 review, tasks/T0501-raw-fetch-into-varraw.md): also fix the stale comment in oracle.rs cell() ~510 ("RAW ... defined as texts"), and add a test of a VAR RAW host variable IN OUT in a PL/SQL block (now bound as RAW, type 23).
- 2026-12-25 14:46 pm: dispatched (main dc4fe1c8c, user approved box round 14:47).
