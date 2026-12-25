---
id: T0353
title: "Java at JA16SJIS: exact bytes for RETURNING INTO, OUT binds, block host tables, LONG and cursor variables; refuse where not exact"
owner: java-engineer
priority: high
size: M
estimate_h: 3.0
actual_min: 54
progress: 100
state: merged
worktree: ../koopa-rs-t0353-java-sjis-rest
branch: t0353-java-sjis-rest
depends: [T0350, T0352]
claims: [crates/cobaltite-java runtime CobolDatabase.java, apps/cobaltite-cli/tests/oracle_sjis.rs]
commits: [9e7f4ac6d, 774cf32df, 6d4a6680f]
evidence: tasks/T0350-java-sjis-other-paths.md (Result, Open)
updated: 2026-12-24
---

## Brief

Rest of T0350. RETURNING INTO via CAST_TO_RAW (DUMP pieces over 2000 bytes); OUT binds and host tables of blocks returning RAW through the block wrapper; LONG columns and cursor variables: first look for an exact route (e.g. a PL/SQL helper fetching RAW); if none, refuse CHAR data on those paths at charsets that do not keep bytes, with a clear message and tests — a silently dropped lone first byte is not acceptable. sjiscut on the PICX-aware send path after T0352. Test the CALL and over-2000-byte refusals of the T0350 send route. Docs en/zh/ja.

## Time
- 2026-12-24 05:15 → 05:25 java-engineer (review fixes, 10 min)
- 2026-12-24 04:21 → 05:05 java-engineer (44 min)

## Log

- 2026-12-23 pm: created from T0350 Open (PM decision: split; LONG/cursor variables: search for an exact route, else refuse).
- 2026-12-24 04:28 java-engineer: plan: RETURNING -> DUMP(TO_CHAR(e),16,..,1000) x4 (returnedRaw); block wrapper Out -> UTL_RAW.CAST_TO_RAW(Qk) as VARBINARY; refuse at RAW_ROUTE (no wrap reaches them): LONG column, cursor-variable CHAR column (non-NULL), Varchar2 host tables of blocks, CALL with a text bind (static + dynamic). Exact route seen for LONG/cursor variables but not built: DBMS_SQL (TO_CURSOR_NUMBER / COLUMN_VALUE_LONG) per fetch in PL/SQL -> Open.
- 2026-12-24 04:38 java-engineer: java sql raw_route probes 2/2 (new raw_route_returning_and_block_wrap_t0353). run outputs measured for 5 new programs (returning-4182, block-4182, longcolumn-4182, curvar-4182, blocktable-4182); .out/.java.out written; returning-8790.java.out removed (now equal); call-82a0.java.out added. progress 60% (code+tests written, docs en/zh/ja done; oracle_sjis run pending).
- 2026-12-24 04:52 java-engineer: green: oracle_sjis 6/6 (50 programs x run/compiled/Java/Java without orai18n), check --workspace --tests 0 warnings, cobaltite-java all binaries green (sql 170), manual_pages ok, oracle 10/10. Committed 9e7f4ac6d.
- 2026-12-24 04:55 java-engineer: PM: merged t0342-host-text-blanks (T0352, 06b6688d1); conflicts: oracle_sjis.rs (doc comment union, PROGRAM_COUNT 51), CobolDatabase.java (In/InOut bind(..., true) of T0352 + Out VARBINARY of T0353; returning uses sentText then returnedRaw), docs compatibility/input en/zh/ja (took T0352 side in the hunks — line-ending only on my side — and reapplied my 2 compatibility replacements). returning-4182.args PICX=VARCHAR2 added, as T0352 refuses a CHARF ending with a lone first byte. Retest running. progress 85%.
- 2026-12-24 05:04 java-engineer: after merge green: check --workspace --tests 0 warnings; cobaltite-java all binaries (sql 174); manual_pages; oracle 10/10; oracle_sjis 6/6 (51 programs x 4 runs). Merge committed 774cf32df. Removed my ec2.md line; box left up (others; only the PM downs it). target/tmp deleted.

