---
id: T0207
title: Research - MF NCHAR"2" (downstream production cobol.dir), which operations need the SBCS->DBCS table, and the table itself
owner: manual-researcher
priority: high (downstream production, 2026-12-22)
size: S
estimate_h: 0.75
actual_min: 21
progress: 100
state: merged
worktree: none
branch: none
depends: []
claims: []
evidence: downstream production $COBDIR/etc/cobol.dir (user screenshot 2026-12-22 14:13) = CURRENCY-SIGN"92" and NCHAR"2". Cobaltite refuses: 'not supported: the option NCHAR"2", as with it MOVE turns characters of one byte into those of two bytes which match them, and no manual has that table (HRLHLHEDBC01, HRLHLHEDBC0Y; HRCDRHCDIR8V, 4J)'. So every program is refused. NCHAR and DBCS are exclusive (HRCDRHCDIR4J): T0190's DBCS default conflict does not apply to this user. T0190 noted the NCHAR MOVE conversion table was not found.
commits: []
updated: 2026-12-22
---
## Brief
(1) What NCHAR"2" (vs "1") means: PIC N / N"..." / NC"..." semantics, VALUE, MOVE, comparison, STRING/INSPECT, padding (full-width space), Japanese chapter rules (the relaxed rules downstream relies on). (2) Exactly which operations need the one-byte -> two-byte conversion (MOVE alphanumeric -> national? comparisons? VALUE with alphanumeric literal?) and which do not, so the refusal can move from the whole option to only those statements. (3) Search hard for the conversion table: Japanese VC/ED/SE/NE manuals at amc.rocketsoftware.co.jp (日本語機能, NCHAR, 半角/全角変換), older MF Japanese editions, KB, Wayback, third-party (Qiita, blogs); also whether it is "the code page's standard mapping" (e.g. JIS X 0208 full-width forms for ASCII 0x20-0x7E, half-width katakana) stated anywhere. (4) CURRENCY-SIGN"92" (0x5C, yen in Shift-JIS) — confirm it is valid and what it does. Propose exact behaviour and tests with page IDs. Record searches. No code, no EC2.
## Time
- 2026-12-22 14:21 → 14:42 manual-researcher (21 min)
## Log
- 2026-12-22 14:21 manual-researcher: started; reading refusal site, reference/micro-focus NCHAR pages
- 2026-12-22 14:28 manual-researcher: NCHAR chapter read in VC 11.0 ja (HRLHLHEDBC01..11), VC 12.0 en, NE 5.1 WP1 en, SE 5.0 ja, OC 4.1 en; NCHAR"1"/"2" difference found in OC 4.1 cyadir (spaces only + DBSPACE); figurative-constant value table only up to NE/SE 5.1 (lhedbc01.htm)
- 2026-12-22 14:36 manual-researcher: web (6 searches), Wayback NE 3.1 atedbc.htm (1996, same text), Rocket white papers 059/074 (locale-dependent DBCS space); no table anywhere; manual's SJIS "/" x"851E" is a typo (EUC x"A1BF" = SJIS x"815E"); Wayback CDX offline 14:40
- 2026-12-22 14:42 manual-researcher: Result + evidence draft written; progress 100 (all 4 brief questions answered with pages); state review
## Result
Conclusion: NCHAR"2" need not refuse the whole program. The table of "equivalent double-byte characters" is in no manual of any edition (1996 to 12.0, en and ja), but only two operations use it: (a) a MOVE whose sender is alphanumeric or alphabetic and whose receiver is NCHAR or NCHAR-EDITED, and (b) ACCEPT formats 4 and 5 (screen) into NCHAR. Everything else in the NCHAR chapter is a byte copy or uses values the manuals give. The refusal can move to those statements, and within (a) to run time: when the sender holds an SBCS byte other than space. SBCS spaces have a documented rule.

