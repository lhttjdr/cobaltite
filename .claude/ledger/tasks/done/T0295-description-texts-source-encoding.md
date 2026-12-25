---
id: T0295
title: "Rest of the description texts in the source encoding (accept, parm, calls, environment, WEB EXTRACT)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 43
progress: 100
state: merged
worktree: ../koopa-rs-t0295-description-texts
branch: t0295-description-texts
depends: T0286
claims: crates/cobaltite-description (given.rs, lib.rs, cics/exec/web.rs), crates/cobaltite-interp (described.rs, outside.rs, files.rs, functions.rs), crates/cobaltite-native (described.rs, cics.rs, lib.rs, outside.rs), crates/cobaltite-runtime (outside.rs), apps/cobaltite-cli (run.rs, sql.rs described_system), crates/cobaltite-interp tests/communication.rs
evidence: see T0286 Result; docs/evidence.md#bms-namel-dbcs
commits: 5f868dc96 eee487488 1acc19e29
updated: 2026-12-23
---

## Brief

Follow-up from T0286 Open (tasks/T0286-cics-texts-java-raw.md, Result). For a source that is not UTF-8, these description texts still go into items as UTF-8: accept lines, parm, parameters, calls sets/returns, environment, the interpreter's CICS LINK `sets` (same path as CALL), and WEB EXTRACT texts. Write them in the source encoding, the way T0286 did for the `cics` texts (`Description::with_cics_in`). Refuse characters that have no code or two codes, and name them. Native and Java must stay equal to the interpreter. Add Shift_JIS and EUC-JP tests naming the pages. Docs in en/zh/ja, plus the compatibility row.

## Time

- 2026-12-23 08:22 → 08:49 runtime-engineer (27 min)
- 2026-12-23 08:49 → 08:56 runtime-engineer (7 min, PM follow-up)
- 2026-12-23 09:03 → 09:12 runtime-engineer (9 min, review fixes)

- 2026-12-23 08:57 → 09:04 reviewer (7 min, review)

- 2026-12-23 09:13 → 09:20 reviewer (7 min, re-review)

## Log

- 2026-12-23 pm: created from T0286 Open.
- 2026-12-23 08:22 runtime-engineer: started in worktree; reading given.rs / calls / environment / WEB EXTRACT paths.
- 2026-12-23 08:33 code done (uncommitted): given::text_bytes (strict encode, names char), given() takes encoding (parm length in encoded bytes), Description::accepted_line_in / variable_in, interp give_in_source for calls sets/returns (CALL + CICS LINK), parameters pass source encoding (interp + native), native described_call/described_link give_in, web.rs: EXTRACT parts, headers, query in text_in_program. Claims widened to description lib.rs + cics/exec/web.rs, interp outside.rs, native cics.rs (described_link) — no running task claims them. Tests: new interp tests/description_texts_in_source_encoding.rs (8 tests), compile cases description-texts-shift-jis-mf, description-parameters-euc-jp-mf, description-texts-refused-mf, cics-web-texts-shift-jis-mf. Java: parm/parameters live in CobolSql.java (T0289/T0290) -> not touched, see Notes. progress 50% (code+tests written, not yet run; docs + NAMEL research left).
- 2026-12-23 08:36 EC2: check --workspace --tests 0 warnings; interp 8 binaries: 1 failure (calls test used RETURNING into PIC X, which MF refuses at lowering: "R after GIVING, which is not a number") -> test and compile case changed to two BY REFERENCE items set by `sets`.
- 2026-12-23 08:40 EC2: interp description_texts 8/8, cics 61/61, cics_names_in_source_encoding 15/15, described 10/10, outside 4/4, ebcdic 18/18, names_in_source_encoding 11/11, run_time_names 11/11; -p cobaltite-description -p cobaltite-native all ok; cli --test compile 12/12, no Skipped (4 new cases run in both run and compiled).
- 2026-12-23 08:42 NAMEL research: CICS TS 5.3 SC34-7402-00 DFHMDF LENGTH "1-256 bytes" (p. 940), GINIT "number of bytes ... not the number of DBCS characters" (p. 939); SC34-7401-00 p. 817 "how many characters were sent" (no DBCS case); ED 11.0 ja CASXB0012E "When PS=8, LENGTH= must be even". MF ref silent otherwise. Conclusion: bytes stay. Recorded docs/evidence.md#bms-namel-dbcs (en/zh/ja), cics.md.
- 2026-12-23 08:46 docs en/zh/ja: input.md (new paragraph, anchor texts-of-the-description), cics.md (web request, LINK sets, NAMEL), compatibility.md names row, evidence.md. EC2: check 0 warnings, cobaltite-rules manual_pages 2/2, description_texts 8/8. Commit 5f868dc96. progress 90% (Java part open, blocked by claims).
- 2026-12-23 08:56 PM follow-up: `arguments` in the source encoding (Description::arguments_in; interp all_arguments -> bytes, checked in main_parameters; native ctx.arguments Vec<Vec<u8>>, checked in make_parameters; runtime Changed::next_argument/line generic over bytes); parse check of parm counts chars, run-time check counts encoded bytes. EC2: check 0 warnings; interp description_texts 10/10, outside 4/4, described 10/10, cics_names 15/15, ebcdic 18/18, micro_focus 164/164 (4 ignored); runtime+description+native ok; cli compile 12/12 (new cases description-arguments-refused-mf, description-parm-long-shift-jis-mf), cli input 47/47; manual_pages 2/2. Docs en/zh/ja input.md + compatibility row. Commit eee487488.

