---
id: T0270
title: "Audit: Shift_JIS codes with two encodings in source literals (X'8790' vs X'81E0') through decode, IR, interp, native, Java, SQL text"
owner: runtime-engineer
priority: high
size: XS
estimate_h: 0.3
actual_min: 5
progress: 100
state: merged
worktree: none (read-only on main)
branch: none
depends: []
claims: []
evidence: [T0252 review doubt]
updated: 2026-12-23
---

## Brief

Read-only audit of main. A Shift_JIS source holds a literal with NEC special or IBM extended characters that have two codes in Shift_JIS/CP932 (e.g. X'8790' and X'81E0' for ≒, X'ED40'/X'FA5C' area). Source decoding to Unicode then re-encoding may give the other code. Trace where literal bytes are kept or re-encoded: core decode (T0258 decode_checked_with), IR literal values, interpreter MOVE/DISPLAY/WRITE, native, Java, EXEC SQL text sent to Oracle, CFG/DFD JSON. For each: are the original bytes preserved? Give a minimal program, file:line and a fix proposal with size. Which encoding table is used (WHATWG Shift_JIS vs CP932 vs JIS X 0208) and what the MF manual says about the source code page (page IDs). Write Result; no code, no commits.

## Time

- 2026-12-23 05:36 → 05:41 runtime-engineer (5 min, by the clock)

## Log

- 2026-12-23 pm: created.
- 2026-12-23 05:36 start: read-only audit on main.
- 2026-12-23 05:38 core: encoding_rs SHIFT_JIS (WHATWG), cp932/ms932/windows-31j aliased to it (crates/cobaltite-core/src/util.rs:106-115); encode_with refuses chars of `ambiguous()` (util.rs:361-385, test encoding_back util.rs:715-717).
- 2026-12-23 05:39 IR bytes_of refuses (crates/cobaltite-ir/src/lower.rs:2145-2166); test literals_in_the_encoding_of_the_source (crates/cobaltite-interp/tests/sql/cases.rs:5331, X'ED40' only). Bypasses found: ir/src/sql.rs:843, ir/src/entries.rs:41, semantics/src/build.rs:2023.
- 2026-12-23 05:40 EXEC SQL statement text is Unicode (ir/src/sql.rs:770 text_of) and goes to Oracle unchecked (description/src/sql/oracle.rs:401; Java CobolSql same); host variables are checked (description/src/sql.rs:1305, 1326). MF manuals (ED 2.1-12.0 ja/en local): no page on NEC/IBM duplicate codes. No cargo run; nothing executed.

## Result

Read-only; no code, no commits, no tests run (static reading of main 60db0a659).

**Table.** `encoding_rs::SHIFT_JIS`, i.e. WHATWG Shift_JIS. Its decoder is Windows-31J/CP932 (JIS X 0208 + NEC row 13 X'87xx' + NEC-selected IBM X'ED/EE' + IBM X'FA-FC' + user area X'F040-F9FC' as PUA); its encoder skips pointers 8272-8835 (X'ED/EE') and takes the first pointer otherwise, so X'8790'→U+2252→X'81E0', X'ED40'→U+7E8A→X'FA5C', X'EEF9'/X'FA54'→U+FFE2→X'81CA'. `cp932`, `ms932`, `windows-31j` are aliases (core/src/util.rs:106-115). Not strict JIS X 0208. Round trip is not identity for these codes; `encode_with` therefore refuses every char of `ambiguous()` (util.rs:361-385, 390-422).

**MF manuals.** No page on duplicate codes found (searched local ED 2.1-12.0 ja/en for NEC, IBM 拡張, 機種依存, CP932/MS932/Windows-31J: only USAGE/byte-order hits). Pages that bound the topic: SOURCE-ENCODING GUID-8D8BB85B (ANSI/OEM/UTF8/UTF16), RUNTIME-ENCODING GUID-12D27CD2 (conversion of alphanumeric literals); docs/input.md:146-150 already states the refusal.

**Per stage (preserved = original bytes reach the program, or the program is refused; "no" = other bytes silently):**