1. What NCHAR"2" means, and how it differs from "1"
   - NCHAR enables the "Micro Focus Extensions for Double-Byte Character Support" (PIC N, Japanese names). NCHAR = NCHAR"2". JAPANESE is a synonym. NCHAR and DBCS are mutually exclusive. Default NONCHAR. Pages: VC 11.0 ja `HRCDRHCDIR4J` (also VC 5.0/8.0 ja, SE 4.0 SP2 cyadir.htm ja); JAPANESE `HRCDRHCDIR8V`.
   - "1": "Compatibility with previous versions of Nihongo Micro Focus products". "2": "Enhanced PIC N support. This setting enables the DBSPACE directive." (Object COBOL 4.1 en, cyadir.htm, NCHAR; same in VC 11.0 ja `HRCDRHCDIR4J`).
   - The only other stated difference is space expansion: "When a PIC X is moved to a PIC N, with NCHAR"2", a space (x"20") is expanded to one double-byte space, and so x"2020" is expanded to two double-byte spaces. With NCHAR"1", x"2020" is expanded to one double-byte space." (OC 4.1 cyadir.htm; ja `HRCDRHCDIR4J`: 「NCHAR"2" を指定して PIC X を PIC N に変更すると、空白文字 (x"20") は 2 バイトの空白文字に拡張されます…」).
   - DBSPACE (`HRCDRHCDIR2J`): "COBOL370、NCHAR"2"、SAA、VSC2"2" または VSC2"3" により、DBSPACE が設定されます"; with DBSPACE the DBCS space is the one the system supplies, with NODBSPACE it is x"2020". COBOL 4.0.5 DG/UX changes.html: "PIC N support and the DB space value are now affected by the NCHAR(2) and DBSPACE directives. The default is NCHAR(2) DBSPACE. For compatibility with previous products use NCHAR(1) NODBSPACE."
   - The system's DBCS space is x"8140" in Shift-JIS and x"A1A1" in EUC (PICTURE (DBCS) NCHAR chapter, VC 11.0 ja `HRLHLHEDBC0N`, VC 12.0 en `NNUmctJq0hwcAD5_DVBjig`). Which one is used depends on the run-time locale: Rocket white paper MFWPV3-2402-00MFB (Feb 2024) "UTF-8 標準の Linux 上での COBOL の活用手法", p. 4: under a UTF-8 locale 「全角スペース(X'8140') ではなく半角スペースが出力されています」, under SJIS 「全角スペース X'8140' が出力されています」 (a PIC G sample, but the same DBSPACE). So Cobaltite needs the code set (its `DoubleByteCode`, Shift JIS or EUC) declared; under a UTF-8 locale the white paper says the double-byte support does not work → refuse.

