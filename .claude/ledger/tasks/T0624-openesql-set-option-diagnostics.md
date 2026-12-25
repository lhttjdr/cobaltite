---
id: T0624
title: "OpenESQL through ODBC: execute SET OPTION (LOGINTIME before CONNECT), SET :h = CURRENT CONNECTION/DATABASE, GET DIAGNOSTICS, SET TRACELEVEL, GET HENV, BIND CONNECTION"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0577
claims: crates/cobaltite-description sql/odbc + to_odbc.rs, cobaltite-interp sql (OpenESQL), docs/using/input/openesql.md
---

## Brief

T0577 (tasks/T0577-openesql-call-no-connection.md) made these valid OpenESQL statements an honest "not yet". Implement those whose pages say enough (dvh1742952516867 for SET host_variable; the SET OPTION page has LOGINTIME before CONNECT as its example); refuse the rest with the page. ODBC tests via odbc-test.sh; Java equal or "not yet"; docs en/zh/ja; compatibility table.

## Time

## Log

- 2026-12-26 02:58 pm: created from the T0577 review.

## Result

## Notes for others
- 2026-12-26 03:06 pm: from the T0577 re-review: move the doc comment of prepared() back (cobaltite-description/src/sql.rs:2982-2988, unconnected() was inserted under it); SET :NAME :IND = CURRENT CONNECTION is not matched (the page has no indicator).
