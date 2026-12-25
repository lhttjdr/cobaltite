---
id: T0252
title: "Pro*COBOL raw bytes (b): Rust runtime connects in NLS_LANG's character set and carries bytes"
owner: procobol-engineer
priority: high
size: L
estimate_h: 3.0
actual_min: 46
progress: 100
state: merged
worktree: ../koopa-rs-t0252-procobol-raw-bytes-runtime
branch: t0252-procobol-raw-bytes-runtime
depends: [T0251]
claims: [EXEC SQL runtime (cobaltite-description sql/oracle, interp sql), docs/input.md, docs/compatibility.md]
evidence: [Globalization 19 GUID-372A5104; ODPI-C dpiCommonCreateParams.encoding; JDBC 19 GUID-CFA6BCB6 (Java stays UCS2)]
commits: [5910c6691, a8c9acb13, 23a8c2924, 1592c58ac]
updated: 2026-12-23 06:05
started: 2026-12-23 05:20
finished: 2026-12-23 05:47
---

## Brief

From the T0251 research (tasks/done or tasks/T0251-…, Result): with the byte API of T0251, connect always in the NLS_LANG character set; carry bytes in Bind and Cell; SQL text, error messages, column names and CLOBs in that set; Oracle does the conversion when client and database differ. Lift T0249's equal-charset refusal when SQL goes to the database (plsql = "database"); the interpreter/mock mode keeps the refusal or converts at the back end (decide, document). Java keeps the refusal: list affected programs as an expected Rust/Java difference in the cross-check with the page. Docs input.md and compatibility.md en/zh/ja.

## Time
- 2026-12-23 05:07 → 05:33 procobol-engineer (26 min)
- 2026-12-23 05:36 → 05:47 procobol-engineer (11 min)
- 2026-12-23 05:56 → 06:05 procobol-engineer (9 min)

## Log

- 2026-12-23 pm: created from the T0251 split.
- 2026-12-23 05:07 procobol-engineer: started; read brief, T0251 Result, vendor/oracle/README.cobaltite.md, sql.rs nls paths, oracle.rs.
- 2026-12-23 05:25 procobol-engineer: design: Oracle back end connects with Connector::encoding(NLS_LANG set) + stmt_cache_size(0); Codec carries SQL, Text binds, table elements, CLOB pieces, cells, given-back values, RETURNING texts, column names, ORA messages as bytes; non-round-trip codes are private-use escapes (nls decode_exact/encode_exact) so Bind/Cell keep Strings; Executing::exact() (Database::carries_bytes) skips T0249 refusal; interpreter keeps it. EC2: check -p cobaltite-description --features oracle --tests 0 warnings; oracle-test.sh 28/28 + 5/5; description 24/24; interp --test sql 126/126; ORA-03106 test fails with the cache on (measured). progress 65 (code+tests; docs, java, workspace check left).
- 2026-12-23 05:33 procobol-engineer: docs input/compatibility/evidence en/zh/ja, vendor README; EC2: check --workspace --tests 0 warnings, manual_pages 2/2, cobaltite-java 425/425, oracle-test.sh 28/28 + 5/5. Commit 5910c6691. progress 100 (all brief steps; T0253 flip noted in Result).
- 2026-12-23 05:35 reviewer: verdict changes needed (5910c6691): SQLDA names written as UTF-8 of the String (sql.rs:3070-3081, escapes leak); plsql="interpreter" connects in NLS_LANG but is not exact (database.rs:362-368) so escapes bypass T0249 checks with wrong messages; every char >= U+F0000 treated as escape (nls.rs escaped) so NCHAR plane-15/16 data into PIC X gives wrong bytes, message_start likewise; 3 new refusals (PIC N sent/got, non-ASCII user/password) untested; JA16SJIS equal-charset end-to-end left to T0253. Details in the reviewer handback.

