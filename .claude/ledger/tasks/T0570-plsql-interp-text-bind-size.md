---
id: T0570
title: "PL/SQL interpreter text_bind does not follow the T0551 bind sizes: values of 24573-32767 bytes differ from the database path"
short: PL/SQL 绑定长度
owner: procobol-engineer
priority: high
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0570-plsql-bind-sizes
branch: t0570-plsql-bind-sizes
depends: T0551 T0571
claims: crates/cobaltite-description/src/sql/interpreted.rs (text_bind)
---

## Brief

From T0551 (tasks/T0551-size-text-bind-to-value.md, Result "Open"). Make interpreted.rs text_bind use the same sizes as the database path (T0551), or refuse where they would differ; add a case between 24573 and 32767 bytes. Tests naming the manual page; Oracle runs with COBALTITE_ORACLE_KEEP=1 in the task slot; Java equal to run or refusing "not yet" before running; docs en/zh/ja.

## Time
- 2026-12-29 00:11 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from the T0551 report.
- 2026-12-29 00:32 procobol-engineer: case table in T0659 (## Cases). The sizes of the database path hold for the interpreter too, measured in both sets; a LONG (over 32767 bytes) differs, to be refused. Host tables are included (interpreters.md names T0570 for them).

## Result

## Notes for others
