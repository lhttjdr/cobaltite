---
id: T0290
title: "T0271 S3: SQL text as Chars with Codes"
owner: procobol-engineer
priority: high (Japanese)
size: M
estimate_h: 1.0
actual_min: 42
progress: 100
state: merged
worktree: ../koopa-rs-t0290-sql-bytes-s3
branch: t0290-sql-bytes-s3
depends: [T0288]
claims: [see T0271 Result step S3; plus ir sql.rs one line, java tests/sql.rs NOT_YET, cli tests/oracle.rs one test]
evidence: [tasks/T0271-sql-byte-values.md Result (design, step table)]
updated: 2026-12-23 08:33
commits: [deec8d777]
---

## Brief

Step S3 of T0271; scope, claims and tests are in tasks/T0271-sql-byte-values.md, Result, step S3. Every commit stays green. Scratch files in your own scratchpad subfolder.

## Time
- 2026-12-23 07:50 → 08:27 procobol-engineer (37 min)
- 2026-12-23 08:28 → 08:33 rules-reviewer (5 min)

## Log

- 2026-12-23 pm: created from the T0271 design.
- 2026-12-23 07:52 procobol-engineer: started; read T0271 S3, T0287/T0288/T0276 Results. Box up.
- 2026-12-23 08:05 procobol-engineer: code written (runtime `Codes` + `Sql::codes`; ir one line `codes: Default::default()`; nls `decode_coded`/`encode_coded`/`two_codes`/`name`; sql.rs `statement_text`/`statement_chars`, prepared keeps codes, `codes_kept`; to_database InText encodes with codes); tests nls + interp cases + cli oracle; docs en/zh/ja. progress 60% (code+docs done, tests pending).
- 2026-12-23 08:15 procobol-engineer: EC2 check --workspace --tests 0 warnings; description 31/31 (after fix: canonical then non-canonical code of one char was not caught -> `seen` of all non-ASCII codes); interp --test sql 132/132; java --test sql 132/134 -> two new tests listed NOT_YET (interpreter; Java keeps no codes, S4a); manual_pages 2/2. oracle-test.sh running on port 1531 (own container, T0289 may use 1521). progress 80%.
- 2026-12-23 08:20 procobol-engineer: first oracle run: description (oracle) 36/36; cli oracle 3/6: all compiled programs "Found an Option discriminant" -> `skip_serializing_if` on `Sql::codes` breaks postcard (native meta); removed. My cli test used --format FREE, which Pro*COBOL FORMAT=ANSI refuses -> FIXED.
- 2026-12-23 08:26 procobol-engineer: rerun: check --workspace --tests 0 warnings; java --test sql 134/134; cli --test compile 12/12; cli oracle (feature oracle, AL32UTF8 Free on 1531) 6/6 incl. with_the_database_and_with_the_answers, in_java_with_the_database, refused_with_the_database, dynamic_text_with_its_codes. Committed deec8d777. progress 100%.

- 2026-12-23 08:33 rules-reviewer: review of deec8d777 (read-only). Checked: decode_coded/encode_coded (code_length bounded and >=1, no panic; `expect` unreachable since no 2/3-byte SJIS/EUC code decodes to ASCII: encoding_rs jis0212 has FF5E not 007E; 5C trail bytes via 0x40-0x7E and the exhaustive JA16SJIS loop); prepared map and Contexted keep (String, Codes); Texts::of and decode use the same client set; serde(default) harmless (postcard, same build; Java reads Sql by map, CobolSql.java:1314); docs en/zh/ja with spacing; tests name 12.2 4-33 / GUID-372A5104; ir one line, java NOT_YET rows, cli test appended; no vendor comparison. No confirmed code bug.
- 2026-12-23 08:33 rules-reviewer: F1 (medium, test gap): the prepared path (session.prepared -> EXECUTE/DESCRIBE/OPEN of a prepared cursor, sql.rs:1820, 1828, 2048) is pinned by no test. cli `dynamic_text_with_its_codes_guid_372a5104` only checks `log.contains("27879027")`, which the EXECUTE IMMEDIATE INSERT already satisfies, and the AL32UTF8 DB finds the row with 81E0 too; a regression storing (text, Codes::default()) passes. Fix: assert the SELECT text bytes (e.g. "3D2027879027", "= '≒'") in the log, or a logging-DB interp test.
- 2026-12-23 08:33 rules-reviewer: F2 (medium, design doubt for PM): two codes of one char and no-char bytes in a dynamic text are refused everywhere (mock, DB of another set), while the static rule (source_bytes_kept, statement_text_with_two_codes_guid_372a5104, input.md bullet above) executes where the sets differ and with the answers, as the DB converts (GUID-372A5104). Scenario: JA16SJIS client, AL32UTF8 DB, EXECUTE IMMEDIATE with X'81E0' and X'8790' -> refused though the result is defined. Follows T0271 design ("two codes refused"); decide whether to refuse only at a same-charset DB.
- 2026-12-23 08:33 rules-reviewer: F3 (low): `codes_kept` refusal has no test (needs JA16SJIS DB, T0293), but docs (input.md en/zh/ja) already state it. F4 (low): decode_coded coverage for EUC is one 3-byte case; no TILDE variants (8160, A1C1, 8FA2B7 as second code of FF5E in JA16EUCTILDE); an exhaustive EUC round trip like the SJIS one is cheap. F5 (note for T0291/T0279): Java ignores `codes`; once T0279 fills them Java would send canonical codes silently, so Java must refuse non-empty `codes` until S4a. F6 (cosmetic): garbled-range message nests "...: not supported: the bytes ...".

