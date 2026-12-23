---
id: T0279
title: "T0273 S5: EXEC SQL text with the recorded codes to Oracle"
owner: procobol-engineer
priority: high (Japanese)
size: M
estimate_h: 2.0
actual_min: 46
progress: 100
state: merged
worktree: ../koopa-rs-t0279-literal-bytes-sql
branch: t0279-literal-bytes-sql
depends: [T0290]
claims: [crates/cobaltite-ir/src/sql.rs, crates/cobaltite-ir/src/lower.rs (recorded_codes pub(crate) only), crates/cobaltite-java/src/CobolSql.java (F5), crates/cobaltite-description/src/sql/nls.rs + sql.rs statement_text/codes parts (F2, F6; T0290 code), tests: crates/cobaltite-interp/tests/sql/cases.rs, crates/cobaltite-description tests, apps/cobaltite-cli/tests/oracle.rs + oracle-refused/twocodes, crates/cobaltite-java/tests/sql.rs, docs input.md + compatibility.md en/zh/ja]
evidence: [tasks/T0273-source-literals-keep-bytes.md Result (design, step table)]
updated: 2026-12-23 09:13
commits: [633b7c5fc (merge of main), b443b4a30, b46e445e4]
---

## Brief

Step of T0273; the design and this step's scope, claims and tests are in tasks/T0273-source-literals-keep-bytes.md, Result, step S5. Keep scratch files in your own scratchpad subfolder.

## Time

- 2026-12-23 08:29 → 08:55 procobol-engineer (26 min)
- 2026-12-23 09:02 → 09:13 procobol-engineer (11 min)
- 2026-12-23 09:14 → 09:18 rules-reviewer (4 min)
- 2026-12-23 08:57 → 09:02 rules-reviewer (5 min)

## Log

- 2026-12-23 pm: created from the T0273 design.
- 2026-12-23 08:29 procobol-engineer: started in worktree from deec8d777; reading ir sql.rs, source_bytes_kept, bytes_of.
- 2026-12-23 08:50 procobol-engineer: T0276 (bytes_with_codes, SourceBytes) is only in main, so merged main into the worktree; one conflict in description sql.rs host_value (main RAW/ROWID rules vs T0288 HostSent), resolved as union. IR: codes_of_text fills Sql::codes from recorded_codes (non-canonical only; two codes in a statement -> bytes_not_known, so refused only at a same-set DB), OPEN takes the DECLARE query node. Added from the T0290 review (pm 08:34): F1 prepared-codes test, F2 dynamic two codes refused only at same-set DB, F4 EUC/TILDE loop, F5 Java refuses non-empty codes, F6 nested message. New estimate: 3 h remaining.

