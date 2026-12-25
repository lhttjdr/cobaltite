---
id: T0623
title: "Java, JA16SJIS client and database: INSERT INTO t VALUES (:1 || n) into a CLOB gives ORA-01489, run stores the row"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.7
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0623-java-clob-1489
branch: t0623-java-clob-1489
depends: T0605
claims: crates/cobaltite-java/src/CobolDatabase.java (binds), apps/cobaltite-cli/tests/oracle_sjis.rs
---

## Brief

Seen once in a probe of T0605 (tasks/T0605-oracle-shared-cursor-binds.md), not pinned by a test, cause unknown: 3998 bytes of double-byte text, :1 || n into a CLOB column, JA16SJIS client and database (the downstream set-up): ORA-01489 in Java, a row in run. Reproduce with a test, find the cause (bind type or length counted in the driver, VARCHAR2 4000-byte limit against a LONG bind), fix it so Java equals run, or refuse before sending as "not yet". Look at the neighbouring lengths and at AL32UTF8. Docs en/zh/ja if a claim changes.

## Time
- 2026-12-26 02:56 → (open) procobol-engineer

## Log

- 2026-12-26 02:54 pm: created from the T0605 report.
- 2026-12-26 02:59 procobol-engineer: reproduced (probe, both databases, run and Java): ORA-01489 for :1 || literal and :1 || :2 wherever the JDBC driver sizes the bind to at most 4000 bytes and run to more; also a silent difference: REPLACE(:1, ...) gives 3999 bytes in Java, 5994 in run. So the declared size of the bind decides, not the value. Looking for a way to size it in the driver.

## Result

## Notes for others
- 2026-12-26 02:55 pm: dispatched from e6e325617 (T0605) in t0623-java-clob-1489; estimate 0.7 h.
- 2026-12-26 02:55 pm: from the T0605 re-review: CobolSql.java:11407 still names the removed select_lobs (fix here); the grown-text refusal has no test in a host table (executeMany) or RETURNING; the 16383 limit of ORA-17056 is inferred from 16380 (passes) and 16386 (fails).