- 2026-12-22 16:13 pm: "Java not yet" not acceptable; write Java now (uncommitted), remove todo item, check float_overflow test.
- 2026-12-22 16:24 Java done: Translator::unchecked set per unchecked Compute/Divide (statements.rs undefined_by; CUT for checked divides); stored_as wraps values that can overflow in Cobol.undefined (digits before point) or Cobol.undefinedBytes (Native/Integer/Wrapped/WholeBinary: Number::cuts logic), constants via check_result -> Cobol.undefinedInt/Long/Big; edited() via Edited::digits_before_point (new pub fn in runtime edit.rs); 4-byte COMP-5 int-wrapping sums off when undefined; hexadecimal compute with undefined targets refused at translation (IBM only, never hit). Message = Fault::Undefined display, same as run. Java test micro_focus.rs size_error_undefined_yagifm (13 programs, check_groups_by + java_failures); comp_5_keeps_its_bytes rewritten within bytes (old values now refused beyond bytes). NOTRUNC binary (WholeBinary) already refused by Java rules.rs. Docs: java.md, semantic-rules.md, compatibility.md Java row en/zh/ja; todo.md Java item deleted. float_overflow test: traced - B*B exact 1E400 -> Floating::put OutOfRange "a number is too large for COMP-1 or COMP-2"; checked -> size error; consistent, still to confirm on EC2.
- 2026-12-23 05:47 procobol-engineer: review fixes, commit a8c9acb13. (1) sqlda_put_name writes the name via host_bytes, Rust and Java (CobolSql.sqldaPutName), test in oracle_method_4 (JA16SJIS 'あ' → X'82A0', length 2). (2) plsql="interpreter" connects inner Oracle in UTF-8 (database.rs client(d, plsql)), test the_connection_is_in_the_character_set_of_nls_lang_guid_372a5104. (3) plane-15/16 chars refused: Codec::national for NCHAR/NVARCHAR2/NCLOB cells and NCLOB READ; description load refuses them in answers when NLS_LANG is JA16SJIS/EUC (sql::private_planes_in_answers); message_start_in(.., exact) refuses them where the database does not carry bytes (interp SQLGLM passes Session::carries_bytes). cobaltite-native (claimed by T0265) keeps message_start = exact=true; it should call message_start_in with d.sql.carries_bytes(). Tests: oracle-refused/nchar-plane16-picx.cbl, -picn.cbl, message case in pic_n_with_the_bytes_of_nls_lang_4_33. (4) tests pic_n_with_the_bytes_of_nls_lang_4_33 (national_sent/national_got as pure fns), a_user_name_or_password_which_is_not_ascii_dpi_common_create_params. SJIS 85/86/EB/EC/EF: kept as one byte, same as decode_sjis, which follows the Oracle Free 23.26.4 measurement (U+FFFD each); comment in code_length. EC2: check --workspace --tests and description+cli with oracle 0 warnings; description 26/26; interp --test sql 126/126; oracle-test.sh 31/31 + 5/5; cobaltite-java 425/425 (19 binaries); manual_pages 2/2. Docs input.md en/zh/ja updated.

- 2026-12-23 06:05 procobol-engineer: merged t0264-names-interp 99b210134 (merge 23a8c2924, no conflicts; lower.rs, compatibility.md, input.md en/zh/ja auto-merged). cobaltite-native sql.rs:428 now sql::message_start_in(&d.description, &message, limit, d.sql.carries_bytes()); test apps/cobaltite-cli/tests/compile/sql-oracle-sqlglm-sjis (JA16SJIS mock, SQLERRMC/SQLGLM bytes native == run, cut before a character). Commit 1592c58ac. EC2: check --workspace --tests 0 warnings; cli --test compile 12/12 (263 programs); native+llvm 2/2 (4 binaries); description 26/26; interp --test sql 126/126; oracle-test.sh 31/31 + 5/5; cobaltite-java 425/425; manual_pages 2/2. progress 100.

## Result

Commits 5910c6691, a8c9acb13, merge 23a8c2924 (T0264), 1592c58ac (native SQLGLM/SQLERRMC via message_start_in) in t0252-procobol-raw-bytes-runtime (worktree C:/Users/lhttjdr/Workspace/koopa-rs-t0252-procobol-raw-bytes-runtime).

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
- 2026-12-23 05:46 pm: verified a8c9acb13. Pending: after T0264 final, merge t0264-names-interp into this branch and switch native sql.rs:428 to message_start_in with a test; then batch 212.
- 2026-12-23 06:04 pm: verified 23a8c2924 + 1592c58ac; ready-to-merge (batch 212). PIC N national bind -> T0282; DATABASE_LOG escapes -> T0271.
- 2026-12-23 06:12 pm: merged in batch 212 (main 626fdc19d), pushed.