## Result

Commit deec8d777 on t0290-sql-bytes-s3 (on T0288 92e953f82; merge after T0287+T0288).

Done (S3 of T0271):
- cobaltite-runtime sql.rs: `Codes(Vec<(char, Vec<u8>)>)` (`of`, `add`, `is_empty`) and `Sql::codes` (`#[serde(default)]`, no skip: postcard). cobaltite-ir sql.rs: `codes: Default::default()` (T0279 fills it).
- nls.rs (new block after `hex`): `Charset::decode_coded(bytes, what)` (strict; non-canonical codes kept; two codes of one char refused in either order; no-char bytes refused), `is_code_of`, `name`; `encode_coded(set, text, codes, encode)` (refuses a code that is not one of its char in the NLS set, e.g. a source in another encoding); `two_codes`.
- sql.rs: `statement_text`/`statement_chars` for PREPARE/EXECUTE IMMEDIATE (host text decoded with codes for Pro*COBOL with a client set; literal takes `s.codes`); `prepared` map keeps `(String, Codes)`; `codes` passed through `answered` -> `from_database`; `codes_kept` refuses a coded text for the interpreter at a DB of the NLS_LANG set (SAME_CHARSET). `dynamic_text` (descriptor names) unchanged.
- to_database.rs: `InText { codes }`, `chars` = `encode_coded` with `Texts::put` for the rest.
- Tests (pages 12.2 4-33, GUID-372A5104): nls `statement_texts_with_their_codes_guid_372a5104` (incl. every 2-byte JA16SJIS code round-trips); interp `dynamic_text_with_its_codes_guid_372a5104` (mock: X'8790'/X'81E0' match the answer; two codes, X'85' refused) and `dynamic_text_with_its_codes_by_the_interpreter_guid_372a5104` (comes back X'81E0'); both NOT_YET in java tests/sql.rs; cli oracle `dynamic_text_with_its_codes_guid_372a5104` (log shows 27879027 sent; AL32UTF8 stores \2252, back X'81E0', PREPARE/OPEN finds the row; interpreter mode sends E28992 to the inner UTF-8 connection).
- Docs: input.md "The same character set as the database" new bullet; compatibility.md Pro*COBOL footnote 17 new bullet (en/zh/ja). No ✔ change (dynamic SQL row stays as is; Java not yet).

Not done / open:
- Static SQL text codes: T0279 (IR); until then `source_bytes_kept` refuses as before.
- `codes_kept` refusal and DUMP = 8790 at a JA16SJIS DB: not testable without that container (T0293).
- `CALL "SQLGLS"` gives canonical codes (interp/native sql.rs, outside claims).
- Java: S4a (T0291).

## Notes for others
- 2026-12-23 08:40 procobol-engineer (for T0289/S2b): nls.rs `decode_coded` (new block after `hex`) calls `Charset::code_length` and `one`/`no`; please keep them when the escape block goes. InText::chars still uses `Texts::put` for the characters without codes (no escapes reach it from the text paths any more).
- 2026-12-23 08:40 procobol-engineer (for T0279): fill `Sql::codes` (cobaltite-runtime `Codes`, char -> recorded code, only non-canonical) at cobaltite-ir sql.rs:852 (`codes: Default::default()` now), for OPEN including the cursor's query; then `Executing::source_bytes_kept` should no longer refuse when the codes cover the text (Oracle sends them; `codes_kept` still refuses for the interpreter at a same-charset DB).
- 2026-12-23 08:40 procobol-engineer (for T0291/S4a): Java keeps no codes; NOT_YET `dynamic_text_with_its_codes_guid_372a5104` (two codes not refused) and `..._by_the_interpreter_...` (interpreter). The Java log of a dynamic text with X'8790' would differ from ODPI-C (81E0 vs 8790), so the cli oracle test is a standalone fn, not a tests/oracle program.
- 2026-12-23 08:40 procobol-engineer (for T0293/S5): at the JA16SJIS DB pin DUMP = 87 90 for the dynamic text, and the `codes_kept` refusal with the interpreter; `CALL "SQLGLS"` still gives canonical codes (interp/native, not in S3 claims).
- 2026-12-23 07:49 pm: dispatched; worktree from t0288-sql-bytes-s2a 92e953f82 (S2b and S3 in parallel, per T0271 order).
- 2026-12-23 08:28 pm: deec8d777 verified; rules-reviewer dispatched; T0279 branched from it.
- 2026-12-23 08:34 pm: review passed with follow-ups; F2 decided (two codes refused only at a database of the NLS_LANG set; invalid bytes refused everywhere); F1 F2 F4 F5 F6 fixed in T0279; T0290 merges with T0279.
- 2026-12-23 09:15 pm: re-review passed; ready-to-merge, batch 217 (SQL chain).
- 2026-12-23 09:31 pm: merged in batch 217 (main 8b5dbcda5, 2902/0, NIST unchanged).