- 2026-12-23 08:52 procobol-engineer: EC2 (t0279 worktree): check --workspace --tests 0 warnings; description lib nls 13/13 (EUC loop: JA16EUC keeps no code, JA16EUCTILDE only X'8FA2B7'); interp --test sql 134/134; java --test sql 136/136 (new static test runs in Java with the answers); interp two_code_literals 5/5; rules manual_pages 2/2; cli --features oracle --test oracle all 7/7 incl. new static_text_with_the_codes_of_the_source_guid_372a5104 and extended dynamic_text_with_its_codes_guid_372a5104 (AL32UTF8 container, KEEP). No JA16SJIS run (none; T0293).
- 2026-12-23 08:55 procobol-engineer: committed 633b7c5fc (merge main) and b443b4a30; progress 100 (all done-items of the brief and F1/F2/F4/F5/F6 committed with tests); SQLGLS left open (not small: last_statement type in description sql.rs, interp, native, Java).
- 2026-12-23 09:01 rules-reviewer: review of b443b4a30 + merge 633b7c5fc (read-only). Checked: merge hunk host_value keeps main's RAW (utf8 / hex with connect / raw_text) and ROWID (ASCII or refused) rules, each wrapped in T0288's HostSent::of_text, branch's sent_chars for STRING/CHARZ/default: union, correct. F2 as decided: decode_coded returns the two-codes why, statement_chars refuses it only when keeps_bytes (DB charset known and = NLS set), no-char bytes Err everywhere; empty codes removed in statement_text (only caller), and encode_coded rejects an empty code anyway (no lossy path). F1 (3D2027879027), F4 (all SJIS/SJISTILDE 2-byte, EUC/EUCTILDE 2/3-byte; only 8FA2B7 kept), F6 messages Rust and Java identical. F5 Java refusal text has "the code X'8790' of the character", shared with Rust encode_coded via twocodes.why; REFUSED_ALSO_IN_JAVA keeps twocodes; NOT_YET reason reworded. Tests name GUID-372A5104 / 12.2 4-33; new interp test after an existing fn, helper model_of_file has no attribute taken. Docs en/zh/ja match, CJK spacing ok, two-code row stays ◐ with reasons. No vendor comparison. No Cargo change.
- 2026-12-23 09:01 rules-reviewer: R1 (medium, test coverage lost): the refusal of source_bytes_kept ("..., and Pro*COBOL sends the bytes of the source: ...", description sql.rs:1493) and Java's bytesNotKnown refusal had their only end-to-end test in oracle-refused/twocodes (old .why "of its text is X'81E0' and X'8790' of Shift_JIS"); twocodes is now refused earlier by encode_coded / F5, so neither refusal is pinned by any test now (grep: no test asserts that message). It is testable on the AL32UTF8 container today: a Shift_JIS source with both X'8790' and X'81E0' in one static statement (two codes -> bytes_not_known, codes empty) at AL32UTF8/AL32UTF8 = same set. Add e.g. oracle-refused/twocodes2 (run, compiled, Java). Stale refs: cases.rs:5405 doc of statement_text_with_two_codes still says twocodes is refused by it; IR sql.rs:447-453 and runtime sql.rs:83-88 docs of bytes_not_known still say any multi-code character.
- 2026-12-23 09:01 rules-reviewer: R2 (medium, refusal narrowed; behaviour change): Shift_JIS source with ≒ as X'81E0' (canonical) and NLS_LANG AL32UTF8 with an AL32UTF8 DB was refused before (bytes_not_known, same set); now codes are empty and bytes_not_known None, so it executes sending E28992 while Pro*COBOL sends the source bytes 81E0 as AL32UTF8 (T0274 note). Same gap as every other non-ASCII char (listed in Open: source encoding != NLS set), so not new in kind, but the twocodes scenario with X'81E0' instead of X'8790' now executes. PM: keep the T0274 refusal as its own task.
- 2026-12-23 09:01 rules-reviewer: R3 (medium, pre-existing T0290, lossy in Java): Java keeps no codes of dynamic text and F5 covers only static; EXECUTE IMMEDIATE with X'8790' in the host variable at a JA16SJIS DB runs in Java and stores X'81E0' (Rust sends 8790, or refuses two codes). Documented as "not yet", but it is a silent divergence contrary to refuse-the-unknown; suggest Java refuse non-canonical codes of a dynamic text at a DB of the NLS set until T0291 (decodable in CobolSql with its decode_sjis tables).
- 2026-12-23 09:01 rules-reviewer: D1 (low, doubt): IR codes_of_text returns at the first two-codes char, after adding that char's earlier sorted non-canonical code (纊 ED40+FA5C: codes gets ED40, then Err) and before later chars; at a DB of another set the text then goes with ED40 for both occurrences, unlike the dynamic path which clears the code. Converted to the same char there, so no wrong answer, but inconsistent with the docs ("the characters go"); clear the char's code on Err (no test covers 纊 two codes). D2 (low): codes_of_text takes recorded codes of the whole statement node (host variable names, comments inside EXEC SQL), so a char at another code only there makes a false two-codes refusal at a same-set DB (over-refusal, safe). D3 (low): query_node falls back to the first DECLARE of that name in any program, not necessarily the one self.cursors resolved; identical text with other codes would send the wrong code. D4 (low, design): static no-char bytes (U+FFFD in source text) are refused only at a same-set DB (char_not_known via bytes_not_known), dynamic ones everywhere (F2); docs state both, PM may want them aligned.
- 2026-12-23 09:13 procobol-engineer: review round (pm 09:01) done in b46e445e4. R1 oracle-refused/twocodes2 (8790+81E0 in one static statement, AL32UTF8/AL32UTF8) refused by source_bytes_kept in run/compiled and by bytesNotKnown in Java (REFUSED_ALSO_IN_JAVA); stale docs fixed (IR bytes_not_known, runtime Sql::bytes_not_known, cases.rs). R3 Java `statementCodes` + firstChanged in chars(): dynamic text with a non-canonical code refused at a database ("not supported in Java: STMT has the code X'8790' ..."), cli test dynamic_text_with_other_codes_refused_in_java_guid_372a5104 (Rust runs, Java refused). D1 codes_of_text continues after a two-code char and drops its code (纊 ED40+FA5C test). D3 Lowerer::declarations (lower.rs field) filled with cursors; query_node by index; not found with unknown codes -> refused; test: foreign OPEN takes P1's codes, two programs declaring C -> "declared twice" (existing rule). D4 no-char bytes in static text/query refused at lowering for Pro*COBOL. Tests EC2: check 0 warnings; interp sql 134 + two_code_literals 5; java sql 136; description lib 33; manual_pages 2; cli oracle all 8/8. Docs input.md/compatibility.md en/zh/ja.
- 2026-12-23 09:15 rules-reviewer: re-review of b46e445e4 (read-only): merge. R1 twocodes2 (8790+81E0, AL32UTF8 both sides) hits source_bytes_kept (why matches Rust message and Java bytesNotKnown message; coded null since 81E0 is canonical and the two-code char is dropped) in run/compiled/Java; stale comments fixed (IR, runtime, cases.rs). R3 Java statementCodes only around dynamicText, firstChanged refusal at a database; cli test where Rust runs (JA16SJIS NLS, AL32UTF8 DB) and Java refuses. D1 codes_of_text continues, retain drops the two-code char, test 纊 both orders with ≒ keeping 8790. D3 declarations pushed beside cursors at both push sites only (indices aligned), query_node by index; not-found refusal has no test (hard to reach), low. D4 FFFD in text/query refused at lowering for Pro*COBOL, test incl. OPEN query; note: a genuine U+FFFD in a UTF-8 source is refused too (over-refusal, safe). Docs en/zh/ja updated. EC2 numbers per 09:13 log; nothing run by me.
## Result

