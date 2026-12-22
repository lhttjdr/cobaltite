---
id: T0252
title: "Pro*COBOL raw bytes (b): Rust runtime connects in NLS_LANG's character set and carries bytes"
owner: procobol-engineer
priority: high
size: L
estimate_h: 3.0
actual_min: 26
progress: 80
state: running
worktree: ../koopa-rs-t0252-procobol-raw-bytes-runtime
branch: t0252-procobol-raw-bytes-runtime
depends: [T0251]
claims: [EXEC SQL runtime (cobaltite-description sql/oracle, interp sql), docs/input.md, docs/compatibility.md]
evidence: [Globalization 19 GUID-372A5104; ODPI-C dpiCommonCreateParams.encoding; JDBC 19 GUID-CFA6BCB6 (Java stays UCS2)]
commits: [5910c6691]
updated: 2026-12-23 05:33
started: 2026-12-23 05:20
finished: 2026-12-23 05:33
---

## Brief

From the T0251 research (tasks/done or tasks/T0251-…, Result): with the byte API of T0251, connect always in the NLS_LANG character set; carry bytes in Bind and Cell; SQL text, error messages, column names and CLOBs in that set; Oracle does the conversion when client and database differ. Lift T0249's equal-charset refusal when SQL goes to the database (plsql = "database"); the interpreter/mock mode keeps the refusal or converts at the back end (decide, document). Java keeps the refusal: list affected programs as an expected Rust/Java difference in the cross-check with the page. Docs input.md and compatibility.md en/zh/ja.

## Time
- 2026-12-23 05:07 → 05:33 procobol-engineer (26 min)

## Log

- 2026-12-23 pm: created from the T0251 split.
- 2026-12-23 05:07 procobol-engineer: started; read brief, T0251 Result, vendor/oracle/README.cobaltite.md, sql.rs nls paths, oracle.rs.
- 2026-12-23 05:25 procobol-engineer: design: Oracle back end connects with Connector::encoding(NLS_LANG set) + stmt_cache_size(0); Codec carries SQL, Text binds, table elements, CLOB pieces, cells, given-back values, RETURNING texts, column names, ORA messages as bytes; non-round-trip codes are private-use escapes (nls decode_exact/encode_exact) so Bind/Cell keep Strings; Executing::exact() (Database::carries_bytes) skips T0249 refusal; interpreter keeps it. EC2: check -p cobaltite-description --features oracle --tests 0 warnings; oracle-test.sh 28/28 + 5/5; description 24/24; interp --test sql 126/126; ORA-03106 test fails with the cache on (measured). progress 65 (code+tests; docs, java, workspace check left).
- 2026-12-23 05:33 procobol-engineer: docs input/compatibility/evidence en/zh/ja, vendor README; EC2: check --workspace --tests 0 warnings, manual_pages 2/2, cobaltite-java 425/425, oracle-test.sh 28/28 + 5/5. Commit 5910c6691. progress 100 (all brief steps; T0253 flip noted in Result).
- 2026-12-23 05:35 reviewer: verdict changes needed (5910c6691): SQLDA names written as UTF-8 of the String (sql.rs:3070-3081, escapes leak); plsql="interpreter" connects in NLS_LANG but is not exact (database.rs:362-368) so escapes bypass T0249 checks with wrong messages; every char >= U+F0000 treated as escape (nls.rs escaped) so NCHAR plane-15/16 data into PIC X gives wrong bytes, message_start likewise; 3 new refusals (PIC N sent/got, non-ASCII user/password) untested; JA16SJIS equal-charset end-to-end left to T0253. Details in the reviewer handback.

## Result

Commit 5910c6691 in t0252-procobol-raw-bytes-runtime (worktree C:/Users/lhttjdr/Workspace/koopa-rs-t0252-procobol-raw-bytes-runtime).

