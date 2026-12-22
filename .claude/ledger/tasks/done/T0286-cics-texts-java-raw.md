---
id: T0286
title: "Encoding direction: CICS texts put into program items (ASSIGN PROGRAM, description cics.input, commarea) in the source encoding; Java RAW/ROWID strict"
owner: runtime-engineer
priority: high (Japanese)
size: S
estimate_h: 1.5
actual_min: 51
progress: 100
state: merged
worktree: ../koopa-rs-t0286-cics-texts
branch: t0286-cics-texts
depends: [T0262]
claims: [description cics texts into items, interp/native cics put paths, cobaltite-java CobolSql RAW/ROWID]
evidence: [tasks/T0262-description-names-and-raw.md Result (Open)]
started: 2026-12-23 06:48
updated: 2026-12-23 07:42
finished: 2026-12-23 07:16
commits: [548564ba4, 74e6ef2d4]
---

## Brief

From T0262 Open: (1) texts CICS puts into program items (ASSIGN PROGRAM etc.) and texts from the description (cics.input, commarea) are written as UTF-8 bytes whatever the program's encoding: write them in the source encoding, refuse characters it lacks; interp and native equal. (2) Java reads RAW and ROWID lossily (CobolSql.java:6313): make it equal to the Rust side from T0262, then move the new SQL test into the shared sql/cases.rs so Java runs it too. Shift_JIS tests naming pages; docs en/zh/ja.

## Time
- 2026-12-23 06:48 → 07:16 runtime-engineer (28 min)
- 2026-12-23 07:17 → 07:22 reviewer (5 min, review)
- 2026-12-23 07:43 → 07:44 reviewer (re-review)
- 2026-12-23 07:17 → 07:42 runtime-engineer (23 min, varsend fix + review fixes; ~2 min box restart not counted)

## Log

