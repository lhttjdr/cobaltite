---
id: T0498
title: "OpenESQL part 2: split the rest into tasks"
owner: pm
priority: high
size: S
estimate_h: 0.5
actual_min: 0
progress: 100
state: merged
worktree:
branch:
depends: T0144
claims: ledger only
---

## Brief

After T0144 merges, split the rest of OpenESQL into tasks (one agent each), from T0144 Result "Round 2": INIT auto-connect, dynamic SQL, stored procedures, host tables, scrollable cursors and CURRENT OF, SET CONNECTION, statement prefixes, binary columns, cutting texts with SQLWARN1, COMP-1/2 as SQL_DOUBLE, Java over JDBC. Also a database test for the SELECT INTO warning merge (PostgreSQL gives none at fetch; find a source). Priority: high (MF valid code refused).

## Time

## Log

- 2026-12-25 pm: created from T0144 round 2 report.

## Result

## Notes for others
- 2026-12-25 13:00 pm: from T0144 re-review (add as a task when splitting): (a) UPDATE/DELETE matching no row (SQL_NO_DATA) still marks the connection dirty, so a run ending without COMMIT fails at USQ055 although nothing changed (misleading error, high); (b) SELECT with side effects (writing function) is not counted, so its changes roll back without the warning. Also Result "Round 3" open items: -19701/-19702 wording, SQL_NO_TOTAL, CONNECT RESET with uncommitted changes, SELECT INTO warnings DB test, rollback-after-failed-run test.
- 2026-12-25 13:15 pm: split into T0509-T0514 (chained: same files). Closed.
