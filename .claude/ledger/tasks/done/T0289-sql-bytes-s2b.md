---
id: T0289
title: "T0271 S2b: receive side in bytes, escapes removed, docs"
owner: procobol-engineer
priority: high (Japanese)
size: M
estimate_h: 1.5
actual_min: 71
progress: 100
state: merged
worktree: ../koopa-rs-t0289-sql-bytes-s2b
branch: t0289-sql-bytes-s2b
depends: [T0288]
claims: [see T0271 Result step S2b]
evidence: [tasks/T0271-sql-byte-values.md Result (design, step table)]
updated: 2026-12-23 09:12
commits: [8099a1f24, 6c1344c58, 6988295d8]
---

## Brief

Step S2b of T0271; scope, claims and tests are in tasks/T0271-sql-byte-values.md, Result, step S2b. Every commit stays green. Scratch files in your own scratchpad subfolder.

## Time

- 2026-12-23 07:50 → 08:40 procobol-engineer (50 min)
- 2026-12-23 08:40 → 08:46 rules-reviewer (6 min)
- 2026-12-23 09:03 → 09:04 rules-reviewer (1 min)
- 2026-12-23 08:48 → 09:02 procobol-engineer (14 min)
- 2026-12-23 09:04 → 09:11 procobol-engineer (7 min)

## Log

- 2026-12-23 pm: created from the T0271 design.
- 2026-12-23 07:51 procobol-engineer: started; read T0271 S2b scope, T0287/T0288 Results.
- 2026-12-23 08:15 procobol-engineer: code done (nls escapes deleted, Value::Chars cells/puts, messages as bytes, describe names as bytes, PM items 1-3); cargo check workspace --tests 0 warnings. Progress 60% (code + check; tests, oracle, docs left).
- 2026-12-23 08:32 procobol-engineer: description lib 36/36 (after fixing 4 expectations: SJIS encode puts X'8148' for a missing char, no refusal), interp --test sql 130/130. Oracle run 1: 5 runs of 2 programs failed + host_length + PL/SQL cases (73): Inner (UTF-8) and Interpreted pass-through fetch did not handle Value::Chars, CURRENT OF ROWIDTOCHAR cell, cli schema.rs cells; fixed. New programs lobvarchar, nchar-plane16-picx/picn passed. Docs input.md en/zh/ja done. Progress 80%.
- 2026-12-23 08:40 procobol-engineer: oracle-test.sh (AL32UTF8, KEEP) description 36/36, cli oracle 5/5 (51 programs); interp --test sql 131/131; java --test sql 133/133; manual_pages 2/2; description lib 31/31; cargo check --workspace --tests with and without cobaltite-cli/oracle 0 warnings. Committed 8099a1f24. Progress 100% (scope, tests, docs, commit).

- 2026-12-23 08:46 rules-reviewer: review of 8099a1f24 (read-only). Findings, most severe first:
  - [bug, high] Missing refusal: CHAR data which is not ASCII, with NLS_LANG not told (or an unsupported set such as WE8ISO8859P1), now goes into PIC X as raw UTF-8. oracle.rs `cell` always gives Value::Chars; Codec None means a UTF-8 connection; sql.rs `give` (3918-3922) passes Chars to give_text_bytes without client_charset/not_told; `shown` uses `.ok()`; `fitted` checks the charset only when it cuts. Before this commit, Text went through host_bytes and was refused with not_told (or the Err of the set). Case: a tests/oracle program without NLS_LANG that does SELECT UNISTR('\3042') INTO a PIC X(10) gets X'E38182'; Pro*COBOL with US7ASCII gets a replacement. The comment at database.rs:475-477 still says this is refused. Same in message_start_in with chars.
  - [bug, high] Reopens T0249's coming-back refusal that T0252 kept for plsql = "interpreter": fetched_text runs only for Value::Text (sql.rs:3973 set_host, 3537), but Interpreted::cells_out (interpreted.rs:813-819) now gives Value::Chars re-encoded from UTF-8. Case: a database whose set is JA16SJIS, NLS_LANG JA16SJIS, plsql = "interpreter". Bytes which are no character (U+FFFD) become X'8148', and U+7E8A comes back as whichever of X'ED40'/X'FA5C' encode picks, silently. docs/input.md still says these are refused.
  - [doubt, medium] The X'8148' for plane 16 is not measured. The nls.rs header measured UTL_I18N for the BMP only; docs/evidence.md has no record for supplementary characters. tests/oracle/nchar-plane16-picx is circular: NCHAR comes as UTF-8 Value::Text and Cobaltite's encode_sjis makes X'8148'; Oracle's AL16UTF16->JA16SJIS conversion is never exercised. Either measure it (e.g. UTL_I18N.STRING_TO_RAW(TO_CHAR(UNISTR('\DBC0\DC41')),'JA16SJIS') on Oracle Free) and record it in evidence.md, or keep the refusal. Docs en/zh/ja say "as Oracle converts it".
  - [doubt, medium-low] CHARSET"EBCDIC": Value::Chars bypasses the EBCDIC branch of given::give (given.rs:93). ASCII CHAR data from a database is no longer converted, where Value::Text was before. The send side of S2a is raw too; either refuse EBCDIC with a database or convert.
  - [gap, low] The new refusal in Executing::chars (sql.rs:1383-1397: dynamic SQL/CONNECT text with X'8790' or a no-character code at a byte-carrying database) has no test. It also stops what worked through the escapes before, until T0290 S3: mind the merge order if T0287-T0289 land without T0290.
  - [gap, low] nls::fitting has no case with a X'5C' trail byte (e.g. X'955C') and none for room smaller than the first character (fitting(s, X'82A0', 1) == (0,0)). The code is right: code_length takes trail bytes 0x40-0x7E, a short field gets spaces and the indicator gets the byte length. No end-to-end cut of Chars yet (S5).
  - [docs, low] input.md en/zh/ja, ROWID bullet: names var_rowid_of_pro_cobol but the new test is var_rowid_of_pro_cobol_is_ascii_4_7. "X'8790' comes back as X'8790'" is stated without condition, but holds only at a JA16SJIS database (untested; texts_go_as_bytes shows X'81E0' at AL32UTF8).
  - OK: the cut before a whole character for SJIS/EUC/UTF-8 (fitting/code_at); numbers, PIC N, NUMBER/VARNUM/DATE strict (text_received, as_received, set_external_host); messages and describe names as bytes; edits outside the claims minimal (bms.rs one arm, schema.rs shown, Java NOT_YET with reason); tests name pages; CJK spacing fine; compatibility.md unchanged is justified; no vendor comparison.
