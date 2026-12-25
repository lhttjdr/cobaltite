---
id: T0569
title: "Host-table elements in a PL/SQL block still bound as VARCHAR2(8000): an element over 8000 characters can hit the unclear DPI-1019"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0551 T0571
claims: crates/cobaltite-description/src/sql/oracle.rs (TABLE_TEXT), Java Jdbc table binds
---

## Brief

From T0551 (tasks/T0551-size-text-bind-to-value.md, Result "Open"). TABLE_TEXT (measured in T0535) binds every element as VARCHAR2(8000); size it like T0551 does for scalar text binds, or refuse at the place with a clear message where the manual is silent. Tests naming the manual page; Oracle runs with COBALTITE_ORACLE_KEEP=1 in the task slot; Java equal to run or refusing "not yet" before running; docs en/zh/ja.

## Time

## Log

- 2026-12-25 pm: created from the T0551 report.

## Result

## Notes for others
