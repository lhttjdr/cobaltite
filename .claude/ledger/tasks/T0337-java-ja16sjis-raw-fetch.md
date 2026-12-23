---
id: T0337
title: "Java at non-keeping charsets: fetch CHAR bytes exactly via server-side UTL_RAW.CAST_TO_RAW (query wrapping, DUMP pieces > 2000 bytes)"
owner: procobol-engineer
priority: high
size: M
estimate_h: 3.0
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0334, T0332]
claims: [crates/cobaltite-java SQL runtime (CobolSql/CobolDatabase fetch path), apps/cobaltite-cli/tests/oracle_sjis.rs JAVA_NOT_YET]
evidence: T0334 Result (plan, limits: RAW 2000 bytes, SUBSTRB unusable, DUMP exact ~1300 bytes/call, FOR UPDATE after the outer query); GUID-E837A246, GUID-4E1011BD
updated: 2026-12-23
---

## Brief

Implement T0334's phase 2 plan in the Java runtime: at a database whose character set the driver does not keep, wrap fetch queries so CHAR/VARCHAR2 items come back via UTL_RAW.CAST_TO_RAW (DUMP pieces above 2000 bytes), then take the bytes on the same path as at AL32UTF8. Remove invalid-4182 and invalid-82 from JAVA_NOT_YET. RETURNING INTO, PL/SQL OUT binds and sending through CAST_TO_VARCHAR2 are follow-ups unless trivial. Split if over 3.5 h.

## Time

## Log

- 2026-12-23 pm: created from T0334 phase 2 plan.

## Result

## Notes for others
