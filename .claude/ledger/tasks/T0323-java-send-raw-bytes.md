---
id: T0323
title: "Java send side: host variable bytes that are not NLS_LANG characters go as they are (like Rust)"
owner: java-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0323-java-send-raw
branch: t0323-java-send-raw
depends: [T0314, T0282]
claims: [crates/cobaltite-java runtime CobolSql.java (chars, sentBytes, Bind), java tests/sql.rs, tests/oracle samples, docs java.md input.md compatibility.md en/zh/ja]
evidence: [see T0314 Result and evidence.md#jdbc-bytes]
updated: 2026-12-23
---

## Brief

From T0314 Open: the Java send side (T0292) still refuses host-variable bytes that are not characters of NLS_LANG's set, while Rust sends them as they are at a database of the same set. Make Java send them as bytes too (JDBC setBytes / the path T0314 measured), so run, compiled and Java give the same bytes. The cross-check sample tests/oracle/samecharset-bytes.cbl stores X'E38182FF' with UTL_RAW today; after this it should store it from a host variable too. Start from T0314's Result and evidence.md#jdbc-bytes; branch from T0282's reviewed tip (both edit CobolSql.java binds). Done: Oracle tests on EC2, Java tests, 0 warnings, docs en/zh/ja, committed.

## Time

## Log

- 2026-12-23 pm: created from T0314 Open (tasks/T0314-sql-bytes-s4c-fetch.md).

## Result

## Notes for others
