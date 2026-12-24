---
id: T0358
title: "Java at JA16SJIS: host tables of texts in PL/SQL blocks as exact bytes (hex texts through the block wrapper)"
owner: java-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 70
started: 2026-12-24 10:27
updated: 2026-12-24 10:57
state: running
worktree: ../koopa-rs-t0358-java-sjis-block-tables
branch: t0358-java-sjis-block-tables
depends: T0353
claims: crates/cobaltite-java/src/CobolDatabase.java, CobolSql.java, crates/cobaltite-java/tests/sql.rs, tests/oracle-sjis
---

## Brief

Follow-up of T0353 (see tasks/T0353-java-sjis-returning-out-long.md Result, "Open"). Today Java refuses this case at a JA16SJIS database; build the exact route the T0353 author described, remove the refusal, pin with oracle_sjis programs (run, compiled, Java, Java without orai18n.jar equal) and java sql tests naming the manual pages. Docs en/zh/ja, compatibility.md.

## Time
- 2026-12-24 10:27 → (open) java-engineer

## Log

- 2026-12-24 pm: split from T0353.
- 2026-12-24 10:27 java-engineer: started; reading T0353 Result and CobolDatabase.java.

## Result

## Notes for others
- 2026-12-24 10:24 pm: from T0357: older quietly(was) in executeBlock (CobolDatabase.java) can close a statement shared by another cursor variable; check while editing that file. Also open: cursor variables mixing CHAR with DATE/RAW still refused (~1 h).
- 2026-12-24 10:26 pm: nits from T0357 re-review to fold in: page IDs in headers of dbms-error-4182.cbl and picn-long-4182.cbl; longbig-4182.java.out pin the byte count; docs/java.md say what run gets for longscroll (SQLCODE -24390 at FETCH FIRST); unquoted ORA-06512 from WITH FUNCTION dynamic SQL may be stripped wrongly (check).
- 2026-12-24 10:27 pm: dispatched from t0357 tip e7c9e339e (T0357 ready-to-merge, in batch 237 or 238); box up.
