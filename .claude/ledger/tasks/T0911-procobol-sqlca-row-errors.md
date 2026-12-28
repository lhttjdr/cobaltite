---
id: T0911
title: Pro*COBOL - SQLCA warnings and errors in a row of a host table
short: Pro*COBOL 状态区与行内错误
state: running
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0911-procobol-sqlca
branch: t0911-procobol-sqlca
depends: [T0870]
claims: [crates/cobaltite-description/src/sql/oracle.rs, crates/cobaltite-description/src/sql/to_database.rs, crates/cobaltite-description/src/sql.rs, crates/cobaltite-java/src/CobolDatabase.java, crates/cobaltite-java/src/CobolSql.java, vendor/oracle, design/cases/procobol-host-variables.tsv]
size: M
estimate_h: 5
progress: 0
---

## Brief
Defects of the audit T0870, by number in its task file ("## Defects", with pages and programs); rows in design/cases/procobol-host-variables.tsv (branch t0870-audit-hostvars). S2, S3, S4, S9, R5, R8. Silent wrong results first (S4: rows before the failed one are lost). UPDATE without WHERE: the Guide has W in SQLWARN(5) on 5-8 and "no longer in use" on 8-9: a point of the registry, measured where the policy allows. All fields of the SQLCA at a real database.
Every corrected row changes from `defect` to `ok` with its test at the database (run, compiled, Java). Neighbours named in the Result of T0870 ("Where else") get rows too.

## Cases

## Time
- 2026-12-29 02:03 → (open) procobol-engineer

## Log

## Result
