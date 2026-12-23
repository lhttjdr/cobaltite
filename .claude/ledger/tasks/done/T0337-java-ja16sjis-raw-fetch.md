---
id: T0337
title: "Java at non-keeping charsets: fetch CHAR bytes exactly via server-side UTL_RAW.CAST_TO_RAW (query wrapping, DUMP pieces > 2000 bytes)"
owner: procobol-engineer
priority: high
size: M
estimate_h: 3.0
actual_min: 108
progress: 100
started: 2026-12-23 15:02
finished: 2026-12-23 16:04
state: merged
worktree: ../koopa-rs-t0337-java-raw-fetch
branch: t0337-java-raw-fetch
depends: [T0334, T0332]
claims: [crates/cobaltite-java SQL runtime (CobolSql/CobolDatabase fetch path), apps/cobaltite-cli/tests/oracle_sjis.rs JAVA_NOT_YET]
evidence: T0334 Result (plan, limits: RAW 2000 bytes, SUBSTRB unusable, DUMP exact ~1300 bytes/call, FOR UPDATE after the outer query); GUID-E837A246, GUID-4E1011BD
commits: [8c44aecca, 85331297c, 0d16f1569, 85668cb3e, 92552aee2, 08b9a2c06]
updated: 2026-12-23 17:00
---

## Brief

Implement T0334's phase 2 plan in the Java runtime: at a database whose character set the driver does not keep, wrap fetch queries so CHAR/VARCHAR2 items come back via UTL_RAW.CAST_TO_RAW (DUMP pieces above 2000 bytes), then take the bytes on the same path as at AL32UTF8. Remove invalid-4182 and invalid-82 from JAVA_NOT_YET. RETURNING INTO, PL/SQL OUT binds and sending through CAST_TO_VARCHAR2 are follow-ups unless trivial. Split if over 3.5 h.

## Time
- 2026-12-23 15:02 → 16:04 procobol-engineer (62 min)
- 2026-12-23 16:09 → 16:23 procobol-engineer (14 min)
- 2026-12-23 16:28 → 17:00 procobol-engineer (32 min)

## Log

- 2026-12-23 pm: created from T0334 phase 2 plan.

- 2026-12-23 15:04 procobol-engineer: merged t0334-java-raw-char → 8c44aecca (compat.md en/zh/ja conflicts: both sentences kept; oracle_sjis PROGRAM_COUNT 17+3+14=34, fn union checked).

- 2026-12-23 15:12 procobol-engineer: implemented Raw route in CobolDatabase (RAW_ROUTE at connect, raw() wrap with CAST_TO_RAW/DUMP pieces, FOR UPDATE [OF → aliases] after the outer query, rawCell, forRows/row/cell remapped); JAVA_NOT_YET emptied. Probe (scratch, both containers): FOR UPDATE OF original column ORA-00904 after wrap, OF Ci works; LONG in WITH works; DUMP of NULL = 'NULL', piece past end = null; getPrecision is 10 for VARCHAR2(10 CHAR) too (bytes unknown → bound p*4). progress 40

- 2026-12-23 15:28 procobol-engineer: oracle_sjis first run: 24/136 differ, all expected improvements: Java now fetches exact bytes; bind-81e0, bind-fa5c, round-81ca, stored-8790, stored-ed40 now equal .out (java.out deleted); invalid-4182/82/8220/81ad/8540/eaa7 now fetch row 1 exactly and refuse at the INSERT of the host variable (send path, follow-up) → new .java.out. Added tests/oracle-sjis raw-long (DUMP path, 3000 bytes ending X'82', NULL), raw-cursor (FOR UPDATE OF + CURRENT OF, CHAR, two columns of one name, SELECT *), raw-dynamic (ANSI descriptor FETCH); .out from run. progress 65

- 2026-12-23 15:33 procobol-engineer: docs en/zh/ja: input.md (JA16SJIS bullet), compatibility.md (bullet + EXEC SQL Java row), java.md (JA16SJIS paragraph, sub-bullets), evidence.md (T0337 probe results). Full run started: oracle_sjis + oracle (feature oracle, under flock), java --test sql. progress 80

