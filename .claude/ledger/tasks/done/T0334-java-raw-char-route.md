---
id: T0334
title: "Java at JA16SJIS: find a pure-JDBC route to the stored bytes of CHAR data (truncated lead byte X'4182'/X'82' silently changed today)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 13
progress: 100
state: merged
worktree: ../koopa-rs-t0334-java-raw-char
branch: t0334-java-raw-char
depends: [T0328, T0332]
claims: [crates/cobaltite-java SQL runtime (CobolSql/CobolDatabase fetch path), oracle-sjis tests]
evidence: T0328 Result and Notes (tasks/T0328-ja16sjis-roundtrip-table.md); docs/evidence.md#ja16sjis-round-trip; GUID-B53EF51C; GUID-4E1011BD; GUID-E837A246; GUID-A05793C9; GUID-C8A20B57; GUID-CFA006CA
started: 2026-12-23 14:25
commits: [ee1ce6a50]
updated: 2026-12-23 14:38
---

## Brief

At a JA16SJIS database the thin driver receives text the server already converted to UTF-8 (GUID-B53EF51C), so Java gets X'4182' as X'4120' and X'82' as NULL with no way to tell. Find a pure-JDBC route to the stored bytes (driver properties, oracle.sql types, server-side conversion functions, rewriting the select item, etc.), measured on the 1522 container. If one is exact, implement it for CHAR fetches with tests and remove the two JAVA_NOT_YET entries; if none, refuse the cases Java can detect and document precisely what stays undetectable, with evidence. Pure Java only, no JNI.

## Time
- 2026-12-23 14:25 → 14:38 procobol-engineer (13 min)

## Log

- 2026-12-23 pm: created from T0328 Open; dispatched from t0328-ja16sjis-roundtrip ef15d7cb3.
- 2026-12-23 14:25 procobol-engineer: started phase 1 (probe JDBC routes on 1522); phase 2 = proposal in Result only (T0332 owns CobolSql/CobolDatabase now).
- 2026-12-23 14:32 procobol-engineer: measured on 1522 (ojdbc11 23.26.4, with/without orai18n): every driver route (getBytes, defineColumnType VARBINARY/BINARY/RAW, getBinaryStream, getAsciiStream, undocumented JDBCDriverCharSetId=832) gives the server's UTF-8 (4182→41, 82→null); JDBC 19 Table 21-1 (GUID-4E1011BD) allows CHAR/VARCHAR2 only as CHAR/VARCHAR. Server-side UTL_RAW.CAST_TO_RAW (GUID-E837A246) exact for all codes incl. 8790/ED40, CHAR padded; limit 2000 bytes in SQL (ORA-06502), SUBSTRB blanks half characters, DUMP(v,16,start,len) exact by bytes (output silently cut at ~3996 chars). Query wrap `WITH W (C1..Cn) AS (q) SELECT CAST_TO_RAW(Ci)..` works (dup names, ORDER BY, nested WITH, UNION ALL, SELECT *, FETCH FIRST, binds); FOR UPDATE inside → ORA-00907, outside OK. RETURNING CAST_TO_RAW and block CAST_TO_RAW exact; CAST_TO_VARCHAR2(?) send exact. progress 50 (probe measured; test, docs, proposal left).

- 2026-12-23 14:37 procobol-engineer: commit ee1ce6a50: probe test jdbc_gets_the_stored_bytes_from_the_server_only_guid_e837a246 (tests/oracle_sjis.rs + tests/jdbc/SjisRaw.java) 1/1 on 1522, with and without orai18n; jdbc_gets_what_the_server_converts 1/1; manual_pages 3/3; cargo check workspace --tests and cli --features oracle --tests: 0 warnings. evidence.md#jdbc-stored-bytes-ja16sjis en/zh/ja; reference pages saved (JDBC 19 performance-extensions, OracleConnection javadoc 19/23, UTL_RAW 19) + README rows + SHA256SUMS. progress 50 (phase 1 done; phase 2 waits for T0332). Remaining estimate for phase 2: 2.5-3.5 h (size M, not S).
- 2026-12-23 14:38 procobol-engineer: state blocked: phase 2 needs CobolSql/CobolDatabase, which T0332 is changing; proposal in Result.

## Result

Phase 1 done: commit ee1ce6a50 on t0334-java-raw-char (from ef15d7cb3). Runtime unchanged.