- 2026-12-23 09:03 reviewer: review of 5f868dc96 eee487488 (read-only, no build). No blocker. Interp = native on every changed path (shared given::text_bytes / give_in / arguments_in / variable_in; refusals before start in main_parameters and make_parameters). `cobaltite run` command-line arguments unchanged (interp self.arguments and native env::args still UTF-8 bytes; cbl_start Some(Ok(None))/Some(Err) -> empty is equivalent: described::read refuses CLI args with a description; check_arguments / make_parameters refuse). NAMEL quotes verified in the PDFs (LENGTH p.940, GINIT p.939, SOSI p.944, Guide p.817; CASXB0012E file present).
- 2026-12-23 09:03 reviewer M1 (confirmed, widened by this change): cics/exec/web.rs:281/305/330 match names with `eq_ignore_ascii_case` on bytes; headers and query string are now Shift_JIS bytes (web.rs:186,210,224), so a trail byte 0x41-0x5A/0x61-0x7A folds: query = 'ア=1' (X'8341') and WEB READ QUERYPARM('ヂ') (X'8361') finds ア instead of NOTFND; same for STARTBROWSE and HTTPHEADER. Fold only single-byte characters and add a Shift_JIS test with such a pair. EUC-JP safe (bytes >= 0xA1).
- 2026-12-23 09:03 reviewer M2 (confirmed): Rust/Java parse of `parm` now differ for UTF-8 sources: description lib.rs:824 counts chars, CobolDescription.java:917 counts UTF-8 bytes. 20000 kanji, UTF-8 source: Rust parses and refuses at start ('parm is too long: it has 60000 bytes in UTF-8 ...'), Java refuses at parse ('parm is too long' with span); before both refused at parse. Change Java with it or name it in T0299; input.md does not mention the Java parse difference.
- 2026-12-23 09:03 reviewer M3 (confirmed, docs overclaim): compatibility.md names row (en/zh/ja) 'So are the other texts of the description' and input.md#texts-of-the-description 'The texts of a description go into the data ... in the encoding of its source' read as all texts, but still UTF-8: communication `messages` text/segments (description lib.rs:973-977), DL/I segment texts (dli.rs:388), screen typed `keys` for ACCEPT (screens.rs:217-224). Narrow the wording to the listed texts; list the rest as open.
- 2026-12-23 09:03 reviewer L1 (test gap): parse-time parm check changed to characters (lib.rs:824) without its own test (32768 characters refused at parse; UTF-8 source refused at start).
- 2026-12-23 09:03 reviewer L2 (test gap): no 5C trail-byte text (ソ X'835C', 表 X'955C') in description_texts_* or the compile cases; paths are byte-transparent (join on b' ', split on '&'/'=' all < 0x40), no failure found, nothing pins it.
- 2026-12-23 09:03 reviewer doubts: (a) interp checks arguments with programs[0].source_encoding (described.rs:275) but all_arguments uses the current program's (outside.rs:93); native uses the one meta encoding: differ only if programs of a run have different encodings. (b) evidence.md#bms-namel-dbcs: bytes is an inference (no page states the L-subfield unit for PS=8), and 'no page counts characters there' sits next to Guide p.817 'how many characters were sent'; say 'inferred from LENGTH/GINIT'. (c) WEB query: raw non-ASCII now Shift_JIS but %XX escapes give the client's bytes: mixed encodings in one value; pre-existing.