Commits 633b7c5fc (merge of main: T0276 needed; one conflict in description sql.rs RAW/ROWID host value, main rules + T0288 HostSent) and b443b4a30 on t0279-literal-bytes-sql (on T0290 deec8d777; merge together with T0290).

Done:
- IR sql.rs: `codes_of_text` fills `Sql::codes` from `Lowerer::recorded_codes` (made pub(crate) in lower.rs): only codes other than the encoder's (X'8790' kept, X'81E0' not); OPEN also takes the DECLARE query node (`query_node`, own or other program). `bytes_not_known` is now only for codes not known (text not from a file, no-char bytes) and two codes of one char in a statement ("its text has the character ≒ (U+2252) both as X'81E0' and as X'8790' of Shift_JIS"), so `source_bytes_kept` refuses those only at a DB of the NLS_LANG set; elsewhere the characters go (DB converts both).
- F2: `decode_coded` returns `(text, codes, Option<two-codes why>)`; `statement_chars` refuses two codes only when `keeps_bytes()` (DB charset = NLS set); else the char goes without a code. No-char bytes refused everywhere.
- F5: CobolSql.java reads `codes`; at a database refuses a static statement with codes ("not supported in Java: ..., as the source has the code X'8790' of the character ≒ (U+2252) in its text ...").
- F6: garbled message (Rust and Java) without nested "not supported:".
- Tests (pages GUID-372A5104, 12.2 4-33): interp `static_text_with_the_codes_of_the_source_guid_372a5104` (file read in Shift_JIS: codes, 纊 ED40/FA5C, two codes, OPEN query, editor text; mock runs incl. two codes; also in Java); `dynamic_text_with_its_codes_guid_372a5104` now runs two codes with the mock; nls test: two codes not Err, every JA16SJIS/JA16SJISTILDE 2-byte code and every JA16EUC/JA16EUCTILDE code round-trips, FF5E A1C1/8FA2B7 in EUCTILDE; cli oracle new `static_text_with_the_codes_of_the_source_guid_372a5104` (log: 2C2027879027 INSERT, 3D2027879027 SELECT, 4B452027879027 OPEN query, two codes as 2781E081E027; interpreter E28992) and dynamic test asserts the prepared SELECT bytes 3D2027879027 (F1) and two codes running (F2); oracle-refused/twocodes now refused by encode_coded (X'8790' no code of U+2252 in AL32UTF8) and in Java by F5 (.why "the code X'8790' of the character").
- Docs: input.md (en/zh/ja) static-text bullet, refusal bullet, dynamic two codes, Java not yet; compatibility.md (en/zh/ja) footnote line and the two-code literals row: stays ◐ (Java refuses, JA16SJIS DB untested, SQLGLS).

