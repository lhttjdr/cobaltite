---
id: T0570
title: "PL/SQL interpreter text_bind does not follow the T0551 bind sizes: values of 24573-32767 bytes differ from the database path"
short: PL/SQL 绑定长度
owner: procobol-engineer
priority: high
size: S
estimate_h: 1
actual_min: 59
progress: 100
state: review
worktree: ../koopa-rs-t0570-plsql-bind-sizes
branch: t0570-plsql-bind-sizes
depends: T0551 T0571
claims: crates/cobaltite-description/src/sql/interpreted.rs (text_bind)
---

## Brief

From T0551 (tasks/T0551-size-text-bind-to-value.md, Result "Open"). Make interpreted.rs text_bind use the same sizes as the database path (T0551), or refuse where they would differ; add a case between 24573 and 32767 bytes. Tests naming the manual page; Oracle runs with COBALTITE_ORACLE_KEEP=1 in the task slot; Java equal to run or refusing "not yet" before running; docs en/zh/ja.

## Time
- 2026-12-29 00:11 → 2026-12-29 01:50 procobol-engineer (T0659 and T0570 in one session of 99 min: 59 here)

## Log

- 2026-12-25 pm: created from the T0551 report.
- 2026-12-29 00:32 procobol-engineer: case table in T0659 (## Cases). The sizes of the database path hold for the interpreter too, measured in both sets; a LONG (over 32767 bytes) differs, to be refused. Host tables are included (interpreters.md names T0570 for them).
- 2026-12-29 01:50 procobol-engineer: to review. precheck of efce98b1c (the same tree as f4a2f1632) ok; Oracle: 16/16 of oracle.rs, 4/4 of oracle_sjis.rs, by_oracle in both sets, the T0570 tests.
- 2026-12-29 01:53 rules-reviewer: RETURN (first review, a762258d7): a text over 32767 bytes in the database set runs where Oracle gives ORA-01460; host tables at an unmeasured database are not refused; the USQ056 cut of a host table has no program test; guide, design page and three case rows.

## Result

The interpreter sizes texts and elements of host tables as the database path (sql/sizes.rs, shared), at NLS_LANG in 6 sets and both databases. Binds of a block of EXECUTE IMMEDIATE have the length of their variables. A value which goes with more than 32767 bytes is refused before the block. Commit a762258d7. Cases: design/cases/plsql-binds.tsv.

## Notes for others

- Programs which stop now, interpreter only: a text from 32765 bytes (AL32UTF8), 32767 (JA16SJIS, UTF8, EUC), 32768 (US7ASCII) or a RAW from 32768 in a block or CALL; an element of a host table longer than the largest bind. In the guide, with `plsql = "database"`.
- Interpreter against Oracle, not of this task: a host variable which is NULL, in `USING IN OUT :1` of a block of EXECUTE IMMEDIATE, stays NULL in Oracle whatever the block gives it; the interpreter gives the value.
- Interpreter beside the database with NLS_LANG US7ASCII refuses `:1 := SYSDATE`; Oracle gives 9 bytes.
- National binds have a fixed NVARCHAR2(8191) in the interpreter, the database path sizes them to the value.
- The Oracle size tests take about 4 minutes under load.
