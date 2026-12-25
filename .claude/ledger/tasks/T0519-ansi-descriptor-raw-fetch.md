---
id: T0519
title: "FETCH INTO an ANSI descriptor item of TYPE 23/15 (RAW/VARRAW) probably gives hex, not bytes"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 50
state: running
worktree: ../koopa-rs-t0516-raw-followups
branch: t0516-raw-followups
depends: T0516 (same branch, after it)
claims: crates/cobaltite-description/src/sql (ANSI descriptor fetch), Java CobolSql ANSI path
---

## Brief

Suspected wrong data found in the T0501 review (tasks/T0501-raw-fetch-into-varraw.md, 2026-12-25 13:4x): T0501 made RAW/LONG RAW columns arrive as bytes in VAR ... IS RAW/VARRAW host variables, but an ANSI dynamic FETCH INTO a descriptor whose item TYPE is 23 (RAW) or 15 (VARRAW) likely still gets hex characters. First confirm with a test on Oracle Free (task slot); if so, follow the T0501 design (Cursor::raws / Value::Bytes) for descriptor items. Basis: Pro*COBOL 10.2 Table 4-9 (RAW external types plain I/O; note 3 only for character types) and the ANSI dynamic SQL chapter (TYPE codes). Rust and Java.

Done: code checklist of the ledger README; T0500 (ANSI length fields) touches the same path, so start after it merges.

## Time
- 2026-12-25 14:46 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from T0501 review.
- 2026-12-25 15:21 procobol-engineer: confirmed on Oracle Free (task slot): tests/oracle/ansiraw.cbl, RAW column into TYPE 23 REF DATA item got "0304" (hex chars; run, compiled and Java refused for length 4 into 2). Design: the TYPE is known only at FETCH, after OPEN defined the columns, and JDBC cannot define again after execute, so Database::nationals on a regular cursor sets 'hexed' columns (RAW defined as text, now into RAW-typed items) whose hex comes back as bytes (exact inverse of note 3); to_database/CobolSql call it before each descriptor FETCH whose items differ.

## Result

## Notes for others
- 2026-12-25 14:46 pm: dispatched (main dc4fe1c8c, user approved box round 14:47).