2. Rules per construct (NCHAR chapter; VC 11.0 ja page IDs, VC 12.0 en IDs where the file is here)
   - Class: a PIC with N is class NCHAR (`HRLHLHEDBC0O`, en `5clVMylXlJSN2WGoEwvbtQ`); all-N = NCHAR, N with B / 0 = NCHAR-EDITED; each position is 2 bytes; reference modification counts DBCS characters (NE 5.1 WP1 en lhedbc01.htm "NCHAR Data Items"). Possible conflict: NSYMBOL"DBCS" default makes PIC N without USAGE DISPLAY-1 (`HRCDRHCDIR8A`); the NCHAR chapter is specific to NCHAR and should win (DBCS is exclusive with NCHAR).
   - Initial value without VALUE: "data items of class NCHAR initially contain SBCS spaces" (NE 5.1 WP1 en lhedbc01.htm "Spaces"; NE 3.1 atedbc.htm 5.6; SE 5.0 ja lhedbc01.htm). No table.
   - NCHAR literal: a quoted string of DBCS characters only; a quoted string mixing SBCS and DBCS is a mixed literal, "of category alphanumeric, not NCHAR"; its spaces are SBCS (NE 5.1 WP1 en lhedbc01.htm "NCHAR Literals", "Mixed Literals"). VC dropped these sections and links to the DBCS chapter literal pages (`HRLHLHEDBC01S010` → `HRLHLHDBCS01S012/13/15`, `U777`).
   - VALUE: on an NCHAR item the literal must be an NCHAR literal (`HRLHLHEDBC0P`, en `ebYYDrCQSfiNSvRyfiWcTQ`). So `PIC N VALUE 'ABC'` is a compile-time error, not a conversion → refuse statically with that page; no table needed.
   - Figurative constants where only an NCHAR literal is allowed are NCHAR literals: ZERO x"824F"/x"A3B0", SPACE x"8140"/x"A1A1" (footnote: DBSPACE), HIGH-VALUE x"FFFF", LOW-VALUE x"0000", QUOTE x"818D"/x"A1ED" (footnote: "affected by APOST", APOST value not given) (NE 5.1 WP1 en lhedbc01.htm and SE 5.1 WP2 lhedbc01.htm "Figurative Constant Values"; SE 5.0 ja lhedbc01.htm 表意定数の値). Latest edition with the table is NE 5.1 WP1 / SE 5.1 WP2; VC has no NCHAR-specific figurative-constant page (later silent, so the 5.1 text stands). QUOTE under APOST → refuse.
   - Condition-names: an NCHAR literal in a condition-name on a non-NCHAR item is taken as an SBCS literal (`HRLHLHEDBC0S`, en `iJ1l9JdhIrosjB8MfCSypA`). Bytes unchanged.
   - Relation conditions: "No conversion of data, editing or de-editing takes place"; binary order; unequal lengths: the shorter is padded with DBCS spaces (`HRLHLHEDBC0T`, en `H4c3EanP5MVprt9TGuFzvA`). No table. Equal-length comparisons of NCHAR with alphanumeric are byte compares; unequal-length NCHAR vs alphanumeric: the page speaks only of DBCS operands → refuse that case (or pad with DBCS space if the PM reads the page as covering it).
   - Class condition IS JAPANESE: true when only DBCS characters or half-width katakana (`HRLHLHEDBC0U`; SE 5.0 ja: or all spaces). Needs the code set's lead/trail ranges, not the conversion table.
   - INSPECT, STRING, UNSTRING: if any operand is NCHAR all must be NCHAR (syntax rule), counts/pointers in DBCS characters (`HRLHLHEDBC0X`, `HRLHLHEDBC10`, `HRLHLHEDBC11`; en `hlnx_y_UcXUx7YJ_MLiAcA`, `RwWh9iJf73hMmMiR3_pErQ`, `gRZamOKQ0KTFTI19a1rPsg`). No conversion. Mixing is allowed only with OLDSTRMIX, whose page warns of "unexpected results or DBCS data corruption" (`HRCDRHCDIR4S`) → refuse OLDSTRMIX mixing.
   - INITIALIZE: adds the NCHAR/JAPANESE category option (`HRLHLHEDBC0W`, en `HTcIlj4l1q37~UKBv~XVNg`); NCHAR items get SPACE = DBCS space. No table.
   - SEARCH format 1: index in DBCS characters (`HRLHLHEDBC0Z`).
   - NCHAR-EDITED: B = DBCS space, 0 = x"824F"/x"A3B0", / = x"851E" (Shift-JIS, as printed) / x"A1BF" (EUC) (`HRLHLHEDBC0N`, en `NNUmctJq0hwcAD5_DVBjig`, NE 5.1 WP1 lhedbc0n.htm, SE 5.0 ja). x"851E" is not a valid Shift-JIS pair (trail byte 0x1E); the EUC value A1BF is JIS X 0208 row 1 cell 31, whose Shift-JIS form is x"815E". Every edition prints 851E. Proposal: refuse "/" insertion under Shift-JIS with this explanation (or, as a PM decision, use 815E derived from the EUC value; that is an inference, not a manual value). B and 0 are exact.
   - MOVE (`HRLHLHEDBC0Y`, VC 12.0 en `Q8RXrxa5yNKHQxz9qmk9Ng`, SE 5.0 ja lhedbc01.htm): NCHAR → alphanumeric: bytes unchanged, padded with SBCS spaces (G2). NCHAR → NCHAR: bytes unchanged, padded with DBCS spaces (G3). JUSTIFIED NCHAR receiver needs an NCHAR sender (S2), right-aligned, DBCS-space padded (G5). NCHAR-EDITED as sender is not allowed (S1). Alphanumeric/alphabetic → NCHAR (G1) and → NCHAR-EDITED (G4): "the single-byte characters in the source are converted into the equivalent double-byte characters in the target. DBCS characters in the source are moved unchanged", padded with DBCS spaces. Only G1/G4 need the table.
   - ACCEPT (`HRLHLHEDBC0V`, en `vJBlJeqWD3bWSe0iOpkdhQ`): format 1: "SBCS data is not converted to DBCS data" (byte copy; NCHAR-EDITED: no validation). Formats 4 and 5: "single-byte characters are converted to their double-byte equivalent" → table needed.

3. The conversion table: not found. Partial pairs the manuals do give (all from editing symbols and figurative constants, not from the MOVE rule): space → DBCS space (x"8140"/x"A1A1", or x"2020" with NODBSPACE); "0" → x"824F"/x"A3B0"; "/" → x"A1BF" (EUC; SJIS printed wrongly); quotation mark → x"818D"/x"A1ED" (″, double prime). The last one shows that the MF "equivalent" is not a Unicode fullwidth mapping (U+FF02 is not in JIS X 0208), so a standard mapping cannot be assumed: "\" (0x5C, yen in JIS-Roman) could be ￥ (1-79) or ＼ (1-32), "~" could be ￣ or ～, half-width katakana (0xA1-0xDF) could map to full-width katakana with or without combining dakuten. The DBCS chapter only says "In some countries the DBCS character codes also include codes for many of these characters" (Roman Script in DBCS, `HRLHLHDBCS01U003`, en `WeaAU78zqJdU3YG9caeVuA`). No page says the table is the code page's standard mapping.

