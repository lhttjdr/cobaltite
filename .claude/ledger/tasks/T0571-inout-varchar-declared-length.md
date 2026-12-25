---
id: T0571
title: "Bind an IN OUT VARCHAR by its declared length (Pro*COBOL 10.2 p. 4-21), not its current value: a block that lengthens it beyond the bind fails"
owner: procobol-engineer
priority: high
size: M
estimate_h: 0.7
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0623-java-clob-1489
branch: t0623-java-clob-1489
depends: T0551
claims: database::Bind (declared length) and every builder: crates/cobaltite-interp, crates/cobaltite-plsql-base, crates/cobaltite-description/src/sql (oracle.rs, interpreted.rs), Java Jdbc/CobolDatabase
---

## Brief

From the T0551 review doubt 1 (tasks/T0551-size-text-bind-to-value.md, reviewer line 20:36 and author Log). Pro*COBOL binds a VARCHAR by its declared length (Programmer's Guide 10.2 p. 4-21); T0551 sizes each text bind by its current value, so an IN OUT bind in a PL/SQL block whose current value is over 8191 characters and that the block lengthens is too small. Add the declared length to database::Bind and size IN OUT/OUT binds by max(declared, value). Oracle test with COBALTITE_ORACLE_KEEP=1 in the task slot; Java equal to run; docs en/zh/ja (USQ056 paragraph). Coordinate with T0569/T0570 (same files): do T0571 first.

## Time

## Log

- 2026-12-25 pm: created from the T0551 review.

## Result

## Notes for others
- 2026-12-26 02:55 pm: dispatched from e6e325617 (T0605) in t0623-java-clob-1489; estimate 0.7 h.
