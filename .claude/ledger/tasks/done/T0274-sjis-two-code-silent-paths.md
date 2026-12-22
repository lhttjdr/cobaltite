---
id: T0274
title: "Shift_JIS two-code characters: refuse EXEC SQL text that would change; DO CALL literal and ENTRY MAPNAME through strict bytes; X'8790' tests"
owner: procobol-engineer
priority: high (Japanese)
size: S
estimate_h: 1.5
actual_min: 21
progress: 100
state: merged
worktree: ../koopa-rs-t0274-sjis-two-code-paths
branch: t0274-sjis-two-code-paths
depends: [T0252, T0264]
claims: [crates/cobaltite-ir/src/sql.rs, crates/cobaltite-ir/src/entries.rs, crates/cobaltite-description/src/sql/oracle.rs, cobaltite-java sql text, crates/cobaltite-runtime/src/sql.rs (field bytes_not_known), crates/cobaltite-description/src/sql.rs (source_bytes_kept only), crates/cobaltite-interp/tests/sql/cases.rs, crates/cobaltite-interp/tests/currency_signs.rs, apps/cobaltite-cli/tests/oracle.rs, apps/cobaltite-cli/tests/oracle-refused/twocodes.*, docs input.md compatibility.md en/zh/ja]
evidence: [tasks/done/T0270-sjis-two-code-literals-audit.md Result; GUID-372A5104]
commits: [3f18e0ec1]
updated: 2026-12-23 06:35
finished: 2026-12-23 06:35
started: 2026-12-23 06:14
---

## Brief

From T0270 (Result has minimal programs and lines):
1. EXEC SQL statement text goes to Oracle as Unicode unchecked (ir/src/sql.rs:770, description/src/sql/oracle.rs:401, Java the same). When the text holds a character whose code would change (X'8790'→X'81E0', X'ED40'→X'FA5C') and the database carries bytes in the client's set, refuse at execution with the character and both codes named (until T0273 keeps source bytes). Rust and Java equal, cross-check test.
2. WHENEVER ... DO CALL 'literal' puts UTF-8 bytes in the name (ir/src/sql.rs:843): go through the strict source-encoding bytes.
3. ENTRY with MAPNAME uses from_utf8_lossy (ir/src/entries.rs:41): strict, refuse invalid.
4. Add NEC row 13 (X'8790') cases beside the X'ED40' test (interp/tests/sql/cases.rs:5331) and in IR literal tests.
Docs input.md/compatibility.md en/zh/ja.

## Time
- 2026-12-23 06:14 → 06:35 procobol-engineer (21 min)

## Log

