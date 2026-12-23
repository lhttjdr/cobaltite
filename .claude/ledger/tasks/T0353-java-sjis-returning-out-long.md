---
id: T0353
title: "Java at JA16SJIS: exact bytes for RETURNING INTO, OUT binds, block host tables, LONG and cursor variables; refuse where not exact"
owner: java-engineer
priority: high
size: M
estimate_h: 3.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0353-java-sjis-rest
branch: t0353-java-sjis-rest
depends: [T0350, T0352]
claims: [crates/cobaltite-java runtime CobolDatabase.java, apps/cobaltite-cli/tests/oracle_sjis.rs]
evidence: tasks/T0350-java-sjis-other-paths.md (Result, Open)
updated: 2026-12-23
---

## Brief

Rest of T0350. RETURNING INTO via CAST_TO_RAW (DUMP pieces over 2000 bytes); OUT binds and host tables of blocks returning RAW through the block wrapper; LONG columns and cursor variables: first look for an exact route (e.g. a PL/SQL helper fetching RAW); if none, refuse CHAR data on those paths at charsets that do not keep bytes, with a clear message and tests — a silently dropped lone first byte is not acceptable. sjiscut on the PICX-aware send path after T0352. Test the CALL and over-2000-byte refusals of the T0350 send route. Docs en/zh/ja.

## Time
- 2026-12-24 04:21 → (open) java-engineer

## Log

- 2026-12-23 pm: created from T0350 Open (PM decision: split; LONG/cursor variables: search for an exact route, else refuse).

## Result

## Notes for others
- 2026-12-24 04:21 pm: dispatched early (user asked to push high priority) from merge-233 0886b6f0c (main + T0344 T0342 T0350); T0352 (also edits CobolDatabase.java bind) is merged in once it commits.