- 2026-12-23 15:46 procobol-engineer: tests green: check workspace --tests and cli --features oracle --tests 0 warnings; cli oracle 10/10 (1521), oracle_sjis 5/5 (1522; 37 programs x run/compiled/Java/Java w/o orai18n = 148 runs); java --test sql 148/148; rules manual_pages 3/3. ROWIDs of CURRENT OF normalized in oracle_sjis log compare (jdbc::without_rowids moved from oracle.rs). Commit 85331297c. Now porting T0335 decodeSjis rule to Java (PM note): merging t0335-nls-exact a7177d38c. progress 85

- 2026-12-23 15:48 procobol-engineer: merged t0335-nls-exact → 0d16f1569 (docs conflicts en/zh/ja resolved: evidence both sections; compat T0335 sentence into newer bullet; input T0335 bullets + T0337 JA16SJIS bullet; fn union checked). Ported sjis_lead_without_trail/sjis_unit/first_changed/not_known to CobolSql.java; removed sjiscut/sjisend/sjislead from REFUSED_IN_JAVA; invalid-4182/82/8220.java.out take the new messages. Testing.

- 2026-12-23 16:01 procobol-engineer: sjiscut: Java refuses X'82' alone (Oracle makes NULL at AL32UTF8) since it sends characters → REFUSED_IN_JAVA with reason; sjisend, sjislead pass in Java. Final runs: cli oracle 10/10 (1521), oracle_sjis 6/6 (1522), java sql 148/148, description nls 15/15, rules manual_pages 3/3, check workspace + cli feature oracle 0 warnings. Commits 85331297c, 0d16f1569 (merge t0335), 85668cb3e. EC2 line removed, target/tmp cleaned. progress 100

- 2026-12-23 16:04 procobol-engineer: merged T0332 tip de5107782 (PM note 15:13) → 92552aee2; compat.md en/zh/ja conflict resolved (T0337 NLS bullet + T0332 BINARY_DOUBLE); check cli feature oracle 0 warnings; cli --test oracle 10/10. Done.

- 2026-12-23 16:10 reviewer: review of 85331297c+85668cb3e (read-only): no blocking bug; SQL rewrite, DUMP parsing + length check, CURRENT OF via ROWIDTOCHAR, T0335 Java port = nls.rs, deleted .java.out justified. Findings: (1) the two new refusals (FOR UPDATE OF outside select list, WITH FUNCTION) have no test; (2) single-table FOR UPDATE OF an unselected or aliased column is refused though OF only picks the table (could drop OF), common in Pro*COBOL; (3) join with an alias equal to another table's column name maps OF to the wrong table (silent wrong lock). Doubts: wordsAt ignores comments (trailing -- swallows the ')'), row order of the wrapped ORDER BY only measured, p<=0 VARCHAR2 under EXTENDED gives IllegalStateException instead of a refusal.

- 2026-12-23 16:23 procobol-engineer: review fixes (uncommitted, waiting for box): forUpdate() rewritten — one table: OF dropped (OF only picks tables, GUID-CFA006CA); join: FOR UPDATE refused (join-view locking through the WITH not known to equal the query's; fixes the alias/other-table wrong lock); words read with comments blanked (withoutComments), ')' on its own line after the query; rawMost p<=0 → 32767; DUMP length mismatch → refusal not IllegalStateException. Tests: new raw-forupdate (one table OF unselected + CURRENT OF; dynamic SQL with /* it's */ and -- comments; join OF A.SAL with NOWAIT from AT DB2: B 0, A -54 in run, refused in Java), raw-withfunction (refused in Java); PROGRAM_COUNT 39. Rust run of both checked against .out on the box (exact). First oracle_sjis run (with an earlier join-mapping version and raw-ofstar) gave 1/160 differing run, name unseen as the box went down; join mapping since replaced by a refusal, raw-ofstar dropped. java sql 148/148 on that version. Docs java.md, evidence.md, compatibility.md en/zh/ja.

## Result