- 2026-12-23 pm: created from T0270.
- 2026-12-23 06:14 procobol-engineer: started; read brief and T0270 Result.
- 2026-12-23 06:25 procobol-engineer: code done. IR: new runtime Sql field bytes_not_known (ir sql.rs bytes_not_known/codes_of; OPEN takes its cursor query); description sql.rs Executing::source_bytes_kept refuses at a database with the NLS_LANG charset (needs NLS_LANG told); Java CobolSql.sourceBytesKept mirror. DO CALL via bytes_of_name. ENTRY+MAPNAME: already strict on main (entries.rs uses name_of/bytes_of_name, T0261/T0264) - nothing to do. Currency: picture.rs:173 already refuses non-ASCII currency strings in pictures, so lower.rs/data.rs only see ASCII; comment + test currency_string_beyond_ascii_is_refused_in_a_picture_hrlhlhpdf205. Tests: cases.rs statement_text_with_two_codes_guid_372a5104, whenever_do_call_in_the_encoding_of_the_source, X'8790' in literals test; oracle-refused/twocodes (run, compiled, Java via new REFUSED_ALSO_IN_JAVA). Docs input.md/compatibility.md en/zh/ja. Paths beyond claims: runtime/src/sql.rs (field), description/src/sql.rs (one method + call, outside T0262's RAW/ROWID part), interp tests currency_signs.rs, cli tests/oracle.rs + oracle-refused/twocodes.*. progress 70 (code+docs done, tests not run).
- 2026-12-23 06:33 procobol-engineer: EC2: cargo check --workspace --tests 0 warnings; interp sql 128/128 (new tests ran), currency_signs 8/8; description lib 26/26; cobaltite-java all binaries green (sql 130/130); tools/oracle-test.sh with COBALTITE_ORACLE_KEEP=1 (kept cobaltite-oracle, AL32UTF8): description 31/31, cli oracle 5/5 incl. refused_with_the_database (twocodes run, compiled, Java); manual_pages 2/2.
- 2026-12-23 06:35 procobol-engineer: committed 3f18e0ec1 on t0274-sjis-two-code-paths; state review. Size S was right (21 min).

## Result

Commit 3f18e0ec1 (branch t0274-sjis-two-code-paths, from main 626fdc19d).

- Brief 1 (EXEC SQL text): new `Sql::bytes_not_known` (cobaltite-runtime sql.rs, serde default), set by the IR (ir sql.rs `bytes_not_known`/`codes_of`) when the statement text, or for OPEN the query of its cursor, has a char of more than one code of the source encoding (message names all codes: X'81E0' and X'8790'; X'ED40' and X'FA5C'; X'81CA', X'EEF9' and X'FA54') or U+FFFD. Refused at execution by `Executing::source_bytes_kept` (description sql.rs) and `CobolSql.sourceBytesKept` (Java) when a database is connected and its charset equals that of NLS_LANG (GUID-372A5104); NLS_LANG not told then → not_told refusal. Differing charsets and the description answers: executed.
- Brief 2 (DO CALL literal): `bytes_of_name` (strict source bytes); ≒ refused naming the char.
- Brief 3 (ENTRY + MAPNAME): already strict on main (entries.rs uses name_of + bytes_of_name since T0261/T0264): no change.
- Brief 4: X'8790' case added to literals_in_the_encoding_of_the_source.
- PM note (currency string UTF-8 in ir lower.rs / java data.rs): unreachable with non-ASCII, semantics picture.rs refuses a picture whose currency string is not ASCII; pinned by new test currency_string_beyond_ascii_is_refused_in_a_picture_hrlhlhpdf205 and comments at both lines. No code change needed.
- Tests: statement_text_with_two_codes_guid_372a5104, whenever_do_call_in_the_encoding_of_the_source (interp + Java cross-check); oracle-refused/twocodes.{cbl,args,database,why} (Shift_JIS source, AL32UTF8 both sides): run, compiled and Java (new REFUSED_ALSO_IN_JAVA in cli tests/oracle.rs; ojdbc() now locked against the concurrent download).
- Numbers: see Log 06:33.
- Docs: input.md (refused list in the encoding section; same character set section), compatibility.md Pro*COBOL NLS bullet; en/zh/ja.
- Open: a same-charset JA16SJIS database test (T0253's image on port 1522) is not used here; Pro*COBOL with source encoding ≠ NLS_LANG charset sends source bytes labelled as the client charset for any non-ASCII text, which Cobaltite does not model (it sends the characters) - not refused yet, for T0273.

## Notes for others
- 2026-12-23 06:01 pm note (from T0263 Notes): the IR and Java write the currency string as UTF-8 bytes (ir lower.rs:1943, java data.rs:1225); write it in the source encoding bytes (strict), with a Shift_JIS test. Added to this task; claims widened to those two lines.
- 2026-12-23 06:13 pm: dispatched from main 626fdc19d (box up).
- 2026-12-23 06:35 procobol-engineer (for PM): touched paths beyond the brief's claims, each small: cobaltite-runtime/src/sql.rs (one serde field + map line), cobaltite-description/src/sql.rs (one method `source_bytes_kept` + one call before the commit hook; outside T0262's RAW/ROWID parts, merge should be clean), cli tests/oracle.rs (REFUSED_ALSO_IN_JAVA + ojdbc lock), interp tests currency_signs.rs (one fn appended). For T0273: statement text of non-ASCII where the source encoding is not the NLS_LANG charset (e.g. Shift_JIS source, NLS_LANG AL32UTF8) differs from Pro*COBOL for every non-ASCII char, not only two-code ones.
- 2026-12-23 06:35 pm: verified 3f18e0ec1; out-of-claim edits accepted; ready-to-merge (batch 213).
- 2026-12-23 06:55 pm: merged in batch 213 (main 4bef3684a), pushed.
