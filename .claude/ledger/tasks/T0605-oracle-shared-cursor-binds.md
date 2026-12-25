---
id: T0605
title: "Shared Oracle cursor: same statement text with different bind lengths in run and Java"
owner: procobol-engineer
priority: high
size: M
estimate_h: 3
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0605-oracle-shared-cursor
branch: t0605-oracle-shared-cursor
depends: T0551
claims: crates/cobaltite-description/src/sql/oracle*.rs (bind sizing), Java CobolSql binds, apps/cobaltite-cli/tests/oracle.rs
---

## Brief

From T0551 (tasks/T0551-size-text-bind-to-value.md, Result and review 00:44): Oracle gave a different result (1 vs ORA-1401) for a setNString of 32766 characters depending on whether it reused the cursor of the same statement text run with another length. run and Java execute one statement text with different bind lengths (a cursor in a loop with PIC X/N binds near the limits). Measure on Oracle Free whether a shared cursor changes their results (bind of length n after n-1, near 4000/32767 bytes, CHAR/VARCHAR2/NCHAR), and fix or pin. Also check `a_text_bind_sized_to_its_value_guid_2a4c92cd`, which reuses statement texts at several lengths and may flake the same way. A wrong result here is high (Pro*COBOL).

## Time

## Log

- 2026-12-26 pm: created from the T0551 review doubts.

## Result

## Notes for others
- 2026-12-26 01:06 pm: dispatched from origin/main a480da89b.
