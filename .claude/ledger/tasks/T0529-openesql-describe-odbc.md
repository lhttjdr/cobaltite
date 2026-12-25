---
id: T0529
title: "OpenESQL through ODBC: DESCRIBE, PREPARE INTO, USING/INTO DESCRIPTOR (SQLDA from ODBC types)"
owner: procobol-engineer
priority: high
size: M
estimate_h: 3
actual_min: 0
progress: 5
state: running
worktree: ../koopa-rs-t0529-openesql-describe
branch: t0529-openesql-describe
depends: T0510
claims: crates/cobaltite-interp/src/sql/to_odbc.rs, OpenESQL SQLDA code, docs/using/input/openesql.md
---

## Brief

Valid OpenESQL programs that DESCRIBE a prepared statement, PREPARE ... INTO, or EXECUTE/OPEN ... USING DESCRIPTOR against an ODBC database are refused today ("an SQLDA", tested in T0510). Implement them: map ODBC column/parameter types (SQLDescribeCol/SQLDescribeParam) to SQLTYPE/SQLLEN as the OpenESQL pages give, honouring the DESCRIBEDT* / DESCRIBEVARCHAR* directives and BEHAVIOR (HRDBRHESQL18, HRDBRHESQL0C). Where a page is silent, register a point (next free USQ065) with decide("CODE"), tested at default and non-default level. Java: refuse before running (NOT_YET, T0514) and keep cross-check lists equal. Tests via tools/odbc-test.sh (PostgreSQL) naming the pages; docs en/zh/ja; compatibility table. Start after T0510 is merged into main.

## Time
- 2026-12-25 16:33 → (open) procobol-engineer

## Log

- 2026-12-25 15:40 pm: created from T0510 report (Open).

- 2026-12-25 16:34 procobol-engineer: started after T0521 (0d1ee020d); read HRDBRHESQL18 (SQLDA, SQLTYPE values), HRDBRHESQL0C (DESCRIBE: default DATE/TIME/TIMESTAMP-RECORD, BEHAVIOR=OPTIMIZED strings), describe()/in_sqlda of sql.rs.

## Result

## Notes for others
- 2026-12-25 16:21 pm: dispatched after batch 264 (main c15f90841).