- Oracle back end (crates/cobaltite-description/src/sql/oracle.rs): connects via Connector with encoding = NLS_LANG's set (database.rs `client`, from `client_charset_of`; unknown/unsupported set or no NLS_LANG → UTF-8 as before) and `stmt_cache_size(0)`. `Codec` puts SQL text, Text binds, PL/SQL table elements (new vendor `bind_array_bytes`/`array_value_bytes`), CLOB WRITE pieces as bytes; gets cells (VARCHAR2/CHAR/LONG/ROWID/CLOB), given-back Text binds, RETURNING texts, CLOB READ, DESCRIBE column names and ORA messages from bytes. NCHAR data stays UTF-8. Non-ASCII user/password refused when an encoding is set.
- Bind/Cell keep Strings: codes that would not round-trip are escapes U+100000+code (1-2 bytes) / U+F0000+B2B3 (EUC 8F xx yy), `nls::Charset::decode_exact/encode_exact/escaped/has` (JA16SJIS/EUC only; UTF-8 sets have none).
- Executing::exact() (Database::carries_bytes: Oracle with an encoding, via Logged; Interpreted = false): chars/host_bytes use the exact codec, T0249's as_they_are and fetched_text refusals are skipped. Interpreter mode keeps T0249's refusal (decided: it works in characters); answers mode never had a DB charset so nothing changes there. message_start encodes escapes back to their bytes.
- PIC N in exact mode: a character NLS_LANG's set lacks is refused when sent (it goes as VARCHAR2 in NLS_LANG's set; Pro*COBOL sends NLS_NCHAR), escapes into PIC N refused. Open: bind PIC N as NVARCHAR2 would lift this (needs a national BindKind in cobaltite-plsql-base).
- ORA-03106: reproduced in the runtime (test clobs_and_the_statement_cache fails with the cache on: "ORA-03106: fatal two-task communication protocol error"), passes with stmt_cache_size(0).
- Tests: nls `bytes_as_they_are_guid_372a5104`; DB `texts_go_as_bytes_guid_372a5104`, `clobs_and_the_statement_cache` (JA16SJIS client vs AL32UTF8 DB); tests/oracle-refused/samecharset-fffd moved to tests/oracle (+.args/.toml/.out "FETCHED <EFBFBD>"), REFUSED_IN_JAVA ("samecharset-fffd", "with the database", "so that the bytes are not known").
- EC2: cargo check --workspace --tests 0 warnings; -p cobaltite-description 24/24 (no feature); oracle-test.sh: description 28/28 (incl. 3 new), cli oracle 5/5 (incl. in_java_with_the_database, refused_with_the_database); -p cobaltite-interp --test sql 126/126; -p cobaltite-java 425/425 (17 binaries); cobaltite-rules manual_pages 2/2. target/tmp deleted, box left up.
- Docs: input.md "The same character set as the database" rewritten, compatibility.md note ¹⁷ line, evidence.md status line (en/zh/ja); vendor/oracle/README.cobaltite.md.
- Not done, for the T0253 merge: (1) tests/oracle-sjis/*.out: drop each "--- refused" part and add the lines up to FETCHED X'<code>' (bind-8790: STORED 8790 / SQLCODE 0 / FETCHED X'8790' / SQLCODE 0; likewise ED40, 81E0, FA5C and the SQL-stored codes keep their bytes). (2) docs/input.md (en/zh/ja): the last Tests bullet of "The same character set as the database" says "A database of JA16SJIS ... is not yet among the tests" → name tests/oracle-sjis and `COBALTITE_ORACLE_CHARSET=JA16SJIS bash tools/oracle-db.sh`; and add the JA16SJIS database to the oracle-test.sh paragraph (~input.md:1786-1792). Left out here because T0253's files are not in main.
- Known difference not covered by a test: COBALTITE_DATABASE_LOG writes escapes as their private-use characters, where Java (which refuses equal-charset bytes) writes the character; only matters for non-round-trip codes with a database of another set, which no tests/oracle program has.

## Notes for others
- 2026-12-23 pm: note from T0253: add the JA16SJIS test database lines to docs/input.md (near :1228 and :1786-1792, en/zh/ja); flip the tests/oracle-sjis/*.out files from refusal to FETCHED bytes (delete the "--- refused" part).
- 2026-12-23 pm: note from T0251 (tasks/T0251-…, Result): ODPI-C statement cache — the same SQL text prepared first without lob_locator and then with it reuses the cached statement (CLOB defined as LONG) and fails ORA-03106; the runtime prepares texts both ways, check and handle it (vendor/oracle README.cobaltite.md). Tests of vendor/oracle run via `cp Cargo.lock vendor/oracle/ && cargo test --manifest-path vendor/oracle/Cargo.toml ...` (not -p oracle).
- 2026-12-23 05:33 pm: verified 5910c6691 (trailer, clean, no ledger files; vendor/oracle edit accepted). Sent to rules-reviewer: private-use escape collisions (CP932 user-defined chars), exit paths, byte lengths.
- 2026-12-23 05:36 pm: review changes needed; sent back with fixes 1-4 + code_length check; byte-valued Bind/Cell -> T0271; source literal two-code chars -> T0270.