4. CURRENCY-SIGN"92": valid. The parameter is the "ANSI(Windows) または ASCII(UNIX) 文字コード (10 進数)", default "36" ("$"); it must not be a valid PICTURE symbol (VC 11.0 ja `HRCDRHCDIR2B`). 92 = x"5C", "\" in ASCII, displayed as ¥ in Shift-JIS (JIS-Roman). Not a PICTURE symbol, so allowed. Cobaltite already accepts it (options.rs CURRENCYSIGN: any code 33..126 → Effect::Currency). The PICTURE then uses "\" as the currency symbol and the edited data holds byte x"5C". No conversion concerns. NCHAR literal is not allowed as CURRENCY SIGN literal (`HRLHLHEDBC0J`) - irrelevant to the directive.

Proposed behaviour (Cobaltite)
- Accept NCHAR"2" (and NCHAR, JAPANESE"2") as an option: DBSPACE on; code set from the declared encoding (Shift JIS or EUC); refuse NCHAR together with DBCS (HRCDRHCDIR4J); refuse with a UTF-8 run-time encoding (white paper MFWPV3-2402-00MFB p. 4).
- Execute: NCHAR items (2 bytes per position, initial SBCS spaces), NCHAR literals, figurative constants (except QUOTE under APOST), NCHAR→alphanumeric and NCHAR→NCHAR MOVE, JUSTIFIED, comparisons of equal length or both NCHAR, INSPECT/STRING/UNSTRING/SEARCH/INITIALIZE with NCHAR operands counting DBCS characters, NCHAR-EDITED with B and 0, ACCEPT format 1, IS JAPANESE.
- MOVE alphanumeric/alphabetic → NCHAR or NCHAR-EDITED: walk the sender by the code set (DBCS pairs copied unchanged, SBCS x"20" → one DBCS space under NCHAR"2"); any other SBCS byte (letters, digits, symbols, half-width katakana) → refuse at run time with the pages (HRLHLHEDBC0Y "equivalent double-byte characters", no table in any edition; HRCDRHCDIR4J for spaces). A literal sender can be refused at compile time. A group sender: the note of the MOVE table says class alphanumeric illustrates "single-byte or group data items", so group → NCHAR follows G1 as well (same refusal rule). An odd trailing lead byte in the sender: no page → refuse.
- NCHAR"1": x"2020" → one DBCS space, NODBSPACE unless given (DBCS space = x"2020"); a lone x"20" or odd count: no page → refuse. Lower priority (downstream uses "2").
- Refuse statically: VALUE with a non-NCHAR literal on NCHAR (HRLHLHEDBC0P), NCHAR-EDITED sender, JUSTIFIED receiver with a non-NCHAR sender, mixed INSPECT/STRING/UNSTRING operands (or OLDSTRMIX), "/" editing under Shift-JIS, QUOTE under APOST, ACCEPT formats 4/5 into NCHAR (until the table is found).

