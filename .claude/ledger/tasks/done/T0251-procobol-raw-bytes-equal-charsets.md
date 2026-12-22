---
id: T0251
title: "Pro*COBOL raw bytes (a): vendor/oracle byte API and connection encoding"
owner: procobol-engineer
priority: high
size: M
estimate_h: 1.4
actual_min: 25
progress: 100
state: merged
worktree: ../koopa-rs-t0251-procobol-raw-bytes
branch: t0251-procobol-raw-bytes
depends: [T0249]
claims: [vendor/oracle, docs/evidence.md (raw-bytes section)]
evidence: [Globalization Support Guide 19 GUID-372A5104 (no conversion when client and database character sets are equal)]
commits: [7657aceb5, e1803f3b3]
updated: 2026-12-23 04:40
started: 2026-12-23 04:08
finished: 2026-12-23 04:40
---

## Brief

User decision 2026-12-23: with equal client and database character sets (e.g. JA16SJIS both), T0249 refuses values that would not round-trip through UTF-8, including characters with two codes (≒ X'81E0'/X'8790', NEC/IBM duplicates). This task removes the need for that refusal: bind and fetch the bytes unchanged, as Oracle does (GUID-372A5104). Rust: ODPI-C with a client charset equal to the database's (dpiCommonCreateParams encoding / NLS_LANG at connection), raw byte buffers instead of UTF-8 strings, in the patched vendor/oracle crate if needed. Java: JDBC thin always converts to UTF-16; find the documented way (e.g. RAW/UTL_RAW casting, oracle.jdbc properties) or refuse in Java with the page and a cross-check note. Then lift T0249's refusal where bytes now pass unchanged. Tests need a JA16SJIS database: find out whether Oracle Free can be created with JA16SJIS on the box (container image options); if not, state what is untested. Research step first (manual-researcher if needed). Size L; split if research shows more.

## Time
- 2026-12-23 04:08 → 04:14 procobol-engineer (6 min)
- 2026-12-23 04:15 → 04:22 procobol-engineer (7 min)
- 2026-12-23 04:22 → 04:25 reviewer (3 min)
- 2026-12-23 04:26 → 04:30 procobol-engineer (4 min)
- 2026-12-23 04:32 → 04:40 procobol-engineer (8 min)

## Log

