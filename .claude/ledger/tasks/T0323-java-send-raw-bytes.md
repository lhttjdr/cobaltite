---
id: T0323
title: "Java bytes at Oracle: send raw bytes where the driver keeps them, refuse where it converts (JA16SJIS); empty JAVA_NOT_YET of oracle_sjis"
owner: java-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0323-java-send-raw
branch: t0323-java-send-raw
depends: [T0282, T0293]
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
- 2026-12-23 12:35 pm: scope widened from T0293 Result (tasks/T0293-sql-bytes-s5.md): at a JA16SJIS database the JDBC driver keeps no bytes (setCHAR with orai18n stores 8790 as 81E0, ED40 as FA5C; getBytes returns UTF-8; SQLERRMC/SQLGLM/column names converted), pinned by jdbc_converts_the_bytes_in_ja16sjis_guid_cfa6bcb6. Java must refuse there: non-ASCII binds, fetches of characters with two codes, non-ASCII messages and column names; then empty JAVA_NOT_YET (10 programs) in oracle_sjis.rs. The original same-set raw send applies only where the driver is measured to keep bytes (AL32UTF8). Branch from T0293 tip merged with T0282 reviewed tip. Estimate 2.5 h.
- 2026-12-23 12:37 pm: dispatched from t0293-sql-bytes-s5 1f934bdaa (+ merge of t0282 8cd112b19 as first step).
