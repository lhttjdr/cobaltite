---
id: T0519
title: "FETCH INTO an ANSI descriptor item of TYPE 23/15 (RAW/VARRAW) probably gives hex, not bytes"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 29
progress: 100
started: 2026-12-25 15:12
state: merged
finished: 2026-12-25 15:48
updated: 2026-12-25 15:48
commits: [ca533cd96, b3f6593a0]
worktree: ../koopa-rs-t0516-raw-followups
branch: t0516-raw-followups
depends: T0516 (same branch, after it)
claims: crates/cobaltite-description/src/sql (ANSI descriptor fetch), Java CobolSql ANSI path
---

## Brief

Suspected wrong data found in the T0501 review (tasks/T0501-raw-fetch-into-varraw.md, 2026-12-25 13:4x): T0501 made RAW/LONG RAW columns arrive as bytes in VAR ... IS RAW/VARRAW host variables, but an ANSI dynamic FETCH INTO a descriptor whose item TYPE is 23 (RAW) or 15 (VARRAW) likely still gets hex characters. First confirm with a test on Oracle Free (task slot); if so, follow the T0501 design (Cursor::raws / Value::Bytes) for descriptor items. Basis: Pro*COBOL 10.2 Table 4-9 (RAW external types plain I/O; note 3 only for character types) and the ANSI dynamic SQL chapter (TYPE codes). Rust and Java.

Done: code checklist of the ledger README; T0500 (ANSI length fields) touches the same path, so start after it merges.

## Time
- 2026-12-25 15:12 → 2026-12-25 15:30 procobol-engineer (18 min)
- 2026-12-25 15:37 → 2026-12-25 15:48 procobol-engineer (11 min)

## Log

- 2026-12-25 pm: created from T0501 review.
- 2026-12-25 15:21 procobol-engineer: confirmed on Oracle Free (task slot): tests/oracle/ansiraw.cbl, RAW column into TYPE 23 REF DATA item got "0304" (hex chars; run, compiled and Java refused for length 4 into 2). Design: the TYPE is known only at FETCH, after OPEN defined the columns, and JDBC cannot define again after execute, so Database::nationals on a regular cursor sets 'hexed' columns (RAW defined as text, now into RAW-typed items) whose hex comes back as bytes (exact inverse of note 3); to_database/CobolSql call it before each descriptor FETCH whose items differ.
- 2026-12-25 15:30 procobol-engineer: done, state review (Result).
- 2026-12-25 15:48 procobol-engineer: review return (reviewer adff60405268b15b1): flags were refreshed only by FETCH INTO DESCRIPTOR, so a later host-variable FETCH got bytes. Fixed: every FETCH of an open cursor tells the database (to_database.rs ~953, CobolSql ~7417; empty list for host variables/SQLDA). ansiraw.cbl/.toml: FETCH INTO :X1..:X4 PIC X(4) between the descriptor FETCHes -> hex (DYN widened to 400). Full Oracle: description 66/66, 13/13, oracle 19/19, oracle_sjis 8/8; interp sql 176/176, java sql 204/204; check 0 warnings. Commit b3f6593a0. LONG RAW descriptor test (optional) not added: needs a table, item TYPE 24 is covered with a RAW column.

## Result

Commits ca533cd96, b3f6593a0 (review fix: every FETCH of an open cursor refreshes the flags, so a host-variable FETCH after a descriptor FETCH gets hex; tested in ansiraw.cbl) on t0516-raw-followups.
- Confirmed on Oracle Free (task slot): RAW column into ANSI descriptor item TYPE 23 got hex characters (run, compiled, Java).
- Done: before each FETCH INTO an ANSI descriptor whose items with DATA have a RAW type (15, 23, 24, 95; ansi_raws / ansiRaws) differ from the last, Database::nationals tells the database; for a cursor which OPEN defined, oracle.rs (OpenCursor::hexed, row_cells) and CobolDatabase (Open.hexed, row) give the hex text of those RAW columns back as bytes (exact inverse of note 3; JDBC cannot define again after execute, so no redefine). A later FETCH into CHARF items gets hex again (tested, uppercase ABFF measured).
- Refusals added: none (two internal errors for impossible states: non-hex text, PIC N set changed).
- Tests: tests/oracle/ansiraw.cbl/.toml (TYPE 15, 23, 24, 95, then CHARF; database run/compiled/Java and answers); final full Oracle run description 66/66, 13/13, oracle 19/19, oracle_sjis 8/8; interp sql 176/176; java sql 204/204; rules manual_pages 3/3; 0 warnings.
- Docs en/zh/ja: sql.md, java.md, compatibility README.
- Open: items without DATA (GET DESCRIPTOR) keep the hex value as before (GET into a VAR RAW host variable would get hex bytes); Method 4 SQLDA with SELDVTYP 23 not looked into; Java's DBMS_SQL route (regular cursor with a LONG at a JA16SJIS database) does not apply 'hexed'. Candidates for a follow-up.

## Notes for others
- 2026-12-25 14:46 pm: dispatched (main dc4fe1c8c, user approved box round 14:47).
- 2026-12-25 15:31 pm: commits verified (7fa2ee9e2, c77f54f64, ca533cd96); joint review dispatched. Follow-ups T0525, T0526.
- 2026-12-25 15:37 pm: returned: flags refreshed only on descriptor FETCH (to_database.rs:953, CobolSql.java:7416); later host FETCH gets bytes in PIC X (wrong data). Sent back to a6d22aa5bf3f220d8.
- 2026-12-25 15:49 pm: fix b3f6593a0 verified; re-review sent.
- 2026-12-25 15:49 pm: re-review PASS (b3f6593a0); ready-to-merge; batch 263 now.
- 2026-12-25 16:01 pm: merged in batch 263 (main 7810f2180).