Branch t0337-java-raw-fetch (from t0332-picn-cursor-vars e3a15ae7a): 8c44aecca merge t0334-java-raw-char; 85331297c raw fetch; 0d16f1569 merge t0335-nls-exact a7177d38c (PM note); 85668cb3e Java port of the T0335 first-byte rule; 92552aee2 merge T0332 tip de5107782. Depends on T0332, T0334 and T0335 being merged in the same or an earlier batch.

Done:
- CobolDatabase: at a connection where NLS_LANG's set = the database's and not in DRIVER_KEEPS (JA16SJIS), `raw()` describes the query and, if a CHAR/VARCHAR2 column goes into characters (not PIC N, not a locator), prepares `WITH COBALTITE_RAW (C1..Cn) AS (q) SELECT ... FROM COBALTITE_RAW [for_update]`: CAST_TO_RAW(Ci) when p*4 (capped 2000 CHAR / 4000 / 32767) <= 2000, else DUMP(Ci,16,k*1000+1,1000) pieces. FOR UPDATE moved after the outer query, OF columns mapped to aliases (refused if not exactly one select-list column; WITH FUNCTION refused). forRows/row/cell remapped by `Raw.at`; `rawCell` gives Value.chars (same path as AL32UTF8). The log keeps the original text (Logged wraps Jdbc). Bind order unchanged.
- tests/oracle-sjis: JAVA_NOT_YET emptied; bind-81e0, bind-fa5c, round-81ca, stored-8790, stored-ed40 .java.out deleted (Java = run); invalid-4182/82/8220/81ad/8540/eaa7 .java.out now fetch row 1 exactly and refuse only at sending the host variable. New raw-long (3000 bytes ending X'82', DUMP, NULL), raw-cursor (FOR UPDATE OF + CURRENT OF, CHAR, two columns named T, SELECT *), raw-dynamic (ANSI descriptor). PROGRAM_COUNT 37. jdbc::without_rowids moved from oracle.rs to jdbc/mod.rs and used by oracle_sjis's log compare.
- T0335 port: CobolSql sjisLeadWithoutTrail/sjisUnit/firstChanged/notKnown; sjisend, sjislead removed from REFUSED_IN_JAVA; sjiscut kept with new reason (X'82' alone and before blanks: Oracle makes NULL at another-set DB, Java sends characters).

Tests (EC2, under flock): check --workspace --tests and -p cobaltite-cli --features oracle --tests 0 warnings; cli --test oracle 10/10 (1521); --test oracle_sjis 6/6 (1522, 37 programs x 4 runs); cobaltite-java --test sql 148/148; cobaltite-description nls 15/15; cobaltite-rules manual_pages 3/3. Not run: golden/NIST (no grammar change).

Docs en/zh/ja: input.md (JA16SJIS bullet, T0335 bullet), compatibility.md (NLS bullet, T0335 sentence, EXEC SQL Java row), java.md (JA16SJIS paragraph), evidence.md (T0337 probe results under jdbc-stored-bytes-ja16sjis).

Review fixes 08b9a2c06 (Log 16:23): FOR UPDATE of a query of more than one table refused in Java (raw-forupdate.java.out); one-table OF dropped, NOWAIT/WAIT/SKIP kept; comments masked (raw-forupdate dynamic step); WITH FUNCTION refused (raw-withfunction); DUMP length mismatch refused; rawMost p<=0. Tests at 08b9a2c06: check workspace and cli --features oracle 0 warnings; cli oracle 10/10 (1521); oracle_sjis 6/6 (1522, 39 programs x 4 runs); java sql 148/148; rules manual_pages 3/3.

Open (follow-ups, Java at JA16SJIS):
- Driver fact found: without orai18n.jar, ojdbc11 23.26.4 fails a second logon in the same JVM at a JA16SJIS database (ORA-17056 in T4CTTIoauthenticate.setSessionFields → enquoteLiteral), even with no SQL in between; so AT-connections in Java at JA16SJIS need orai18n.jar. raw-forupdate connects DB2 only after the refused step. Not yet in docs or pinned by a test (follow-up, e.g. T0350).
- RETURNING INTO PIC X: rewrite items to UTL_RAW.CAST_TO_RAW(e) + registerReturnParameter VARBINARY (needs item text); still characters, trailing first byte not seen.
- PL/SQL OUT binds / host tables of blocks, LONG columns, cursor variables (REF CURSOR from a block cannot be wrapped): still characters, same gap.
- Sending by UTL_RAW.CAST_TO_VARCHAR2(?) to make invalid-*.java.out and X'8790' host-variable refusals exact; CHAR vs VARCHAR2 bind semantics (PICX) first.
- sjiscut in Java: send NULL for a lone first byte at another-set DB, with PICX blank stripping order — needs PICX-aware send path.
- Column bytes bound uses p*4 since getPrecision does not tell CHAR semantics: VARCHAR2(501..4000 BYTE) goes the DUMP path (correct, slower).

