---
id: T1192
title: "Passwords in statements of SQL Server and Db2 are hidden"
short: "SQL Server/Db2 语句里的密码会显示出来"
state: running
priority: high
size: S
estimate_h: 1.5
depends: []
claims: [crates/cobaltite-core/src/password.rs, crates/cobaltite-core/src/password/, crates/cobaltite-java/src/CobolSql.java (passwords), crates/cobaltite-java/src/comments.rs, crates/cobaltite-lint/src/rules/sql.rs, crates/cobaltite-parser/src/preprocessing/copy_include.rs]
commits: [e01cda0fa]
actual_min: 60
progress: 100
batch: 302
branch: t1192-passwords
updated: 2026-12-30 14:04
---

## Brief

studies/found-2026-12-30.md section 2, No. 6, with G6 (section 4): find every output that shows the text of a statement (ir, java, analyze, run --json, messages, traces), not only the two.

## Time

- 2026-12-30 13:05 → 2026-12-30 14:04 author of T1192

- 2026-12-30 14:11 → (open) author of T1192, return 1
## Log

- 2026-12-30 13:12 Read; pages fetched (sql-docs 28064c4c, Db2 11.5 PDF, Db2 for z/OS 12 in reference/). All outputs but `parse` and `query` go through cobaltite_core::password. Design: a second reader beside `Secrets`, driven by rows.txt.
- 2026-12-30 14:04 e01cda0fa handed over; precheck ok (890 s). Found by trying and corrected: the COPY INTO warning, lint SQL008 (columns 73 to 80), comments of the program in the Java class.

## Result

Passwords of 27 kinds of forms (PWD-001 to 027) of SQL Server and Db2 are `***` wherever the text of a statement is shown; the database gets the statement as it is. One list, `password/rows.txt`, for Rust and Java. Page: design/openesql-passwords.md; self-check: selfcheck/T1192-code.tsv.

## Notes for others

- Not looked up: PostgreSQL, MySQL, Db2 for i.
- reference/ibm/db2-11.5-sql-reference.pdf is new in the main checkout (README and SHA256SUMS in the commit): not in S3 yet. tools/dev/editions.py was not run.
- The precheck asks to look at PWD-018 and PWD-019 (java yes): cobaltite-java/tests/sql.rs runs that test of cases.rs in Java too.
- Not run: golden full, Oracle suites.
