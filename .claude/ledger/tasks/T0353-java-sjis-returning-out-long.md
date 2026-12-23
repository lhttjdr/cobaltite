---
id: T0353
title: "Java at JA16SJIS: exact bytes for RETURNING INTO, OUT binds, block host tables, LONG and cursor variables; refuse where not exact"
owner: java-engineer
priority: high
size: M
estimate_h: 3.0
actual_min: 0
progress: 60
state: running
worktree: ../koopa-rs-t0353-java-sjis-rest
branch: t0353-java-sjis-rest
depends: [T0350, T0352]
claims: [crates/cobaltite-java runtime CobolDatabase.java, apps/cobaltite-cli/tests/oracle_sjis.rs]
evidence: tasks/T0350-java-sjis-other-paths.md (Result, Open)
updated: 2026-12-24
---

## Brief

Rest of T0350. RETURNING INTO via CAST_TO_RAW (DUMP pieces over 2000 bytes); OUT binds and host tables of blocks returning RAW through the block wrapper; LONG columns and cursor variables: first look for an exact route (e.g. a PL/SQL helper fetching RAW); if none, refuse CHAR data on those paths at charsets that do not keep bytes, with a clear message and tests — a silently dropped lone first byte is not acceptable. sjiscut on the PICX-aware send path after T0352. Test the CALL and over-2000-byte refusals of the T0350 send route. Docs en/zh/ja.

## Time
- 2026-12-24 04:21 → (open) java-engineer

## Log

- 2026-12-23 pm: created from T0350 Open (PM decision: split; LONG/cursor variables: search for an exact route, else refuse).
- 2026-12-24 04:50 java-engineer: plan: RETURNING -> DUMP(TO_CHAR(e),16,..,1000) x4 (returnedRaw); block wrapper Out -> UTL_RAW.CAST_TO_RAW(Qk) as VARBINARY; refuse at RAW_ROUTE (no wrap reaches them): LONG column, cursor-variable CHAR column (non-NULL), Varchar2 host tables of blocks, CALL with a text bind (static + dynamic). Exact route seen for LONG/cursor variables but not built: DBMS_SQL (TO_CURSOR_NUMBER / COLUMN_VALUE_LONG) per fetch in PL/SQL -> Open.
- 2026-12-24 05:00 java-engineer: java sql raw_route probes 2/2 (new raw_route_returning_and_block_wrap_t0353). run outputs measured for 5 new programs (returning-4182, block-4182, longcolumn-4182, curvar-4182, blocktable-4182); .out/.java.out written; returning-8790.java.out removed (now equal); call-82a0.java.out added. progress 60% (code+tests written, docs en/zh/ja done; oracle_sjis run pending).
- 2026-12-24 05:20 java-engineer: green: oracle_sjis 6/6 (50 programs x run/compiled/Java/Java without orai18n), check --workspace --tests 0 warnings, cobaltite-java all binaries green (sql 170), manual_pages ok, oracle 10/10. Committed 9e7f4ac6d.
- 2026-12-24 05:35 java-engineer: PM: merged t0342-host-text-blanks (T0352, 06b6688d1); conflicts: oracle_sjis.rs (doc comment union, PROGRAM_COUNT 51), CobolDatabase.java (In/InOut bind(..., true) of T0352 + Out VARBINARY of T0353; returning uses sentText then returnedRaw), docs compatibility/input en/zh/ja (took T0352 side in the hunks — line-ending only on my side — and reapplied my 2 compatibility replacements). returning-4182.args PICX=VARCHAR2 added, as T0352 refuses a CHARF ending with a lone first byte. Retest running. progress 85%.

## Result

## Notes for others
- 2026-12-24 04:21 pm: dispatched early (user asked to push high priority) from merge-233 0886b6f0c (main + T0344 T0342 T0350); T0352 (also edits CobolDatabase.java bind) is merged in once it commits.
