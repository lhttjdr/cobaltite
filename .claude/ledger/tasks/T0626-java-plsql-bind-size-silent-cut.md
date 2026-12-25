---
id: T0626
title: "Java: SQL inside a PL/SQL block with a short VARCHAR2 bind cuts text to 4000 bytes silently (RPAD) or gives ORA-01489; run gives the longer text"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0623
claims: crates/cobaltite-java/src/CobolDatabase.java (block binds), apps/cobaltite-cli/tests/oracle.rs (T0623 test)
---

## Brief

Left by T0623 (tasks/T0623-java-clob-concat-sjis-1489.md, Open), pinned there as differences and documented:
(a) SQL inside a PL/SQL block with a short VARCHAR2 bind: Oracle sizes the expression by the declared bind size, the JDBC driver declares at most 4000 bytes; ORA-01489, or RPAD cuts silently. A silent cut is a wrong result, so high.
(b) SQL with a CHARF of 1001-2000 bytes that are not valid UTF-8, client and database AL32UTF8: ORA-01489.
Find a way to declare the size run uses (for example a local variable of that size in the wrapped block, or another setter), and measure it on both databases. A blanket refusal of (a) is ruled out: it would refuse WHERE X = UPPER(:1). If no way exists, refuse only the expressions that can differ, or warn, and say so to the PM first. Turn the pinned differences into equalities; docs en/zh/ja.

## Time

## Log

- 2026-12-26 03:27 pm: created from the T0623 report.

## Result

## Notes for others
