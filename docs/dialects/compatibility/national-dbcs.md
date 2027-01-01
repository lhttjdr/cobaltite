# National and DBCS items of Micro Focus

English · [简体中文](../../zh/dialects/compatibility/national-dbcs.md) · [日本語](../../ja/dialects/compatibility/national-dbcs.md)

Part of [Versions and what is supported](README.md). Related: [all docs](../../README.md)

For Micro Focus national items are refused too, with this reason; DBCS items with the directive `DBCS` are
supported, see below. What its manuals tell of national items:

- `USAGE NATIONAL` is UTF-16 (HRLHLHPDF40Q from 6.0 on; HHNLCHUNIC01), in the byte order of the
  machine, which is the low byte first on Intel, unless the directive `UNICODE"PORTABLE"` is given
  (HHNLCHUNIC03; HRCDRHCDIR8B); as these items are refused, `UNICODE"PORTABLE"` changes nothing
  here. `NX"…"` gives the code units, the high byte first (HHNLCHUNIC05).
- `N"…"` is converted to UTF-16 at run time, from the code page of the locale (HHNLCHUNIC02). With the
  default `NSYMBOL"DBCS"` it is a DBCS literal, and `PIC N` without `USAGE` is DBCS (HRCDRHCDIR8A).
- National `SPACE` is `NX"0020"`, `HIGH-VALUE` `NX"FFFF"`, `QUOTE` `NX"0022"` (HRLHLHCLANU014F004, 6.0 on);
  justified items are padded with `NX"0020"` (HRLHLHPDF40B). `NATIONAL"2"` allows numbers and edited
  items with `USAGE NATIONAL`, `NATIONAL"1"` is the default (GUID-485FD903).

What they do not tell, in no version:

- How a national item is displayed or accepted (HRLHLHPDF80D, HRLHLHPDF801).
- How it is compared, with which collating sequence, and with alphanumeric items (HRLHLHPDF60A,
  HRLHLHPDF60C).
- How alphanumeric items and numbers become national in a `MOVE`. Up to 4.0 that `MOVE` is
  not allowed, with no conversion; from 5.0 on the table of HRLHLHPDFA02 allows it, but no rule says how.
- `ZERO` and `LOW-VALUE` are not given for national items.
- Two pages disagree on what `PIC N` is: USAGE
  (HRLHLHPDF40Q) makes it national, HRLHLHCLANU950 makes it `DISPLAY-1`; `NSYMBOL` settles that.

Moves between national items alone could be executed, but a program cannot show or compare them.

We looked in the
Japanese manuals of Visual COBOL and Enterprise Developer 3.0 to 11.0, with the pages on Unicode of the
Programmer's Guide (HHNLCHUNIC01 to 05) and the directives `NATIONAL`, `NSYMBOL`, `UNICODE`, `NCHAR` and `DBCS`
of 5.0, 8.0 and 11.0, in Net Express 3.0 to 4.0, Server Express 1.0 to 5.0 and Object COBOL 4.1. Net Express
4.0 is the first with national literals and `USAGE NATIONAL`; the older ones only have `NATIONAL-OF`,
`DISPLAY-OF` and `CHAR-NATIONAL`.

<a id="utf-8-items-of-micro-focus"></a>