## Notes for others
- 2026-12-23 15:02 pm: dispatched from t0332-picn-cursor-vars e3a15ae7a; agent merges t0334-java-raw-char ee1ce6a50 first (docs conflicts in input.md).
- 2026-12-23 15:04 pm: note from T0335 (tasks/T0335-nls-trailing-lead-byte.md Result): Rust nls.rs now maps a JA16SJIS first byte without a valid second byte to one U+FFFD (before a byte that cannot follow) or drops it (at the end), measured via OCI for 3740 cases. Java CobolSql.decodeSjis still refuses these; port the same rule while you are in that file (programs sjisend/sjislead/sjiscut in REFUSED_IN_JAVA of tests/oracle.rs). If it does not fit, list it under Open.
- 2026-12-23 15:13 pm: T0332 tip is now de5107782; merge it before finishing.
- 2026-12-23 16:03 procobol-engineer: outside the listed claims I changed apps/cobaltite-cli/tests/oracle.rs (REFUSED_IN_JAVA sjis*, without_rowids moved to tests/jdbc/mod.rs), tests/jdbc/mod.rs, tests/oracle-sjis/* and docs (brief asked for docs). Branch contains t0335-nls-exact a7177d38c merged: merge T0335 before or with T0337.
- 2026-12-23 16:04 pm: 92552aee2 verified; review dispatched. Follow-ups -> T0350.
- 2026-12-23 16:09 pm: review findings 1-3 + 2 doubts sent back; test at next batched box.
- 2026-12-23 16:23 procobol-engineer: waiting for box. Review fixes uncommitted in the worktree. To run: flock /tmp/cobaltite-oracle.lock cargo test --locked --no-fail-fast -p cobaltite-cli --features oracle --test oracle_sjis --test oracle -- --include-ignored (COBALTITE_ORACLE_JA16SJIS=//localhost:1522/FREEPDB1, COBALTITE_ORACLE=//localhost:1521/FREEPDB1); cargo test --locked -p cobaltite-java --test sql; cargo check --locked --workspace --tests; cargo test -p cobaltite-rules --test manual_pages. Then commit.
- 2026-12-23 16:24 pm: fixes uncommitted, waiting for the next box (1/160 oracle_sjis diff on an earlier version to check).
- 2026-12-23 16:28 pm: box i-0a8a92acdd62c27b7 ready; testing the uncommitted fixes.
- 2026-12-23 16:40 procobol-engineer: new box: AL32UTF8 container up on 1521; JA16SJIS image building (holds flock). Uncommitted fixes: check workspace --tests and cli --features oracle --tests 0 warnings; cli oracle 10/10 (1521); java sql 148/148; rules manual_pages 3/3. oracle_sjis waits for 1522.
- 2026-12-23 17:00 procobol-engineer: oracle_sjis first run 1/156 differ: raw-forupdate without orai18n.jar, ORA-17056 at AT DB2 CONNECT. Probe (plain JDBC, two getConnection): the driver fails any second logon at JA16SJIS without orai18n.jar. Moved the DB2 connect after the refused join step; rerun oracle_sjis 6/6. Committed 08b9a2c06. target/tmp cleaned, ec2.md line removed, containers and box left up. state review.
- 2026-12-23 17:00 pm: 08b9a2c06 verified; ready-to-merge (batch 232). Driver fact (no orai18n: second logon at JA16SJIS fails ORA-17056) -> T0350.
- 2026-12-23 17:01 pm: in batch 232.
- 2026-12-23 17:16 pm: merged in batch 232 (main 46873e273, pushed).