- 2026-12-23 pm: created from T0262 Open.
- 2026-12-23 06:48 runtime-engineer: started; reading T0262 code (cics exec, description, CobolSql).
- 2026-12-23 06:52 runtime-engineer: findings: description cics texts are UTF-8 bytes at parse (characters()), file keys/record lengths checked in those bytes; plan: re-parse `cics` in the program's encoding at prepare_cics (Description keeps its text), give_in(encoding) for item values, exec texts (ASSIGN, RETRIEVE, EIB) encoded strictly, EIB names keep their bytes. General description texts (accept, parm, parameters, calls) stay UTF-8: out of scope, Open. Size: M not S, remaining ~3 h.
- 2026-12-23 07:04 runtime-engineer: code, tests, docs written (description `cics` re-read in the program's encoding via Enc::NotYet/In + Description::with_cics_in at prepare_cics, interp and native; given::give_in; ASSIGN/RETRIEVE/EIB texts; CSPG input and template #set as bytes; Java RAW/ROWID strict; RAW/ROWID test moved to sql/cases.rs; compile case cics-texts-shift-jis-mf). progress 70% (all steps written; EC2 check/tests left).
- 2026-12-23 07:16 runtime-engineer: EC2 green (see Result), committed 548564ba4; progress 100% (all brief steps done and tested). Size was M (28 min actual, the scope was wider than S: description texts are encoded at parse).
- 2026-12-23 07:21 reviewer: review of 548564ba4 (on bf1938246), read-only, no build. Findings, most severe first:
  - BUG high: crates/cobaltite-description/src/cics/exec/bms.rs:723 (receives_map, RECEIVE MAP with mapset macros) still puts `values` of an input as UTF-8 (`Given::Text(t) => t.as_bytes()`); the length check (`data.len() > f.length`, message says "characters") and NAMEL (`data.len()`) count UTF-8 bytes. Scenario: --encoding Shift_JIS, [cics.mapsets.S] field LENGTH=4, input values { NAMEI = '日本' } -> refused "has 6 characters, but the field has 4"; with LENGTH=10 the field gets X'E697A5E69CAC', NAMEL 6 (should be X'93FA967B', 4). Interp and native alike (shared code). Contradicts docs/cics.md "the values of ... `values` of an input go into their items in the same bytes". Only terminal.rs (RECEIVE MAP without mapset) was changed.
  - GAP medium (testing.md: every behaviour/refusal has a test): no test for puts_text_at refusal of a too-long name (was a panic; docs cite it), CSPG strict decode refusal (typed_text), the hex form in typed(), template #set value bytes, eib::first encoding + refusal of `cics.transaction`/`cics.terminal`, START TRANSID/TERMID bytes into EIBTRNID/EIBTRMID, EIBRSRCE/EIBDS/EIBREQID bytes, RETRIEVE RTRANSID/RTERMID/QUEUE in the encoding, map `values` via give_in and NAMEL in bytes, commarea `values`, ts/td/tctua/load/templates in the encoding, duplicate key after re-read, native refusal path (prepare_cics -> not_given). Tests cover only commarea value, input text, retrieve data, a file record/key, ASSIGN PROGRAM/USERID, and no-code refusal of input text/USERID.
  - BUG low: cics.rs name() (`cics.transaction`, `cics.terminal`, rtransid/rtermid/queue, ts/td/file names) counts UTF-8 bytes, not bytes of the source encoding, and is not affected by Enc: Shift_JIS `terminal = '端末'` (4 bytes in Shift_JIS) is refused "has 4 characters at most". eib::first then writes via eib::put_text, which truncates silently (`min(text.len(), field.len())`): with GB18030, a name of 4 UTF-8 bytes whose characters are 4-byte GB18030 (e.g. 'ÄÄ') is cut mid-character into EIBTRNID/EIBTRMID. Needs the same length refusal as puts_text_at.
  - Doubt: terminal.rs given_length `encode_with(..).map_or(t.len(), ..)` falls back to UTF-8 length when encoding fails (national item, EBCDIC path) instead of refusing.
  - Doubt: interp prepare_cics and the commarea fill use programs[0].source_encoding, exec uses the current program's (cics.rs:716); native has one meta.source_encoding. Equal only if all programs share one encoding.
  - Doubt: interp Rc::make_mut(&mut d.description) clones when the Rc is shared (Described::recording?): another holder keeps the NotYet `cics` whose non-ASCII records skipped length/duplicate-key checks.
  - OK: 5C trail bytes: byte comparisons added (trailing ' '/NUL strip in name_with_bytes_in, `#set var=`/` value='`/`'` in documents parse) use bytes outside the Shift_JIS trail range 0x40-0xFC. Java RAW/ROWID equals Rust (message, hex with connect, ROWID ASCII); shared test in sql/cases.rs, old file and references removed. Docs en/zh/ja, CJK spacing, anchors (#values-and-characters, #値と文字, #值与字符), compatibility rows in all three. No Cargo changes. No vendor comparison.

- 2026-12-23 07:20 runtime-engineer: follow-up for batch 214 (oracle varsend: RW X'0102ABFF' refused): RAW with answers now compared as bytes (sql::raw_text: UTF-8 text, else U+100000+B per byte), `with` takes { hex = "..." }, Java mirrored (rawText, withOf, isValue); ROWID stays strict. Test raw_bytes_compared_as_bytes_and_rowid_as_ascii_g_4_6 replaces the refusal test; docs input.md en/zh/ja.
- 2026-12-23 07:27 runtime-engineer: old box ended at its 3 h limit mid-run (varsend sql re-run + oracle-test.sh lost); new box from 07:28 (pm).
- 2026-12-23 07:40 runtime-engineer: review fixes: bms receives_map `values` via text_in_program (bytes, length check and NAMEL in the source encoding); cics.rs name() and new bytes_in() count bytes of the source encoding (transaction/terminal/rtransid/rtermid 4, transactions ids 4, load 8, templates 48; NotYet non-ASCII counted 1 and re-checked); eib::put_text / eib_text return Result and refuse instead of cutting; CSPG chain: transaction length checked in source bytes (chars <= 4 first, then bytes <= 4). Doubts settled: (a) terminal.rs NAMEL: no UTF-8 fallback now: national items count UTF-16 bytes, others the encoded bytes, an encode failure is an error (give_in already refused it); (b) programs[0] vs current: prepare_cics now refuses programs with different source encodings ("not supported: EXEC CICS with programs whose sources are read in different encodings"), so the encoding read and the one exec uses are the same; native has one program meta; (c) Rc::make_mut: prepare_cics runs at the start of run_in, before any statement takes a clone (the clones in described.rs/sql.rs are statement temporaries), and every later use reads d.description, so the re-read copy is the one used; a Described is per run (Taken per run). Tests: 7 new in cics_names_in_source_encoding.rs (map '日本' X'93FA967B' NAMEL 4 + '日本語' too long; names in bytes incl. UTF-8 refusals; START TRANSID/TERMID/REQID + EIBTRNID/EIBTRMID of the started task, RETRIEVE RTRANSID/RTERMID/QUEUE, EIBRSRCE/EIBDS; ts/td/tctua/load/template #set; duplicate key after re-read; CSPG chain '取引' + ENTER refusal / PF3 hex display; mixed encodings refused); compile: cics-texts-shift-jis-mf gains EIBTRNID/EIBTRMID '取引'/'端末', new cics-texts-refused-mf (native refusal path, run = compiled). Docs cics.md en/zh/ja.
- 2026-12-23 07:40 runtime-engineer: EC2 (new box): check --workspace --tests 0 warnings; interp cics 61/61, cics_names_in_source_encoding 15/15, sql 127/127; description 28; native ok; java all ok (sql 129/129); cli compile 12/12 (no Skipped, incl. both cics-texts cases); manual_pages 2/2. oracle-test.sh running.
- 2026-12-23 07:42 runtime-engineer: tools/oracle-test.sh (COBALTITE_ORACLE_KEEP=1, AL32UTF8): description --features oracle 33/33, cli --test oracle 5/5 (varsend with_the_database_and_with_the_answers green). Committed 74e6ef2d4. progress 100%.

- 2026-12-23 07:44 reviewer: re-review of 74e6ef2d4: MERGE. (1) bms.rs receives_map uses text_in_program (bytes, field length, NAMEL in source bytes), tested by cics_texts_typed_into_a_map_*; name()/bytes_in count source bytes (transaction, terminal, rtransid, rtermid, transactions, load, templates, queues, files), tested in Shift_JIS/EUC-JP and refused in UTF-8; eib::put_text refuses instead of cutting; the tasks.rs expect() calls are safe (TRANSID/TERMID Named(4), CSPG and cics.terminal checked). The missing tests from the first review are now there (START/RETRIEVE/EIB, ts/td/tctua/load/templates, duplicate key after re-read, CSPG strict and hex display, native compile case cics-texts-refused-mf). (2) Mixed encodings refused in interp prepare_cics (native already refuses them in emit.rs:553); tested by cics_texts_programs_in_different_encodings_are_refused_dfhp4_link; documented in cics.md en/zh/ja. Note: broader than needed (also with ASCII-only or no description); conservative, acceptable. (3) RAW: raw_text plane-16 bytes, with { hex } accepted in with_of, is_value compares raw_text(b); ROWID still refuses non-ASCII (test kept); Java rawText/shownRaw/CobolDescription mirror Rust; tests/oracle/varsend.* unchanged since 626fdc19d. Doubt: { hex } is accepted for any host variable, not only RAW; a non-RAW value is not matched and is refused for no answer, not silently. (4) NAMEL: national = UTF-16 bytes, others = encoded bytes, consistent with what give_in writes; no UTF-8 fallback is left. Doubt only: no page was checked for whether BMS NAMEL counts bytes or characters for DBCS fields.

## Result

Done (commit 548564ba4, branch t0286-cics-texts):
- Description `cics` texts (commarea, input, retrieve, files/ts/td records, tctua, load, templates) go into program data in the source encoding: `Enc::NotYet` at parse (non-ASCII texts counted, byte-dependent record checks deferred), `Description::with_cics_in(encoding)` re-reads `cics` at `prepare_cics` (interp `Machine::prepare_cics` -> Result, native `Ctx::prepare_cics` -> not_given), keeping transactions added later (CLI with_transactions). Characters without exactly one code (한, ∪ in Shift_JIS) refused naming them. web.body stays UTF-8.
- `given::give_in(.., encoding)` for cics.assign values, map input values (NAMEL counts encoded bytes) and the commarea `values` (fill_parameter got an `encoding` param; general parameters pass None).
- Exec texts: `text_in_program` (ASSIGN PROGRAM/INVOKINGPROG/RETURNPROG/CHANNEL/ABCODE, RETRIEVE RTRANSID/RTERMID/QUEUE, CSPG chain), `name_with_bytes_in` (EIBRSRCE/EIBDS/EIBREQID, START TRANSID/TERMID bytes kept in Started for EIBTRNID/EIBTRMID); eib::first encodes transaction/terminal -> Result. puts_text_at refuses a text longer than the field (was a slice panic). CSPG input decoded strictly; template `#set` values parsed as bytes.
- Java CobolSql RAW/ROWID equal to Rust (strictUtf8 / hex with connect / refusal; ROWID ASCII); test moved to sql/cases.rs as `raw_and_rowid_bytes_which_are_no_text_are_refused_g_4_6` (Shift_JIS + EUC-JP via new `encoded()` helper), sql_raw_and_rowid_bytes.rs deleted.
- Tests (EC2): check --workspace --tests 0 warnings; -p cobaltite-description -p cobaltite-interp 38 binaries all ok (cics_names_in_source_encoding 8/8 incl. 3 new cics_texts_*); -p cobaltite-java all ok (sql 129/129); cli --test compile 12/12 (no Skipped; new case cics-texts-shift-jis-mf); -p cobaltite-native ok; cobaltite-rules manual_pages 2/2.
- Docs en/zh/ja: cics.md (what CICS puts into data, encoding), input.md (test name, Java), compatibility.md names row.
Open: general description texts (accept lines, parm, parameters, calls `sets`/`returns`, environment) still go in as UTF-8 for non-UTF-8 sources (needs give_in/encoding there; interp call_described is shared by CALL and CICS LINK, so LINK `sets` too); WEB EXTRACT header/path texts still UTF-8; Shift_JIS two-code characters in names decoded then re-encoded (ASSIGN PROGRAM, RETRIEVE names) are refused rather than kept (T0273 family).

Follow-up (commit 74e6ef2d4): RAW answers compared as bytes (Rust + Java, `with` takes { hex }; ROWID strict), oracle-test.sh green; review fixes: RECEIVE MAP values/NAMEL in source bytes, description names counted in source bytes (bytes_in), EIB put_text refuses instead of cutting, CSPG chain transaction 4 bytes, mixed source encodings refused with EXEC CICS; 7 new interp tests + compile cases cics-texts-shift-jis-mf (EIB) and cics-texts-refused-mf; doubts settled in Log 07:40.

## Notes for others
- 2026-12-23 06:48 pm: dispatched from t0262-description-names bf1938246.
- 2026-12-23 07:16 runtime-engineer: touched outside the literal claims, no running task claims them: cobaltite-description given.rs (give_in, fill_parameter encoding param), lib.rs (Description keeps source\/folder, with_cics_in), cics\/exec documents.rs, tasks.rs; interp described.rs (fill_parameter param), lib.rs (prepare_cics Result); native described.rs; apps\/cobaltite-cli\/tests\/compile new case. Open items in Result for a follow-up task (general description texts in the source encoding).
- 2026-12-23 07:17 pm: commit verified (trailer, clean tree); rules-reviewer dispatched.
- 2026-12-23 07:17 pm: also fixing the T0262 varsend RAW-answers failure in this branch.
- 2026-12-23 07:22 pm: review back (bms.rs receives_map UTF-8, name() byte count, put_text truncation, missing tests); sent to the author after the varsend fix.
- 2026-12-23 07:43 pm: 74e6ef2d4 verified (trailer, clean); re-review sent.
- 2026-12-23 07:44 pm: re-review passed (74e6ef2d4); ready for batch 215 (merge t0286-cics-texts, which contains T0262).
- 2026-12-23 08:22 pm: merged in batch 215 (main 2871605c0, pushed).