Open (after review round b46e445e4: R2 -> T0301; D2 over-refusal from host names/comments in the statement node stays, safe):
- Same-set side of the two-code refusals (static and dynamic) and DUMP = 8790 need a JA16SJIS DB: T0293.
- `CALL "SQLGLS"` gives the set's canonical codes: needs `last_statement` with codes in description sql.rs plus interp/native/Java; not small, not done.
- Java keeps no codes: T0291 (S4a) should replace the F5 refusal.
- Source encoding ≠ NLS set (T0274 note): only codes are refused by encode_coded; other non-ASCII chars still go converted.

## Notes for others
- 2026-12-23 06:35 pm note (from T0274 Open): when the source encoding differs from the NLS_LANG character set (Shift_JIS source, AL32UTF8 client), Pro*COBOL sends the source bytes as client bytes, so every non-ASCII character of a statement differs from Cobaltite's converted text; refuse that case (cite the Pro*COBOL/OCI page) as part of S5. Also test with T0253's JA16SJIS container (port 1522).
- 2026-12-23 pm note (from T0278): core util.rs now has decode_checked_kept (decoder that keeps the recorded codes) on branch t0278-literal-bytes-format; reuse instead of writing another.
- 2026-12-23 06:58 pm: narrowed per T0271 design: drop the escape plan; only fill Sql::codes in the IR from the recorded source codes, after T0290 (S3).
- 2026-12-23 08:28 pm: dispatched from t0290-sql-bytes-s3 deec8d777.
- 2026-12-23 08:34 pm: added from the T0290 review: F1 prepared-codes test, F2 refusal only at same-set DB, F4 EUC loop, F5 Java refuses non-empty codes, F6 message.
- 2026-12-23 08:56 procobol-engineer (for T0291/S4a): CobolSql.java `Sql.coded` + refusal at the top of `sourceBytesKept` ("not supported in Java") is a stopgap for static `codes`; remove it when Java sends the codes, and update oracle-refused/twocodes.why (now "the code X'8790' of the character", shared by Rust encode_coded and the Java refusal). NOT_YET reason of `dynamic_text_with_its_codes_guid_372a5104` reworded.
- 2026-12-23 08:56 procobol-engineer (for T0293): pin at the JA16SJIS DB: static INSERT with X'8790' stored as 8790; static and dynamic two codes refused there (`source_bytes_kept`, `statement_chars` with `keeps_bytes`).
- 2026-12-23 08:57 pm: commits verified; rules-reviewer dispatched.
- 2026-12-23 09:01 pm: review back; decided: R1 test + comments, R3 Java refuses non-canonical codes in dynamic text, D1 纊 consistency, D3 cursor resolution, D4 refuse non-character bytes everywhere; R2 → T0301.
- 2026-12-23 09:15 pm: re-review passed; ready-to-merge, batch 217 (SQL chain).
- 2026-12-23 09:31 pm: merged in batch 217 (main 8b5dbcda5, 2902/0, NIST unchanged).