- 2026-12-23 pm: created from the user's decision on T0249.
- 2026-12-23 04:08 procobol-engineer: started; step 1 research.
- 2026-12-23 04:10 procobol-engineer: ODPI-C docs read (dpiCommonCreateParams.encoding/nencoding, dpiContextCreateParams.defaultEncoding default "UTF-8", dpiConn_prepareStmt SQL, dpiQueryInfo.name, dpiErrorInfo.encoding, dpiVar_setFromBytes): all CHAR text of a connection is in its encoding; an Oracle charset name (JA16SJIS) is accepted. vendor/oracle 0.6.3 keeps the UTF-8 default (src/context.rs:356) and has no setter; it reads every text as UTF-8 (from_utf8_lossy in lib.rs:259 error messages, sql_value.rs:577/591 values, str::from_utf8 for CLOBs in sql_type/lob.rs).
- 2026-12-23 04:11 procobol-engineer: design consequence: the database charset is known only after CONNECT (T0249 session block) but the ODPI-C encoding is fixed at connect, so "equal charsets only" cannot be chosen per connection; the connection must always take NLS_LANG's charset (as OCI under Pro*COBOL does), Oracle then converts for an unequal database instead of Cobaltite's nls tables.
- 2026-12-23 04:12 procobol-engineer: JDBC Developer's Guide 19 4.4.3 oracle.sql.CHAR (GUID-CFA6BCB6): "All Oracle JDBC drivers handle all character data in the Java UCS2 character set. Using the oracle.sql.CHAR does not prevent conversions"; GUID-98B72A83 "oracle.sql.CHAR is constructed from java.lang.String". No documented byte path except SQL casting to RAW (UTL_RAW), which rewrites the statement. Java keeps the T0249 refusal.
- 2026-12-23 04:12 procobol-engineer: JA16SJIS test DB: gvenzl/oracle-free (tools/oracle-db.sh) is prebuilt, no charset option. oracle/docker-images dockerfiles/23.26.0 Containerfile.free + createDB.sh writes ORACLE_CHARACTERSET into CHARSET of oracle-free-26ai.conf before `configure` → `-e ORACLE_CHARACTERSET=JA16SJIS` at first start gives one (local image build from the public RPM; not tried; expect ~30-45 min build+create, ~10-15 GB disk on the box).
- 2026-12-23 04:13 procobol-engineer: research recorded in docs/evidence.md (en/zh/ja, uncommitted). Size: implementation is ~9-11 h (vendor patch ~2 h, Rust plumbing of bytes through Bind/Cell/SQL text/errors/column names/CLOB ~5 h, JA16SJIS container + Oracle tests ~2 h + box, Java refusal note + docs ~1 h) > 4 h: stopping after step 1 per brief, split proposed in Result. progress 20 (step 1 of the brief's 2 steps done; step 1 ≈ 20% of the work).

- 2026-12-23 04:15 procobol-engineer: part (a) started (vendor/oracle byte API + encoding); progress reset to 0 for the new scope (counted by API items: encoding, statement bytes, CHAR bind, CHAR fetch, CLOB, errors, column names, README, tests).
- 2026-12-23 04:19 procobol-engineer: vendor/oracle written: Connector::encoding/nencoding, statement_bytes, batch_bytes, CharBytes (bind/fetch, CLOB), ColumnInfo::name_bytes, DbError::message_bytes; existing &str API unchanged for callers (statement/batch pass as_bytes). 6 tests in sql_type/char_bytes.rs (3 need COBALTITE_ORACLE). README.cobaltite.md section added.
- 2026-12-23 04:21 procobol-engineer: evidence.md en/zh/ja status line updated (crate has the API, runtime not yet). Uncommitted; not compiled (box down). progress 80: all API items, README and tests written; compile + test run left (EC2 commands in Result).

- 2026-12-23 04:25 reviewer: pre-review (read only): no memory-safety or UTF-8 regression; findings: CLOB test runs the LONG path not dpiLob_readBytes, Clob locator Read/Write still UTF-8 (runtime uses locators), EC2 lib tests need filter sql_type::char_bytes; Result/Review.
- 2026-12-23 04:30 procobol-engineer: review fixes 1–5 done (CLOB test via lob_locator; Clob/Nclob read_bytes_at/write_bytes_at/append_bytes + test; Connector::encoding doc on characters vs bytes; non-ASCII bind names refused on non-UTF-8 connections + Connection::encodings; README; EC2 filter sql_type::char_bytes; equal-charset and X'8790' left to T0252/T0253). Uncommitted, not compiled. progress 80 (all written; compile + 7 tests left).
- 2026-12-23 04:40 procobol-engineer: EC2: check 0 warnings; char_bytes 7/7 with Oracle (UNISTR expectation fixed: national charset; ORA-03106 of the statement cache found, test uses two texts); oracle-test.sh 25+5 passed. Commits 7657aceb5, e1803f3b3. progress 100 (all tests green, committed).

## Result

Part (a) written, uncommitted, not yet compiled or tested (box down). Step 1 findings and the split: Log 04:10–04:13 and docs/evidence.md.

Design (approved 04:14): the connection always takes NLS_LANG's character set (as OCI under Pro*COBOL); T0252 uses the byte API below. Java keeps T0249's refusal (JDBC Developer's Guide 19, 4.4.3, GUID-CFA6BCB6; GUID-98B72A83), listed as an expected cross-check difference.

Changed (worktree C:/Users/lhttjdr/Workspace/koopa-rs-t0251-procobol-raw-bytes):
- vendor/oracle/src/connection.rs: `Connector::encoding(&str) -> Result<&mut Connector>`, `Connector::nencoding` (dpiCommonCreateParams.encoding/nencoding, CString kept in CommonCreateParamsBuilder; empty or NUL → InvalidArgument); `Connection::statement_bytes(&[u8])`, `Connection::batch_bytes(&[u8], n)`; `statement`/`batch` pass `sql.as_bytes()` (unchanged for callers).
- vendor/oracle/src/statement.rs, batch.rs: builders hold the SQL as `&[u8]`; `ColumnInfo::name_bytes()`.
- vendor/oracle/src/error.rs: `DbError::message_bytes()` (raw dpiErrorInfo.message; DbError::new → UTF-8 of the message).
- vendor/oracle/src/sql_value.rs: `to_char_bytes` (Char/Number raw dpiData bytes, CLOB via dpiLob_readBytes in 8192-char pieces, crate-converted types as ASCII of to_string), `set_char_bytes` (Char → dpiVar_setFromBytes/dpiData_setBytes, CLOB → dpiLob_writeBytes, others must be UTF-8 → set_string).
- vendor/oracle/src/sql_type/char_bytes.rs (new) + mod.rs: `oracle::sql_type::CharBytes` (FromSql, ToSql as VARCHAR2(len), ToSqlNull, Debug with \xHH).
- vendor/oracle/README.cobaltite.md: section "Text in the encoding of the connection".
- docs/evidence.md (en/zh/ja): research section; status line says the crate has the API, the runtime does not use it yet.

Tests (in char_bytes.rs): 3 without a database (CharBytes basics, encoding name checks, DbError::new bytes); 3 `#[ignore]` with COBALTITE_ORACLE, connecting COBALTITE in JA16SJIS to the AL32UTF8 test DB: fetch UNISTR('\3042\2252') = 82A0 81E0, CHAR(4) pad, NUMBER digits, binds 82A0 → E38182 and 81E0 → E28992, NULL both ways; statement_bytes with SJIS literal and quoted column name (name_bytes = 82A0), RAISE_APPLICATION_ERROR message_bytes starts "ORA-20001: \x82\xA0", batch_bytes with a CharBytes bind; CLOB fetch, incl. 9001 characters (> one 8192 piece).
Not tested by design: CLOB bind from CharBytes (same code path as the crate's String → CLOB bind), NCHAR with nencoding, pools (no encoding setter on PoolBuilder; Cobaltite uses Connector only).

EC2 (worktree name t0251-procobol-raw-bytes); vendor/oracle is excluded from the workspace but is the [patch] of `oracle`, so `-p oracle` selects it from the root:
1. `ec2.sh t0251-procobol-raw-bytes 'cargo check --locked -p oracle -p cobaltite-description --features cobaltite-description/oracle --tests 2>&1 | grep -E "^(warning|error)" ; cargo test --locked -p oracle --lib --no-fail-fast 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
2. With the database: `ec2.sh t0251-procobol-raw-bytes '. tools/oracle-db.sh && cargo test --locked -p oracle --lib --no-fail-fast -- --include-ignored 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
3. Regression of the callers (statement/batch now via bytes): `ec2.sh t0251-procobol-raw-bytes 'COBALTITE_ORACLE_KEEP=1 bash tools/oracle-test.sh --no-fail-fast 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
(Commands 1–3 above are replaced by "EC2 (replaces 1–3 above)" below; `-p oracle` works from the root per the review.)
Commit after green: one commit with vendor/oracle + docs/{,zh/,ja/}evidence.md.



Review fixes (2026-12-23 04:26–04:30, uncommitted, not compiled):
1. CLOB test: `clob_values_as_bytes_dpi_lob_read_bytes` keeps one query without lob_locator (LONG path) and runs two with `.lob_locator()` (one of 9001 characters), so get_clob_as_bytes_unchecked and its 8192-character loop run.
2. LOB locators (PM decision): `Clob`/`Nclob::read_bytes_at(offset, amount) -> (bytes, chars)`, `write_bytes_at(offset, bytes)`, `append_bytes(bytes) -> chars added` (lob.rs, LobLocator helpers; offsets/amounts in characters from 1 as DBMS_LOB; chars read = min(amount, size-offset+1), chars added from size before/after, so no decoding). Read/Write/SeekInChars unchanged (UTF-8). Connector::encoding doc now states characters vs bytes and that Read/Write/SeekInChars need UTF-8. Test `lob_locators_as_bytes_dpi_lob_read_bytes` (temp CLOB append/read/overwrite/offset 0 refused/bound to TO_CHAR; fetched locator; NCLOB in UTF-8).
3. EC2 commands filtered to `sql_type::char_bytes` (below).
4. README.cobaltite.md: user name and password in the encoding; bind names. Non-ASCII bind names on a non-UTF-8 connection are refused at once (`InnerConn::check_bind_name` via dpiConn_getEncodingInfo, called from BindIndex/BatchBindIndex for &str), tested in `statements_column_names_errors_and_bind_names_dpi_conn_prepare_stmt`. New `Connection::encodings()`. Offline tests renamed with their page (…_guid_372a5104, …_dpi_common_create_params, …_dpi_error_info); DB tests renamed so they no longer claim the equal-charset case.
5. Equal character sets (GUID-372A5104, no conversion) and X'8790' (NEC row 13) are tested only once T0253's JA16SJIS database exists, in the T0252 round; the tests here run JA16SJIS client against the AL32UTF8 test DB (Oracle converts).

EC2 (replaces 1–3 above):
1. `ec2.sh t0251-procobol-raw-bytes 'cargo check --locked -p oracle -p cobaltite-description --features cobaltite-description/oracle --tests 2>&1 | grep -E "^(warning|error)" ; cargo test --locked -p oracle --lib --no-fail-fast sql_type::char_bytes 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'` → expect 3 passed, 4 ignored.
2. `ec2.sh t0251-procobol-raw-bytes '. tools/oracle-db.sh && cargo test --locked -p oracle --lib --no-fail-fast sql_type::char_bytes -- --include-ignored 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'` → expect 7 passed.
3. `ec2.sh t0251-procobol-raw-bytes 'COBALTITE_ORACLE_KEEP=1 bash tools/oracle-test.sh --no-fail-fast 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'` (callers unchanged).


EC2 round (2026-12-23 04:32–04:40, box i-0baa484a0b50b4ea6):
- `cargo check --locked -p cobaltite-description --features oracle --tests`: 0 warnings, 0 errors.
- `-p oracle` does not work (cargo: "package ID specification `oracle` did not match any packages"; vendor/oracle is excluded from the workspace). Used instead: `cp Cargo.lock vendor/oracle/ && cargo test --manifest-path vendor/oracle/Cargo.toml --lib --no-fail-fast sql_type::char_bytes` → 3 passed, 4 ignored; with `. tools/oracle-db.sh` and `-- --include-ignored` → 7/7 passed (Oracle Database Free 23.26.4, AL32UTF8).
- Measured and as expected: CHAR(4) of U+3042 gives X'82A0 20'; the bind of X'81E0' reaches the database as E28992; the ORA-20001 message bytes start with "ORA-20001: \x82\xA0"; the non-ASCII bind name is refused.
- Expectation fixed (Oracle right, SQL Language Reference: UNISTR returns the national character set): `SELECT UNISTR(...)` gave the UTF-8 of the NCHAR encoding, now `TO_CHAR(UNISTR(...))`.
- Found: the same SQL text prepared without and then with lob_locator on one connection gets ODPI-C's cached statement (CLOB defined as LONG) and ORA-03106; the test uses two texts; noted in README.cobaltite.md (worth a look in T0252, the runtime prepares texts with and without locators).
- `COBALTITE_ORACLE_KEEP=1 bash tools/oracle-test.sh --no-fail-fast`: cobaltite-description 25 passed (+0 doc), cobaltite-cli oracle 5 passed, no FAILED.
- target/tmp deleted; box left up (T0247/T0246).
Commits: 7657aceb5 (crate + tests + evidence.md en/zh/ja), e1803f3b3 (README: test command, ORA-03106) in t0251-procobol-raw-bytes.

### Review (reviewer, 2026-12-23 04:25; read only, not built)

Verdict: no memory-safety defect and no change for UTF-8 callers found; findings 1 and 3 should be fixed before the EC2 run, 2 decided (here or T0252); the rest are doubts.

Checked and fine: the encoding CStrings live in CommonCreateParamsBuilder and are borrowed by build() while connect()/pool build hold self (connection.rs:246-251, 526); OdpiStr takes AsRef<[u8]>, so statement/batch(&str) pass the same ptr/len as before (statement.rs:600, batch.rs:160), no other use of the builders' sql, no Debug on them; dpiData_getBytes is copied at once; set_char_bytes reuses set_bytes_unchecked (keep_bytes / dpiVar_setFromBytes); Varchar2(n) is sized in characters (size_is_byte 0), so the buffer is n x max bytes per char of the client set and holds n bytes; dpiLob_readBytes amount is characters for CLOB and the buffer comes from dpiLob_getBufferSize in the connection encoding, as upstream's string reader; dpiLob_writeBytes takes CLOB bytes in the client encoding; error and column-name bytes come straight from dpiErrorInfo/dpiQueryInfo; the only from_utf8_unchecked on fetched data is for NUMBER (ASCII digits), so no UB with another encoding. No dependency change, so Cargo.lock untouched is right. evidence.md en/zh/ja agree, the input.md anchors exist in all three, CJK spacing fine, no word "downstream".

Findings:
1. Test does not test what it says. char_bytes.rs clob_as_bytes_guid_372a5104: Connection::query_row_as builds with the default LobBindType::Bytes (statement.rs:88, connection.rs:969) and init_handle maps CLOB to LONG / NativeType::Char (sql_value.rs:286-288, oracle_type.rs:451). Both CLOB queries go through dpiData_getBytes; get_clob_as_bytes_unchecked and its 8192-character loop never run. Fix: conn.statement(..).lob_locator().build() and query_row_as on it (keep one query without it for the LONG path).
2. Scope gap for T0252. The runtime fetches LOBs as locators (cobaltite-description/src/sql/oracle.rs:277) and uses Clob/Nclob Read/Write/Seek (sql_type/lob.rs:110-135, 680), which still assume UTF-8: read_chars counts the position with utf16_len and errors on non-UTF-8 bytes. With encoding JA16SJIS, LOB READ/WRITE on a CLOB fails or miscounts. Add byte read/write on Clob here, or record it in T0252 and in the Connector::encoding doc (connection.rs:492-508), which lists the byte APIs but does not say Clob/Nclob Read/Write need UTF-8.
3. EC2 command 1/2 will go red. About 30 upstream #[test] in vendor/oracle/src without #[ignore] (statement.rs:1564 column_info, batch.rs, lob.rs, ref_cursor.rs, ...) connect to ODPIC_TEST_CONNECT_STRING (default localhost/orclpdb, schema odpic; lib.rs:291ff) and fail on the box. Filter: `cargo test --locked -p oracle --lib --no-fail-fast sql_type::char_bytes` (plus `-- --include-ignored` for 2).

Doubts:
4. The three database tests connect JA16SJIS to an AL32UTF8 database, so they test Oracle's conversion, not the equal-charset pass-through of GUID-372A5104 that their names cite (the comment says so). X'8790' (NEC duplicate of U+2252) is not exercised; that needs T0253.
5. Statement::bind(name: &str) sends UTF-8 and bind names are read lossily (statement.rs:633); non-ASCII bind names would not match on a JA16SJIS connection. Likely irrelevant (positional host variables), worth a line in README.cobaltite.md.
6. The offline tests cite no page (encoding-name test could cite ODPI-C dpiCommonCreateParams); README.cobaltite.md omits that user name and password are also in the encoding (evidence.md says so).

`cargo test -p oracle` from the workspace root works: -p takes any package in the resolve graph, [patch] makes vendor/oracle that package, and the crate has no dev-dependencies (normalized published Cargo.toml), so its lib test target builds; the vendor-dir fallback is not needed, only the filter of finding 3.

## Notes for others
- 2026-12-23 04:08 pm: dispatched (box down; write uncommitted, pre-review, test next round).
- 2026-12-23 04:14 pm: split approved: T0251 = (a) vendor/oracle encoding setter + byte API (statements from bytes, CHAR bind/fetch, CLOB, errors, column names as bytes), plus the evidence section already written; T0252 = (b) Rust runtime; T0253 = (c) JA16SJIS Oracle Free container + byte tests. Design approved: connect always in the NLS_LANG character set (as OCI under Pro*COBOL). Java keeps the T0249 refusal (JDBC GUID-CFA6BCB6), listed as an expected cross-check difference.
- 2026-12-23 04:41 pm: verified 7657aceb5, e1803f3b3; ready-to-merge.
- 2026-12-23 05:07 pm: merged in batch 210 (main 08dd8b250, 2721 passed, golden full, NIST same, oracle 30/30, vendor char_bytes 7/7).
