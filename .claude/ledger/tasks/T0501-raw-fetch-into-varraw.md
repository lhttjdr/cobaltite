---
id: T0501
title: "RAW column fetched into VAR RAW/VARRAW host variable gives hex text, not bytes (real database)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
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

## Log

- 2026-12-25 pm: created from T0445 Result (open points).

## Result

## Notes for others
- 2026-12-25 12:56 pm: dispatched (deps merged in batch 257, main d2e1916dd).
