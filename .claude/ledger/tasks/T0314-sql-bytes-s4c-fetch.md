---
id: T0314
title: "T0271 S4c: Java fetches stored bytes (getBytes/getCHAR) at the set of the database; same-charset statement text codes"
owner: java-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0314-sql-bytes-fetch
branch: t0314-sql-bytes-fetch
depends: T0292 (review), T0299, T0300 (all edit CobolSql.java)
claims: crates/cobaltite-java runtime CobolSql.java (fetch/write paths, fetchedText, codesKept), java sql tests, cli oracle tests (1521)
evidence: tasks/T0292-sql-bytes-s4b.md (Result, Notes for others); docs/evidence.md#jdbc-bytes
updated: 2026-12-23
---

## Brief

Receive side of T0292. At a database whose charset equals NLS_LANG, Java must move fetched CHAR/VARCHAR2 bytes as stored (getBytes/getCHAR) through every CobolSql write path into host variables, as ODPI-C does on the Rust side, instead of refusing them in fetchedText. Also: same-charset statement text codes, now refused by codesKept, go through as bytes. Cross-check run vs Java byte for byte (cli oracle tests on 1521; JA16SJIS checks stay in T0293). Tests citing GUID-372A5104 and the JDBC pages of evidence.md#jdbc-bytes; docs en/zh/ja (java.md, input.md, compatibility.md).

## Time

## Log

- 2026-12-23 pm: created from T0292 Open (receive side ~2 h raw).

## Result

## Notes for others
