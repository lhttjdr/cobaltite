---
id: T0500
title: "ANSI dynamic SQL DATA length field in machine byte order (TYPE 9/15/94/95); SQLADR COMP refusal as USQ053"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0500-ansi-dynamic-length-order
branch: t0500-ansi-dynamic-length-order
depends: T0445
claims: crates/cobaltite-ir/src/sql.rs ansi_typed, cobaltite-interp sql ANSI dynamic, cobaltite-java ansiTyped, tests, docs
---

## Brief

Wrong data: ANSI dynamic SQL DATA from a PIC X with TYPE 9, 15, 94 or 95 still reads the length field high-order byte first; the run.byte-order rule (T0445) does not reach ansi_typed / ansiTyped at run time. Fix per Pro*COBOL 19c F.1.2 (GUID-5EBBE48C), as T0445 did for VAR. Also make the Method 4 CALL "SQLADR" COMP-buffer refusal the registered point USQ053 instead of a plain error. Delete todo item 41 when done. See tasks/T0445-procobol-varchar-length-byte-order.md Result.
Standard checklist: Java does what run does or refuses before running; refusals tested at their place; docs en/zh/ja; compile before committing; Oracle tests via tools/oracle-test.sh (task slot).

## Time

## Log

- 2026-12-25 pm: created from T0445 Result (open points).

## Result

## Notes for others
- 2026-12-25 12:56 pm: dispatched (deps merged in batch 257, main d2e1916dd).