- 2026-12-23 09:12 review fixes (commit 1acc19e29): M1 web.rs same_name() folds case only in single-byte characters (core characters_with), used by READ QUERYPARM/FORMFIELD, HTTPHEADER, STARTBROWSE; M3 communication messages in source encoding (Description::communication(now, encoding); CLI run.rs makes them after lowering with programs[0] encoding, sql.rs likewise; native read() gets meta encoding); DL/I `ims` texts and screen `keys` NOT done (DL/I needs a re-read like with_cics_in; keys need a screens-trait encoding and the screen-section field path) -> docs narrowed (input.md, compat row en/zh/ja) and listed open; L1 tests parse 32768 chars refused / 32767 ok, UTF-8 11000 kanji refused at start (33000 bytes), fits in Shift_JIS; L2 ソ/表 via ACCEPT, parm, arguments, query string + communication compile case; doubt (b) NAMEL wording "inferred from LENGTH and GINIT" (cics.md, evidence.md en/zh/ja). EC2: check 0 warnings; interp description_texts 13/13, cics 61/61, cics_names 15/15, communication 10/10; description+native+runtime ok; cli compile 12/12 (new case description-messages-shift-jis), input 47/47, mcs 3/3, mq_queue_manager 7/7; NIST CM* 4 dialect tests ok, by_the_rules_of_ibm panics "there are no such programs" (no CM programs in the IBM table: selection artefact, not a failure); manual_pages 2/2. progress 95%.

- 2026-12-23 09:19 reviewer re-review 1acc19e29: MERGE. M1 ok: same_name (web.rs) folds only 1-byte characters via characters_with, used at READ QUERYPARM/FORMFIELD (reads_pair), HTTPHEADER, STARTBROWSE; test web_names_fold_only_single_bytes covers ア/ヂ for all three plus 'x-name'. M3 ok: Description::communication(now, encoding) encodes segments with text_bytes; native read() gets meta encoding; all callers updated. run.rs order change acceptable: communication errors still come before anything runs, only after lowering/source errors (and --mcs conflict is still checked first via has_described_one); no test pins the order, none needed. DL/I `ims` and typed `keys` listed as not yet in input.md and the compat row (en/zh/ja). L1/L2 tests present. NAMEL wording now "inferred from LENGTH and GINIT" (cics.md, evidence.md en/zh/ja). run.rs/sql.rs: no running or review task claims them.
- 2026-12-23 09:19 reviewer nits (not blocking): (1) web.rs:1000 same_name was inserted between host_type's doc comment ("HOSTNAME: ...") and fn host_type, so that doc now attaches to same_name and host_type has none; move it. (2) No refusal test for a message of `communication` with a character without one code (new refusal site, same text_bytes). (3) description-messages-shift-jis.cbl names no page. (4) the last assert_eq! in web_names_fold_only_single_bytes is indented 8 spaces.

## Result