- 2026-12-23 08:49 procobol-engineer: fix round started (7 items from the coordinator, review 08:46). Progress 10% (items read).
- 2026-12-23 08:58 procobol-engineer: measured on Oracle Free (AL32UTF8): UTL_I18N.STRING_TO_RAW and CONVERT give X'8148' for U+100041, U+F0000, U+1F600, U+0E01 (U+3042 82A0, U+E000 F040): kept, evidence.md en/zh/ja + DB test. Code: CHAR cells and block/RETURNING values of a UTF-8 connection are Value::Text again (oracle.rs cell, to_database `Back`), messages/names as bytes only when exact, LOB READ of a UTF-8 connection via host_bytes; interpreter cells_out removed (inner gives Text, fetched_text runs); EBCDIC branch for Chars (given.rs, sql.rs give); fitting tests; 4 new oracle-refused programs (nls-not-told-char/message, dynamic-two-codes, samecharset-fffd-interpreter; runner takes `<name>.interpreter`); docs. Progress 60% (code+docs; build/tests left).
- 2026-12-23 09:02 procobol-engineer: check --workspace --tests with and without cobaltite-cli/oracle 0 warnings; description lib 32/32; interp --test sql 131/131; manual_pages 2/2; oracle-test.sh (AL32UTF8, KEEP) description 38/38 (incl. the new X'8148' test), cli oracle 5/5 (refused_with_the_database runs the 4 new programs). Committed 6c1344c58. Progress 100%.
- 2026-12-23 09:11 procobol-engineer: re-review item (Log 09:04): LOB READ without bytes decodes with Texts::received (the interpreter gives the NLS_LANG set). New tests/oracle/lobreadsjis (JA16SJIS, .interpreter): reads X'82A042', AMOUNT 2; it fails without the fix (checked), passes with it: oracle-test.sh description 38/38, cli oracle 5/5; check --tests with oracle 0 warnings. Committed 6988295d8.

