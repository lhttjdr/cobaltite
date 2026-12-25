---
id: T0546
title: "OpenESQL: DESCRIBE SELECT LIST FOR and DESCRIBE BIND VARIABLES FOR are refused at lowering (valid MF code)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 2
actual_min: 0
progress: 0
state: running
worktree:
branch:
depends: T0529
claims: crates/cobaltite-ir/src/sql.rs (OpenESQL DESCRIBE lowering), to_odbc.rs describe, reference/ (BKDBDBDATAS019-022)
---

## Brief

From T0529 (tasks/T0529-openesql-describe-odbc.md, Open): DESCRIBE SELECT LIST FOR and DESCRIBE BIND VARIABLES FOR are valid OpenESQL (HRDBRHESQL0C) but cobaltite-ir refuses them before the program runs; the refusal is pinned in what_open_esql_still_refuses. Lower them and run them through ODBC (SQLDescribeCol / SQLDescribeParam) as T0529's DESCRIBE does; points: ask the PM for codes. Also store pages BKDBDBDATAS019-022 in reference/ (README row, SHA256SUMS; URLs in docs/evidence/sql.md). Java NOT_YET with T0514. Tests via tools/odbc-test.sh naming the pages; docs en/zh/ja. Start after T0529 is merged.

## Time

## Log

- 2026-12-25 pm: created from T0529 report.

## Result

## Notes for others
- 2026-12-25 17:21 pm: T0529 ready-to-merge; starts after it merges.
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0540-openesql-grammar. One agent: T0546, T0540. to_odbc.rs shared with t0539 (different functions: describe/dispatch only).
