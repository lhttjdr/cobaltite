---
id: T0314
title: "T0271 S4c: Java fetches stored bytes (getBytes/getCHAR) at the set of the database; same-charset statement text codes"
owner: java-engineer
priority: high
size: M
estimate_h: 2.0  # owner: ~3 h remaining after design
actual_min: 0
progress: 65
state: running
worktree: ../koopa-rs-t0314-sql-bytes-fetch
branch: t0314-sql-bytes-fetch
depends: T0292 (review), T0299, T0300 (all edit CobolSql.java)
claims: crates/cobaltite-java runtime CobolSql.java (fetch/write paths, fetchedText, codesKept), java sql tests, cli oracle tests (1521)
evidence: tasks/T0292-sql-bytes-s4b.md (Result, Notes for others); docs/evidence.md#jdbc-bytes
updated: 2026-12-23 11:53
started: 2026-12-23 11:27
---

## Brief

Receive side of T0292. At a database whose charset equals NLS_LANG, Java must move fetched CHAR/VARCHAR2 bytes as stored (getBytes/getCHAR) through every CobolSql write path into host variables, as ODPI-C does on the Rust side, instead of refusing them in fetchedText. Also: same-charset statement text codes, now refused by codesKept, go through as bytes. Cross-check run vs Java byte for byte (cli oracle tests on 1521; JA16SJIS checks stay in T0293). Tests citing GUID-372A5104 and the JDBC pages of evidence.md#jdbc-bytes; docs en/zh/ja (java.md, input.md, compatibility.md).

## Time
- 2026-12-23 11:27 → (open) java-engineer

## Log

- 2026-12-23 pm: created from T0292 Open (receive side ~2 h raw).

- 2026-12-23 11:27 java-engineer: started; reading T0292 Result, evidence.md#jdbc-bytes, CobolSql.java fetch paths.

- 2026-12-23 11:37 java-engineer: base lacked T0292 (send side); merged main 75be52401 → 094b06bba (conflicts util.rs docs, SHA256SUMS, compatibility rows en/zh/ja: union). EC2: check --workspace --tests 0 warnings; cobaltite-java all 21 binaries green.
- 2026-12-23 11:37 java-engineer: design: Value.chars (Rust Value::Chars) from JDBC getBytes for CHAR/VARCHAR2/LONG at connections in BYTES_KEPT, RETURNING and block OUT texts; CobolSql mirrors give/setHost/setExternalHost/fitted/asReceived/Method 4/ANSI; fetchedText skipped when exact (as Rust); codesKept stays (JDBC takes statement text only as String). progress 20 (steps: merge, design).

- 2026-12-23 11:53 java-engineer: Java receive side implemented (Value.chars, CobolDatabase getBytes for CHAR/VARCHAR2/LONG, RETURNING, block/CALL OUT; CobolSql give/setHost/setExternalHost/fitted/asReceived/Method 4/ANSI/ROWID; tableTexts for block host tables). New tests tests/oracle/samecharset-bytes.cbl, oracle-refused/samecharset-bytes-picn.cbl; samecharset-fffd off REFUSED_IN_JAVA. EC2 1521: in_java_with_the_database, with_the_database_and_with_the_answers, refused_with_the_database 3/3 (53+17 programs). Found: Java send side refuses bytes which are no character (Rust sends them as they are) — test stores them by UTL_RAW; noted as open. progress 65 (impl + cross-check green; docs zh/ja, check, rest of tests left).

## Result

## Notes for others
- 2026-12-23 11:26 pm: dispatched from t0299-java-description-texts ade4b3587 (contains T0311, T0313; T0292/T0300 in main).
- 2026-12-23 11:27 pm: base reset to t0299 tip f8b5cc666 (same tree as ade4b3587).