- 2026-12-23 09:04 rules-reviewer: re-review of 6c1344c58. Fixed: (1) cells/block/RETURNING values/messages/names come as Text from a UTF-8 connection (oracle.rs cell, `Back`), refused via host_bytes/message_start_in; tests nls-not-told-char/message. (2) cells_out removed, Interpreted gives Text, fetched_text runs; test samecharset-fffd-interpreter. (3) X'8148' measured (evidence.md#plane16-ja16sjis en/zh/ja, UTL_I18N and CONVERT); the new DB test compares the table with Oracle's conversion through the JA16SJIS connection, so it is not circular. (4) EBCDIC: ASCII Chars converted, others refused, given.rs test. (5)-(7) dynamic-two-codes test, fitting 5C/short cases, docs fixed.
  - [bug, low-medium, new] lob/database.rs:221-230: the non-exact LOB READ path does String::from_utf8(c.0). With plsql = "interpreter", Interpreted::lob (interpreted.rs ~1027) hands back LobData::Chars already re-encoded by `outward` into the NLS_LANG set. Case: interpreter + NLS_LANG JA16SJIS + LOB READ of a CLOB holding あ → refused "the Oracle client gave a text which is not UTF-8". Before S2b this worked (Texts::got decoded in the NLS_LANG set). Fix: Texts::of(self.description).received(&c), plus a test (unit test with Interpreted, or an oracle program with .interpreter and a JA16SJIS NLS_LANG).

## Result

Done (8099a1f24 on t0289-sql-bytes-s2b, on top of T0288 92e953f82):
- Receive side bytes: CHAR/VARCHAR2/LONG/CLOB cells are `Value::Chars`; fitted, set_host (VARCHAR), external, give, oracle_put_row, ansi_put_rows, GET DESCRIPTOR, sqlda names, LOB READ take bytes, cut before a character (`nls::fitting`). Numbers, PIC N, NUMBER/VARNUM/DATE decode strictly (`text_received`). ROWID cells and host variables ASCII only. NCHAR stays UTF-8.
- Messages bytes: `Ending.message_chars`, `Session.last_message_chars`, `message_start_in` (interp and native SQLGLM).
- Deleted: decode_exact/encode_exact/escapes/escaped, is_private_plane, private_planes_in_answers, plane-15/16 refusals, Texts::got, national_got. A plane-16 char becomes X'8148' in JA16SJIS (measured conversion).
- T0288 review items: lobvarchar.cbl (DB LOB WRITE, DUMP 227,129,130); U+FFFD refused only where `replaces_no_character` (AL32UTF8 X'EFBFBD' passes, unit test); ROWID strict (`var_rowid_of_pro_cobol_is_ascii_4_7`, Guide 4-7).
- nchar-plane16-picx/picn moved from oracle-refused to oracle (now run).
- Docs: input.md en/zh/ja. compatibility.md unchanged: its row already says bytes are sent and got as they are; no support level changed.

Review round (6c1344c58): Value::Chars only from a connection in the set of NLS_LANG (oracle.rs cell, to_database `Back`, lob READ, message_chars/name_chars); otherwise CHAR data and messages are texts and non-ASCII is refused without NLS_LANG (oracle-refused nls-not-told-char/message); interpreter cells are texts again so fetched_text refuses (oracle-refused samecharset-fffd-interpreter); CHARSET"EBCDIC" converts ASCII Chars, refuses others (given.rs test); X'8148' measured (evidence.md plane16-ja16sjis, DB test); Executing::chars refusal tested (oracle-refused dynamic-two-codes, lifted by S3: update or delete it in the T0290 merge); fitting X'5C' trail and short-field cases; docs items.

Open: dynamic SQL/CONNECT text with X'8790' at a byte-carrying DB refused until S3 (T0290) Codes; `InText::failed` identity, removable after S3; Java ROWID strictness S4a (NOT_YET entry); JA16SJIS end to end S5 (T0293); PIC N via Texts::put T0282; LOB piece splitting S5.

## Notes for others
- 2026-12-23 07:49 pm: dispatched; worktree from t0288-sql-bytes-s2a 92e953f82 (S2b and S3 in parallel, per T0271 order).
- 2026-12-23 07:55 pm: added from the T0288 review: DB LOB WRITE AL32UTF8 test, U+FFFD check only where set.escapes(), ROWID strict.
- 2026-12-23 08:32 T0289 → T0290 (S3, merge with this branch): (1) `Executing::chars` with a byte-carrying database now refuses a code which does not come back from its character (X'8790') or bytes which are no character, as such a text is parsed and sent as characters (dynamic SQL, CONNECT); binds use the new `sent_text` (shown, U+FFFD) and keep their bytes. S3's Codes lift that refusal. (2) to_database.rs now uses `database::{Answered, Failed}` (Chars messages) and `database_ending`; `InText::failed` is identity, `InText::text` is gone, `returning` gives Chars rows, `describe` gives the shown name; `finish` takes `texts`. Expect conflicts near InText methods and the imports. (3) `Texts::got` is gone (use `Texts::shown` for display; strict decode where needed). (4) `nls::decode_exact/encode_exact/escapes` are gone; `nls::code_at`, `fitting`, `Charset::decode_shown`, `replaces_no_character` are new.
- 2026-12-23 08:32 T0289 outside the S2b claim list, needed to stay green: cics/exec/bms.rs (one `Given::Chars` arm), apps/cobaltite-cli/src/schema.rs (Chars cells), crates/cobaltite-java/tests/sql.rs (NOT_YET `var_rowid_of_pro_cobol_is_ascii_4_7` for S4a).
- 2026-12-23 08:40 pm: 8099a1f24 verified; rules-reviewer dispatched.
- 2026-12-23 08:47 pm: review handed back (missing refusal without NLS_LANG; interpreter path reopens T0252; X'8148' unmeasured: decided to measure on Oracle Free; EBCDIC; tests; docs). Plan: T0287-T0290 + T0279 merge as one batch (T0289 refusal 5 is lifted by T0290).
- 2026-12-23 09:03 pm: 6c1344c58 verified; re-review sent. Note for the chain merge: tests/oracle-refused/dynamic-two-codes.cbl must turn into a passing program or go when T0290 merges.
- 2026-12-23 09:11 pm: 6988295d8 verified (LOB READ regression fixed); T0287+T0288+T0289 ready; merge with T0290+T0279 when T0279 is done.
- 2026-12-23 09:31 pm: merged in batch 217 (main 8b5dbcda5, 2902/0, NIST unchanged).