Done (commit 5f868dc96, branch t0295-description-texts):
- For a non-UTF-8 source the description texts go into data in the source encoding: ACCEPT lines (`Description::accepted_line_in`), `parm` (`given::given(.., encoding)`, length counts encoded bytes, > 32767 refused), `parameters` (interp + native pass the source encoding to `fill_parameter`), `calls` sets/returns (interp `give_in_source`, shared by CALL and CICS LINK; native `cbl_described_call` and `described_link` use `give_in`), `environment` (`Description::variable_in`, interp outside.rs + native described.rs), and the `cics.web` request (WEB EXTRACT HOST/METHOD/VERSION/PATH/QUERYSTRING, headers, query string for READ/READNEXT, via `text_in_program`). `web.body` stays UTF-8.
- Characters with no code or two codes refused naming them (`given::text_bytes`, message `not supported: "∪" for the value 1 for ACCEPT has '∪', for which Shift_JIS, ...`).
- NAMEL stays bytes for DBCS fields (evidence in docs/evidence.md#bms-namel-dbcs).
- Tests: interp `description_texts_*` 8 (Shift_JIS + EUC-JP; pages HRLHLHPDF801, GUID-12D27CD2, HRLHLHPDF902, HRLHLHPDF80D, dfhp4_link, dfhp4_webextract/HRRHCAPISE0I); compile cases description-texts-shift-jis-mf, description-parameters-euc-jp-mf (EUC-JP), description-texts-refused-mf, cics-web-texts-shift-jis-mf (native equals run).
- Docs en/zh/ja: input.md, cics.md, compatibility.md names row, evidence.md.

Open:
- (review M3) Not yet in the source encoding: DL/I segment texts of `ims` (dli.rs characters(), parsed before the encoding is known; needs a re-read like with_cics_in) and the keys typed for ACCEPT on the screen (`keys`, screens.rs line_on_screen and the screen-section fields of cobaltite-runtime). Docs say so.
- (review M2) Java parse of parm counts UTF-8 bytes, Rust characters: moved to T0299.
- Java: `parm` and `parameters` still UTF-8 (CobolSql.parameters / fillParameter in CobolSql.java, claimed by T0289/T0290). Needs: procedures.rs to pass the source encoding to `CobolSql.parameters`, and parm/give to encode strictly as `given::text_bytes`/`give_in`. Java refuses `accept` and `calls` already; its `environment` is only read for SQL (NLS_LANG), not into items.
- (closed in eee487488) `arguments` now in the source encoding, refused before start.
- (closed in eee487488) parse check of parm counts characters; length counted in source-encoding bytes at start (11000 kanji fit in Shift_JIS). Java parse still counts UTF-8 bytes (Java follow-up).

## Notes for others
- 2026-12-23 07:44 pm: from the T0286 re-review: also check the manual on whether BMS NAMEL counts bytes or characters for DBCS fields (now bytes).
- 2026-12-23 08:22 pm: dispatched from main 2871605c0 (T0286 merged).
- 2026-12-23 08:49 T0295 → whoever takes CobolSql.java after T0289/T0290: Java `CobolSql.parameters` puts `parm` and `parameters` texts in UTF-8; the interpreter and compiled programs now use the source encoding (given::text_bytes / give_in). Follow-up task needed (procedures.rs + CobolSql.java + a cross-check test like description_texts_parm/parameters).
- 2026-12-23 08:49 pm: 5f868dc96 verified; asked to finish arguments and the parm length check before review. Java parm/parameters → T0299.
- 2026-12-23 08:57 pm: commits verified; rules-reviewer dispatched.
- 2026-12-23 09:03 pm: review back; M1 (web.rs case folding of SJIS trail bytes) and M3 (messages, DL/I, screen keys) to fix before merge, L1 L2 tests, NAMEL wording; M2 → T0299.
- 2026-12-23 09:13 pm: 1acc19e29 verified; re-review sent; DL/I texts and screen keys → T0302 (branched from this).
- 2026-12-23 09:15 pm: re-review passed; ready-to-merge, batch 217 (SQL chain).
- 2026-12-23 09:31 pm: merged in batch 217 (main 8b5dbcda5, 2902/0, NIST unchanged).
