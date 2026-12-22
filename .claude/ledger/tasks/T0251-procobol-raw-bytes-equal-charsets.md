---
id: T0251
title: "Pro*COBOL raw bytes (a): vendor/oracle byte API and connection encoding"
owner: procobol-engineer
priority: high
size: M
estimate_h: 1.4
actual_min: 6
progress: 20
state: blocked
worktree: ../koopa-rs-t0251-procobol-raw-bytes
branch: t0251-procobol-raw-bytes
depends: [T0249]
claims: [vendor/oracle, docs/evidence.md (raw-bytes section)]
evidence: [Globalization Support Guide 19 GUID-372A5104 (no conversion when client and database character sets are equal)]
commits: []
updated: 2026-12-23 04:14
started: 2026-12-23 04:08
---

## Brief

User decision 2026-12-23: with equal client and database character sets (e.g. JA16SJIS both), T0249 refuses values that would not round-trip through UTF-8, including characters with two codes (≒ X'81E0'/X'8790', NEC/IBM duplicates). This task removes the need for that refusal: bind and fetch the bytes unchanged, as Oracle does (GUID-372A5104). Rust: ODPI-C with a client charset equal to the database's (dpiCommonCreateParams encoding / NLS_LANG at connection), raw byte buffers instead of UTF-8 strings, in the patched vendor/oracle crate if needed. Java: JDBC thin always converts to UTF-16; find the documented way (e.g. RAW/UTL_RAW casting, oracle.jdbc properties) or refuse in Java with the page and a cross-check note. Then lift T0249's refusal where bytes now pass unchanged. Tests need a JA16SJIS database: find out whether Oracle Free can be created with JA16SJIS on the box (container image options); if not, state what is untested. Research step first (manual-researcher if needed). Size L; split if research shows more.

## Time
- 2026-12-23 04:08 → 04:14 procobol-engineer (6 min)

## Log

