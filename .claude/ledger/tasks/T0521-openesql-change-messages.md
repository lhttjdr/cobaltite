---
id: T0521
title: "OpenESQL: misleading change messages (FOR UPDATE locks; MySQL DDL implicit commit)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0529-openesql-describe
branch: t0529-openesql-describe
depends: T0509
claims: crates/cobaltite-description/src/sql/to_odbc.rs, docs/using/input/openesql.md
---

## Brief

From the T0509 review (tasks/T0509-openesql-dirty-flag-fixes.md, 2026-12-25 13:5x):
1. PostgreSQL SELECT ... FOR UPDATE gets a transaction id, so USQ055/USQ058 refuse with "changes which no COMMIT or ROLLBACK ended" although nothing was written. Refusing is conservative and acceptable, but the message misleads, and openesql.md (en/zh/ja, "a query which only reads changes nothing") is inaccurate for FOR UPDATE. Fix the wording ("wrote or locked rows") or tell locks from writes if PostgreSQL lets us ask; test.
2. mysql: a definition (DDL) is marked Surely (to_odbc.rs:205), but MySQL DDL commits implicitly (MySQL reference manual, "Statements That Cause an Implicit Commit"). So INSERT; CREATE TABLE; end of run warns "which were rolled back" when the INSERT was committed. Fix the state after DDL on mysql, or refuse DDL on mysql while changes are pending, citing the page; test with the driver mock (no real MySQL by decision).
3. Nit: name HRDBRHESQL17 in the comment of texts_of_minus_19701_and_19702_through_odbc_usq059.

Done: code checklist of the ledger README; docs en/zh/ja.

## Time

## Log

- 2026-12-25 pm: created from T0509 review.

## Result

## Notes for others
- 2026-12-25 16:21 pm: dispatched with T0529 (same to_odbc.rs), same agent and branch, first.
