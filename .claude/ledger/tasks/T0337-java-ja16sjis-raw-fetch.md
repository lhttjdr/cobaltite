---
id: T0337
title: "Java at non-keeping charsets: fetch CHAR bytes exactly via server-side UTL_RAW.CAST_TO_RAW (query wrapping, DUMP pieces > 2000 bytes)"
owner: procobol-engineer
priority: high
size: M
estimate_h: 3.0
actual_min: 0
progress: 5
started: 2026-12-23 15:02
state: running
worktree: ../koopa-rs-t0337-java-raw-fetch
branch: t0337-java-raw-fetch
depends: [T0334, T0332]
claims: [crates/cobaltite-java SQL runtime (CobolSql/CobolDatabase fetch path), apps/cobaltite-cli/tests/oracle_sjis.rs JAVA_NOT_YET]
evidence: T0334 Result (plan, limits: RAW 2000 bytes, SUBSTRB unusable, DUMP exact ~1300 bytes/call, FOR UPDATE after the outer query); GUID-E837A246, GUID-4E1011BD
updated: 2026-12-23 15:04
---

## Brief

Implement T0334's phase 2 plan in the Java runtime: at a database whose character set the driver does not keep, wrap fetch queries so CHAR/VARCHAR2 items come back via UTL_RAW.CAST_TO_RAW (DUMP pieces above 2000 bytes), then take the bytes on the same path as at AL32UTF8. Remove invalid-4182 and invalid-82 from JAVA_NOT_YET. RETURNING INTO, PL/SQL OUT binds and sending through CAST_TO_VARCHAR2 are follow-ups unless trivial. Split if over 3.5 h.

## Time
- 2026-12-23 15:02 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from T0334 phase 2 plan.

- 2026-12-23 15:04 procobol-engineer: merged t0334-java-raw-char → 8c44aecca (compat.md en/zh/ja conflicts: both sentences kept; oracle_sjis PROGRAM_COUNT 17+3+14=34, fn union checked).

## Result

## Notes for others
- 2026-12-23 15:02 pm: dispatched from t0332-picn-cursor-vars e3a15ae7a; agent merges t0334-java-raw-char ee1ce6a50 first (docs conflicts in input.md).
- 2026-12-23 15:04 pm: note from T0335 (tasks/T0335-nls-trailing-lead-byte.md Result): Rust nls.rs now maps a JA16SJIS first byte without a valid second byte to one U+FFFD (before a byte that cannot follow) or drops it (at the end), measured via OCI for 3740 cases. Java CobolSql.decodeSjis still refuses these; port the same rule while you are in that file (programs sjisend/sjislead/sjiscut in REFUSED_IN_JAVA of tests/oracle.rs). If it does not fit, list it under Open.
