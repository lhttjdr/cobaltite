---
id: T0358
title: "Java at JA16SJIS: host tables of texts in PL/SQL blocks as exact bytes (hex texts through the block wrapper)"
owner: java-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0358-java-sjis-block-tables
branch: t0358-java-sjis-block-tables
depends: T0353
claims: crates/cobaltite-java/src/CobolDatabase.java, CobolSql.java, crates/cobaltite-java/tests/sql.rs, tests/oracle-sjis
---

## Brief

Follow-up of T0353 (see tasks/T0353-java-sjis-returning-out-long.md Result, "Open"). Today Java refuses this case at a JA16SJIS database; build the exact route the T0353 author described, remove the refusal, pin with oracle_sjis programs (run, compiled, Java, Java without orai18n.jar equal) and java sql tests naming the manual pages. Docs en/zh/ja, compatibility.md.

## Time

## Log

- 2026-12-24 pm: split from T0353.

## Result

## Notes for others
