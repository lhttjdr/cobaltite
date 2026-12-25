---
id: T0447
title: "COBSQL CSTOP (kzt1742952534548): allow once a test shows every path rolls back at an abnormal end"
owner: procobol-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 0
progress: 70
started: 2026-12-25 09:38
state: running
worktree: ../koopa-rs-t0447-cobsql-cstop
branch: t0447-cobsql-cstop
depends: [T0380]
claims: [crates/cobaltite-runtime/src/sql*, COBSQL directive handling]
---

## Brief

From docs/todo.md (section Pro*COBOL, COBSQL). Today refused. Needs tests for every abnormal-end path (run, compiled, Java) before it is accepted.

## Time
- 2026-12-25 09:38 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from todo items without a task (user: 必须做).
- 2026-12-25 09:49 procobol-engineer: pages read (kzt1742952534548 VC 11/12, ED 11/12; Pro*COBOL 26 3.5, 3.6, 3.9: Oracle rolls back what a program ending unusually did not commit). Paths: run (ODPI-C, connection dropped or socket closed), compiled (process::exit, server ends session), Java (System.exit, no close so no JDBC commit-on-close). Decision: accept CSTOP as no-op, pinned by Oracle test per path. Code+tests+docs written; progress 60 (code/docs done, tests not run).
- 2026-12-25 10:05 procobol-engineer: EC2: rules --test cobsql 18/18; interp --test sql cobsql 2/2 (new cobsql_cstop_kzt1742952534548); java --test sql cobsql 2/2; check -p cobaltite-cli --features oracle --tests and --workspace --tests: 0 warnings. Oracle run (cstop filter, task slot) started.

## Result

## Notes for others
- 2026-12-25 09:38 pm: dispatched code-first (box down; user 09:36 "派").
