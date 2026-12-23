---
id: T0334
title: "Java at JA16SJIS: find a pure-JDBC route to the stored bytes of CHAR data (truncated lead byte X'4182'/X'82' silently changed today)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0334-java-raw-char
branch: t0334-java-raw-char
depends: [T0328]
claims: [crates/cobaltite-java SQL runtime (CobolSql/CobolDatabase fetch path), oracle-sjis tests]
evidence: T0328 Result and Notes (tasks/T0328-ja16sjis-roundtrip-table.md); docs/evidence.md#ja16sjis-round-trip; GUID-B53EF51C
started: 2026-12-23 14:25
commits: []
updated: 2026-12-23 14:25
---

## Brief

At a JA16SJIS database the thin driver receives text the server already converted to UTF-8 (GUID-B53EF51C), so Java gets X'4182' as X'4120' and X'82' as NULL with no way to tell. Find a pure-JDBC route to the stored bytes (driver properties, oracle.sql types, server-side conversion functions, rewriting the select item, etc.), measured on the 1522 container. If one is exact, implement it for CHAR fetches with tests and remove the two JAVA_NOT_YET entries; if none, refuse the cases Java can detect and document precisely what stays undetectable, with evidence. Pure Java only, no JNI.

## Time
- 2026-12-23 14:25 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from T0328 Open; dispatched from t0328-ja16sjis-roundtrip ef15d7cb3.
- 2026-12-23 14:25 procobol-engineer: started phase 1 (probe JDBC routes on 1522); phase 2 = proposal in Result only (T0332 owns CobolSql/CobolDatabase now).

## Result

## Notes for others
