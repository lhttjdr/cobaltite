---
id: T0326
title: "Java: unknown SQL marks name the data item (checkUnknown redesign), oraca_groups test out of NOT_YET"
owner: java-engineer
priority: medium
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0326-java-checkunknown
branch: t0326-java-checkunknown
depends: [T0317]
claims: [crates/cobaltite-java runtime Area/Cobol.java checkUnknown, CobolSql.java notKnown, java codegen for EXEC SQL programs, java tests/sql.rs NOT_YET]
evidence: [Pro*COBOL Programmer's Guide 19, 8-20, 8-22 (ORASTXT, ORASFNM)]
updated: 2026-12-23
---

## Brief

From T0317 Open (tasks/T0317-java-give-differences.md, log 12:16 has the analysis): Java's unknown-SQL marks are kept by range and checked in Area.text(), where no item name is known; marks do not move with MOVE; the named check is generated only in the first program with parameters. So Java names the marked field instead of the group, and oraca_groups_with_orastxtc_not_known_8_22 stays NOT_YET. Design first (in the task file), then implement only if it does not make translatable SQL programs refused; otherwise record why and keep NOT_YET with the reason. Branch from main after T0317 merges.

## Time

## Log

- 2026-12-23 pm: created from T0317 Open.

## Result

## Notes for others
- 2026-12-23 13:48 pm: dispatched from main 589a9d66b (parallelism raised; box has 128 vCPU, load ~10).