- 2026-12-24 05:25 java-engineer: review fixes 6d4a6680f: RETURNING in 33 DUMP pieces (32767 bytes, MAX_STRING_SIZE=EXTENDED max of TO_CHAR), so no refusal after the DML ran (mismatch now internal error); block-82a0 split out (block part of call-82a0 runs in Java again); call-dynamic-82a0 (execute path) and call-curvar-82a0 (executeBlock path) refused in Java; call-82a0 comment, oracle_sjis.rs notes, java.md counts (54) en/zh/ja. Tests: check --workspace --tests 0 warnings; java sql 174/174; manual_pages ok; oracle_sjis 6/6 (54 programs x 4 runs). RETURNING >4000 at EXTENDED not testable on the STANDARD test db: pinned by the probe (33 pieces).

## Result

Commits 9e7f4ac6d (T0353) and 774cf32df (merge of T0352 06b6688d1) on t0353-java-sjis-rest. At a JA16SJIS-like database (RAW_ROUTE), Java:
- RETURNING: each text item as DUMP(TO_CHAR(e),16,start,1000) x4 (CobolDatabase.returnedRaw, GUID-A05793C9), exact bytes incl. X'4182' and X'8790' across a piece boundary, CHAR/NUMBER/DATE equal to run; >4000 bytes or unreadable expression list refused.
- Block wrapper: Out texts as UTL_RAW.CAST_TO_RAW(Qk) registered VARBINARY (GUID-E837A246), exact.
- Refused (no wrap reaches, driver gives chars only, GUID-B53EF51C): non-NULL LONG columns, CHAR data of cursor variables, Varchar2 host tables of blocks, CALL (static and dynamic) with a text bind (CobolDatabase.charsOnly).
- Tests: tests/oracle-sjis returning-4182, block-4182, longcolumn-4182(.java.out), curvar-4182(.java.out), blocktable-4182(.java.out); returning-8790 now equal; call-82a0.java.out (CALL now refused); Java probe raw_route_returning_and_block_wrap_t0353 (crates/cobaltite-java/tests/sql.rs).
- Docs java.md, input.md, compatibility.md, evidence.md en/zh/ja.
- Paths beyond the claims: crates/cobaltite-java/tests/sql.rs, tests/oracle-sjis/*, docs (needed for tests/docs of the change).

Open: an exact route for LONG and cursor variables exists but is not built: run the query / convert the REF CURSOR through DBMS_SQL (TO_CURSOR_NUMBER, COLUMN_VALUE / COLUMN_VALUE_LONG) in PL/SQL and give each CHAR cell as UTL_RAW.CAST_TO_RAW, one PL/SQL call per fetch (~3-4 h). Host tables of blocks could go as hex texts through the wrapper (~1.5 h). Block IN side still sends characters (bytes that characters do not keep stay refused, block-two). sjiscut on the CHARF send path: covered by T0352's refusal of a lone trailing first byte.

## Notes for others
- 2026-12-24 04:21 pm: dispatched early (user asked to push high priority) from merge-233 0886b6f0c (main + T0344 T0342 T0350); T0352 (also edits CobolDatabase.java bind) is merged in once it commits.
- 2026-12-24 05:05 pm: 9e7f4ac6d + merge 774cf32df verified (trailers, clean); review dispatched. Follow-ups split: T0357 (DBMS_SQL route for LONG/cursor variables), T0358 (host tables in blocks as hex).
- 2026-12-24 05:14 pm: review approve with fixes: java.md program count; call-82a0 block part split; tests for executeBlock CALL refusal, dynamic CALL, RETURNING>4000; RETURNING>4000 refused after DML ran -> refuse before executing. Sent back; goes to batch 236.
- 2026-12-24 05:25 pm: 6d4a6680f verified (trailer, clean); all 4 review points fixed (RETURNING now 33 DUMP pieces, no refusal after DML). ready-to-merge (batch 236).
- 2026-12-24 05:41 pm: merged in batch 235 (main 9df04e9c9, pushed).