Findings (all measured on 1522, ojdbc11 23.26.4, with and without orai18n.jar; docs/evidence.md#jdbc-stored-bytes-ja16sjis):
- No driver route: getBytes, getBinaryStream, getAsciiStream and defineColumnType to VARBINARY, BINARY or RAW all give the server's UTF-8 (4182→41, 82→NULL). JDBC 19 Table 21-1 (GUID-4E1011BD) allows CHAR/VARCHAR2 → CHAR/VARCHAR only. The undocumented property JDBCDriverCharSetId=832 gives ORA-17056 without orai18n.jar and no change with it.
- Server route, exact: UTL_RAW.CAST_TO_RAW(col) returns the stored bytes of every code (4182, 82, 418241, 8220, 8790, ED40; CHAR with its blanks; NULL stays NULL), GUID-E837A246. UTL_I18N.STRING_TO_RAW and DUMP(col,16) agree.
- Limits: a RAW has at most 2000 bytes in SQL (ORA-06502 above; UTL_RAW.SUBSTR around it fails too). SUBSTRB blanks half characters, so it cannot cut a value into pieces. DUMP(col,16,start,len) is exact by bytes, but its text is cut silently at 3996 characters (about 1300 bytes per call); a start past the end gives NULL.
- Query wrap `WITH W (C1..Cn) AS (<q>) SELECT ..UTL_RAW.CAST_TO_RAW(Ci).. FROM W` works with: duplicate column names, SELECT *, the query's own WITH, UNION ALL, ORDER BY (order kept), FETCH FIRST, and binds. FOR UPDATE inside the WITH gives ORA-00907; after the outer query it works.
- RETURNING UTL_RAW.CAST_TO_RAW(col) INTO ? (registerReturnParameter VARBINARY) is exact, and so is CAST_TO_RAW inside a block. An OUT VARCHAR2 registered as VARBINARY is read as hex (ORA-06502). Sending: setBytes into UTL_RAW.CAST_TO_VARCHAR2(?) stores 8790/4182/82 unchanged.

Proposed phase 2 (to implement on top of T0332; only in the case "set of NLS_LANG = set of the database, but not in DRIVER_KEEPS", today JA16SJIS):
1. CobolDatabase connect: record that connection as `RAW_ROUTE` with the charset id (like BYTES_KEPT), so keptBytes() is true for the cells that come as RAW.
2. Every query that the runtime runs (cursor open incl. scrollable, SELECT INTO, dynamic method 4): run the describe it already does (forRows/getMetaData). If any column is CHAR or VARCHAR2, prepare instead `WITH CBL_RAW (C1..Cn) AS (<text without a trailing for_update_clause>) SELECT <items> FROM CBL_RAW [for_update_clause]`. Items:
   - `UTL_RAW.CAST_TO_RAW(Ci)` when the column's byte length is ≤ 2000;
   - `DUMP(Ci, 16, 1, 1000), DUMP(Ci, 16, 1001, 1000), …` up to the byte length when it is longer; Java parses the hex and joins the pieces (NULL piece = end);
   - Ci unchanged for the other columns.
   Keep a map from the original column index to the wrapped positions, so that forRows' defineColumnType for DATE/RAW/LONG RAW and the LOB slots still hit the right columns. The binds stay as they are, because the text of the query does not change.
3. Log the original text to cobaltite.database.log, so it still equals the ODPI-C log in the cross-check.
4. cell(): a wrapped CHAR/VARCHAR2 cell takes getBytes (or the DUMP pieces) as the stored bytes, on the same Value.chars path as at AL32UTF8. Then charactersOfTheDatabase is not needed for those columns, so some `.java.out` refusals may become `.out` (stored-*, round-81CA, invalid-*: review each). Drop invalid-4182 and invalid-82 from JAVA_NOT_YET.
5. LONG columns: CAST_TO_RAW does not take a LONG. Keep characters mode and refuse where the bytes would change, as today, unless a measured way exists.
6. Not covered by the wrap, separate steps or follow-ups:
   - RETURNING INTO a PIC X: rewrite the item to UTL_RAW.CAST_TO_RAW(e) with registerReturnParameter VARBINARY (measured exact). This needs the item text from the translator.
   - PL/SQL OUT binds: wrap the block with a local VARCHAR2 per OUT bind and `:r := UTL_RAW.CAST_TO_RAW(v)`. This needs bind rewriting.
   - Sending by UTL_RAW.CAST_TO_VARCHAR2(?) would make the X'8790' host-variable refusals exact. CHAR vs VARCHAR2 bind semantics (PICX) must be checked first. Separate task.
7. Risk: the order of rows through the WITH is measured, not promised by the SQL Language Reference. The outer query has no join or set operation, so the merged view keeps the order. State this in the code comment.
8. Tests: tests/oracle-sjis programs for a PIC X(4000) ending in X'82' (DUMP path), a FOR UPDATE / CURRENT OF cursor, SELECT * with two columns of one name, method 4, and a CHAR column. Also the java gnucobol/oracle cross-check suites and docs/java.md + compatibility.md (Java ◐ → per case).
Estimate for phase 2: 2.5–3.5 h. The 1.5 h estimate was for phase 1 only.

Open: phase 2 waits for T0332 to finish CobolSql/CobolDatabase.

## Notes for others
- 2026-12-23 14:38 procobol-engineer → PM: phase 1 done (ee1ce6a50, tests/docs only). An exact route exists (server-side UTL_RAW.CAST_TO_RAW via a WITH wrap; DUMP pieces above 2000 bytes). Proposal in Result. Blocked on T0332 for CobolSql/CobolDatabase; phase 2 is about 2.5–3.5 h.
- 2026-12-23 14:39 pm: ee1ce6a50 verified (probe + docs); phase 1 closes T0334 as ready-to-merge; phase 2 becomes T0337 (depends T0332).
- 2026-12-23 15:29 pm: merged in batch 229 (main f1aab82c1, 3025/0, oracle 45+10+6).
