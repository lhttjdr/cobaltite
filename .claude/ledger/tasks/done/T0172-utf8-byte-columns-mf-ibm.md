---
id: T0172
title: "MF/IBM/GC with UTF-8 sources: are columns bytes? (today Koopa widths, a line crossing 72 in bytes runs silently)"
owner: manual-researcher
priority: high
size: M
estimate_h: 1
actual_min: 33
progress: 100
started: 2026-12-22 05:54
state: merged
worktree:
branch:
depends: [T0169]
claims: []
evidence: [VC 12.0 en qEqyn_rdUHZxTI1S~ofKyA, UlZubuEfG3a7MzmmzMWEYg, OBGYGeKWSP4ZyaeXvNcpBQ; VC/ED 3.0-11 ja HRLHLHINTR01U008; SE 4.0 SP2 lhintr.htm; IBM SC27-8713-03 p. 809, SC27-8714-03 p. 353, SC28-3117-01 p. 648, SC28-3118-01 p. 201/205; cobc 3.2 measured]
commits: []
updated: 2026-12-22 06:27
---

## Brief

Found in the T0169 review (tasks/T0169-straddle-unknown-bytes.md Log 05:45): the MF glossary and IBM SC27-8713-03 p. 809 point to byte columns for UTF-8 sources too, but Cobaltite counts Koopa widths for UTF-8 in MF/IBM/GC (`Dialect::counts_bytes` only for non-UTF-8 encodings, T0157). A UTF-8 line whose bytes cross column 72 runs without a message. Research first (MF per version, IBM, cobc 3.2 for GC with -std values), record in evidence.md; then an implementation task (runtime-engineer: cobaltite-cobol program_area/util, formatter, LSP) is split off with the decision. Note the earlier user decision: Pro*COBOL 11.1+ UTF-8 non-ASCII is refused everywhere — keep it. Start after T0169 is merged (same files).

## Time
- 2026-12-22 05:54 → 06:27 manual-researcher (33 min)

## Log
- 2026-12-22 05:54 manual-researcher: started; reading T0169 MF search extension

- 2026-12-22 06:10 manual-researcher: cobc 3.2 measured (-std=default/mf/ibm, fixed and -fformat=variable, UTF-8): bytes in every case; 72|73 split keeps the lead byte silently, 6|7 and 7|8 splits give invalid indicator. MF VC 12 en SOURCE-ENCODING/RUNTIME-ENCODING/Unicode Support/cobutf8 pages fetched: silent on columns; free format 256 bytes in UTF8 (VC 11/12 en, ja 3.0-11). Progress 40% (GC done, MF partly, IBM open).

- 2026-12-22 06:27 manual-researcher: IBM: Enterprise COBOL z/OS source is EBCDIC only (SC27-8714-03 p. 353); COBOL for Linux on x86 1.2 (UTF-8 locale allowed, SC28-3118-01 p. 201/205) defines column as a byte position (SC28-3117-01 p. 648). MF older versions checked (SE 4.0 SP2, ED 2.1). 6 pages saved to reference/ (README rows, SHA256SUMS lines). Result written; state review. Progress 100% (brief: MF per version, IBM, cobc -std values, decision, brief).

## Result

2026-12-22, manual-researcher, research only (no code, no docs edited; evidence.md entry below is to be copied in by the implementer, en/zh/ja). No vendor compiler run; libcob not read.

### Conclusion

With UTF-8 sources, MF, IBM and GC count source columns in **bytes** (of UTF-8), not characters and not display widths. A UTF-8 character whose bytes cross 6|7, 7|8 or 72|73 is a split character, the same case as a split DBCS code.

