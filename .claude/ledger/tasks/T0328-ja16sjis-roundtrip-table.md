---
id: T0328
title: "JA16SJIS round trip of the characters where CP932 and Oracle's JA16SJIS may differ (wave dash, 815F, 817C, 8191/8192/81CA, gaiji F040-F9FC, invalid bytes)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0328-ja16sjis-roundtrip
branch: t0328-ja16sjis-roundtrip
depends: [T0323]
claims: [apps/cobaltite-cli/tests/oracle-sjis (new programs), tests/oracle_sjis.rs lists, docs input.md compatibility.md evidence.md en/zh/ja; product code only if a difference is found]
evidence: [Oracle Database Globalization Support Guide 19 (JA16SJIS, JA16SJISTILDE); T0293 Result]
updated: 2026-12-23
---

## Brief

From the T0323 review (tasks/T0323-java-send-raw-bytes.md log): only 8790/ED40/81E0/FA5C are tested at the JA16SJIS database. Cobaltite decodes Shift_JIS with encoding_rs (WHATWG = CP932); Oracle's JA16SJIS (and JA16SJISTILDE) may map some codes differently. Add oracle-sjis programs that store and fetch, via run, compiled and Java: wave dash X'8160', X'815F', X'817C', X'8191', X'8192', X'81CA', a user-defined character F040 and F9FC, and invalid JA16SJIS bytes already in the database (inserted with UTL_RAW, fetched: U+FFFD, '?' or refusal). Every difference between Cobaltite and the database is a defect to fix (or refuse with the page), never a weakened test. Find what the Globalization Support Guide says about JA16SJIS vs JA16SJISTILDE first; record in evidence.md. Branch from main after T0323 merges.

## Time
- 2026-12-23 13:51 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from the T0323 review (doubt 1).

## Result

## Notes for others
- 2026-12-23 13:51 pm: dispatched from t0323-java-send-raw 0bc143f69 (ready-to-merge).
