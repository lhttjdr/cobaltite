---
id: T0249
title: "Pro*COBOL: NLS session from the description, SQLERRMC in bytes, no silent change of JA16SJIS values"
owner: procobol-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 51
progress: 100
state: merged
worktree: ../koopa-rs-t0249-procobol-nls-session
branch: t0249-procobol-nls-session
depends: []
claims: [EXEC SQL runtime: ODPI-C connection and SQLCA filling (Rust), JDBC connection and SQLCA (Java), docs/input.md, docs/compatibility.md]
evidence: [Globalization Support Guide 19 GUID-372A5104 (no conversion when client and database character sets are equal); Pro*COBOL 19c SQLCA SQLERRMC/SQLERRML]
commits: [e5736f17d]
updated: 2026-12-23 03:58
started: 2026-12-23 03:08
---

## Brief

Three runtime defects in EXEC SQL against Oracle, Rust and Java alike (cross-check equal):
1. The session's NLS language/territory come from the process environment (ODPI-C) or the JVM locale (JDBC), not from the description's NLS_LANG. Set them from the description after CONNECT (ALTER SESSION or the driver's equivalent), so date text and message language match the description and Rust equals Java.
2. SQLERRMC is cut at 70 bytes of UTF-8 and SQLERRML is the UTF-8 length. Both must be in the client character set (e.g. JA16SJIS bytes): cut at 70 bytes there, length in those bytes, never splitting a character.
3. With client and database character sets equal (e.g. both JA16SJIS), Oracle converts nothing (GUID-372A5104). Cobaltite converts through UTF-8, so vendor-duplicate codes come back changed and invalid bytes are refused. Refuse a value that would not round-trip unchanged, with a message; do not change it silently. (Raw-byte binding through ODPI-C is a later L task, not this one.)
Tests name the pages; Oracle tests use COBALTITE_ORACLE and skip without it. Docs input.md en/zh/ja, compatibility rows. Write with the box down; pre-review; test in the next box round.

## Time

- 2026-12-23 03:05 → 03:24 procobol-engineer (19 min)
- 2026-12-23 03:25 → 03:28 research-agent (3 min)
- 2026-12-23 03:25 → 03:32 reviewer (7 min, pre-review)
- 2026-12-23 03:33 → 03:40 procobol-engineer (7 min, review and research fixes)
- 2026-12-23 03:43 → 03:58 procobol-engineer (15 min, box round: tests, fixes, commit)

## Log

- 2026-12-23 pm: created from T0245 Result (P2-P4); dispatched.
- 2026-12-23 03:21 procobol-engineer: evidence: Globalization Support Guide 19 (reference/oracle/dl-nls/setting-up-19.html) GUID-86A29834 (NLS_LANG components; language default AMERICAN; territory "derived from the language" = not stated which, refused), GUID-7ADAF88C (ALTER SESSION overrides), GUID-372A5104 (equal sets: no conversion); Pro*COBOL 19 8.3.4.4 p 8-11 (SQLERRMC up to 70, SQLERRML length). Conflict noted: "Overriding Language and Territory Specifications" says unset NLS_LANG keeps instance values, "Choosing a Locale" says default AMERICAN_AMERICA.US7ASCII; took the latter (existing docs already do).
- 2026-12-23 03:21 procobol-engineer: code written (uncommitted): Rust database.rs SessionNls/session_nls/open(description)/Database::charset; oracle.rs ALTER SESSION + NLS_CHARACTERSET per connection; sql.rs message_start (SQLERRMC/SQLGLM bytes), chars() records non-round-trip bytes, as_they_are() at db.at() and on_database, host_bytes refuses U+FFFD and multi-code chars when sets equal; nls.rs first_changed/several_codes; interp + native SQLGLM via message_start; Java CobolDatabase/CobolSql mirror. Progress 55% = code of 3 items done, docs + tests on box open.
- 2026-12-23 03:24 procobol-engineer: tests written (not run, box down): description lib `session_language_and_territory_from_nls_lang_guid_86a29834`, nls.rs `codes_which_do_not_come_back_as_they_are_guid_372a5104`, interp sql cases `sqlerrmc_and_sqlglm_in_bytes_of_nls_lang` (Java picks it up via crates/cobaltite-java/tests/sql.rs), Oracle program apps/cobaltite-cli/tests/oracle/nlssession.{cbl,args,database,out} (.out is a best guess for the error-message lines; confirm on the box). Docs: input.md "Character sets" bullet + 2 new subsections, compatibility.md ¹⁷ bullet, en/zh/ja. Searched for the default territory of a language (setting-up-19/23.html, loc-appendix-A-locale-data.html): not stated, so NLS_LANG without territory is refused (evidence.md not in claims; record to add there if the PM wants). Progress 70% = code+docs+tests written; compile, test runs, commit remain.
- 2026-12-23 03:24 procobol-engineer: stopped as briefed (box down): state blocked until pre-review and the next box round (compile, tests, commit).

- 2026-12-23 03:28 research-agent: NLS_LANG-unset research done (no code); findings and search record under Notes for others / Research: NLS_LANG unset. The "unset = AMERICAN_AMERICA" rule in the uncommitted code contradicts the 19c Reference; see there.

- 2026-12-23 03:32 reviewer: pre-review of the uncommitted diff: approve with changes; 1 bug (host_bytes refuses program texts such as ORASTXTC), 3 should-fix (2 extra round trips, unmarked .out guesses, evidence.md record), 4 doubts; see Result > Review.

- 2026-12-23 03:38 procobol-engineer: applied research + pre-review: NLS_LANG absent = instance values (no ALTER; NLS_INSTANCE_PARAMETERS), Java from description or instance values; one anonymous block per CONNECT (ALTER via EXECUTE IMMEDIATE + SELECT NLS_CHARACTERSET INTO :CS), Rust and Java; fetch refusal moved from host_bytes/hostBytes to fetched_text/fetchedText (setHost text + SQLDA method 4 only); SQLGLM order PIC X first in interp, native, Java; `.JA16SJIS` accepted (AMERICAN_AMERICA), apostrophe/period names refused and tested; input.md NLS_TERRITORY formats line; evidence.md section en/zh/ja. New Oracle cases: tests/oracle/samecharset (ORACA=YES, U+FFFD literal, AL32UTF8 both sides: not refused) and tests/oracle-refused/samecharset-fffd (fetched U+FFFD refused); oracle.rs with_database also reads `.database` in oracle-refused. Progress 80% = all fixes written; compile, tests, nlssession.out check, commit remain.
- 2026-12-23 03:38 procobol-engineer: box.sh status = terminated (T0242/T0248 registered at 03:30, box gone); not started (no approval): state blocked until the next box round.

- 2026-12-23 03:58 procobol-engineer: box round (i-09240bbef0001a41b): check workspace --tests 0 warnings; description lib sql:: 17/17 (new 2/2); interp --test sql 126/126; java --test sql 128/128 (javac -Werror); native `sql` filter 0 tests; oracle-test.sh (port 1549): description 25/25, cli oracle 5/5; manual_pages 2/2. Fixes in the round: samecharset source must be ASCII (GUID-E8EED541), so U+FFFD reaches the ORACA by EXECUTE IMMEDIATE of X"EFBFBD"; nlssession/samecharset got answer files (.toml), as programs without one must be refused without a database. nlssession.out checked against Oracle Free 23 (Rust run, compiled, Java): all lines as written, Japanese message files present (NOT ASCII AFTER THE CODE holds). Commit e5736f17d. target/tmp removed.

## Result

Commit e5736f17d in t0249-procobol-nls-session; tests green (see log 03:58).

- Item 1: session NLS from the description. `database::session_nls` / `SessionNls` (Rust) and `CobolDatabase.sessionNls` (Java); `ALTER SESSION SET NLS_LANGUAGE/NLS_TERRITORY` right after CONNECT in oracle.rs and Jdbc.connect. `database::open` now takes the whole Description (call sites sql.rs, to_database.rs, cli schema.rs). Absent NLS_LANG = instance values (NLS_INSTANCE_PARAMETERS, GUID-0DD64F19/GUID-161ABCAF/GUID-1344B558), Java the same (JDBC thin ignores NLS_LANG, GUID-78A71337); `.CHARSET` only = AMERICAN_AMERICA; no language = AMERICAN; language without territory = refused; one anonymous block per CONNECT does ALTER + charset query.
- Item 2: `sql::message_start` (Rust) / `Executing.messageStart` (Java): SQLERRMC/SQLERRML and SQLGLM MSG-TEXT/MSG-LENGTH in NLS_LANG bytes, cut before a character; interp, native and Java SQLGLM use it. Non-Pro*COBOL SQLCA keeps the old path.
- Item 3: `Database::charset()` (NLS_CHARACTERSET per connection, asked at CONNECT). When it equals the NLS_LANG charset: binds whose bytes do not round-trip (`nls::Charset::first_changed`) are refused at the statement (`as_they_are`, after `db.at`, and in `on_database`); fetched chars with several codes (`several_codes`) or U+FFFD are refused in `fetched_text` (fetched cells only; ORACA program text is not checked, tests/oracle/samecharset). Java mirrors all of it.
- Open: item 3 with a JA16SJIS database is untestable here (Oracle Free is AL32UTF8 only); tested with AL32UTF8 on both sides (samecharset, samecharset-fffd); nlssession.toml message text is hand-written (the database run checks the real one); ORACA ORASTXTC/SQLGLS statement text still cut in UTF-8 bytes (source text, not in the brief).
- EC2 commands (worktree name t0249-procobol-nls-session): see the final report.

### Review (pre-review, 2026-12-23 03:31, reviewer; read only, not built)

Verdict: approve with changes. Design sound, Rust and Java mirror each other; fix 1 before commit, 2-4 in the box round.

Confirmed:
1. False refusal of texts that do not come from the database. The fetch check is in `host_bytes` (crates/cobaltite-description/src/sql.rs:1348), which `give` (sql.rs:3605) uses for every non-ASCII text put into a host place. ORACA ORASTXTC and ORASFNMC (sql.rs:1945-1947, `set_place`) are program text: with ORACA=YES, NLS_LANG JA16SJIS and a JA16SJIS database, a statement with a literal such as U+2252 or U+2160 (codes in JIS and NEC/IBM rows), or a source path with one, is refused as "what the database has for ORASTXTC". Apply the check only to fetched cells (flag or separate path); Java `hostBytes` the same; add a case.
2. Round trips: CONNECT makes two extra (ALTER SESSION, then SELECT NLS_CHARACTERSET): oracle.rs:390/392, CobolDatabase.java:925-929. One anonymous block (EXECUTE IMMEDIATE of the ALTER, SELECT ... INTO :c) does both; or ask the charset only when NLS_LANG names a set where first_changed/several_codes can hit.
3. nlssession.out guesses are not marked in the file (only in Result): LANGUAGE/TERRITORY, `DATE 26-12-23` (JAPAN default format RR-MM-DD), and the three -942 lines depend on Oracle Free 26ai shipping Japanese message files; without them the text stays ASCII and "NOT ASCII AFTER THE CODE" fails. Check every line on the box; if Japanese messages are missing, change the test, not the expectation.
4. docs/evidence.md lacks the record of the search for the default territory (setting-up-19/23.html, loc-appendix-A) that the refusal rests on (.claude/rules/evidence.md step 4). Not in claims: PM to add it to claims or do it at merge. Also note the research-agent finding above on "unset = AMERICAN_AMERICA" vs the 19c Reference; that decision is still open.

Doubts:
5. SQLGLM order differs: Rust interp (interp/src/sql.rs:267) and native build the bytes first and check PIC X after; Java (CobolSql.java:1621-1623) checks PIC X first. Different error only when both fail. Rust interp keeps a UTF-8 prefix without a description; Java has no such branch.
6. `session_nls` refuses NLS_LANG `.JA16SJIS` (charset only, a common form) as "without a territory"; follows from the guide's wording, but may hit real descriptions.
7. The name whitelist (letters, digits, blank, hyphen) rules out injection and keeps "SIMPLIFIED CHINESE" (quoted values are valid in ALTER SESSION). A Table A-3 territory with an apostrophe or period, if any, would be refused: check the table once.
8. ALTER SESSION NLS_TERRITORY also resets NLS_DATE_FORMAT, NLS_NUMERIC_CHARACTERS, NLS_CURRENCY. Number binds go as NUMBER (Rust OracleType::Number, Java setBigDecimal), so they are safe; implicit char/number conversions in SQL text and the PL/SQL interpreter's own session values (plsql = "interpreter" with connect) now follow the description's territory. Intended, worth one line in input.md.

Checked and fine: every `database::open` caller updated (sql.rs:1505, to_database.rs:226, cli schema.rs:53; none in LSP/GUI/native; tests use Oracle::new); the new interp case reaches Java through include! (cobaltite-java/tests/sql.rs:226), not in NOT_YET; no stolen #[test]; ALTER SESSION per connection incl. AT names (in `connect`, keyed by `current`); `charset()` forwarded by Logged, Interpreted and Java Logged; `changed` is set while values are read, before `as_they_are` after `db.at` and in `on_database`; message_start never splits a character; the 69/81/9/70 arithmetic of the case is right; docs en/zh/ja agree, CJK spacing fine; tests cite page IDs; no vendor-compiler comparison; no Cargo changes.

## Notes for others
- 2026-12-23 03:26 pm: user decision: equal charsets → refuse values that would not round-trip, incl. fetched characters with two codes; raw-byte passthrough follows as T0251.

### Research: NLS_LANG unset (research-agent, 2026-12-23)

Conclusion: the two 19c sections do not conflict. Unset NLS_LANG gives the client character set US7ASCII, but the session language and territory stay the instance's (init parameters), not AMERICAN_AMERICA; JDBC (thin) always overrides them from the JVM default locale with a Unicode client set. Language without territory: territory is "derived from the language" (9.2 to 23ai), with no public table of which; the only example is ITALIAN_ → ITALY.

Rule Cobaltite can implement:
- OCI/Pro*COBOL, NLS_LANG absent: client charset US7ASCII; do NOT ALTER SESSION; session language/territory = instance values (`NLS_INSTANCE_PARAMETERS`). JDBC must then ALTER SESSION to those instance values (read after CONNECT) to equal OCI. Mock (no database): the instance default is "Operating system-dependent" (Reference), so the description must name it or the run refuses.
- NLS_LANG `JAPANESE` / `JAPANESE_`: territory comes from Oracle's locale data, not stated per language. Refusal stays right for the mock. With a real database, one exact option: give the description's NLS_LANG to the Oracle client (environment before OCI init), read back `NLS_SESSION_PARAMETERS`, and have JDBC ALTER SESSION to the values read.
- `.CHARSET` only: AMERICAN_AMERICA (FAQ item 5); `_TERRITORY` only: language AMERICAN (FAQ item 3, guide "defaults to AMERICAN").

Evidence:
- Database Reference 19c, NLS_LANGUAGE (GUID-0DD64F19-BEF2-4B4B-A232-3BA3F8494949) and NLS_TERRITORY (GUID-161ABCAF-6095-4991-929A-B991A3642782), same text in 23 and 26: "This initial value is overridden by a client-side value if the client uses the Oracle JDBC driver or if the client is OCI-based and the NLS_LANG client setting (environment variable) is defined." NLS_LANGUAGE default "Operating system-dependent, derived from the NLS_LANG environment variable"; NLS_TERRITORY default "Operating system-dependent".
- Globalization Support Guide 19 and 23 (reference/oracle/dl-nls/setting-up-19.html, -23.html), GUID-1344B558-5EDD-4071-B447-B3D06CB8A16B "Overriding Language and Territory Specifications": "If the NLS_LANG parameter is not set, then the server session environment remains initialized with values of NLS_LANGUAGE, NLS_TERRITORY, and other NLS instance parameters from the initialization parameter file." Same in 9.2 (a96529 ch3) and 10.2 (b14225 ch3globenv).
- Same guides, GUID-86A29834-AE29-4BA5-8A78-E19C168B690A: "if the Oracle Universal Installer does not populate NLS_LANG, then its value by default is AMERICAN_AMERICA.US7ASCII"; "The language argument specifies default values for the territory and character set arguments. If the language is not specified, then the value defaults to AMERICAN."; "If the territory is not specified, then the value is derived from the language value."; "Otherwise, the value is parsed as a language name" (so `JAPANESE` without `_` is a language). Table 3-2 (GUID-6475CA50-…) NLS_LANG default "AMERICAN_AMERICA.US7ASCII".
- Oracle NLS_LANG FAQ (https://www.oracle.com/database/technologies/faq-nls-lang.html, public): item 7 "If the NLS_LANG is not set at all, then it defaults to <Language>_<Territory>.US7ASCII and the values for the <Language>_<Territory> part used are the ones found in NLS_INSTANCE_PARAMETERS." Item 4: NLS_LANG=ITALIAN_.WE8MSWIN1252 gives NLS_TERRITORY ITALY. Item 5: `.WE8MSWIN1252` gives AMERICAN_AMERICA. Myth list: "If you don't set the NLS_LANG on the client it uses the NLS_LANG of the server. This is also NOT true!" (about the charset).
- Database Installation Guide 19c (axdbi), "Setting Language and Locale Preferences for Client Connections" GUID-78A71337-2199-4FED-B0F1-D313F769B22C: "Oracle JDBC maps the default locale of the Java VM in which the application runs to the Oracle Database language and territory settings. Oracle JDBC then configures the connected database session using these settings. Because Java works internally in Unicode, the client character set is always set to Unicode." Windows: "Oracle Universal Installer sets a default value for the NLS_LANG setting in Registry"; "Environment variable values take precedence over Registry values."
- JDBC Developer's Guide 19 globalization-support.html: "the NLS_LANG variable is no longer part of the JDBC globalization mechanism ... setting it has no effect."
- SQL*Plus User's Guide 19 11.2 (GUID-EABC3386-F563-4AAD-94FC-36C468E73DEA): "If territory is not set, the default value is derived from the language value, and so is set to AMERICA." (example with the default language AMERICAN; not a per-language table).
- Oracle8i NLS Guide 8.1.5 (a67789 ch2, 1999): "If territory is not specified, the value defaults to America." Superseded from 9.2 by "derived from the language value"; later manuals win.

Searched without an answer (for docs/evidence.md, date 2026-12-23):
- Which territory each language derives: setting-up-19/23.html, loc-appendix-A-locale-data.html (language/territory lists only), Globalization 19 customizing-locale-data.html (Locale Builder: associated territories "most appropriate or the most commonly used items are displayed first", no default named), Oracle8i appa.htm, NLS_LANG FAQ (only ITALIAN → ITALY).
- Pro*COBOL 19 guide (ja, datatypes-and-host-variables.html): NLS_LANG/NLS_NCHAR roles, nothing on unset.
- Administrator's Reference for Linux and UNIX 19 (unxar administering-oracle-database.html): NLS_LANG row, no default.
- 404: 19/jjdbc/JDBC-and-globalization-support.html, 19/nlspg/programming-in-multilingual-environment.html, 19/lnoci/oci-globalization-support.html, 19/nlspg/database-globalization-support-guide.pdf, 19/ladbi/setting-language-preferences-for-client-connections.html.
- Not checked: the Java-locale → Oracle language/territory mapping table (GDK LocaleMapper, nlspg GDK chapter) for JDBC.
- 2026-12-23 03:57 pm: verified e5736f17d (trailer, clean tree, no ledger files); ready-to-merge.
- 2026-12-23 04:07 pm: merged in batch 209 (main c10451df3, 2711 passed, golden full, NIST same, oracle 30/30).