- 2026-12-23 pm: created from the user's decision on T0249.
- 2026-12-23 04:08 procobol-engineer: started; step 1 research.
- 2026-12-23 04:10 procobol-engineer: ODPI-C docs read (dpiCommonCreateParams.encoding/nencoding, dpiContextCreateParams.defaultEncoding default "UTF-8", dpiConn_prepareStmt SQL, dpiQueryInfo.name, dpiErrorInfo.encoding, dpiVar_setFromBytes): all CHAR text of a connection is in its encoding; an Oracle charset name (JA16SJIS) is accepted. vendor/oracle 0.6.3 keeps the UTF-8 default (src/context.rs:356) and has no setter; it reads every text as UTF-8 (from_utf8_lossy in lib.rs:259 error messages, sql_value.rs:577/591 values, str::from_utf8 for CLOBs in sql_type/lob.rs).
- 2026-12-23 04:11 procobol-engineer: design consequence: the database charset is known only after CONNECT (T0249 session block) but the ODPI-C encoding is fixed at connect, so "equal charsets only" cannot be chosen per connection; the connection must always take NLS_LANG's charset (as OCI under Pro*COBOL does), Oracle then converts for an unequal database instead of Cobaltite's nls tables.
- 2026-12-23 04:12 procobol-engineer: JDBC Developer's Guide 19 4.4.3 oracle.sql.CHAR (GUID-CFA6BCB6): "All Oracle JDBC drivers handle all character data in the Java UCS2 character set. Using the oracle.sql.CHAR does not prevent conversions"; GUID-98B72A83 "oracle.sql.CHAR is constructed from java.lang.String". No documented byte path except SQL casting to RAW (UTL_RAW), which rewrites the statement. Java keeps the T0249 refusal.
- 2026-12-23 04:12 procobol-engineer: JA16SJIS test DB: gvenzl/oracle-free (tools/oracle-db.sh) is prebuilt, no charset option. oracle/docker-images dockerfiles/23.26.0 Containerfile.free + createDB.sh writes ORACLE_CHARACTERSET into CHARSET of oracle-free-26ai.conf before `configure` → `-e ORACLE_CHARACTERSET=JA16SJIS` at first start gives one (local image build from the public RPM; not tried; expect ~30-45 min build+create, ~10-15 GB disk on the box).
- 2026-12-23 04:13 procobol-engineer: research recorded in docs/evidence.md (en/zh/ja, uncommitted). Size: implementation is ~9-11 h (vendor patch ~2 h, Rust plumbing of bytes through Bind/Cell/SQL text/errors/column names/CLOB ~5 h, JA16SJIS container + Oracle tests ~2 h + box, Java refusal note + docs ~1 h) > 4 h: stopping after step 1 per brief, split proposed in Result. progress 20 (step 1 of the brief's 2 steps done; step 1 ≈ 20% of the work).

## Result

Step 1 (research) done; step 2 not started (brief: stop and split when > ~4 h).

Findings (evidence in docs/evidence.md, section "Pro\*COBOL: bytes as they are with the character set of the database (T0251)", en/zh/ja, uncommitted in the worktree):
- ODPI-C can pass bytes unchanged: connect with dpiCommonCreateParams.encoding = NLS_LANG's charset (Oracle name accepted); then SQL text, column names, CHAR values, CLOB data and OCI error messages are bytes of that set.
- The ODPI-C encoding is fixed at connect while the DB charset is known only after; so the design is "always connect in NLS_LANG's charset" (what OCI does for Pro*COBOL), not "only when equal". This also hands the unequal case (SJIS client, AL32UTF8 DB) to Oracle's own conversion instead of Cobaltite's nls tables; Java keeps its tables, so equality Rust/Java in that case rests on the T0249 measurements.
- vendor/oracle 0.6.3 needs a patch: Connector encoding/nencoding, statement from bytes, CHAR bind/fetch as bytes, CLOB read/write as bytes, error message and column name bytes.
- JDBC: no documented byte path (JDBC Guide 19 4.4.3 GUID-CFA6BCB6, GUID-98B72A83); Java keeps T0249's refusal; the cross-check must list such programs as an expected difference.
- JA16SJIS DB is possible with oracle/docker-images Containerfile.free + ORACLE_CHARACTERSET=JA16SJIS (not tried).
- plsql = "interpreter" passes SQL as Strings; it would either keep the T0249 refusal or encode at the back-end boundary: decide in the Rust task.

Proposed split:
- T0251a vendor/oracle byte API + encoding (vendor/oracle/src, README.cobaltite.md): ~2 h, S/M.
- T0251b Rust runtime: connect in NLS_LANG's charset, Bind/Cell carry bytes, SQL text/errors/column names/CLOB through the client charset, lift T0249 refusal for plsql = "database"; docs input.md/compatibility.md en/zh/ja: ~5 h, L; depends a.
- T0251c JA16SJIS Oracle Free for the tests (tools/oracle-db.sh option building oracle/docker-images Free with ORACLE_CHARACTERSET) + Oracle tests (≒ X'8790'/X'81E0', X'ED40'/X'FA5C' round trip): ~2 h + ~1 h box; depends b for the tests.
- Java: no code change; refusal page and cross-check note go into b's docs (~0.5 h).

Commits: none (uncommitted: docs/evidence.md, docs/zh/evidence.md, docs/ja/evidence.md).
Tests: none (docs only; the box is down). manual_pages scans only compatibility*.md, so evidence.md needs no test; the docs commit can go alone or with T0251b.

## Notes for others
- 2026-12-23 04:08 pm: dispatched (box down; write uncommitted, pre-review, test next round).
- 2026-12-23 04:14 pm: split approved: T0251 = (a) vendor/oracle encoding setter + byte API (statements from bytes, CHAR bind/fetch, CLOB, errors, column names as bytes), plus the evidence section already written; T0252 = (b) Rust runtime; T0253 = (c) JA16SJIS Oracle Free container + byte tests. Design approved: connect always in the NLS_LANG character set (as OCI under Pro*COBOL). Java keeps the T0249 refusal (JDBC GUID-CFA6BCB6), listed as an expected cross-check difference.
