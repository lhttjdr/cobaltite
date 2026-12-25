---
id: T0546
title: "OpenESQL: DESCRIBE SELECT LIST FOR and DESCRIBE BIND VARIABLES FOR are refused at lowering (valid MF code)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 2
actual_min: 25
progress: 100
state: review
commits: [28f81368d]
updated: 2026-12-25 19:12
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0540-openesql-grammar
branch: t0540-openesql-grammar
depends: T0529
claims: crates/cobaltite-ir/src/sql.rs (OpenESQL DESCRIBE lowering), to_odbc.rs describe, reference/ (BKDBDBDATAS019-022)
---

## Brief

From T0529 (tasks/T0529-openesql-describe-odbc.md, Open): DESCRIBE SELECT LIST FOR and DESCRIBE BIND VARIABLES FOR are valid OpenESQL (HRDBRHESQL0C) but cobaltite-ir refuses them before the program runs; the refusal is pinned in what_open_esql_still_refuses. Lower them and run them through ODBC (SQLDescribeCol / SQLDescribeParam) as T0529's DESCRIBE does; points: ask the PM for codes. Also store pages BKDBDBDATAS019-022 in reference/ (README row, SHA256SUMS; URLs in docs/evidence/sql.md). Java NOT_YET with T0514. Tests via tools/odbc-test.sh naming the pages; docs en/zh/ja. Start after T0529 is merged.

## Time
- 2026-12-25 18:40 → 19:05 grammar/runtime agent (25 min)

## Log

- 2026-12-25 pm: created from T0529 report.
- 2026-12-25 18:58 agent: pages BKDBDBDATAS019-022 stored (VC110 = ED110 bytes) in main reference/micro-focus/visual-cobol-11.0-ja, README row + SHA256SUMS. IR lowers SELECT LIST FOR (= DESCRIBE) and BIND VARIABLES FOR (SqlAction::Describe bind flag) for OpenESQL; to_odbc via new Odbc::described_params (SQLNumParams + SQLDescribeParam, odbc.rs + driver.rs: additive, describe part); SQLNAME of a parameter added to USQ074 open list (no new code); mock description refuses BIND (Rust sql.rs, Java CobolSql same). First ODBC run: psqlODBC gives NUMERIC(28,6) and unknown nullability for params. progress 70 (basis: code+tests+docs written, full T0546 test batch running).

- 2026-12-25 19:05 agent: EC2: check --workspace --tests 0 warnings; odbc-test 13/13 + 26/26; interp sql 201/201; java sql 230/230 + unspecified 2/2 (Unspecified.java regenerated); rules unspecified_sql, manual_pages ok; description lib 57/57. Committed 28f81368d. progress 100.

## Result
Commit 28f81368d on t0540-openesql-grammar. OpenESQL DESCRIBE SELECT LIST FOR (= DESCRIBE) and BIND VARIABLES FOR are lowered (SqlAction::Describe `bind`, serde default) and run through ODBC; BIND uses new Odbc::described_params (SQLNumParams + SQLDescribeParam; odbc.rs trait + driver.rs impl, additive next to `described`). SQLNAME of a parameter: no page; added to the open list of USQ074 (no new code; registry what/why, Unspecified.java, unspecified-behaviour en/zh/ja, inventory row). Refusals added, each tested at its place: (1) BIND VARIABLES FOR without an ODBC database (description answers describe columns): Rust description sql.rs + Java CobolSql, test describe_select_list_and_bind_variables_hrdbrhesql0c (runs in Java too); (2) USQ074 SQLNAME at default and unguaranteed: describe_bind_variables_through_odbc_hrdbrhesql0c (PostgreSQL; Java NOT_YET T0514); (3) SQLDescribeParam driver error: unreachable with psqlODBC, commented as the existing SQLDescribeCol path. Removed the 2 refusals from what_open_esql_still_refuses. Pages BKDBDBDATAS019-022 in main reference/micro-focus/visual-cobol-11.0-ja + README row + SHA256SUMS. Docs en/zh/ja: using/input/openesql.md, unspecified-behaviour.md, evidence/sql.md (search record), compatibility README note 19; todo.md item narrowed. Open: web search (evidence step 2) for SQLNAME of a parameter not done; psqlODBC gives NUMERIC(28,6) and unknown nullability for parameters (so BIND refuses at default via USQ074).

## Notes for others
- 2026-12-25 17:21 pm: T0529 ready-to-merge; starts after it merges.
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0540-openesql-grammar. One agent: T0546, T0540. to_odbc.rs shared with t0539 (different functions: describe/dispatch only).
- 2026-12-25 19:12 agent: for T0539/merge: 28f81368d adds Odbc::described_params to odbc.rs (trait, after `described`) and driver.rs (impl, after `described`), and `bind` to SqlAction::Describe (runtime sql.rs); to_odbc.rs changes only the Describe arm, the PREPARE INTO call and sqlda_columns.
