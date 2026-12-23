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
updated: 2026-12-23 15:48
---

## Brief

Implement T0334's phase 2 plan in the Java runtime: at a database whose character set the driver does not keep, wrap fetch queries so CHAR/VARCHAR2 items come back via UTL_RAW.CAST_TO_RAW (DUMP pieces above 2000 bytes), then take the bytes on the same path as at AL32UTF8. Remove invalid-4182 and invalid-82 from JAVA_NOT_YET. RETURNING INTO, PL/SQL OUT binds and sending through CAST_TO_VARCHAR2 are follow-ups unless trivial. Split if over 3.5 h.

## Time
- 2026-12-23 15:02 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from T0334 phase 2 plan.

- 2026-12-23 15:04 procobol-engineer: merged t0334-java-raw-char → 8c44aecca (compat.md en/zh/ja conflicts: both sentences kept; oracle_sjis PROGRAM_COUNT 17+3+14=34, fn union checked).

- 2026-12-23 15:12 procobol-engineer: implemented Raw route in CobolDatabase (RAW_ROUTE at connect, raw() wrap with CAST_TO_RAW/DUMP pieces, FOR UPDATE [OF → aliases] after the outer query, rawCell, forRows/row/cell remapped); JAVA_NOT_YET emptied. Probe (scratch, both containers): FOR UPDATE OF original column ORA-00904 after wrap, OF Ci works; LONG in WITH works; DUMP of NULL = 'NULL', piece past end = null; getPrecision is 10 for VARCHAR2(10 CHAR) too (bytes unknown → bound p*4). progress 40

- 2026-12-23 15:28 procobol-engineer: oracle_sjis first run: 24/136 differ, all expected improvements: Java now fetches exact bytes; bind-81e0, bind-fa5c, round-81ca, stored-8790, stored-ed40 now equal .out (java.out deleted); invalid-4182/82/8220/81ad/8540/eaa7 now fetch row 1 exactly and refuse at the INSERT of the host variable (send path, follow-up) → new .java.out. Added tests/oracle-sjis raw-long (DUMP path, 3000 bytes ending X'82', NULL), raw-cursor (FOR UPDATE OF + CURRENT OF, CHAR, two columns of one name, SELECT *), raw-dynamic (ANSI descriptor FETCH); .out from run. progress 65

- 2026-12-23 15:33 procobol-engineer: docs en/zh/ja: input.md (JA16SJIS bullet), compatibility.md (bullet + EXEC SQL Java row), java.md (JA16SJIS paragraph, sub-bullets), evidence.md (T0337 probe results). Full run started: oracle_sjis + oracle (feature oracle, under flock), java --test sql. progress 80

- 2026-12-23 15:46 procobol-engineer: tests green: check workspace --tests and cli --features oracle --tests 0 warnings; cli oracle 10/10 (1521), oracle_sjis 5/5 (1522; 37 programs x run/compiled/Java/Java w/o orai18n = 148 runs); java --test sql 148/148; rules manual_pages 3/3. ROWIDs of CURRENT OF normalized in oracle_sjis log compare (jdbc::without_rowids moved from oracle.rs). Commit 85331297c. Now porting T0335 decodeSjis rule to Java (PM note): merging t0335-nls-exact a7177d38c. progress 85

- 2026-12-23 15:48 procobol-engineer: merged t0335-nls-exact → 0d16f1569 (docs conflicts en/zh/ja resolved: evidence both sections; compat T0335 sentence into newer bullet; input T0335 bullets + T0337 JA16SJIS bullet; fn union checked). Ported sjis_lead_without_trail/sjis_unit/first_changed/not_known to CobolSql.java; removed sjiscut/sjisend/sjislead from REFUSED_IN_JAVA; invalid-4182/82/8220.java.out take the new messages. Testing.

## Result

## Notes for others
- 2026-12-23 15:02 pm: dispatched from t0332-picn-cursor-vars e3a15ae7a; agent merges t0334-java-raw-char ee1ce6a50 first (docs conflicts in input.md).
- 2026-12-23 15:04 pm: note from T0335 (tasks/T0335-nls-trailing-lead-byte.md Result): Rust nls.rs now maps a JA16SJIS first byte without a valid second byte to one U+FFFD (before a byte that cannot follow) or drops it (at the end), measured via OCI for 3740 cases. Java CobolSql.decodeSjis still refuses these; port the same rule while you are in that file (programs sjisend/sjislead/sjiscut in REFUSED_IN_JAVA of tests/oracle.rs). If it does not fit, list it under Open.
- 2026-12-23 15:13 pm: T0332 tip is now de5107782; merge it before finishing.