UTF-8 items of Micro Focus (`PIC U`, `U"…"`, `UX"…"`) are refused at every level: below level 21 as not in that version, from it because the runtime does not have their rules yet. They are not items of IBM alone ([evidence.md](../../evidence/micro-focus.md#mf-pic-u)).

| Level | What the manuals say | What Cobaltite does |
| --- | --- | --- |
| up to 20 (5.0 and older; COBOL Server 2.3J is 18) | no `PIC U`, `BYTE-LENGTH` or UTF-8 literals in the Language References of 3.0 to 5.0 | refused as not in that version: Micro Focus has them from 6.0, level `MF"21"` (HRLHLHPDF40G, HRCDRHCDIR4E) |
| 21 (6.0, 7.0) and later, `MF` alone | `PIC U`, `BYTE-LENGTH`, `U"…"`, `UX"…"`, `GROUP-USAGE UTF-8` (What's New of 6.0, GUID-60E2DD1E; PICTURE, HRLHLHPDF40G; levels, HRCDRHCDIR4E) | refused, with the rules below and "not executed yet" |
| 22 (8.0) and later | the directive `DISPLAY-PICU` (GUID-44E3F22D, GUID-D7ABC936) | taken without effect, see [the directives](option-effects.md#which-options-change-what-programs-do) |

- The rules which the runtime would need, each named in the refusal: 4 bytes a character, padded with x'20' and cut on a character boundary (UTF-8 data, GUID-ED574236); `BYTE-LENGTH n` exactly n bytes (HRLHLHPDF40G); `VALUE` converts alphanumeric literals (HRLHLHPDF40R); `U` and `UX` literals checked as UTF-8 (GUID-03D75585); `MOVE` converts other senders to UTF-8 (HRLHLHPDFA02); a comparison pads with UTF-8 blanks and ignores the collating sequence (HRLHLHPDF60C); `GROUP-USAGE UTF-8` holds only `BYTE-LENGTH` items (HRLHLHPDF40V); `LENGTH` counts characters (HRLHLHPDF70O); `DISPLAY-PICU` converts them for display (GUID-D7ABC936).
- Tests: `micro_focus_utf8_items_from_level_21_are_refused_with_their_pages` and `micro_focus_utf8_items_below_level_21_are_refused_as_not_in_the_version` (`crates/cobaltite-interp/tests/national.rs`).

With the directive `DBCS`, the chapter "DBCS Support" of the Language Reference applies (HRLHLHDBCS01), and
its items are supported: `PIC N` without `USAGE`, which is DBCS with `NSYMBOL"DBCS"`, the default
(HRCDRHCDIR8A), or with `USAGE DISPLAY-1`, `PIC G`, and `N"…"` and `G"…"` literals (HRLHLHDBCS0T, HRLHLHDBCS0W).

Which level of `DBCS` applies:

- `DBCS"3"` allows all of them, `DBCS"2"` only `PIC G` and G literals (HRCDRHCDIR2I).
- The program gives the level,
  or the default does, which from level 12 on is `DBCS"3"` on Windows and `NODBCS` on UNIX (HRCDRHCDIR2I). So the rules must tell
  the `platform` (see semantic-rules.md); without it these items are refused.
- On UNIX they are refused by default unless the program gives `DBCS` or `NODBCS`: the point `UDI007` of
  [unspecified-behaviour.md](../../unspecified-behaviour.md). `unguaranteed` takes `DBCS"3"` with a warning. What to set: [directives](../../using/directives.md#pic-n-and-pic-g-without-dbcs).
  - The default dialect, `DIALECT"MF"`, sets `DBCS"3"` (HRCDRHCDIR2P, HRCDRHCDIRB7), against that page.
  - This holds from level 12 on, and for `MF` without a version.
  - Level 11 on UNIX: `NODBCS` is the default, and not the point, as `DIALECT"ANS85"`, the default dialect there, has `NODBCS` too (cyadir of Server Express 1.0 to 2.2 SP1). These items are refused as with `NODBCS` in the program.
- Levels 8 to 10: `UDI007` on every platform, Windows too. There is no `DIALECT`, and the page of `DBCS` gives `NODBCS`, "Environment: All", but the default of `MF`, `MF"9"` or `MF"10"`, sets `DBCS"3"` (System Reference Volume 2, B2433-90046; cyadir of Object COBOL 4.1). For level 8 this rests on the pages of 9 and 10, as `MF"8"` is above 7 too.
- Level 11 on Windows (Net Express 3.0 and 3.1): `UDI007`, as `NODIALECT` is the default there and all defaults are those of Object COBOL 4.0 (mcdire).
- Up to level 7: refused at every level of the policy, on every platform. By these pages `MF"7"` sets `DBCS"2"`, and nothing below it sets `DBCS`, so `DBCS"3"` would be wrong.
- At level 11 without a `platform`: refused, with the advice to give `DBCS"3"`, as it is the default on neither.
- With 2.1 to 4.0 (`MF:VC-2.1` to `MF:VC-4.0`, and `MF:LEVEL-16` to `MF:LEVEL-19`) the page of `DBCS` gives `NODBCS` on every platform, so `UDI007` holds on Windows too.
- With `NODBCS` in the program the point does not arise, and these items are refused, as no page tells what they are then.
- `SAA`, `VSC2` without a value or above 1, and `MF"7"` set `DBCS"2"`; `COBOL370`, `MF"8"` and
  higher, `XOPEN`, and from level 12 on `ENTCOBOL`, `OS390` and `MVS` set `DBCS"3"` (HRCDRHCDIR2I, HRCDRHCDIR76, HRCDRHCDIR9D, HRCDRHCDIR91, HRCDRHCDIR8Y).
  Up to level 8 `VSC2"2"` sets `DBCS"1"` (helps of Microsoft COBOL 4.5 and 5.0), with which `PIC G` and `PIC N` are refused. The last directive counts.

Characters and spaces:

- The characters are in the code page of the source, which
  `--encoding` gives, Shift_JIS or EUC-JP; without it these items are refused.
- The columns of fixed and variable format count bytes of that code page, so an EUC katakana of half width takes
  two (FLAGEUC, message 1092, HRCDRHCDIRCH; HRLHLHINTR01U999); IBM and GC too ([input.md](../../using/input/README.md#the-encoding-of-the-source)).
- With `DBSPACE`, the default above
  `MF"7"` ([products of levels 8 and 9](option-effects.md#dbspace-by-product)), the DBCS space is X'8140' in Shift JIS and X'A1A1' in EUC (HRLHLHEDBC0N); with `NODBSPACE` it is x"2020"
  (HRCDRHCDIR2J).
- `DBSPACE"MIXED"` is accepted from 2.3 Update 1 on; with `MF:VC-2.3` and before it is refused, as the page of 2.3 has no MIXED (HRCDRHCDIR2J of ED23). It is a form of `DBSPACE`, so the DBCS space and the padding are those of `DBSPACE`; its own rules are for comparisons with `SPACE` (HRCDRHCDIR2J).
  - In `IF`, `EVALUATE` and `PERFORM UNTIL`, a comparison for equal or not equal of a data item with `SPACE` follows the page. A PIC G or N item is equal to `SPACE` if each pair of bytes is a DBCS space or two single-byte spaces. An alphanumeric item (also a group or a reference-modified part) is equal to `SPACE` if it has only single-byte spaces and DBCS spaces, the DBCS spaces at any byte offset but within the item.
  - Two data items of different lengths with no difference within the shorter are equal if the rest of the longer is equal to `SPACE` by these rules.
  - The page names no other comparison: an order (`<`, `>`, `THRU`), a literal, a level 88, `SEARCH` and other figurative constants. These keep the general rule. Only where the page's rules make the operands equal, the general rule does not, and the relation then gives another answer than it would for equal operands, the program stops with a message naming HRCDRHCDIR2J.
    - With X = x"208140208140", `X >= SPACE`, `SPACE <= X` and `WHEN SPACE THRU "Z"` run; `X > SPACE` and `X <= SPACE` stop.
    - `SEARCH ALL` and serial `SEARCH` follow the same rule, also for the order by which `SEARCH ALL` halves the table.
  - Only category alphanumeric counts as the page's alphanumeric (英数字): PIC X items, groups and reference-modified parts. PIC A and alphanumeric-edited items keep the general rule and stop only where the result would differ, as above.
  - Refused: `DBSPACE"MIXED"` with `CHARSET"EBCDIC"`, in either order, which the page calls undefined; a directive which sets `DBSPACE` as its dependency (`NCHAR"2"`, `SAA`, …) after it, as no page tells whether the rules stay; and the comparisons when the code page of the source is not given, as the DBCS space of the system depends on it. `DBSPACE` and `NODBSPACE` after it turn the rules off.
  - The interpreter, compiled programs (`cbl_compare_mixed`) and Java (its own `Cobol.compareMixed`) do the same. Tests: `mixed_spaces_hrcdrhcdir2j` in cobaltite-runtime, `micro_focus_dbspace_mixed_hrcdrhcdir2j` in options.rs, `dbspace_mixed_comparisons_hrcdrhcdir2j` and `dbspace_mixed_refusals_hrcdrhcdir2j` in interp micro_focus_dbcs.rs, `dbspace_mixed_hrcdrhcdir2j` in cobaltite-java micro_focus.rs, and the compiled program `dbspace-mixed-mf.cbl`.

What the statements do with DBCS items:

- `MOVE`: DBCS items mix with alphanumeric and alphabetic items, with the bytes as they are, and a DBCS receiver
  is padded with DBCS spaces (HRLHLHDBCS16). Refused: padding with an odd number of bytes; a DBCS literal moved to
  an item which is not DBCS.
- `MOVE` of a DBCS item to a longer alphanumeric item runs only with `NODBSPACE`, and is padded with x"20"
  ([evidence](../../evidence/micro-focus.md#mf-dbcs-strictness)):
  - With `NODBSPACE` a DBCS space is two single-byte spaces, x"2020" (HRCDRHCDIR2J), so the DBCS spaces of
    HRLHLHDBCS16 and the single-byte spaces of Mixed Data Items are the same bytes.
  - With `DBSPACE`, the default above `MF"7"` and with a product of level 9, it is refused: the pages conflict (DBCS spaces in HRLHLHDBCS16,
    single-byte spaces in Mixed Data Items, no such `MOVE` in the general `MOVE` page), and the message names them.
  - An odd number of padding bytes, half a DBCS space, is refused, as no page tells it.
  - A sending or receiving item without a fixed length (reference modification, a variable length) is refused, as how much is padded is only known when it runs.
- The `VALUE` of a DBCS item is a DBCS literal or `SPACE` (HRLHLHDBCS0X, HRLHLHDBCS01U777). A quoted literal is
  refused, even with DBCS characters, as it is alphanumeric (HRLHLHDBCS01S015); quoted NCHAR literals belong to
  the directive `NCHAR`, which excludes `DBCS` (HRCDRHCDIR4J).
- A DBCS item can be where an alphanumeric item can (HRLHLHDBCS01S010): `DISPLAY` shows its bytes, and
  `INITIALIZE` fills it with DBCS spaces (HRLHLHDBCS14). Reference modification counts DBCS characters.
- A DBCS literal can be where an alphanumeric literal can (HRLHLHDBCS01S014): in `EVALUATE`, as in relation
  conditions; after `STOP` (HRLHLHDBCS18); as an argument of `CALL`, its bytes; in the `VALUE` of a table; and
  `DISPLAY` shows its bytes. With `ALL` it is a figurative constant (HRLHLHDBCS01S012), in `MOVE` and comparisons.
  It cannot be in `CURRENCY SIGN`, `ALPHABET` or `CLASS` (HRLHLHDBCS0P).
- `STRING`, `UNSTRING` and `INSPECT`: if one item or literal is of class DBCS all are, but the pointers and counts,
  which count DBCS characters (HRLHLHDBCS19, HRLHLHDBCS1A, HRLHLHDBCS15); `SPACE` is then a DBCS literal. The
  pieces of `UNSTRING` are moved as by `MOVE` (HRLHLHDBCS10); a receiver of the other class is refused, as such a
  move could need padding which HRLHLHDBCS16 does not tell.
- `INITIALIZE ... REPLACING DBCS`, `NATIONAL` or `NATIONAL-EDITED` is for DBCS items (HRLHLHDBCS14), which get a
  DBCS literal, an item or `SPACE` as by `MOVE`. More than one of these categories is refused, as the page does
  not tell which one wins.
- The values of a level-88 item of a DBCS item are DBCS literals or `SPACE`, and only such items have DBCS
  literals (HRLHLHDBCS0X).
- Comparisons are binary, by the bytes, whatever the `PROGRAM COLLATING SEQUENCE`, and the shorter operand is
  padded with DBCS spaces. Each operand is a DBCS item, a group, a DBCS literal or `SPACE` (HRLHLHDBCS0ZU902);
  an alphanumeric item or a quoted literal is refused, and the message says why (HRLHLHDBCS01S015).
- `SORT` keys with DBCS characters are compared in the same way (HRLHLHPDFC04).

Still refused:

- The class conditions `DBCS`, `KANJI` and `JAPANESE`, which call the operating system (HRLHLHDBCS0ZU903).
- `ACCEPT` into a DBCS item, whose padding the page does not tell (HRLHLHDBCS11).
- DBCS literals with `DBCSSOSI` (HRCDRHCDIR8M).
- DBCS items without a `VALUE` with `INIT-BY-TYPE`, whose page does not list them (GUID-FC6FFD2F).
- `NODBCS` and `DBCS"1"`, which no page describes.
- A DBCS literal with a character which is not a DBCS character of the code page: with `DBCHECK`, the default, it is error 1048; with `NODBCHECK` it is not checked, and as no page tells what bytes it then has, it is refused (HRCDRHCDIR2H).

Names, editing and functions:

- A `PROGRAM-ID` of DBCS characters is taken as other names are (HRLHLHDBCS0L).
- As MF no longer forbids them, a DBCS literal is the name of a program in `CALL` and `CANCEL`
  (HRLHLHDBCS12, HRLHLHDBCS13) and of a file in `ASSIGN` (HRLHLHDBCS0Q): the name of its characters, as an
  alphanumeric literal of them is; the name in an item of class DBCS is refused, as the page does not tell whether its
  DBCS spaces at the end belong to it.
- `JUSTIFIED` DBCS items are filled from the right and cut on the left (HRLHLHDBCS0S).
- `PIC G` with `B` is DBCS-edited, each `B` a DBCS space put in (HRLHLHDBCS0T); such an item cannot
  be `JUSTIFIED`, nor the receiving item of `STRING` or `UNSTRING`, and `B` with `N` is refused, as the page only has
  `G` and `B`.
- `LENGTH` of a DBCS item counts its characters, as "the length of the data item for all purposes is the number of" its `G` and `B` (lhdbcs01.htm of Net Express 5.1 WP1, HRLHLHDBCS01S010); AMC white paper 074 (MFWPV3-2402-00MFB) counts such items in characters too. `BYTE-LENGTH` gives the bytes of DBCS items and literals (HRLHLHDBCS01S014). Test `lengths`; the search: [evidence](../../evidence/README.md#length-nchar-t0443).
  - `LENGTH` of a DBCS literal is the point `UNC020`, refused by default: the Returned Values of `LENGTH` name only an "alphanumeric literal" and a "national literal" (HRLHLHPDF70O). `unguaranteed` counts characters ([unspecified-behaviour.md](../../unspecified-behaviour.md)). Test `dbcs_and_nchar_literal_length_unc020_hrlhlhpdf70o`.
  - COBOL 3.2 (`MF:COBOL-3.2`) refuses a DBCS item or literal there: "For MF only: It must not be DBCS" (Language Reference, Issue 14, language-reference-48.htm). Test `length_dbcs_refused_mf32_language_reference_48`.
  - IBM excludes DBCS items from `LENGTH` (p. 583 of its Language Reference of 6.4).
  - Java refuses DBCS items, and gets a literal only as the number folded at `unguaranteed`. Test `dbcs_length_unc020_hrlhlhpdf70o` (cobaltite-java).
- Other functions do not take DBCS literals, as their pages do not tell whether they take the characters by one byte or
  by two, as `REVERSE` and `UPPER-CASE` would have to (tests in `micro_focus_dbcs.rs`).

The directive `NCHAR"2"` (also `NCHAR` and `JAPANESE` without a value) is accepted since 2026-12-22. A `MOVE` from an alphanumeric item to an NCHAR item runs too: it stops the program only at a character of one byte other than a space, as no manual of any edition has the table of "equivalent double-byte characters" ([evidence.md](../../evidence/README.md)).

- A picture of `N`, also with `B`, `/` or `0` (NCHAR-EDITED) and without a `USAGE`, and `USAGE NCHAR` or `JAPANESE` with such a picture, make items of class NCHAR, two bytes a character, in the code page of the source (Shift JIS or EUC); `SYNCHRONIZED` is ignored and `BLANK WHEN ZERO` refused (HRCDRHCDIR4J, HRCDRHCDIR8V, HRLHLHEDBC0O). Without the directive, `USAGE NCHAR` is refused, as the directive turns these extensions on (HRLHLHEDBC01).
- "NCHAR and DBCS are mutually exclusive directives" (HRCDRHCDIR4J): `DBCS` given with `NCHAR` is refused in either order (`NODBCS` is not), and so are `PIC G` and G literals. The `DBCS"3"` which the default `LANGLEVEL"24"` sets at once (HRCDRHCDIR4E) is no `DBCS` of the program, so `NCHAR"2"` alone runs on Windows too.
- `NCHAR"2"` sets `DBSPACE`, so the DBCS space is X"8140" in Shift JIS and X"A1A1" in EUC (HRCDRHCDIR2J, HRLHLHEDBC0N); `NODBSPACE` after it sets x"2020" again, by the order of the directives.
- The code set is that of the locale. With a UTF-8 locale a DBCS space comes out as a space of one byte (Rocket white paper MFWPV3-2402-00MFB, p. 4), and no page tells what class NCHAR then is: an encoding other than Shift JIS or EUC is refused.
- Executed: SBCS spaces in items without `VALUE` (lhedbc01.htm "Spaces"); N literals and `SPACE` in `VALUE` (HRLHLHEDBC0P); `SPACE` and `INITIALIZE` without `REPLACING`, which give DBCS spaces (lhedbc01.htm of Net Express 5.1 WP1).
- `INITIALIZE ... REPLACING NCHAR` or `JAPANESE` initializes the items of the category NCHAR, and only them, as `MOVE` does: an N literal or `SPACE` padded with DBCS spaces, an alphanumeric literal or item converted by the table below. The two together, or with `DBCS` or `NATIONAL`, are an error by the syntax rule of the page (HRLHLHEDBC0W; additional-topics-49.htm of COBOL 3.2); `NATIONAL-EDITED` may be there too and names no NCHAR item. `ZERO`, `QUOTE`, `HIGH-VALUE` and numbers after `BY` are refused as `MOVE` refuses them, and both categories without the directive `NCHAR`, which turns the extension on (HRLHLHEDBC01). Test `nchar2_initialize_replacing_nchar_hrlhlhedbc0w`.
- The class test `JAPANESE` and the categories `NCHAR` and `JAPANESE` of `INITIALIZE` are syntax from level 10 (`MF:LEVEL-10`): the NCHAR chapter of the Additional Topics of COBOL 3.2 has them (additional-topics-49.htm, as HP printed it for MPE/iX 5.0), and so have Net Express 5.0 (lhedbc0u.htm, lhedbc0w.htm) and Enterprise Developer 2.1 (HRLHLHEDBC0U, HRLHLHEDBC0W). `DBCS` and `KANJI` stay from level 19. Test `nchar_extension_of_cobol_3_2_additional_topics_49`.

`MOVE` follows the table of HRLHLHEDBC0Y:

| Sender | Receiver | What happens |
| --- | --- | --- |
| NCHAR item or N literal | NCHAR, NCHAR-EDITED, JUSTIFIED NCHAR | bytes unchanged, padded with DBCS spaces (G3, G4, G5) |
| NCHAR item or N literal | alphanumeric without `JUSTIFIED` | bytes unchanged, cut or padded with single-byte spaces (G2) |
| alphanumeric, alphabetic or group item | NCHAR, NCHAR-EDITED | DBCS characters unchanged, x"20" becomes one DBCS space (G1, G4; HRCDRHCDIR4J); any other byte stops the program |
| alphanumeric literal, also hexadecimal, or `ALL` with one | NCHAR, NCHAR-EDITED | converted the same way when the program is lowered; any other character of one byte is refused then |
| anything but NCHAR | JUSTIFIED NCHAR | error (S2) |
| NCHAR-EDITED | anything | error (S1) |

- Only what is moved is converted: what is cut off is not looked at. The first byte of a DBCS character without a byte which can end it stops the program too. In EUC a half-width katakana (x"8E" and a byte) and a character of three bytes (x"8F" and two) stop it as well, told with their size; `MOVE CORRESPONDING` checks each pair the same way.
- NCHAR-EDITED puts in X"8140"/X"A1A1" for `B` and X"824F"/X"A3B0" for `0`, and X"A1BF" for `/` in EUC (HRLHLHEDBC0N). Refused: `/` in Shift JIS, which every edition prints as x"851E", no character of Shift JIS; `B` with `NODBSPACE`, which could be X"8140" or x"2020" (HRCDRHCDIR2J).
- Native programs move by the same runtime. Java refuses items of class NCHAR, as it has no DBCS items.
- `FUNCTION LENGTH` of an NCHAR item counts its characters at every level, 3 for `PIC N(3)` or `PIC NBN`: each `N`, `B`, `/` or `0` is "one 2-byte character position", and "except where otherwise stated, the length of the data item for all purposes is the number of" them (lhedbc01.htm of Net Express 5.1 WP1; HRLHLHEDBC01; COBOL 3.2 additional-topics-45); AMC white paper 074 counts such items in characters too. `BYTE-LENGTH` gives the bytes. Test `nchar_item_length_characters_lhedbc01_white_paper_074`.
- Comparisons take the bytes, the shorter of two NCHAR operands padded with DBCS spaces; a group of another length is refused, as the page pads only DBCS operands (HRLHLHEDBC0T). `STRING`, `UNSTRING` and `INSPECT` refuse mixed operands (HRLHLHEDBC0X, HRLHLHEDBC10, HRLHLHEDBC11).

With `NCHAR`, a quoted literal of DBCS characters only is an NCHAR literal up to level 15, the products before Visual COBOL, and alphanumeric from Visual COBOL 2.1 (level 16). The old reading is "a defect fixed in Visual COBOL", says the white paper; it is followed by level, wherever an NCHAR literal can be.

- Source: AMC white paper "Visual COBOL アプリケーション互換性ガイド" (2025-12), section 6.1 item 2, in `reference/micro-focus/other-books/t0424/`. Its example, `IF A-WK = "あいう"` after `MOVE "あいう" TO A-WK` with `A-WK PIC X(08)`, is true in Visual COBOL (the literal padded with single-byte spaces) and false in the old products (padded with DBCS spaces).
- Up to level 15: the `VALUE` of an NCHAR item, padded with DBCS spaces and not longer than the item ("NCHAR Literals" of MF COBOL 3.2, Server Express 4.0 SP2, Net Express 5.0 and 5.1 WP1); compared with an NCHAR item (HRLHLHEDBC0T); moved to a `JUSTIFIED` one (HRLHLHEDBC0Y S2); `ALL` with it is `ALL` with an NCHAR literal.
- Up to level 15, refused: compared with an alphanumeric item, as `N"..."` is. The white paper shows one case of DBCS padding, not the rule, and HRLHLHEDBC0T pads only DBCS operands.
- Up to level 15, the refusal names the white paper only where an operand of the relation is such a literal, not for `N"..."` alone: in `A-WK = N"あいう" OR "日本"` the first relation is refused without it. Test `nchar2_quoted_dbcs_literal_note_by_operand_white_paper_6_1_2`.
- `FUNCTION LENGTH` from 2.1 gives its bytes, 4 for `"日本"` in Shift JIS, as of an alphanumeric literal (HRLHLHPDF70O). Without `NCHAR` it is a mixed literal, "of category alphanumeric" (lhedbc01.htm), at every level: bytes, 10 for `"あいうえお"` as in AMC white paper 074. Test `nchar2_quoted_dbcs_literal_length_white_paper_6_1_2`.
  - Up to level 15 with `NCHAR` it is an NCHAR literal, whose `LENGTH` no page states: the point `UNC020`, refused by default, as for `N"..."`. The NCHAR chapter says "All DBCS literals can be used wherever nonnumeric literals can be used, subject to rules and exceptions given in the appropriate places in this chapter" (Net Express 5.1 WP1 lhedbc01.htm, "Category of NCHAR Literals"), but the Returned Values of `LENGTH` speak only of an "alphanumeric literal" and a "national literal" (lhpdf70o.htm of the same book; HRLHLHPDF70O from 2.1 has the same words). Test `dbcs_and_nchar_literal_length_unc020_hrlhlhpdf70o`.
  - `BYTE-LENGTH` is a function from level 21 only (GUID-60E2DD1E), where the literal is alphanumeric: also 4. Below, it is refused as a function the level does not have.
- A concatenation expression such as `"日" & "本"` is no NCHAR literal at any level, nor is a quoted part of it: compared with an alphanumeric item it runs (lhedbc01.htm "NCHAR Literals"; HRLHLHCLANU014F006). Test `nchar2_quoted_dbcs_literal_note_by_operand_white_paper_6_1_2`.
- Up to level 15, also refused: in `STRING`, `UNSTRING` and `INSPECT` with alphanumeric operands, as all operands are NCHAR if one is (HRLHLHEDBC0X, HRLHLHEDBC10, HRLHLHEDBC11); from 2.1 these run.
- Moved to an alphanumeric item it keeps its bytes, padded with single-byte spaces, at every level (HRLHLHEDBC0Y G2). As the value of a level 88 whose item is not of class NCHAR it is alphanumeric at every level (Net Express 5.1 WP1 lhedbc0s.htm "Condition-name"; the Japanese HRLHLHEDBC01 of 2.3 Update 2).
- From level 16: alphanumeric, so refused as the `VALUE` of an NCHAR item, in a comparison with one, and as the sender to a `JUSTIFIED` one. Item 1 of the same section shows the case: `PIC G(10) VALUE "あいう"` then has an alphanumeric literal, at odds with the class of the item. The Japanese HRLHLHEDBC01 of 2.1 to 2.3 Update 2 still calls it an NCHAR literal ("NCHAR 定数", s012, s013); the later white paper corrects it. From 3.0 the DBCS chapter says the same (HRLHLHEDBC01S010, HRLHLHDBCS01S015).
- Without `NCHAR`, and with `DBCS`, it is alphanumeric at every level (HRLHLHDBCS01S015, HRCDRHCDIR4J).
- Elsewhere, as the `VALUE` of an alphanumeric item, its bytes are the same either way.
- Tests: `nchar2_quoted_dbcs_literal_white_paper_6_1_2` and `nchar2_value_by_version_hrlhlhedbc01_s012` in `crates/cobaltite-interp/tests/micro_focus_dbcs.rs`.

Up to level 18 (Enterprise Developer and Visual COBOL 2.3 Update 2, and the products before), the `VALUE` of an NCHAR item can also be `ZERO`, `HIGH-VALUE`, `LOW-VALUE` or `QUOTE`. From 3.0, and for `MF` without a version, they are refused (below).

- Pages: the Japanese HRLHLHEDBC01 of Enterprise Developer 2.1 to 2.3 Update 2 and Visual COBOL 2.3 Update 2, "表意定数" (s015), "表意定数の値" (s016) and the `VALUE` clause (s030); "NCHAR Literals" of MF COBOL 3.2, Server Express 4.0 SP2, Net Express 5.0 and 5.1 WP1. The white paper says nothing of them.
- Values: `ZERO` X"824F" (EUC X"A3B0"), `HIGH-VALUE` X"FFFF", `LOW-VALUE` X"0000", `QUOTE` X"818D" (EUC X"A1ED").
- The manuals disagree at 2.1. The English Enterprise Developer 2.1 has already moved HRLHLHEDBC01S010 "Literals" under the DBCS chapter (HRLHLHDBCS01) and only cross-references it, without defining an NCHAR literal. The explicit text of the Japanese 2.x pages, with which the earlier English manuals agree, is followed up to level 18.
- Still refused at those levels: `QUOTE` with `APOST`, and `HIGH-VALUE` or `LOW-VALUE` with a `PROGRAM COLLATING SEQUENCE`, for which the table gives no value; `ALL` with an alphanumeric literal; a symbolic character.
- At every level, as s012 defines an NCHAR literal by its form, a quoted string: a hexadecimal literal, a concatenation expression (HRLHLHCLANU014F006) and a constant-name (GUID-286A88B5), whatever their bytes.
- Test: `nchar2_value_by_version_hrlhlhedbc01_s012` in `crates/cobaltite-interp/tests/micro_focus_dbcs.rs`.

What stays refused, each with the pages that leave it open:

- From Visual COBOL 2.1 (level 16), a quoted literal of DBCS characters only in `VALUE` (above). From 3.0, and for `MF` without a version, `ZERO`, `HIGH-VALUE`, `LOW-VALUE` or `QUOTE` in `VALUE`; at every version these figurative constants in `MOVE`. Visual COBOL and Enterprise Developer from 3.0 take the literals of the NCHAR chapter from the DBCS chapter (HRLHLHEDBC01S010), where a quoted literal is alphanumeric (HRLHLHDBCS01S015) and only `SPACE` is a DBCS literal (HRLHLHDBCS01U777). A figurative constant is an NCHAR literal only where nothing else can be (s015), and a `MOVE` to an NCHAR item also takes alphanumeric senders (HRLHLHEDBC0Y G1). An alphanumeric literal in `VALUE` is an error (HRLHLHEDBC0P).
- `IS JAPANESE`: no page tells which pairs of bytes are valid double-byte characters, and Net Express 5.1 WP1 counts an item of spaces only while Visual COBOL does not (lhedbc0u.htm, HRLHLHEDBC0U).
- `ACCEPT` format 1, which does not convert, but whose padding no page tells (HRLHLHEDBC0V); `ACCEPT` on the screen, which converts characters of one byte by the same missing table (HRLHLHEDBC0V formats 4 and 5), also into a group holding NCHAR items typed as one field (block mode, `MS`).
- `INITIALIZE ... REPLACING DBCS`, `NATIONAL` or `NATIONAL-EDITED`, as NCHAR items are of the category NCHAR (HRLHLHEDBC0W).
- `NCHAR"1"`, whose rules no page describes beyond the expansion of spaces (HRCDRHCDIR4J).

Records which hold items of `USAGE NCHAR` or `JAPANESE` are laid out without the directive too, two bytes for each `N`, `B`, `/` and `0` of the picture (HRLHLHEDBC0N, HRLHLHEDBC0O of Visual COBOL and Enterprise Developer 3.0 to 11.0), and can be moved and written as a whole.

The table of "equivalent double-byte characters" was looked for in the Japanese manuals of Visual COBOL and Enterprise Developer 3.0 to 11.0, Net Express
3.0 to 4.0, Server Express 1.0 to 5.0 and Object COBOL 4.1, and again in 2026-12 ([evidence.md](../../evidence/README.md)).

`DISPLAY` shows signed numbers of IBM as with `DISPSIGN(COMPAT)`, the default of its compiler:
without a decimal point, and with the sign in the last digit, so that `-12.2` is `12K`. Positive
numbers have such a letter only if they are zoned (`12B`). Here a zoned number always has it, on the
mainframe not after digits without a sign were moved to its group. To read them more easily, set
`display-numbers = "readable"` under `[run]` in a rule file. This is what GnuCOBOL does. With
`-std=ibm` (`--rules GC,GC+IBM`) it shows `122-`.

The rule `run.byte-order` says in which order `COMP-5`, pointers and indexes of IBM have their bytes:
`big-endian`, the highest byte first, or `little-endian`, the lowest. IBM has `big-endian`, as its Language
Reference says of all binary data; cobc 3.2 `little-endian`, also with `-std=ibm`, as on Intel. For Micro
Focus the manual leaves it to the system, and `little-endian` is taken, for Windows. `BINARY` and `COMP`
are always `big-endian`.

`BINARY-CHAR`, `BINARY-SHORT`, `BINARY-LONG`, `BINARY-DOUBLE` and the like are the same as `COMP-5`
items with 2, 4, 9 and 18 digits, also with cobc 3.2. If `ADD` or `SUBTRACT` gives an unsigned one of
these, or of `COMP-5`, a number below zero, cobc keeps the bits, so that -1 is 255 in one byte. `cobaltite run` drops the
sign, as cobc does for `COMPUTE` and `MOVE`.

By the rules of GnuCOBOL, the bytes which `SYNCHRONIZED` leaves free after data without a `VALUE` are
filled like these: with spaces or `0`. In tables of groups cobc 3.2 fills a few of them differently in
the first occurrence, which is not followed.

With `-std=ibm` and `-std=mf` cobc does not cut numbers in `BINARY` and `COMP` to the digits of the
`PICTURE`: they can have all numbers which fit their bytes, as `COMP-5` can. This is the rule
`binary = "bytes"` under `[run]`. What is said above about `ADD` and `SUBTRACT` for `COMP-5` is true
of these as well.

Programs can also be executed as with `-std=mf` of cobc 3.2, by `--rules GC,GC+MF`. All data without
a `VALUE` starts as spaces then, even numbers of any `USAGE` and indexes. Only items with `SIGN SEPARATE`
are zero, and `EXTERNAL` and file records are `LOW-VALUES`. Micro Focus itself fills
those too with the byte of `DEFAULTBYTE`, as `--dialect MF` does. An item of level 01 or 77 which redefines another one, and has `SIGN SEPARATE`, is
zero from the start with cobc 3.2, even if the other one has a `VALUE`. This is taken for a mistake, and
not followed.

`SEARCH ALL` halves what is left of the table each time. The table has to be in order, and
at most one occurrence can have the keys; otherwise it is not defined which one is found,
if any. The manual of IBM does not tell where the index is if none is found. Both are
as with cobc 3.2, for which the index is at the last one which was looked at. `WHEN` has to
be as the manual of IBM wants it, also for GnuCOBOL: cobc takes other subscripts
than the index as well, and does not need the keys which come before others. The item
after `VARYING` gets the value of the index for GnuCOBOL, each time that this goes on.
For IBM it goes up by one.

`COMP-1` and `COMP-2` are binary for GnuCOBOL, and hexadecimal for IBM: other numbers can
be kept in them, and the bytes are not the same. By the rules of GnuCOBOL two of them are
the same if they differ by less than a ten millionth, and so is a number with decimals, but not
an integer or an expression. This is as with cobc 3.2. What `ROUNDED` does to them there is
not followed: it makes 1 / 1000 a little more than 0.001.

Those of IBM are as its manuals say, and were not compared with a mainframe. `ROUNDED` does
nothing to them, as results are always rounded. The manuals do not tell how; here they are the
nearest number there is, so the last hexadecimal digit can differ. A number in fixed point gets
9 digits of a `COMP-1`, and 18 of a `COMP-2`. `VALUE` has to be a floating-point literal, such
as `1.5E0`, or zero.

A declarative which is needed again before it has come to its end, as it has an
error itself, ends the program with an error too. COBOL does not define that;
GnuCOBOL executes it again. For IBM the program goes on after a declarative also if
the error is what its manual calls a critical one, for which that does not tell.

By the rules of IBM an expression with a function like `SQRT`, `MEAN` or `ANNUITY`
in it is computed in floating point as a whole, and the result is rounded, as the
Programming Guide says, with 14 hexadecimal digits. The functions of the mainframe
may have other ones at the end. By the rules of GnuCOBOL these functions have 96 digits.
`DISPLAY` shows all of them, as cobc does. A result from 1000000000 to 2147483647 is shown
with all its digits, where cobc 3.2 loses the first one. Invalid arguments such as `SQRT(-1)` end the program for
both, where cobc gives zero. `RANDOM` has numbers of its own, and `WHEN-COMPILED` is
when the program was started.

For IBM `NUMVAL` and `NUMVAL-C` are such functions as well, though they get the number exactly from the
text: they "return long (64-bit) floating-point values" (Programming Guide of Enterprise COBOL 6.4,
"Converting to numbers (NUMVAL, NUMVAL-C, NUMVAL-F)", page 115; its Language Reference calls the result "a
floating-point approximation", page 605). So the whole expression is in floating point (Programming Guide,
"Fixed-point contrasted with floating-point arithmetic", page 62), with the number nearest to the one
in the text.

Functions which a version of IBM does not have:

- Enterprise COBOL 6.4 has no `FRACTION-PART`, `CONCATENATE`, `SUBSTITUTE` and
  `SUBSTITUTE-CASE`. Their names are then those of functions of the user, as its Language Reference has
  it, and the program is refused.
- So are the functions which the version of IBM in `syntax` of the rules
  does not have yet, by the Language Reference of that version: `TRIM` with `IBM:6.1`, for example. 5.1 has
  those of 5.2, as the Migration Guide of 6.4 tells what 5.1 changed.
- Of a version which is not among these, the functions are not known, and every one is refused.

For Micro Focus the same goes by the level of `MFLEVEL` in `syntax` (`syntax = "MF:LEVEL-21"`), with the
functions of its Language References (`OF_MF` in `crates/cobaltite-rules/src/intrinsics.rs`). The level, as the version of IBM, is that of `--dialect` when it has one, as `--dialect MF:LEVEL-12`, also with `--rules`, and otherwise that of `syntax`; the options in the source take it too (`FLAGCD`).
A level has the functions of all its products. Names which no level has, such as `CONCATENATE`, are refused as for IBM.

What each level has:

- Net Express 3.0,
  3.1 and 4.0, Server Express 2.0 and Visual COBOL and Enterprise Developer 3.0 and 4.0 (levels 11 to 19)
  have the same 56 functions (`lrpdf7.htm`, `HRLHLHPDF795`).
- 2.2 Update 2 and 2.3 (level 18) add `ULENGTH`, `UPOS`, `USUBSTR`, `USUPPLEMENTARY`, `UVALID` and `UWIDTH` for alphabetic and alphanumeric arguments of UTF-8 text (ULENGTH, GUID-B1074B5A, of ED22U2; it answers 404 for ED21, ED22 and ED22U1). Their table HRLHLHPDF795 does not list them, but the pages are there, so 3.0 to 5.0 (19, 20) have them too; 6.0 adds national and UTF-8 arguments (GUID-60E2DD1E). They are refused as not executed yet, with this page ([evidence.md](../../evidence/micro-focus.md#mf-pic-u)); below level 18 as functions which the level does not have.
- 6.0 (21) adds `BIT-OF`, `BIT-TO-CHAR`, `BYTE-LENGTH`, `HEX-OF`,
  `HEX-TO-CHAR`, `NUMVAL-F`, `TEST-NUMVAL`, `TEST-NUMVAL-C`, `TEST-NUMVAL-F` and `TRIM`.
- 7.0, of the same level, adds `TEST-DATE-YYYYMMDD` and `TEST-DAY-YYYYDDD`.
- 8.0 (22) adds `COMBINED-DATETIME`, the five `FORMATTED-` functions,
  `INTEGER-OF-FORMATTED-DATE`, `SECONDS-FROM-FORMATTED-TIME`, `SECONDS-PAST-MIDNIGHT`, `TEST-FORMATTED-DATETIME`
  and `UUID4`.
- 9.0 adds `CONTENT-OF`, which the books of 10.0 and 11.0 do not have, but those of 12.0 do.
- Visual COBOL and Enterprise Developer 2.1 to 2.3 (levels 16 to 18) have the 56 too
  (HRLHLHPDF795 of ED21, ED22, ED22U1, ED22U2 and ED23 on amc.rocketsoftware.co.jp), and so have Net Express 5.0, 5.0 WS3
  and 5.1 WS1 and Server Express 5.1 (level 12; the entries "... Function" of their contents, `lhtocc.htm` and `lrtocc.htm`).
- Visual COBOL 12.0 is of level 24 ("11.0 or later", `LANGLEVEL` of its Directives), and its 87 functions (the topics "The
  ... Function" of "Definitions of Functions") are those of 8.0, `CONTENT-OF` among them.
- Net Express 6.0 (14) and every later one have `BOOLEAN-OF-INTEGER` and `INTEGER-OF-BOOLEAN` (`lhpdf910` and `lhpdf911` of REUZE Developer 6.0d, HRLHLHPDF910, HRLHLHPDF911), which have pages but no line in the table. Both are executed; where a boolean value can be used is in the notes on [bit items](README.md).
- Levels 13 to 15 (Net Express 5.1 WS2 to 6.0 SP1, Visual COBOL R1, HRCDRHCDIR4E) have the 56 of levels 12 and 16, and none of the functions of level 18 or later. `TRIM` is refused there as a function which the level does not have.
  - For level 13 no book tells whether it has the two boolean functions, so they are refused there with that reason.
  - Evidence: [evidence.md](../../evidence/micro-focus.md#mf-functions-13-15).
- Object COBOL 4.1 (level
  10, its default) has 53 of the 56, all but `YEAR-TO-YYYY`, `DATE-TO-YYYYMMDD` and `DAY-TO-YYYYDDD` (section 11.9
  of `lrpdf7.htm`). Level 10 has the 53 of Object COBOL 4.1, as a level has the
  functions of all its products.
- Level 9 (COBOL 3.1, COBOL Workbench 3.1) has the 42 of the 1989 Addendum; the other 11 are refused at level 9
  (see below).
- Levels 7 and 8 have the 42 of the 1989 Addendum, the other 11 are refused: Microsoft COBOL 4.5
  (level 7, "MF(7)") supports them fully (README.DOC of its first disk, "Intrinsic Functions"), and the help of Microsoft
  COBOL 5.0, whose default is `MF "8"` (topic MF of cobol2.hlp), lists these 42 (topic "Intrinsic Functions" of
  cobol1.hlp).
- Below level 7 there are none: `FUNCTION` is a new reserved word "when using MF(7)" (CBL-CMPT.DOC of 4.5;
  `lrares.htm`).

Why level 9 has the 42 too, as no book of its own was found:

- The Language Reference of
  Micro Focus COBOL which HP reprinted for MPE/iX 5.0 ("Copyright (c) 1978-1994 Micro Focus", BB243390047.15064 on
  3kranger.com, `reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/language-reference-*.htm`) is a book of level 10: it
  names MF(10), "additional features in Micro Focus COBOL Version 3.2" (page 81), and has `TYPEDEF` (page 33), which came
  with MF(10) at V3.2 (change notes of COBOL 4.0.5), and the DBCS and NCHAR items which came with V3.1.
- Its intrinsic
  functions are these 42 and no other (pages 47 to 49), and a level has no function which a later product of the same
  line does not have.

Search record before this book was found: [evidence.md](../../evidence/micro-focus.md#mf-functions-level-9).

The other dialects take the functions of their manuals in the same way (`functions_of` in `crates/cobaltite-rules/src/intrinsics.rs`), by the name in `syntax` and, for ISO, its version; another name is refused, as a function of the user where the dialect has those (ISO from 2002, GnuCOBOL), else as a function which the dialect does not have.

The 42 functions of the amendment of 1989 to COBOL 85 (ISO 1989:1985/Amd 1) are the 76 of the Final Committee Draft of COBOL 2002 (15.6 to 15.81 of `iso/iso-iec-fcd-1989-2001.pdf`) but the 34 which its Annex D, item 77, names as new; COBOL 85 itself has none (FIPS PUB 21-2). By dialect:

| Dialect | Functions | Source |
| --- | --- | --- |
| `ISO:1985` | the 42 | the amendment, which the grammar takes as part of COBOL 85: ANSI X3.23a-1989 as FIPS PUB 21-3 (`iso/fips-21-3-ansi-x3.23a-1989.pdf`), sections 2.5 to 2.46 (Table 1, pp. A-30 to A-32), the same 42 as Annex D of the Final Committee Draft of 2001 gives; a refusal names FIPS PUB 21-3. Tested: `iso_1985_functions_are_the_42_of_x3_23a_1989_sections_2_5_to_2_46_fips_21_3` |
| `ISO:2002` | 76: the 42 and the 34 of Annex D, item 77 | Final Committee Draft of 2001, clause 15 |
| `ISO:2014` | 87: those and 11 more, `TRIM` among them | Committee Draft 1.2 of 2009, clause 15 and Annex D.2, item 4 (p. 855); the same 87 in clause 15 of Final Committee Draft 1.0 of 2010 (SC22 N4561, 15.7 to 15.93), which a refusal names. Tested: `iso_2014_functions_are_the_87_of_n4561_clause_15` |
| `ISO:2023`, `ISO` | the 87 of 2014; other names are not known | only the contents of ISO/IEC 1989:2023 are here, which end before clause 15 |
| `GC` | the 115 of GnuCOBOL 3.2, the 12 it does not implement among them | Appendix C of the GnuCOBOL Manual 3.2-dev (pp. 66 to 68), the same as `function_list` of `cobc/reserved.c` of 3.2 but `ABSOLUTE-VALUE`, which only `acu.words` switches on |
| `ACU` | the 42, `ABS` (also `ABSOLUTE-VALUE`), `COUNT-LEADING`, `COUNT-TRAILING`, `INTERVAL-TIMER`, `TRIM` | Appendix F of extend 11.0 (docs.rocketsoftware.com); the last four came with 10.2 (ECN-4487, ECN-4490, pp. 31 and 32 of its release notes). Its `TRIM` takes a second argument, the character to trim: only the first character of it, which is taken away at the start and at the end, and if nothing is left the result has no characters; `LEADING` and `TRAILING`, which it does not have, are refused |
| `RM` | none | the Language Reference of RM/COBOL 12 has no intrinsic function; `FUNCTION` is only a reserved word (Appendix A, p. 445) |
| `ILE` | 60: the 42 and 18 more, `TRIM`, `TRIML`, `TRIMR` and the date and time functions among them | Table 39 and pp. 483 to 519 of the ILE COBOL Language Reference 7.3 (SC09-2539-09) |
| `TANDEM` | the 42, `TEST-NUMVAL`, `TEST-NUMVAL-C` | tables 97 to 100 and pp. 699 to 742 of the NonStop COBOL Manual (862332-003) |
| `FUJITSU` | 56: the 42 and 14 more, as `ADDR`, `STORED-CHAR-LENGTH` and five of .NET | 2.7, 6.6 and 12.9 of the NetCOBOL Language References V10.2 to V12.2, the same in all five |
| `HITACHI` | those which 拡張仕様編 and 使用の手引 name, 40 of the 42 among them (not `ORD-MAX`, `ORD-MIN`); other names are not known | 拡張仕様編 (3021-3-605-60) and "COBOL2002 使用の手引 手引編" (3021-3-602-40); its standard functions are in "COBOL2002 言語 標準仕様編", which is not to be had ²⁶ |

²⁶ The functions of `HITACHI`:

- Its standard functions are in "COBOL2002 言語 標準仕様編", chapter 11, which is only on CD-ROM (the list of
  manuals on itpfdoc.hitachi.co.jp).
- 拡張仕様編 (3021-3-605-60) names `ADDR` (15.4.3), the functions of OLE2 (18.5) and of Unicode (25.5), those
  whose digits 21.10.2 extends (`ANNUITY`, `INTEGER`, `MAX`, `MOD` and others), `TRIM`, `LENGTH`, `CURRENT-DATE`
  and `WHEN-COMPILED`.
- "COBOL2002 使用の手引 手引編" (3021-3-602-40) names the functions which raise exceptions (21.8.1 (1), pp. 426
  and 427), the four `EXCEPTION-` functions (21.7.1, p. 420) and `STANDARD-DEVIATION` and `VARIANCE`
  (-PortabilityCheck, p. 723).
- The sections which they cite of 標準仕様編 (11.18 `CURRENT-DATE`, 11.22 to 11.25 the `EXCEPTION-` functions,
  11.32 `LENGTH`, 11.72 `WHEN-COMPILED`) are not in the order of ISO, so its list cannot be taken from ISO.
- Chapter 11 of 標準仕様編 has at least 71 sections (`WHEN-COMPILED` is 11.71 or 11.72 by the edition of
  拡張仕様編), more than the functions known here, so it has others, but which is not known.
- The other manuals searched name no function besides these; `NCHARPOS` in 25.5.5 is a data item.

Search record for 標準仕様編 and the names of functions: [evidence.md](../../evidence/README.md#hitachi-functions).

The functions of `ISO:1985`, `ISO:2002` and `ISO:2014` are thus those of drafts, as the published standards are not here (the samples of 2014 and 2023 end in their contents, at 15.3), and a refusal says so: `FUNCTION TRIM, which ISO COBOL 2002 does not have, as a function of the user; by its Final Committee Draft (2001), a draft, as the published standard is not here`.

An edited picture can have `P` after all of its digits, as in `ZZZPP`, or before them if they are only
`9`. Others are refused, such as `VPPZZ`, of which cobc 3.2 makes something odd. For a number which is too
large for such an item there is a size error, which cobc finds only if it has as many digits
more as there are `P`.

`NUMVAL-C` takes the currency sign of its second argument, or else the one of the program.
Letters of it have to be in the same case. cobc 3.2 gets a number from most texts which do not
have the right form, for which `cobaltite run` ends with an error, and its `TEST-NUMVAL-C` only
knows the first character of the sign. Neither is followed.

The literal of `CURRENCY SIGN` can be any alphanumeric literal, so also a hexadecimal one: `X"40"` is `@`, as it is for cobc 3.2. Without `PICTURE SYMBOL` it has to be one character, and with it the symbol is the literal of `PICTURE SYMBOL`. A hexadecimal literal must have pairs of hexadecimal digits only: `X"+4"` is refused.

The characters which each compiler excludes are refused:

- For IBM those of the clause on p. 129-130 of the Language Reference of Enterprise COBOL 6.4.
- For Micro Focus those of HRLHLHPDF205 for the dialect MF (`C` and `R` are allowed, `E`, `N` and `G` are not, and a symbol in lower case is the one in upper case).
- For GnuCOBOL those which cobc 3.2 refuses (as IBM, but `G` and `U` are allowed).
- The currency string of `PICTURE SYMBOL` must not have digits or `+ - . ,` (and `*` for Micro Focus and GnuCOBOL), and for Micro Focus it has at most 32 bytes, counted in the encoding of the source: ≒, which Shift_JIS has at X'81E0' and X'8790', is two either way; a U+FFFD, whose bytes are not known, is refused (test `currency_string_bytes_in_the_encoding_of_the_source`).

How the currency string is edited:

- Where that string is not the symbol, as `"EUR" WITH PICTURE SYMBOL "@"`, the first occurrence of the symbol in a picture adds the characters of the string to the size of the item and each other one adds one, and editing puts in the string where the symbol would go, by fixed or floating insertion; moving from the item takes it off again (p. 210 and 221-223 of the Language Reference of Enterprise COBOL 6.4, HRLHLHPDF40G).
- Where zero makes the item all spaces or all asterisks (`BLANK WHEN ZERO`, or `Z` or `*` for every digit, p. 224), so are the positions which the string adds.
- A symbol in lower case without `PICTURE SYMBOL`, as `"f"`, is put in as it is written, for IBM and Micro Focus; for IBM `"F"` and `"f"` are different symbols (p. 129-130), and two which differ only in case are refused, as pictures are read here in upper case (the test `symbols_in_lower_case`).
- For IBM a letter in a picture in the other case than the currency symbol is no symbol: with `"f"`, `PIC FF9.99` is refused ("Unlike all other PICTURE clause symbols, currency symbols are case sensitive", p. 129). Micro Focus takes it as the same symbol (HRLHLHPDF205), and so do the others here. The same holds for the sign of the option `CURRENCY('f')`.
- cobc 3.2 puts in only the symbol, which is followed for GnuCOBOL.
- Without its second argument, `NUMVAL-C` takes the currency string for Micro Focus (HRLHLHPDF711) and "the currency symbol specified for the program" for IBM (p. 607); for GnuCOBOL, which does not tell, it is refused.

A currency string with characters which are not in ASCII, as `"€" WITH PICTURE SYMBOL "Q"`, is edited with the bytes which it has in the encoding of the source, for Micro Focus in `run`, compiled programs and Java (HRLHLHPDF205; the tutorial on `JSON GENERATE`, abk1742952287635). `JSON GENERATE` and `XML GENERATE` of such an item end the run, as of all characters beyond ASCII ([UXJ025](../../unspecified-behaviour.md#registered-points)). For IBM it is refused.

- **A character of several bytes**, as the euro in UTF-8: "the number of characters" which it adds to the size of the item (HRLHLHPDF40G) does not tell whether these are bytes. The value can be used in `MOVE`, `DISPLAY`, comparisons and arithmetic. Each place which needs the length is refused before the run, unless [UDT066](../../unspecified-behaviour.md#registered-points) is `unguaranteed`, which counts bytes: `LENGTH OF`, an item behind it in its group, `REDEFINES`, a table, the record of a file, a `MOVE` of its group. `cobaltite layout` and the graph count bytes and mark the length as assumed.
- **Without `PICTURE SYMBOL`** a sign of several bytes is refused ([UDT067](../../unspecified-behaviour.md#registered-points)); one of one byte, as the euro in windows-1252, is the symbol too. The length of an item with such a sign of several bytes is not known, and `cobaltite check` tells why.
- Refused as well: such a string with `CHARSET"EBCDIC"` or `RUNTIME-ENCODING`, and in an item of `USAGE NATIONAL`.

Where the sign of the argument of `NUMVAL-F` and `TEST-NUMVAL-F` can be, the rule `run.numval-f-sign` decides. For IBM it is `"before"` and for Micro Focus `"before-and-in-exponent"`: their pages draw the sign only before the number (p. 609 of SC27-8713-03; GUID-5166B535 and GUID-65449310), so `1.5-` and `12CR` are not numbers there, and `TEST-NUMVAL-F` gives the position of the sign. The diagram of Micro Focus has no way around the sign of the exponent: `1.5E+3` is a number, `1.5E3` is not, nor is one with more than 16 digits before an exponent ([what to change](../../using/strings-functions.md)). For GnuCOBOL it is `"before-or-after"`, measured with cobc 3.2 (`PROBE63`, with `-std=default`, `ibm` and `mf`): without an exponent the sign can come after the number, also as `CR` or `DB`, as for `NUMVAL`. The COBOL 85 standard has no `NUMVAL-F`; `ISO1985` has `"before"`, as IBM.

For GnuCOBOL a power with an integer exponent has all its digits, others have 96, and
`2 ** 3 ** 2` is 2 ** 9. For IBM it is 8 ** 2, and an exponent with decimals makes the whole
expression one in floating point, with the result nearest to the exact one. Otherwise
the result has all digits before some are cut off, as the Programming Guide says. An exponent with a
division or `**` in it is refused there. If there is no result, such as for
`0 ** 0` or `(-3) ** 0.5`, there is a size error; without `ON SIZE ERROR` it goes on as the manual
of IBM says, but without its message, and as with cobc 3.2. A condition with one ends the program
for GnuCOBOL. cobc 3.2 computes `3 ** -1` as 9 if both are literals, which is not followed.

An edited number which is moved to a number is the one which was edited. It has to have the
form of its picture, otherwise the program ends with an error, where cobc 3.2 takes the digits it finds.
It also loses the sign of `DB`, which is not followed.

`INSPECT` of a number with a sign sees only its digits, and the sign stays as it is. They can only be
replaced by other digits. In the phrases of `INSPECT` a number with a sign is refused for GnuCOBOL,
which finds its bytes as they are stored.

`STOP` with a literal shows it, and waits for a line of the standard input. At its end the program goes on
at once, as with cobc 3.2, and so it does with a [description of the input](../../using/input/README.md) which does not
have `accept = "standard-input"`.

An `EXTERNAL` file is the same for all programs which have it. Each sets its own
`FILE STATUS`, and executes its own declaratives. `CANCEL` closes such files with cobc
3.2, as does the end of an `INITIAL` program; by the manual of IBM it only closes the others.
That also wants the descriptions to agree, with a `RELATIVE KEY` which is `EXTERNAL`. cobc
does not check this, and takes the description of the first program, with its item for `DEPENDING ON`,
but not its `RELATIVE KEY`; this is refused. If a program writes such a file
with `ADVANCING`, it has lines for all of them. For IBM a program without `ADVANCING`
cannot write it then, as it is not known what happens.

For indexed and relative files some things of cobc 3.2 are taken for mistakes, and
not followed: a sequential `DELETE` or `REWRITE` of a relative file goes by the
`RELATIVE KEY` and not by the record which was read, `REWRITE` makes a relative
record which is not there, a sequential `REWRITE` fails with 22 if the file has
alternate keys, and `GIVING` writes all records to the same number of a relative
file with `ACCESS DYNAMIC`. Nor that a sequential `REWRITE` of an indexed file can change the
primary key, where here the `FILE STATUS` is 21, and that in a relative file with `ACCESS DYNAMIC`
`WRITE`, `REWRITE` and `DELETE` of another record move what `READ NEXT` reads.

`READ PREVIOUS` is there for the indexed files of GnuCOBOL, with each key and with duplicates, and goes
the same way as with cobc 3.2 after `START`, at both ends of the file, and mixed with `READ NEXT`.
It is refused for relative files, as cobc 3.2 reads wrong records there. For Micro Focus see
[READ PREVIOUS of Micro Focus](execution.md#read-previous-of-micro-focus).

What locks do is only seen by another program which has the same file open. `cobaltite run` does not keep others
out, and does not notice their locks: `LOCK MODE`, `SHARING`, `RETRY`, the phrases for locks and `UNLOCK` are
accepted for GnuCOBOL, and do nothing. Within one program cobc 3.2 does not show an effect either. `ALLOWING`,
`MASS-UPDATE` and `FOR LOCK` are refused, as are locks for the other dialects. For Micro Focus see
[LOCK MODE and SHARING of Micro Focus](execution.md#lock-mode-and-sharing-of-micro-focus).

`EXCEPTION-STATUS` and `EXCEPTION-FILE` tell the last exception as cobc 3.2 does without `-debug`. Where it is not
known which one that is, such as after a result was cut off without `ON SIZE ERROR`, or after `SORT`, asking for it
ends the program with an error. `MODULE-DATE`, `MODULE-TIME` and `MODULE-FORMATTED-DATE` are when the program was
started, as for `WHEN-COMPILED`. These are refused, as they depend on something else than the program:
`EXCEPTION-STATEMENT` and `EXCEPTION-LOCATION` on the options of cobc, `MODULE-PATH` and `MODULE-SOURCE` on the
computer, and `LOCALE-…` on its locale.

For reports the two differ a lot. Enterprise COBOL itself does not have them, only an
optional precompiler, which was not at hand. So for IBM they go by the rules of COBOL 85,
with a form feed between the pages. For GnuCOBOL the printed file is that of cobc 3.2: pages
end with empty lines, and are one line shorter than `PAGE LIMIT` says in most cases, and
only at the start of a `GENERATE` it is looked whether the page is full. Where cobc prints
something which does not make sense, the program is refused: a report without `PAGE LIMIT`,
`NEXT GROUP` with the number of a line, `PAGE FOOTING` with `LINE PLUS`, `CONTROL HEADING`
on the `NEXT PAGE`, `REPORT FOOTING` with several lines or on the `NEXT PAGE`, `USE BEFORE
REPORTING` for other groups than those for controls, changes of `PAGE-COUNTER`, and the
items with `SUM` in the `PROCEDURE DIVISION`.

Some things of cobc 3.2 are taken for mistakes, and not followed. It does not go by `UPON`
and `RESET`, and adds up other totals wrongly if there are several in a group. It repeats
the headings if several controls have one, and never prints `CONTROL HEADING FINAL`. After a
`NEXT GROUP` which goes past the page, or a `LINE PLUS` which goes past the `PAGE FOOTING`,
the next page has its lines at the wrong place. And it goes on after an `INITIATE` without
the `TERMINATE` before it, and a `GENERATE` or `TERMINATE` without `INITIATE`, where the
program ends with an error here.

For a file with `LINAGE` the two differ in what a `WRITE` without `ADVANCING` does. For IBM
it is as `AFTER ADVANCING 1`. With cobc 3.2 each record is a line of its own, without the
spaces at its end. If the numbers of lines are not valid, the `FILE STATUS` is 57 for
GnuCOBOL, and for IBM the program ends with an error.

`RECORD CONTAINS` with one number says for IBM how long all records are, also if the program
describes shorter ones: the rest is what is in the record area. For GnuCOBOL each record
keeps its own length, and the number is only the largest one. If the numbers do not agree
with the records, the program is refused for IBM, and for GnuCOBOL those of the records count, as with
cobc 3.2. That also gives the `FILE STATUS` 39 when an empty file is opened which is
described with records of different lengths; this is not followed.

After `READ` gives a record which is shorter than the record area, the rest of the area is undefined
for IBM, and stays as it was for GnuCOBOL (`kept`).

- Evidence for IBM: "READ statement notes" and "Processing files with variable-length records or multiple
  record descriptions" in the Language Reference of 6.4, and "VLR" in the Programming Guide of 6.4. That
  is so for sequential, relative and indexed files.
- The exception are line-sequential files, where it is
  spaces ("Reading records from line-sequential files" in the Programming Guide of 6.4), as for all
  compilers here.
- No IBM manual says what the bytes hold: all which speak of them call them undefined, from OS/VS COBOL
  of 1983 to Enterprise COBOL 6.4. The search is in [evidence.md](../../evidence/README.md#ibm-rest-of-area), and
  the error message names it.
- Programs which use these bytes stay refused: the user decided so (ANSI X3.23-1985 READ
  general rule 13; ISO/IEC FCD 1989:2001 B.2 item 39; CD 2009 A.2 item 42). None of the 14 NIST programs
  concerned lets the bytes decide a PASS or FAIL; 12 stay refused, and RL207A and RL209A run by the
  `MOVE` rule below ([evidence.md](../../evidence/README.md#ibm-rest-of-area) has the table).

This is the rule `rest-of-area = "undefined"` (`crates/cobaltite-ir/src/undefined.rs` has these rules):

- The interpreter, Java and compiled
  programs end the program with the same error when a statement uses such bytes before something was put
  there: `MOVE`, `DISPLAY`, comparisons, computing, subscripts and reference modification, and the part of
  the record which `WRITE` and `REWRITE` write.
- A `MOVE` of characters to characters does not use the bytes it moves: it puts them into each receiving
  item as they are, and the undefined ones stay undefined there. Only a later use of them is an error.
  - Evidence: "Alignment rules" (p. 174: from the left, truncated or padded with spaces on the right),
    "Elementary moves" (p. 403), "JUSTIFIED clause" (p. 198: from the right) and "Group moves" (p. 405:
    a group move is an alphanumeric-to-alphanumeric move, also to a numeric or edited item), in the
    Language Reference of 6.4.
  - So a `MOVE` of the whole record to another item is no error, as in NIST IX217A and SQ224A; what is
    truncated never reaches the receiving item.
  - An elementary item moved to a numeric or edited item is converted, which uses all of it.
  - `WRITE ... FROM`, `REWRITE ... FROM` and `INITIALIZE` move the same way ("FROM phrase", pp. 304,
    432 and 473; "INITIALIZE statement", p. 352), in Java too: the record gets the marks before the part
    which is written is checked.
  - `RELEASE ... FROM` is a `MOVE` and then the `RELEASE` ("RELEASE statement", p. 430). So the
    record gets the marks, and is then used as a whole: a shorter record of the `SORT` takes only its own
    bytes. `RELEASE` changes nothing else in storage, so the marks stay after it.
  - Java follows this in these statements only; in others the sending item is checked as used.
- A mark goes only where and when a value is stored. So a statement which stores nothing of the program, as
  `CANCEL`, `SORT` or `FREE`, takes none, and `INITIALIZE` leaves those of `FILLER` and of the items which it
  passes over; a use of these goes on with a warning ([what that changes](../../using/other-results.md#undefined-bytes-after-sort-cancel-initialize-and-other-statements)).
  - `STRING` changes only the part of its item which it fills ("STRING statement", p. 461), `INSPECT`
    only some characters, and which ones `UNSTRING` changes is not followed either. So all that these use
    is checked, their receiving items too.
  - A program with such a statement does not carry marks with `MOVE`: there a `MOVE` of undefined bytes
    is the error, as the use of undefined bytes stays refused. The same holds for `JSON` and `XML` statements,
    reports, `ACCEPT` on the screen, `ACCEPT ... FROM ENVIRONMENT` and sections with parameters.
  - Nor are marks carried into storage which other programs use: `LINKAGE`, `EXTERNAL` and `GLOBAL`
    items. A `MOVE` of undefined bytes to them is the error.
  - Nor does a program carry marks which can go back to the program which called it (`USING`, or a
    `GOBACK`, `EXIT PROGRAM` or end of its procedure division which can be reached), unless it is the
    first program of the run. Its own `WORKING-STORAGE` keeps its contents until the next call, and
    marks carried there would have to be kept across the calls; this is not done, so there a `MOVE` of
    undefined bytes is the error.
    - In Java the first program of the run is the one whose class gets `main`, which no other
      program calls; it need not be the first source (`ksub.cbl kmain.cbl` starts with `KMAIN`).
      Every program which others call is never the first.
- Storage which is gone has no marks: what is freed, `LOCAL-STORAGE` when the program comes back, and a program
  which is cancelled. `CANCEL` in a program called leaves the undefined bytes of its caller's record undefined.
- A `CALL` uses its arguments, and passing undefined bytes is the error, at the `CALL`.
  - Evidence: `BY REFERENCE` the item "occupies the same storage area as the data item in the called
    program", and `BY CONTENT` the program called gets its value ("CALL statement", pp. 320 and 321).
    No program called checks what its `LINKAGE` items have, so it cannot carry the marks.
  - What is after an argument `BY REFERENCE` in its record is used only if the program called has a
    longer parameter: both "must describe the same number of character positions" (p. 320).
    - The run stops at the `CALL`, before the program is entered, if bytes there are undefined which
      the parameter has. The longest description counts: records which redefine the parameter, and the
      most occurrences of `OCCURS DEPENDING ON`; `OCCURS UNBOUNDED` reaches the end of the record.
    - A parameter passed on is asked for at the `CALL` which passes it on.
    - Where `[[calls]]` of a description answers the `CALL`, the rest of the record counts
      as used, as it is not known how much of it that uses. [MQ](../../execution/communication.md#the-bytes-which-a-call-uses) and DL/I
      where they are executed ask only for the bytes their pages tell the program to fill ([an I/O area which is filled in part](../../using/input/README.md#an-io-area-which-is-filled-in-part)).
    - A program which is not there uses nothing: `ON EXCEPTION` is done, or the run ends as there is
      no such program.
    - Java too asks for what is behind the argument only as far as the parameter goes, but not for a
      parameter which the program called uses if it is longer than the argument: by a literal the program
      is refused when it is translated, by a name in an item or a pointer the run stops at the `CALL`
      ([the guide](../../using/other-results.md#a-call-with-a-part-of-a-shorter-record)).
  - A `CALL` also uses the records of `GLOBAL` files, whatever it calls, as a contained program uses
    them as its own. So calling with undefined bytes in a `GLOBAL` record is the error too.
  - A run in which a program takes or sets the address of a `LINKAGE` item and a `CALL` passes an item
    of such a record `BY REFERENCE` is refused before it starts: the program called could keep the
    address and read the record in a later call, which is not followed.
  - Only the record areas of the program's own files are followed. A `READ` which gives a shorter
    record of an outer program's `GLOBAL` file in a contained program, or of an `EXTERNAL` file, ends
    the run as not supported; a record as long as the area is read as usual.
  - `INVOKE` and `EXEC CICS LINK` or `XCTL` with `COMMAREA` are calls too. `INVOKE` passes its
    arguments `BY VALUE` (p. 363), so they are used and none of their marks is forgotten; the
    `COMMAREA` is passed as `BY REFERENCE` (LINK, p. 391 of the CICS TS 5.3 Application Programming
    Reference), so it is used with the whole record it is in, its marks are forgotten after `LINK`, and it
    counts for the refusal of kept addresses above. A program which passes its own `DFHCOMMAREA` on uses
    as many bytes as `LENGTH` tells.
  - Other `EXEC CICS` commands, `EXEC DLI` and `EXEC SQL` hand data over too, so what they send is
    checked, like an argument. None of them forgets marks in advance: what CICS, DL/I or SQL puts
    into storage loses its marks where it is put, and only there.
    - `EXEC CICS`: every name or number in an item before the command, and exactly the bytes
      which the command sends from a data area, where it takes them: every area except `INTO`
      (`FROM` of `WRITEQ TS`, "the data to be written to temporary storage", p. 864 of the CICS TS
      5.3 Application Programming Reference; also `WRITEQ TD`, `START`, `SEND`, `WEB SEND`,
      `PUT CONTAINER`, `WRITE`, `REWRITE`, `RETURN COMMAREA`, `RIDFLD`, `DOCUMENT` data,
      `SYMBOLLIST` and `VALUE`, `URL`, `HTTPHEADER`). With `LENGTH`, `FLENGTH` or `FROMLENGTH`
      these can be fewer bytes than the item has, or run past it to the end of its record, and a
      subscript or reference modification moves them. `INTO` gets only as many bytes as the data
      has, and none after `QIDERR`, `ITEMERR` or `NOTFND`; the rest keeps its marks. `SET`
      and a `LENGTH` which the command sets lose the marks of the bytes they get.
      `SEND MAP FROM` without `cics.mapsets` sends only the named fields of the symbolic map
      which are not LOW-VALUES (dfhp4_sendmap), so only their bytes are checked, not `FILLER`.
    - `EXEC DLI`: every name or number before the command, and exactly the bytes sent, where
      they are taken: the segment in the I/O area of `ISRT`, `REPL`, `DLET` and `LOAD` (without
      `SEGLENGTH` it can run past the item), `KEYS`, and the areas of `LOG`, `CHKP` and `SYMCHKP`.
      `INTO` and `KEYFEEDBACK` are received; after `GE` nothing is put there.
    - `EXEC SQL`, where the statement reads them: the input host variables with their indicators,
      "to pass data to the database" (Pro*COBOL Programmer's Guide 10.2, 2-5), also those of the
      cursor which `OPEN` opens, the text of `PREPARE` and `EXECUTE IMMEDIATE`, `FOR`, `ABSOLUTE`,
      LOB buffers, descriptors and SQLDAs; each row of a host table which is sent, as many as `FOR`
      says. Of a `VARCHAR` input value only the characters its length covers are checked; a host
      variable with the text of a dynamic statement is checked whole, `VARCHAR` too. Output host
      variables are not checked, and a host variable which gets nothing (a `NULL`, `NOT FOUND`,
      `COMMIT`) keeps its marks.
  - At the `CALL` only the marks of its `BY REFERENCE` arguments are forgotten: the rest of a record
    which was passed in part stays undefined. The `RETURNING` item is defined when it gets its value. With
    `ON EXCEPTION` or `ON OVERFLOW` it "is not changed" (p. 323), and stays undefined.
  - The marks of a record which is `GLOBAL`, `EXTERNAL` or of a `GLOBAL` file, or whose address a
    statement takes, stay too, though another program can change it: a later use of its undefined
    bytes is refused rather than let through.
  - A program with a `CALL` still carries no marks with `MOVE`.
- What `ACCEPT ... FROM ENVIRONMENT` of Micro Focus leaves undefined is not carried either:
  HRLHLHPDF801 says only that the item is undefined, so a `MOVE` of it is the error.
- Only the program's own items in the record area, and the items to which a `MOVE` carries its bytes, are
  checked, not those which point there, and only for files whose records can be shorter than the area by
  their descriptions.
- The bytes themselves are spaces,
  which is what a program sees where it is not told. `READ ... INTO` of characters or of a group moves only the record which was read,
  so the rest of the item which gets it has spaces, as `MOVE` pads it.
- Java checks the places of a statement
  at its start, so a `PERFORM VARYING` whose `FROM` or `BY` uses such an item is not translated.

By the rules of GnuCOBOL control characters are not written to a `LINE SEQUENTIAL` file, with
the `FILE STATUS` 71, and reading a line which has one gives 09. Tabs and a few others are no
error when they are read. For IBM they are written and read like others.

`RECORD DELIMITER`, `PADDING CHARACTER` and `VALUE OF` do nothing, as there are no blocks and
no tapes; only [`VALUE OF FILE-ID`](../../using/file-id.md) can name the file. For GnuCOBOL `RECORD DELIMITER IS LINE-SEQUENTIAL` makes a file `LINE SEQUENTIAL`. For Micro Focus from 4.0 on `LINE-SEQUENTIAL` and `BINARY-SEQUENTIAL` are refused
where they name another kind than the file has, as the pages disagree: [`UFI053`](../../using/record-delimiter.md).

The same goes for a number which is too long for a picture with floating signs. cobc 3.2
moves -10156.00 to `PIC +(4)9.99` as `-0156.00`: the digit which is lost still ends the
suppression of zeros. `cobaltite run` makes ` -156.00` of it.
