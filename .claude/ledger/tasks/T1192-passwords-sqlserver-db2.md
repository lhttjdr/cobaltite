---
id: T1192
title: "Passwords in statements of SQL Server and Db2 are hidden"
short: "SQL Server/Db2 语句里的密码会显示出来"
state: running
priority: high
size: S
estimate_h: 1.5
depends: []
claims: [crates/cobaltite-core/src/password.rs, crates/cobaltite-core/src/password/, crates/cobaltite-java/src/CobolSql.java (passwords)]
progress: 20
batch: 302
branch: t1192-passwords
updated: 2026-12-30 13:12
---

## Brief

studies/found-2026-12-30.md section 2, No. 6, with G6 (section 4): find every output that shows the text of a statement (ir, java, analyze, run --json, messages, traces), not only the two.

## Time

- 2026-12-30 13:05 → (open) author of T1192

## Log

- 2026-12-30 13:12 Read; pages fetched (sql-docs 28064c4c, Db2 11.5 PDF, Db2 for z/OS 12 in reference/). All outputs but `parse` and `query` go through cobaltite_core::password. Design: a second reader beside `Secrets`, driven by rows.txt.