- GC (cobc 3.2, measured, -std=default, mf, ibm; fixed and -fformat=variable): bytes in every case. Evidence for GC only.
- MF: no page states the unit for fixed-format columns of a UTF-8 source. Every page that gives a unit for a source line gives bytes, one of them explicitly for UTF-8 (free format, "256 bytes of source when represented in UTF8 encoding", VC/ED 3.0 to 12.0). Taken together with the glossary (column = character position = storage of one USAGE DISPLAY character) this is the same grade of evidence on which T0157 chose bytes for Shift_JIS/EUC. Indirect, stated as such.
- IBM: Enterprise COBOL for z/OS has no UTF-8 source (CODEPAGE must be an EBCDIC CCSID). IBM's own UTF-8 source compiler, COBOL for Linux on x86 1.2, compiles in the code page of the locale (UTF-8 allowed) and defines a column as "a byte position" in its glossary: direct.
- Pro*COBOL: unchanged, UTF-8 non-ASCII stays refused (user decision; Programmer's Guide 11.1+ "does not support source code written with Unicode").

### Evidence

Micro Focus (per version):
- SE 4.0 SP2 (`server-express-4.0-sp2/lhintr.htm`, Free Format): "restricts the maximum length of a source line to 250 single-byte or 125 double-byte characters". UTF-8 appears in SE 4.0 SP2 only in XML samples and the reserved-word list `lhares01.htm`; no UTF-8 source support documented (same in SE 5.1, NX 5.1 WS1). Bytes of the locale encoding.
- ED 2.1 en (`HRLHLHINTR01U008`): the same 250/125 sentence; no UTF8 sentence.
- VC 3.0 ja to 11.0 ja and ED 3.0 ja to 11.0 ja (`HRLHLHINTR01U008`, all 18 local copies): 「固定の右マージンはないが、この実装では実際上、UTF8 符号化で表現されている場合は、ソース行の最大長がソースの 256 バイトに制限される。」
- VC 11.0 en (`XXEVosWDQ2d60fSqs5d3mw`) and VC 12.0 en (`qEqyn_rdUHZxTI1S~ofKyA`), Free Format: "There is no fixed right margin, though for practical purposes this implementation restricts the maximum length of a source line to 256 bytes of source when represented in UTF8 encoding."
- VC 11.0 en (`ErOIdWdzdhiEX9h8JCbgXw`), VC 12.0 en (`OBGYGeKWSP4ZyaeXvNcpBQ`), Variable Format: "250 single-byte or 125 double-byte characters" (also HRLHLHINTR01U999, ED 2.1 / VC 11 ja).
- VC 12.0 en Glossary (`UlZubuEfG3a7MzmmzMWEYg`): "column: A character position within a print line or a screen line"; "character position: The amount of physical storage required to store a single standard data format character described as USAGE IS DISPLAY"; "free format source: ... up to 250 bytes of characters"; "fixed format source: ... 80 characters". (OC 4.1 `lrglos.htm`, VC 11 ja `HRLHLHGLOS01` the same, cited in T0154.)
- VC 12.0 en Fixed Format (`_TBm1Hdg69jDh9cV7lKJOA`): "A COBOL source record can extend up to a maximum of 80 columns in length. The contents of columns 73 to 80 are ignored". No unit.
- SOURCE-ENCODING (VC 11.0 ja `GUID-8D8BB85B-BE9B-40A0-8BB9-11DFB177CA49`; VC 12.0 en `eY4vVVGe4sV0CftO_viVtA`): values ANSI, OEM, UTF8, UTF16, UTF16P; "SOURCE-ENCODING can be overridden if the source file includes a Unicode byte order mark (BOM) for UTF-8, UTF-16, portable or native." Silent on columns. In the web search index from VC 3.0 (VS2017) on; microfocus.com URLs now redirect to opentext 404, not in the Wayback Machine.
- COBOL for VS Code, Writing Code Efficiently (`GUID-07A6E876-A375-4BCF-922A-207738843630`): "When utf8bom is set, the Compiler will recognise the file encoding as UTF8." (UTF-8 sources are a supported input.)
- DBCS: the programmer must keep the two bytes of a DBCS code from being split (VC 11 ja `HRLHLHDBCS01S015`), cited in T0169: the closest MF rule for a split character; nothing on a split UTF-8 sequence.

IBM:
- Enterprise COBOL for z/OS 6.4 Language Reference, SC27-8713-03, Glossary p. 809: "column: A byte position within a print line or within a reference format line. ... A column holds one single-byte character." Chapter 6 p. 55: "Reference format consists of the following areas in a 72-character line."
- Enterprise COBOL for z/OS 6.4 Programming Guide, SC27-8714-03, CODEPAGE, p. 353: "ccsid must be an integer that represents a valid CCSID for an EBCDIC code page." and basic COBOL characters are always interpreted as code page 1140. So no UTF-8 source on z/OS; a UTF-8 file is a converted copy, whose DBCS (SO/SI dropped, 2 bytes -> 3) matches neither UTF-8 bytes nor characters of the host line. The PG has no sentence on ASCII/UTF-8 source files.
- IBM COBOL for Linux on x86 1.2 Language Reference, SC28-3117-01 (May 2026), Glossary p. 648: same "column: A byte position ..." sentence; Chapter 6 p. 45: fixed source format "72-character line", extended source format "252-character line"; p. 37: comments can contain "any single-byte or multibyte character from the code page in effect for compilation"; national literal: "If the source content of the literal contains one or more multibyte characters, the maximum length is limited by the available space in Area B of a single source line"; multibyte words and literals cannot be continued.
- IBM COBOL for Linux on x86 1.2 Programming Guide, SC28-3118-01, p. 201: "The code page that is used for compilation is based on the locale setting at compile time."; Table 20 p. 205: locale "any", ASCII-based code page "utf-8".
- Context only (editor, not compiler): IBM LPEX useSourceColumns (Eclipse CDT 0.5.0 docs): "By default, column-related editor settings are in terms of Unicode characters. The useSourceColumns parameter changes this to bytes for DBCS/MBCS ... source character encodings, in order to better emulate the editing of host files in their native environment."

GnuCOBOL, cobc 3.2.0 (MSYS2 ucrt64), measured 2026-12-22:
- Setup: `PATH=/c/DevKit/msys64/ucrt64/bin:$PATH COB_CONFIG_DIR=C:/DevKit/msys64/ucrt64/share/gnucobol/config cobc -x -std=<default|mf|ibm> [-fformat=variable] -o p.exe p.cbl && ./p.exe | od -An -tx1`. Sources UTF-8 without BOM, generated in the scratchpad (not kept). Results identical for all three -std:

| Case (UTF-8 source, fixed unless noted) | By characters | By bytes | cobc 3.2 |
| --- | --- | --- | --- |
| `DISPLAY 'éééééé'` padded so `'B'` is in chars 68-70 | shows `B` | `'B'` at 74-76, ignored | prints `éééééé` only (no 42): bytes |
| same with `'eeeeee'` (ASCII control) | shows `B` | shows `B` | prints `eeeeeeB` |
| `DISPLAY 'ああ'` + `'B'` at chars 68-70 | fine | `'B` from 72 on: open literal | error "continuation character expected": bytes |
| 8 x あ, `'B'` at chars 60-62 (Koopa width puts it at 68-70, bytes at 76) | shows `B` (chars and widths) | ignored | `B` not shown: bytes, not widths |
| `12345あ` (あ bytes 6-8: across 6|7 and 7|8) | indicator ' ' valid | indicator X'81' | "invalid indicator at column 7" |
| `12345é` (é bytes 6-7: across 6|7) | indicator ' ' valid | indicator X'A9' | "invalid indicator at column 7" |
| `123456é` (é bytes 7-8: across 7|8) | indicator é invalid | indicator X'C3' | "invalid indicator at column 7" |
| literal to col 71, é at char 72 = bytes 72-73, continued `-    'YZ'` | literal ends `é` | literal ends X'C3' | compiles, output ends `c3 59 5a`: lone lead byte, silently |
| same with あ at bytes 72-74 | literal ends `あ` | literal ends X'E3' | compiles, output ends `e3 59 5a`, silently |
| literal to 70, あ at char 71 (bytes 71-73), quote at char 72 (byte 74) | closed | open | error "continuation character expected" |
| `*` comment line with é across 72 | comment | comment | compiles, nothing displayed |
| -fformat=variable, `'B'` at chars 246-248, 6 x é before | shows `B` | ignored (past 250) | prints `éééééé` only: bytes |

### Searched without a result (for evidence.md, 2026-12-22)

- Local `reference/micro-focus/`: VC 11.0 ja all pages with UTF-8 x (桁, カラム, 列位置, 文字位置, 72, ソース行, ソース プログラム): only false hits (literals, directives, SQL, `HRCDRHCDIR0X` $SET by column 72 without unit, `GUID-03D75585` UTF-8 定数). VC 11.0 en / 12.0 en: "right margin", SOURCE-ENCODING, "UTF-8 source": only the pages above. SE 4.0 SP2, SE 5.1, NX 5.1 WS1: UTF-8 only in XML samples and lhares01.htm. SOURCE-ENCODING not in the local copies of ED 2.1 en/ja, 2.2 ja, 2.3 ja, 3.0 ja, VC 2.0 en, 3.0 en/ja, 5.0 en (partial mirrors).
- docs.rocketsoftware.com (khub map kqSEc7PNreRDjTSXypD2pg, VC 12.0 Eclipse Windows): SOURCE-ENCODING `eY4vVVGe4sV0CftO_viVtA`, RUNTIME-ENCODING `u0hIaEMU1nBpGX6YmomW3A`, Unicode Support `dFfHA2nJK4vtE80sl2838g`, cobutf8 `zUfW~ByOd16aGFjVldmQPg`, COBOL and character encoding `nM6RujG6IaVkbN5jmUBHKA`, UNIX/Windows character encoding `Dj5kZykmzhZniJbLUh9saQ`/`K0LZTqpwRuHNAfI1Ls6iZw`: all 200, all silent on source columns.
- docs-be.rocketsoftware.com bundle visualcobol_dg4_80_html: UTF-8 Data `GUID-ED574236-40D7-4D2E-8BD7-E36DC883E54C` 200 (data items only); "Specifying character encoding" `GUID-B456C3FA-E471-4D9F-94BA-FB98E7737669`: 404 in bundles 80/90/100, cabs.microfocus.com vc90 404.
- microfocus.com/documentation/visual-cobol/{VC22/VS2013,VC23/VS2015,VC24/VS2017,VC30/VS2017,VC40/VS2017}/GUID-8D8BB85B...: redirect to opentext.com 404; Wayback Machine: no snapshot of the VC22/VC23/VC30 URLs.
- Web searches: "Visual COBOL UTF-8 source file fixed format column 72 bytes characters SOURCE-ENCODING"; "Micro Focus COBOL UTF-8 ソース 固定形式 72 桁 バイト 全角"; "Visual COBOL Eclipse COBOL editor margins column double-byte characters bytes ruler DBCS source"; "\"COBOL for Linux on x86\" source file UTF-8 encoding column 72 bytes": no page on UTF-8 fixed-format columns beyond the above (editor margin pages, Fujitsu/Hitachi manuals, gcobol docs).
- IBM Enterprise COBOL 6.4 PG SC27-8714-03 (local PDF): UTF-8 x source/column/compil, ASCII x source/compil/tag, "source ... EBCDIC": only CODEPAGE p. 353.
- ibm.com/docs SS7FZ2_1.2.0 pdf: curl 403, read by web fetch (saved).

### Pages saved (main checkout, uncommitted; README rows and SHA256SUMS lines added)

- `reference/ibm/cobol-linux-x86-1.2-language-reference-sc28-3117-01.pdf`
- `reference/ibm/cobol-linux-x86-1.2-programming-guide-sc28-3118-01.pdf`
- `reference/ibm/t0172/lpex-useSourceColumns-rlpusesc.htm`
- `reference/micro-focus/t0172/vc12-en-SOURCE-ENCODING-eY4vVVGe4sV0CftO_viVtA.html`, `vc12-en-RUNTIME-ENCODING-u0hIaEMU1nBpGX6YmomW3A.html`
- `reference/micro-focus/t0172/vscode-cobol-GUID-07A6E876.html`

### Proposed decision per dialect

| Dialect | UTF-8 source columns | Split character across 6|7, 7|8, 72|73 | Basis |
| --- | --- | --- | --- |
| GC | bytes | refuse (cobc: invalid indicator at 6|7/7|8; silent lone lead byte at 72|73, which Cobaltite should not imitate: "refuse unknown") | cobc 3.2 measured |
| MF (VC/ED 3.0+, SOURCE-ENCODING UTF8 or BOM) | bytes | refuse (like a split DBCS code, HRLHLHDBCS01S015) | qEqyn_rdUHZxTI1S~ofKyA / HRLHLHINTR01U008 (256 bytes in UTF8), UlZubuEfG3a7MzmmzMWEYg glossary, OBGYGeKWSP4ZyaeXvNcpBQ; indirect for fixed columns |
| MF before 3.0 (SE 4.0 SP2, NX, ED 2.x) | bytes (no UTF-8 source support; read as locale bytes) | refuse | SE 4.0 SP2 lhintr.htm, ED 2.1 HRLHLHINTR01U008 |
| IBM | bytes | refuse (multibyte words/literals cannot be continued, SC28-3117-01) | SC28-3117-01 p. 648, SC28-3118-01 p. 201/205; SC27-8713-03 p. 809 |
| Pro*COBOL (any host dialect) | unchanged: UTF-8 non-ASCII refused | unchanged | Programmer's Guide 11.1+ (evidence.md#procobol-multibyte-columns) |
| Others (ILE, ACU, RM, ...) | unchanged: Koopa widths | Cobaltite convention (T0169) | not searched here |

### Implementation brief (runtime-engineer; after T0169 is merged, same files)

1. `crates/cobaltite-cobol/src/util.rs`: `byte_encoding()` returns the encoding also when it is UTF-8 (or a new `column_encoding(bytes: bool)` that yields `Some("utf-8")` for a UTF-8 source when the dialect counts bytes); `source_columns` then gives `encoded_length(c, utf-8)` = 1..4. U+FFFD from invalid UTF-8 keeps the "unknown bytes" refusal of T0169. Update the doc comments (they now say "A source in UTF-8 keeps the columns of Koopa").
2. `crates/cobaltite-cobol/src/sources/program_area.rs`: `with_byte_columns(true)` must set the encoding for UTF-8 too; `check_columns` then flags UTF-8 sequences across 6|7, 7|8, 72|73 (and variable 6|7, 7|8; 250 not an area end). Messages cite per dialect: GC cobc 3.2; MF qEqyn_rdUHZxTI1S~ofKyA + HRLHLHDBCS01S015; IBM SC28-3117-01 p. 648.
3. `crates/cobaltite-grammars/src/dialects.rs` `counts_bytes` doc comment: drop "other than UTF-8", add the pages above; the Pro*COBOL branch must keep its UTF-8 refusal (crates/cobaltite-rules/src/oracle.rs:293 path), so check that a Pro*COBOL dialect with UTF-8 non-ASCII still gets exactly one refusal (T0169 `precompiler_refused_lines`).
4. `apps/cobaltite-cli/src/format.rs` (layout, ~1165): uses `byte_encoding()`: follows automatically; check `--renumber` and area alignment keep byte columns for UTF-8 (columns 73-80 placement).
5. `apps/cobaltite-lsp/src/text.rs:61`: LSP positions are UTF-16 units anyway; the source columns for diagnostics/semantic areas must follow the same rule (the T0168 byte-column work).
6. `crates/cobaltite-ir/src/lower.rs:2081`, `crates/cobaltite-backend/src/parser.rs:107`, `crates/cobaltite-parser/src/tokens.rs:119`: they filter out UTF-8 too; make them use the same helper.
7. Risks: Koopa grammar tests and golden files run with no dialect, so they keep Koopa widths; `crates/cobaltite-parser/tests/issues.rs` github_30 (U+3000 across 7|8) runs with which dialect? Check: with MF/IBM/GC it becomes bytes (U+3000 = 3 bytes). Real MF Japanese programs in UTF-8 with full-width text in comment lines are unaffected (72 not checked in `*` lines); in program text a line that fits 72 characters but not 72 bytes will now be refused or cut, which is what the compilers do.
8. Docs (en/zh/ja): input.md encoding section, compatibility.md row (UTF-8 source columns: GC ✔ measured, IBM ✔, MF ◐ indirect with reason), evidence.md new anchor `utf8-source-columns` with the search record above.

### Tests that should pin it (each names its page)

- `apps/cobaltite-cli/tests/input.rs` `utf8_columns_count_bytes_gc` (cobc 3.2 measured): `'éééééé'` + `'B'` at chars 68-70 displays `éééééé`; ASCII control displays `eeeeeeB`; -fformat=variable at 250.
- `utf8_columns_count_bytes_mf` (qEqyn_rdUHZxTI1S~ofKyA, HRLHLHINTR01U008, UlZubuEfG3a7MzmmzMWEYg): same program under MF.
- `utf8_columns_count_bytes_ibm` (SC28-3117-01 p. 648, SC28-3118-01 p. 201): same under IBM.
- `utf8_character_across_an_area_is_refused` for 6|7 (`12345é`), 7|8 (`123456é`), 72|73 (é at byte 72) in MF/IBM/GC, citing HRLHLHDBCS01S015 / SC28-3117-01 / cobc; comment line `*` with é across 72 accepted.
- `utf8_display_width_is_not_a_column` (8 x あ, `'B'` at chars 60-62: not shown under MF/IBM/GC).
- `pro_cobol_utf8_non_ascii_still_refused_once` (Programmer's Guide 11.1 B28428-03 4-30).
- `apps/cobaltite-cli/tests/format.rs` `columns_are_bytes_of_utf8_where_the_dialect_counts_bytes`.
- `crates/cobaltite-grammars` `columns_count_bytes_by_dialect`: add UTF-8 cases.

## Notes for others

## PM decision 2026-12-22

Per-dialect decision in Result approved: with UTF-8 sources MF, IBM and GC count fixed/variable columns in bytes; a UTF-8 character split at 6|7, 7|8, 72|73 is refused (GC too, although cobc keeps the lone byte at 72|73: a broken UTF-8 byte is not executed); MF stays ◐ (indirect evidence); Pro*COBOL keeps its refusal. Reference registration saved as tasks/T0172-reference-registration.patch (main restored). Implementation: T0175. Research task closed (no branch).