| Stage | Preserved | Where | Note |
|---|---|---|---|
| Decode | n/a (Unicode, distinction lost by design) | core/src/util.rs:183, 240-261 | Not executed itself. |
| IR literal (VALUE, MOVE, compare, ALL, DBCS G/N via name_with_dbcs) | yes, by refusal | ir/src/lower.rs:2145-2166; ir/src/national.rs:424 | Test only for X'ED40' (cases.rs:5343), none for NEC row 13 X'8790'. |
| Interpreter, native (LLVM), MCS | yes (consume IR bytes) | no re-encoding in interp/native/llvm/mcs src | DISPLAY writes bytes. Screen output is lossy UTF-8 (console/src/lib.rs:89), generic, not specific to duplicates. |
| Java | yes (IR bytes, octal escapes) | java/src/texts.rs:46-61 | |
| WHENEVER ... DO CALL 'lit' | **no** | ir/src/sql.rs:843 `text.into_bytes()` | UTF-8 bytes instead of Shift_JIS, no refusal; any non-ASCII name, ≒ gives E2 89 92. |
| ENTRY 'lit' with MAPNAME | **no** | ir/src/entries.rs:41 `from_utf8_lossy` | Shift_JIS bytes become U+FFFD; generic encoding bug (names: T0261/T0264 area). |
| Currency string length (MF, 32 bytes) | count wrong | semantics/src/build.rs:2023 | On Err falls back to UTF-8 length (≒ counts 3, not 2). Check only. |
| EXEC SQL statement text (literals in it) | **no** | ir/src/sql.rs:770 `text_of`; description/src/sql/oracle.rs:401 (ODPI-C, characters); Java CobolSql/JDBC same | `INSERT INTO T VALUES ('≒')` with X'8790': Pro*COBOL with NLS_LANG=JA16SJIS into a JA16SJIS database keeps X'8790' (GUID-372A5104, no conversion); Cobaltite sends U+2252, stored X'81E0'. Host variables are refused for this (description/src/sql.rs:1305, 1326 as_they_are); the statement text is not. Harmless when the DB charset differs (Oracle converts to U+2252 anyway). Mock answers match on Unicode: both codes match the same answer. |
| CFG/DFD JSON | n/a (Unicode `text`, places point to source) | api/src/types.rs:665, 682 | Two codes give the same JSON text; nothing executed. Indexer keys hash source bytes. |
| `cobaltite format` | yes, by refusal | apps/cobaltite-cli/src/format.rs:115 | Refuses the whole file even when ≒ (X'8790') is only in a comment. |

**Minimal program (all stages):** Shift_JIS source, `--encoding Shift_JIS`, with bytes X'8790' inside the quotes:
`01 W PIC X(2) VALUE '≒'.` → refused at lowering (correct). `EXEC SQL INSERT INTO T VALUES ('≒') END-EXEC.` → executed, sends U+2252 (defect). `EXEC SQL WHENEVER SQLERROR DO CALL 'ｱ' END-EXEC.` → CALL name EF BD B1 instead of B1 (defect).

**Fix proposals:**
1. EXEC SQL text (S, ~1.5 h, Rust + Java mirror): at lowering, if the source encoding is set and the statement text has a char of `ambiguous()` (expose `core::util::is_ambiguous(c, enc)`) or U+FFFD, mark the Sql; at execution refuse like `as_they_are` when the database has the client charset (same message family, GUID-372A5104), else send. Tests: X'8790' and X'ED40' in a statement literal, JA16SJIS same/different DB, Java cross-check.
2. WHENEVER DO CALL literal (XS, 20 min): use `self.bytes_of(&text, &name)` at ir/src/sql.rs:843; test with ｱ and with X'ED40' (refused).
3. ENTRY + MAPNAME (XS, 20 min, or fold into T0261/T0264): decode with the source encoding and re-encode via bytes_of, not from_utf8_lossy; check calls.rs `changed_by_mapname` likewise.
4. Currency length (XS, 10 min): use `encoded_length` per char (all duplicates are 2 bytes in Shift_JIS) instead of falling back to UTF-8 length.
5. Test gap (XS, 10 min): add X'8790' (NEC row 13 vs JIS X 0208) beside X'ED40' in `literals_in_the_encoding_of_the_source`.
6. Optional (M): `cobaltite format` keeping bytes of ambiguous chars in comments/literals by position instead of refusing the file; JSON `text` could carry the source bytes in hex when not round-trippable (XS doc note in docs/json.md otherwise).

## Notes for others
- 2026-12-23 05:41 pm: closed. Fixes 1-3,5 -> T0274; fix 4 (currency length build.rs:2023) -> T0263; literals keeping their bytes -> T0273.