Tests to pin (each names its page)
- `nchar2_option_accepted_sets_dbspace` (HRCDRHCDIR4J, HRCDRHCDIR2J); `nchar_and_dbcs_exclusive_refused` (HRCDRHCDIR4J); `nchar_utf8_runtime_refused` (white paper MFWPV3-2402-00MFB p. 4).
- `nchar_initial_value_sbcs_spaces` (NE 5.1 WP1 lhedbc01.htm "Spaces").
- `nchar_value_alphanumeric_literal_refused` / `nchar_value_nchar_literal_accepted` (HRLHLHEDBC0P; lhedbc01.htm "Mixed Literals").
- `nchar_figurative_constants_sjis_euc` (lhedbc01.htm "Figurative Constant Values"); `nchar_quote_with_apost_refused`.
- `nchar_move_nchar_to_alnum_pads_sbcs`, `nchar_move_nchar_to_nchar_pads_dbcs`, `nchar_move_justified` (HRLHLHEDBC0Y G2/G3/G5); `nchar_move_alnum_spaces_and_dbcs_converted` (HRLHLHEDBC0Y G1, HRCDRHCDIR4J: x"20" → x"8140", DBCS pairs unchanged); `nchar_move_alnum_letter_refused_at_run_time` (HRLHLHEDBC0Y "equivalent double-byte characters", no table); `nchar_move_group_to_nchar_follows_g1` (HRLHLHEDBC0Y note); `nchar1_x2020_to_one_dbcs_space` if NCHAR"1" is taken up.
- `nchar_compare_no_conversion_pads_dbcs_space` (HRLHLHEDBC0T); `nchar_compare_alnum_unequal_length_refused`.
- `nchar_inspect_string_unstring_counts_dbcs_chars`, `nchar_mixed_string_refused`, `oldstrmix_refused` (HRLHLHEDBC0X, 10, 11; HRCDRHCDIR4S).
- `nchar_edited_b_and_0`, `nchar_edited_slash_sjis_refused` (HRLHLHEDBC0N, x"851E" typo).
- `nchar_accept_format1_no_conversion`, `nchar_accept_screen_refused` (HRLHLHEDBC0V).
- `nchar_is_japanese_class` (HRLHLHEDBC0U).
- `currency_sign_92_backslash` (HRCDRHCDIR2B): extend the mf_directives table row for HRCDRHCDIR2B with `CURRENCY-SIGN"92"` and an editing test producing x"5C".
No code, no commits, no EC2.
## Notes for others
Draft for docs/evidence.md (and zh/ja), section "Micro Focus NCHAR: the SBCS to DBCS table of MOVE (T0207, 2026-12-22)":
- Conclusion: no manual of any edition has the table of "equivalent double-byte characters" (HRLHLHEDBC0Y); only spaces (HRCDRHCDIR4J) and the editing/figurative values (lhedbc01.htm, HRLHLHEDBC0N) are given.
- reference/micro-focus/visual-cobol-11.0-ja HRLHLHEDBC01..11, HRCDRHCDIR4J/2J/4S/8A/8V/2B; visual-cobol-12.0-en NCHAR chapter (toc-*.tsv, Q8RXrxa5yNKHQxz9qmk9Ng, NNUmctJq0hwcAD5_DVBjig, WeaAU78zqJdU3YG9caeVuA); net-express-5.1-wp1 and server-express-5.1-wp2 lhedbc01*.htm, lhedbc0n.htm, lhedbc0y.htm; server-express-5.0-ja lhedbc01.htm; object-cobol-4.1 cyadir.htm, prnals.htm; cobol-4.0.5-dgux changes.html; SE 4.0 SP2 cyswit.htm (Z switch: DBCS space → x"2020" on input only): conversion described, no table.
- net-express-5.0-ja PDFs (lrpubb.pdf etc.): pdftotext gives undecoded UTF-16 text, not searchable; the HTML of SE 5.0 ja has the same chapter.
- Wayback: microfocus.com/documentation/net-express/nx31books/atedbc.htm (capture 2025-09-10, text © 1996) and atexam.htm: same chapter, no table. CDX of amc.rocketsoftware.co.jp/manuals/ at 2026-12-22 14:40: "Internet Archive services are temporarily offline". amc.rocketsoftware.co.jp/manuals/ index: HTTP 403. microfocus.com nx31books pages: 404.
- Rocket white papers: amc.rocketsoftware.co.jp/pdf/products/COBOL/whitepaper/visualcobol/white_paper_059.pdf (MFWP05-2012-00MFC, Unicode) and white_paper_074.pdf (MFWPV3-2402-00MFB, UTF-8 Linux): DBCS space depends on the run-time locale; no table.
- Web searches 2026-12-22 (6): "Micro Focus COBOL NCHAR 1バイト文字 対応する 2バイト文字 変換 半角 全角 MOVE PIC N"; "\"NCHAR\" Micro Focus COBOL \"single-byte characters\" \"converted into the equivalent double-byte characters\" table"; "site:amc.rocketsoftware.co.jp NCHAR 全角 半角 変換 MOVE"; "Micro Focus COBOL 日本語 NCHAR\"2\" NCHAR\"1\" 違い 全角空白 PIC N 転記"; "マイクロフォーカス COBOL 英数字項目 から 日本語項目 転記 …"; "マイクロフォーカス COBOL FAQ 技術情報 PIC N 英数字 MOVE 半角カナ 全角 変換 NCHAR"; "community.rocketsoftware.com NCHAR PIC N MOVE PIC X …": only copies of the same MF pages, Fujitsu/Hitachi/IBM manuals (other vendors, not evidence for MF), opensource COBOL PR (not evidence). No KB article, Qiita or blog gives the MF table.
- Errata found: Shift-JIS "/" for NCHAR-EDITED printed x"851E" in every edition (invalid pair); EUC x"A1BF" corresponds to Shift-JIS x"815E".
Earlier search records for the same table: tasks/T0190 Notes (2026-12-22).
Note for the PM: the existing test `nchar_items` (crates/cobaltite-interp/tests/micro_focus.rs:441) and lower.rs:1769 refuse every NCHAR item; options.rs:3354/4315 refuse the option. These are what an implementation task would change.

- 2026-12-22 15:32 pm: merged in batch 199 (main 16a7154cb, pushed).
