---
id: T0501
title: "RAW column fetched into VAR RAW/VARRAW host variable gives hex text, not bytes (real database)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 5
actual_min: 0
progress: 5
state: running
worktree: ../koopa-rs-t0501-raw-fetch-varraw
branch: t0501-raw-fetch-varraw
depends: T0445
claims: crates/cobaltite-description sql/oracle.rs RAW column definition, Java JDBC RAW path, tests, docs
---

## Brief

Wrong data: with a real database, fetching a RAW column into a VAR RAW / VARRAW host variable gives the hex characters, not the bytes; sql/oracle.rs defines every RAW column as VARCHAR2(4000). Define/bind RAW as RAW per the Pro*COBOL guide (datatype tables) and ODPI-C; make Java JDBC equal. Change apps/cobaltite-cli/tests/oracle/varmf.cbl to check the RAW value directly instead of RAWTOHEX. See tasks/T0445-procobol-varchar-length-byte-order.md Result.
Standard checklist: Java does what run does or refuses before running; refusals tested at their place; docs en/zh/ja; compile before committing; Oracle tests via tools/oracle-test.sh (task slot).

## Time

- 2026-12-25 12:57 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from T0445 Result (open points).
- 2026-12-25 13:04 procobol-engineer: started. Finding: a RAW column must be defined as RAW only for columns which a FETCH/SELECT puts into a RAW/VARRAW/LONG (VAR)RAW host variable (a character host variable needs the hex, Table 4-9 note 3, 10.2 4-31). JDBC cannot redefine after the ResultSet (ORA-17028), so per-column at OPEN like `Cursor::nationals`: new `Cursor::raws` (IR cursor_locators, one small hunk outside T0500's ANSI path), `Database::open`/`nationals` get `raws`, conflict FETCHes refused as for nationals; Java mirrors. Size S is wrong: new estimate 4-5 h remaining.

## Result

## Notes for others
- 2026-12-25 12:56 pm: dispatched (deps merged in batch 257, main d2e1916dd).
