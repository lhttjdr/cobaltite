# Notes on the versions table

English · [简体中文](../../zh/dialects/compatibility-notes/README.md) · [日本語](../../ja/dialects/compatibility-notes/README.md)

The reasoning and sources behind single cells of the versions tables, note by note, each reachable by its note number.

Related: [compatibility](../compatibility/README.md) · [evidence](../../evidence/README.md) · [dialect-versions](../dialect-versions.md) · [all docs](../../README.md)

The details behind the notes of the tables in [compatibility.md](../compatibility/README.md#dialects-and-versions), moved here to keep those notes short.

<a id="note-2"></a>

## Note 2: levels and versions of Micro Focus

The numbers are the levels of the directive `MFLEVEL` (`LANGLEVEL` since 11.0): 10 is COBOL 3.2, 11 Net
Express 3.0, 12 Net Express 4.0 to 5.1 and Server Express 4.0 to 5.1, 13 to 18 Net Express 5.1 WrapPack 2
to Visual COBOL and Enterprise Developer 2.2 Update 2, 19 their 3.0 and 4.0, 20 5.0, 21 6.0 and 7.0, 22 8.0
and 9.0, 23 10.0 and 24 11.0 (HRCDRHCDIR4E of 2.2 Update 2 and 11.0). Server Express 2.0 and 2.2 SP1 and Net
Express 3.1 are of level 11, the highest of their tables of reserved words. Each product with a table of
its own is a version (`MF:NE-4.0`), and a level with products stands for the latest of them (`MF:LEVEL-12` is
`MF:NE-5.1`); a level without one, as `MF:LEVEL-5`, takes the table of the nearest product. All are in
[dialect-versions.md](../dialect-versions.md). 12.0 adds no level (Cumulative Changes 12.0).

- [Micro Focus: Language References and diagrams](diagrams.md#micro-focus-language-references-and-diagrams)
- [IBM Enterprise COBOL: Language References and diagrams](diagrams.md#ibm-enterprise-cobol-language-references-and-diagrams)
- [RM/COBOL: Language Reference and diagrams](diagrams.md#rmcobol-language-reference-and-diagrams)
- [Hitachi COBOL2002: 拡張仕様編 and diagrams](diagrams.md#hitachi-cobol2002-拡張仕様編-and-diagrams)
- [ACUCOBOL-GT: Reference Manual and diagrams](diagrams.md#acucobol-gt-reference-manual-and-diagrams)
- [Note 4: strict mode by level of Micro Focus](strict-mode.md#note-4-strict-mode-by-level-of-micro-focus)
- [Note 5: reserved words of each Micro Focus version](strict-mode.md#note-5-reserved-words-of-each-micro-focus-version)

<a id="note-6"></a>

## Note 6: layouts of Micro Focus

`SYNCHRONIZED` and 64 bits are done (see [more on record layouts](../compatibility/README.md#more-on-record-layouts), notes ²¹ and ²⁰). For the sizes of the pointer usages:

- `THREAD-POINTER` is as long as an address, 8 bytes with `P64`. It holds the handle of a thread, which the library routines take as a `cblt-pointer` (`USAGE POINTER`), and the examples pass such an item `BY VALUE` as the thread-id of `CBL_THREAD_IDDATA_GET` (mtwrit and mtcblr of Server Express 2.2, BKMTMTWRITS012 and 014 of Visual COBOL 8.0).
- `FUNCTION-POINTER`, `EVENT-POINTER`, `MONITOR-POINTER`, `MUTEX-POINTER` and `SEMAPHORE-POINTER`: no manual gives their size (searched on the web too, 2026-12-17 and 2026-12-18; below), so items with them are refused ("the length of ... is not known").
- `PROCEDURE-POINTER` "with a mainframe dialect" is done, for the dialects of IBM from COBOL/370 on, as the only difference between COBOL/370 and VS COBOL II is that a procedure-pointer is 8 bytes by default and not 4 (HRLHLHNOTN of 2.1 to 11.0; lrfrnt of Object COBOL 4.1, Net Express 3.0 to 4.0, Server Express 2.0 to 4.0).

Tests: `nchar_items` in `crates/cobaltite-interp/tests/micro_focus.rs` and `micro_focus_dialects` in `crates/cobaltite-rules/src/options.rs`.

The size of `PROCEDURE-POINTER` by dialect:

- `DIALECT"ENTCOBOL"`, `"MVS"` and `"OS390"`, which set `NOCOBOL370`, give 8 bytes from 8.0 (level 22) on and 4 before (HRLHLHCLANU945 of 2.1 to 7.0 says only "COBOL370 directive").
- `"COBOL370"` to `"COBOL372"` give 8 by the `COBOL370` they set.
- `"OSVS"`, `"DOSVS"` and `"VSC21"` to `"VSC24"` stay at 4.
- `"BS2000"` of the Siemens mainframes is not decided.

But these values of `DIALECT` are all refused for other directives which they set.

The pages are the same across versions:

- The pages of storage (`HRLHLHCLANU903` to `HRLHLHCLANU950`, among them POINTER and PROCEDURE-POINTER, 944 and 945) are the same in 2.1, 2.2, 2.2 Update 1, 2.2 Update 2 and 2.3, and so are those of `USAGE` and `SYNCHRONIZED` (`HRLHLHPDF40L` to `HRLHLHPDF40Q`), but for their titles (compared without markup and white space, 2026-12-18; `reference/micro-focus/enterprise-developer-<v>-ja/`).
- Those of 12.0 are those of 11.0 (`HRLHLHCLANU945`: "If a mainframe dialect or P64 directive is specified, then eight bytes of storage are allocated"; the pages of USAGE, SYNCHRONIZED, OCCURS, PICTURE, COMP-X and COMP-5, COMP-3, COMP-1 and COMP-2 the same text, POINTER and POINTER-32 with one more link; `reference/micro-focus/visual-cobol-12.0-en/`).
- Those of 8.0 and 9.0 are those of 11.0 (in Japanese, compared without markup and white space). Those of 10.0 in English say what those of 12.0 say; the Japanese ones of 10.0 are the files of 8.0 and 9.0 ([table](../dialect-versions.md)).

Searched for the sizes of the five on 2026-12-18 too, with nothing found:

- the pages of the synchronization primitives (`BKMTMTSYNCS007` to `S011`), of their library routines (`HRCLRHCALL36`, `38`, `46`, `48`, whose handles are `USAGE POINTER`, with no word of the usages), `HHMXCHMIXL16` and GUID-8A3FBCAA of 5.0, 8.0 and 11.0 on amc, which give the size of POINTER and PROCEDURE-POINTER only;
- the phrases "mutex-pointer", "event-pointer", "semaphore-pointer", "monitor-pointer" and "function-pointer" in all books of docs.rocketsoftware.com, which are in the Language Reference (MOVE, HRLHLHPDFA02; SET, HRLHLHPDFC03, which says that one of them references the item another one references), the tables of reserved words, JSON and XML GENERATE and the Messages Reference Guides of 9.0 to 13.0, with no size;
- `mtsync`, `mtcblr` and `mtwrit` of Server Express 2.0 and `mtsync` of Net Express 3.1 in the Wayback Machine;
- the web.

◐: levels 1 to 9 and 13 to 15, which have no Language Reference of their own, take the layouts of the nearest version which has one.

- [Note 17: what is executed of Pro\*COBOL](procobol.md#note-17-what-is-executed-of-procobol)
- [Note 18: what each version of Pro\*COBOL has](procobol.md#note-18-what-each-version-of-procobol-has)
- [Note 19: OpenESQL](procobol.md#note-19-openesql)

<a id="note-21"></a>

## Note 21: `SYNCHRONIZED` with Micro Focus

By default (`NOIBMCOMP`) the clause is documentary only (HRLHLHPDF40N); with `IBMCOMP`, `COMP` and `COMP-5`
are aligned on their size (HRLHLHCLANU936, 938). Uncertain, with no offset: `POINTER`, `PROCEDURE-POINTER`,
`PROGRAM-POINTER`, `INDEX`, `COMP-1`, `COMP-2` and `OBJECT REFERENCE` with `SYNC` under `IBMCOMP` (HRLHLHCLANU944
and 945 give no count of padding bytes); binary items with `SYNC` under `MFSYNC` which have not 1, 2, 4 or 8 bytes (HRCDRHCDIR83). Under `ACUSYNC` or `DIALECT"ACU"`
binary items stand on 2, 4 or 8 by their bytes, and a group on its largest boundary, with a length which is a multiple of it (GUID-363C40C7,
BKRFRFDATAS046); `UDI081` refuses the rest. Tests: `micro_focus_sync_is_documentary_by_default`,
`micro_focus_sync_with_ibmcomp`, `micro_focus_mfsync_hrcdrhcdir83`, `micro_focus_acusync_guid_363c40c7` and
`micro_focus_acusync_untold_guid_363c40c7_hrcdrhcdir83` in
`crates/cobaltite-semantics/tests/model.rs`, and `synchronized_items` in `crates/cobaltite-interp/tests/micro_focus.rs`.

<a id="note-22"></a>

## Note 22: `STRING` into a numeric item, and items in parentheses in a relation (B4)

Both stay refused by default. No page tells what the compiler does with such a program (the severity of its messages depends on directives, HRERRHSERR01), so they are the points `UDT042` and `UDT043` of [the registry](../../unspecified-behaviour.md#registered-points), which `unguaranteed` accepts. ISO, IBM and GnuCOBOL take a number of USAGE DISPLAY as the receiver of `STRING`, and GnuCOBOL compares an item in parentheses as without them ([evidence](../../evidence/README.md#mf-syntax-rule-violations-t0412)).

The same holds for a selection subject or object of `EVALUATE` in parentheses, which is an arithmetic expression too (HRLHLHPDF903, syntax rule 6a and general rule 1c):

- MF: an alphanumeric item there is `UDT042`, as a subject, as an object, after NOT, nested and in a range; a numeric item reaches no point (test `alphanumeric_items_in_parentheses_in_evaluate_hrlhlhpdf903`).
- ISO 1985 (6.13.3 rule 6a, VI-85), ISO 2002 (14.10.12 rule 7a) and IBM (EVALUATE, p. 356): refused with the pages of the relation condition (test `alphanumeric_item_in_parentheses_in_evaluate_by_dialect_vi_85`).
- GnuCOBOL: cobc 3.2 with -std=default, mf, ibm and cobol85 compares as if the parentheses were absent, and so does the GC dialect (same test).

All 86 folders under `reference/micro-focus` were checked on 2026-12-19, English and Japanese, by
the text and the page IDs, with every dialect icon (as alt text, as the GIF, `dialov.gif`, or as the comment
`<!--DIAL TYPE=OV-->`). The rule for `STRING` is the same in every version: identifier-3 "must represent an
elementary alphanumeric data item without editing symbols or the JUSTIFIED clause" (一意名-3は、基本英数字データ項目とする。
編集記号またはJUSTIFIED句を伴っていてはならない), with no icon. The only icons on the receiving item are `[ANS85]`, no
reference modification; `[MF]` or `[MF][OS390]`, reference modification; `[ENT][MF]`, a dynamic-length item (ED and
VC 7.0 and later, Japanese); and `[Rocket][Enterprise COBOL for z/OS]`, NATIONAL or UTF-8 when all three operands
match (VC 11.0 and 12.0, English). The relation condition has only "A nonnumeric literal can be enclosed in
parentheses" (文字定数はかっこで囲むことができる), always under OS/VS COBOL and VS COBOL II and never `[MF]`. An
identifier in parentheses is an arithmetic expression, whose operands have to be numeric (HRLHLPDF603), and
parentheses enclose only subscripts, function arguments, reference modifiers, arithmetic expressions and
conditions (HRLHLHCLANU904).

| Folders | Rule of `STRING` | Relation condition | Icon on the literal in parentheses |
|---|---|---|---|
| LEVEL II COBOL (Feb 1984, May 1985) | pp. 3-97 and 3-113, as identifier-7 | pp. 3-37 and 3-39: no literal in parentheses | none |
| OC 4.1, OC 4.1.20 UNIX, OCDS 4.1.40, NX 3.0, 3.1, 4.0, SX 1.0, 2.0, 2.0.11 SP1, 2.2 SP1, MFE 2.5 SP1 | lrpdfc.htm | lrpdf6.htm | `dialov.gif` (OSVS and VSC2) |
| SX 2.2 ja, SX 4.0 SP1 ja, SX 4.0 SP2 (classic) | lrpdfc.htm | lrpdf6.htm | `dialov.gif` |
| MFE 3.0 | lrpdfc.htm, lhpdfc07.htm | lrpdf6.htm, lhpdf60a.htm | `dialov.gif`; `[OSVS][VSC2]` |
| NX 5.0, NX 5.1 WP1, SX 4.0 SP1, SX 4.0 SP2, SX 5.0, SX 5.1 WP2 | lhpdfc07.htm | lhpdf60a.htm | `[OSVS][VSC2]` |
| SX 5.0 ja, SX 5.1 ja | lhpdfc07.htm | lhpdf607.htm | `dialov.gif` |
| NX 5.0 ja | not in lrpubb.pdf, the volume without the statements | lrpubb.pdf, PDF page 129 | a picture, not in the text layer |
| NX 5.0 WS3, SX 5.1 | not among the pages here | lhpdf60a.htm | `[OSVS][VSC2]` |
| SX 4.0 | not among the pages here | lrpdf6.htm | `dialov.gif` |
| OCDS 4.2, Studio EE 6.0 UNIX | lrpdfc.htm; HRLHLHPDFC07 | not among the pages here | |
| ED 2.1 en | HRLHLHPDFC07 | HRLHLHPDF60A | `[OSVS][VSC2]` |
| ED 2.1, 2.2, 2.2 U1, 2.2 U2, 2.3 ja | HRLHLHPDFC07 | HRLHLHDPF608 (条件式) | `dialov.gif` |
| ED 3.0 to 11.0 ja, VC 3.0 to 11.0 ja | HRLHLHPDFC07 | HRLHLHPDF60A | `[OSVS][VSC2]` |
| VC 11.0 en, VC 12.0 en | 5Zs5YF7AJpmroA3MZnRVTg; hTLo1dF188xJCHq_aJW34Q | QIxrHjnntjA2fe1C1WBuqw; vhwR3haDc2wyc8Tsy9uNTA | `[OS/VS COBOL][VS COBOL II]` |

55 folders have at least one of the two pages. The other 31 have neither: there is no Language Reference
(`boxes`, COBOL 4.0.5 DG/UX, `community`, Dialog System, OC 4.1.10 DG/UX, `other-books`, Personal COBOL 1.1, SX 1.1,
REUZE 6.0SV, `web`; ED 7.0 to 12.0 en and VC 2.0, 3.0 and 5.0 to 10.0 en, which have other books), or only some
other pages of it (COBOL for UNIX HP MPE/iX 5.0, MFE 2.0, NX 5.1 WS1, NX 6.0, REUZE 6.0D, SX 6.0, VC 9.0 en UNIX).

No directive allows either form. The pages of `DIALECT`, `OSVS`, `VSC2`, `ENTCOBOL`, `COBOL370`, `ANS85`, `MF`,
`OS390`, `COMP` and `IBMCOMP` (137 places in all the folders) say nothing about `STRING`, parentheses or relation
conditions. `DIALECT"ENTCOBOL"` sets `NOOSVS` and `NOVSC2` (HRCDRHCDIRB5), but these directives only reserve
words (HRLHLHNOTN), so they change nothing here. The expressions of JVM and .NET COBOL (GUID-CF8F85BD, VC 3.0 to 11.0
ja) allow `(expression)`, but a relation there is between two arithmetic expressions, whose operands are numeric
or of a type with that operator, and they are not native code.

What Cobaltite does: `STRING` into a numeric item and an alphanumeric item in parentheses in a relation are
refused when the program is lowered, with no directive, with `OSVS` and with `VSC2` (tests
`string_into_a_number_is_refused` and `alphanumeric_items_in_parentheses_are_refused` in
`crates/cobaltite-interp/tests/micro_focus.rs`). A nonnumeric literal in parentheses is taken on either side
of the relation, as the rule names no side, and without a directive, as it needs no word (HRLHLHNOTN).
`FLAG` with `FLAGAS"S"` or `"E"` reports it for `ANS85` and `ISO2002`, which have neither icon of its box;
not for `OSVS`, `VSC2` and `MF`, nor for `COBOL370`, `OS390` and `ENTCOBOL`, which have all that is boxed
VSC2 (HRLHLHNOTN). Tests: `literals_in_parentheses_in_relations` in `crates/cobaltite-parser/tests/dialects.rs`
and `literals_in_parentheses_are_compared` in `crates/cobaltite-interp/tests/micro_focus.rs`. Two objects in
parentheses, as `X = ('A' OR 'B')`, are an abbreviated combined condition, which all dialects have.

## Note 23: what may not follow a numeric literal

A numeric literal, integer or decimal, may not be followed directly by a letter, a digit, a hyphen, an underscore, or a period with digits after it; that is refused in every dialect, but for some cases of GnuCOBOL (below). So `.5E`, `1.5E`, `+1A`, `-1_2` and `1.5-A` are refused. Before, the parser took `VALUE .5E` as the literal `.5` and the alphabet-name `E` of a condition-name (`VALUE literal [IN] alphabet-name`), found with the floating-point literal of Fujitsu (`tests/diagrams/fujitsu/lr12a.ebnf`, p. 12).

The rule:

- A character-string, which a literal is, is delimited by separators; a letter, a digit, a hyphen or an underscore right after the last digit goes on with it. `.5E` is then one character-string, and neither a literal nor a COBOL word, as `.` is no character of a word.
- A period is a separator only when a space follows it, so the `1` of `1.5E` is no literal either.
- Sources: ISO 1989:1985 4.2.1 Separators and 4.2.2 Character-Strings (p. IV-4); ISO/IEC 1989:2002 8.3.1 Character-strings (p. 68) and 8.3.2 Separators (p. 83); Micro Focus Character-strings (HRLHLHCLANU905) and Separators (HRLHLHCLANU904); IBM Enterprise COBOL for z/OS 6.4 Language Reference, chapter 3 (p. 11) and chapter 4, Separators (p. 49).

Still taken after a literal: a space, the period at the end of a sentence or entry, a comma or a semicolon, a parenthesis, a colon (`(1:2)`). A floating-point literal (`1.5E+3`, `-.5E-3`; Micro Focus HRLHLHCLANU014F002, Fujitsu p. 12, IBM chapter 3, p. 45) is taken when its exponent has digits, and a word which starts with digits, as `12E` or `404-NOT-FOUND`, is still a word. Test: `a_numeric_literal_ends_at_a_separator` in `crates/cobaltite-parser/tests/dialects.rs`, for each dialect.

The same rule holds for a level-number and after an exponent, in every dialect:

- `05E`, `05-E` and `05_E` are one character-string, so no level-number; so are `01E`, `1E`, `66E`, `78E` and `88E`, where the grammar writes the level-number as a literal. cobc 3.2 takes each of them for a word and reports the entry (measured 2026-12-23: `05-E`, `05_E`, `01E`, `1E`, `66E`, `78E`, `88E` give "syntax error, unexpected Identifier"; `05 E`, `66 E`, `78 E`, `88 E` are taken).
- A period and digits right after the exponent go on with the literal: `1.5E+3.5` is refused, as cobc 3.2 does ("invalid floating-point literal"). `1.5E3_X` is refused as well; the exponent already took every letter, digit, hyphen and underscore after it.
- Test: the same `a_numeric_literal_ends_at_a_separator`.

GnuCOBOL has its own exceptions. The first: after a literal with a decimal point, a minus sign and digits start another literal, and so do a minus sign, a point and digits after any literal. cobc 3.2 (measured on 2026-12-23):

| Text | cobc 3.2 |
| --- | --- |
| `ADD 1.5-2 TO A` | taken: adds 1.5 and -2, A is -0.5 |
| `ADD 1.5-.5 TO A`, `ADD 1-.5 TO A` | taken: A is 1.0 and 0.5 |
| `MOVE 1.5-2 TO A` | refused: "unexpected Literal, expecting TO", two literals |
| `ADD 1-2 TO A` | refused: `1-2` is a word |
| `78 A VALUE 1.5-A.`, `1.5E.`, `-1_2.` | refused |

- So `GC` takes them, and strict mode of the other dialects reports them (same test).
- `78 ... VALUE`, measured first, proves nothing: cobc takes a list of literals there (`78 A VALUE 1 2.`).

An operator, a relation character or a quote right after a literal is refused too, in every dialect but GnuCOBOL. This covers `+`, `*`, `/`, `**`, `=`, `<`, `>` and an opening quote right after a numeric literal, and a word, a number, an operator, a relation character or an opening quote right after a closing quote.

- None of them is a separator. An opening quote has a space or a left parenthesis before it; a closing quote has a space, a comma, a semicolon, a period, a right parenthesis or a pseudo-text delimiter after it (Micro Focus Separators, HRLHLHCLANU904).
- Arithmetic operators and relational operators have a space before and after them (Micro Focus HRLHLPDF603S001 and HRLHLHPDF60A).
- So `1*2`, `1=A`, `1'A'`, `1.5E3*2`, `'AB'TO` and `'A'"B"` are each one character-string, no literal and what follows (HRLHLHCLANU905, HRLHLHCLANU014F002).
- The other vendors say the same: ACUCOBOL-GT 8.1.3 Reference Manual 2.1.4 (p. 2-8, 2-9) and Arithmetic Expressions (p. 6-6); RM/COBOL 12 Language Reference Manual, Separators (p. 6, 7) and Arithmetic Operators (p. 205); NetCOBOL V11.1 Language Reference 1.2.1 (p. 2, 3) and rule 4 of arithmetic expressions (p. 242); ILE COBOL Language Reference 7.3, p. 40 and p. 228; NonStop COBOL Manual 862332-003, p. 58 and p. 274.
- Hitachi is reported too: COBOL2002 "supports the main functions of ISO/IEC 1989:2002" (COBOL2002 言語 拡張仕様編, 3021-3-605-60, はじめに), so ISO 2002 8.3.2 and 8.7 decide. Its 標準仕様編, which would say more, is not published online ([evidence](../../evidence/README.md#separators-of-literals-spaces-around--the-other-vendors-t0321-2026-12-23)).
- cobc 3.2 takes them all (table below), so `GC` takes them and strict mode of the other dialects reports them.
- Test: `an_operator_or_a_quote_is_no_separator` in `crates/cobaltite-parser/tests/dialects.rs`.

A string right after a closing quote is another literal. The parser took `'A'"B"` for one literal, as it takes the parts of a continued literal.

- The parts of a continued literal still make one literal: the quote which starts the continuation line is skipped text, which comes before each part.
- `MOVE 'A'"B" TO B` is refused in every dialect, as cobc 3.2 refuses it ("unexpected Literal, expecting TO"); `DISPLAY 'A'"B"` is taken by `GC`, as by cobc, and reported by the others.
- A closing pseudo-text delimiter may follow a closing quote (HRLHLHCLANU904), but pseudo-text is never parsed as literals, so `=` is refused after a closing quote whatever follows it; `REPLACE =='A'== BY =='B'==` is taken in each dialect.
- Each operator after a closing quote has a case of its own: `H'0A'*2`, `H'0A'/2`, `H'0A'**2`, `H'0A'-C`, `IF H'0A'>C`, and literals with a prefix, `X'41'TO` and `N'A'TO`. Strict mode of Micro Focus reports them and takes them with spaces.
- Test: `a_closing_quote_ends_at_a_separator`.

A sign with digits right after it is no binary operator: `+2` in `C +2` is a literal, as a binary operator has a space after it, and two operands are no expression.

- Sources: Micro Focus Arithmetic Operators (HRLHLPDF603S001); ISO/IEC 1989:2002 8.7.1 (p. 120); IBM Enterprise COBOL 6.4 Language Reference, chapter 27, Arithmetic operators (p. 267); ACUCOBOL-GT p. 6-6; RM/COBOL p. 205; NetCOBOL p. 242; ILE COBOL p. 228; NonStop COBOL p. 274.
- cobc 3.2 reads a sign and digits as a literal anywhere, so `GC` refuses `COMPUTE A = 1+2`, `1 +2`, `C+2`, `C +2`, `(C)+2`, `C+.5` and `MOVE B(C+1:2) TO B` as cobc does.
- Every dialect takes `C + 2`, `C + +2`, `C - -2` and `C * -2`; in a list of operands `+2` is the next one, so `ADD 1 +2 TO A` adds 1 and +2.
- Hitachi is reported, by ISO 2002, as above. No dialect has it, so strict mode reports it in each; without a dialect it is still taken, as Koopa took it (`signs_in_lists` of `cobaltite-interp`).
- Test: `a_sign_with_digits_after_it_is_no_operator`.

The concatenation operator `&` has a space before and after it. The page of Concatenation Expressions (HRLHLHCLANU014F006) says nothing of spaces, so other pages decide.

- Micro Focus: "&", which must be immediately preceded and followed by the separator space (Language Reference of COBOL for UNIX as reprinted for MPE/iX 5.0, issue of April 1994, page 6); Separators (HRLHLHCLANU904) has no `&` among what may follow a closing delimiter or come before an opening one.
- ISO/IEC 1989:2002 8.7.3 (p. 120); NetCOBOL V11.1 Language Reference 1.2.1 (p. 3); RM/COBOL 12: `&` is no separator (p. 6, 7), Concatenation Expressions (p. 27).
- cobc 3.2 takes `'A'&'B'`, `'A' &'B'` and `'A'& 'B'`, so `GC` takes them; Hitachi is reported, by ISO 2002 8.7.3.
- Test: `a_concatenation_operator_has_spaces_around_it`, for `MF`, `FUJITSU`, `RM`, `HITACHI`, `ISO` and `GC`.

With DECIMAL-POINT IS COMMA, a comma and digits after the exponent go on with a floating-point literal, as a period and digits do after `1.5E+3`.

- `1,5E+3,5` is refused in every dialect: cobc 3.2 reports it as an invalid floating-point literal.
- `1,5E+3.5` is taken by `GC`, as cobc 3.2 takes it, and refused by the others: the period has no space after it (HRLHLHCLANU904).
- Test: `a_floating_point_literal_with_a_decimal_comma_ends_at_a_separator`, for `MF`, `IBM`, `FUJITSU` and `GC`.

DECIMAL-POINT IS COMMA decides the decimal point of the numeric literals of each program. The parser reads the clause of every program before it parses: with the clause `1,5` and `,5` are literals and `1.5` is none; without it `1,2` is two literals.

- The clause exchanges the functions of comma and period in numeric literals: Micro Focus Special-Names paragraph (HRLHLHPDF205), ISO/IEC 1989:2002 12.2.6, general rule 14 (p. 205), IBM Enterprise COBOL 6.4 Language Reference (p. 131).
- A literal may start with its decimal point (ISO/IEC 1989:2002 8.3.1.2.2.1, rule 3), so `,5` and `-,5` are literals with the clause, as `.5` is without it.
- The clause applies to the programs contained in its own (HRLHLHPDF205; ISO/IEC 1989:2002 12.2.3, general rule 1), not to the next program after `END PROGRAM`.
- A floating-point literal has the same point: `1,5E+0` with the clause, `1.5E+0` without it.
- A comma and digits right after a literal with a decimal comma go on with it, so `1,5,3` is no literal (HRLHLHCLANU904/905); `GC` takes it, as cobc 3.2 adds 1,5 and ,3.
- A limit: where the parser cannot know the clause, it takes either point, as before, and checks neither. This is so in a copybook parsed by itself, which does not tell whether the program that copies it has the clause, and in a program with a COPY which was not expanded before its data or procedure division, or before its PROGRAM-ID: a parse without preprocessing, or a copybook which was not found, wherever the COPY is (configuration section, FILE-CONTROL and the rest). Tests: `the_decimal_point_of_a_copybook_by_itself_is_not_known` and `the_decimal_point_from_a_copybook`.
- With the clause, `E(1,2)` has two subscripts only for Micro Focus, by `NODPC-IN-SUBSCRIPT`, its default (HRCDRHCDIRCG), and without a dialect; with `DPC-IN-SUBSCRIPT`, and in the other dialects, where `1,2` is the literal 1.2, it is refused when the program is lowered, as cobc 3.2 refuses it (test `a_comma_between_digits_in_subscripts_with_decimal_point_is_comma` in `crates/cobaltite-interp/tests/programs.rs`).
- Without the clause, a comma right between two digits is no separator, as a comma is one only with a space after it (HRLHLHCLANU904; ISO/IEC 1989:2002 8.3.2; IBM p. 49): `ADD 1,2 TO A` and `ADD 1.5,3 TO A` are refused, in strict mode and without it. `GC` takes them, as cobc 3.2 does; Micro Focus, and a parse without a dialect, take `E(1,2)` as two subscripts (HRCDRHCDIRCG makes the comma a point there only with the clause).
- A parse again after a change uses what it kept only where the tokens have the decimal point they had before, so moving an `END PROGRAM` changes how `1,5` is read as in a fresh parse.
- Tests: `the_decimal_point_is_the_one_of_the_program`, `the_decimal_point_of_a_contained_program`, `the_decimal_point_from_a_copybook`, `the_decimal_point_of_a_copybook_by_itself_is_not_known`, `a_comma_between_digits_is_no_separator`, `a_parse_again_has_the_decimal_point_of_each_program` in `crates/cobaltite-parser/tests/dialects.rs`.

cobc 3.2, measured on 2026-12-23 with `-std=default`, `mf`, `ibm`, `cobol85` and `acu` (all alike):

| Text | cobc 3.2 |
| --- | --- |
| `COMPUTE A = 1*2`, `1/2`, `1**2`, `1.5*2`, `1.5E3*2` | taken |
| `COMPUTE A = 1+C`, `1.5+C` | taken |
| `IF 1=C`, `1<C`, `1>C`, `1>=C`, `1<=C`, `1<>C`, `1.5=C` | taken |
| `DISPLAY 1'A'`, `1"A"`, `1.5'A'`, `1.5E3'A'` | taken |
| `MOVE 'AB'TO B`, `DISPLAY 'A'1`, `DISPLAY 'A'+1`, `IF 'A'=B`, `IF B>'A'AND B<'C'CONTINUE` | taken |
| `COMPUTE A = H'0A'*2`, `H'0A'/2`, `H'0A'**2`, `H'0A'-C`, `IF H'0A'>C`, `MOVE X'41'TO B`, `DISPLAY N'A'1` | taken |
| `DISPLAY 'A'"B"` | taken: two literals, as `MOVE 'A'"B" TO B` is refused |
| `MOVE 'A'&'B' TO B`, `DISPLAY 'A' &'B'`, `DISPLAY 'A'& 'B'` | taken |
| `COMPUTE A = 1+2`, `1.5+2`, `1 +2`, `C+2`, `C +2`, `(C)+2`, `C+.5`, `C-.5` | refused: a sign and digits are one literal for cobc, with a space before them or not |
| `COMPUTE A = 1+ 2`, `C+C`, `C + +2`, `C - -2`; `ADD 1+2 TO A` (3) | taken |
| `DISPLAY 'A'-'B'` (AB); `DISPLAY 'A'-1` | taken; refused: "only literals with the same category can be concatenated" |
| `COMPUTE A = 1,5E+3,5` (DECIMAL-POINT IS COMMA) | refused: invalid floating-point literal |
| `COMPUTE A = 1,5E+3`, `1,5E+3.5` (DECIMAL-POINT IS COMMA) | taken |
| `ADD 1,2 TO A`, `ADD ,5 TO A`, `ADD 1.5,3 TO A`, without DECIMAL-POINT IS COMMA | taken: 3.00, 5.00 and 4.50, the comma is a separator |
| `ADD 1,5E+0 TO A`, without DECIMAL-POINT IS COMMA | refused |
| `ADD 1,5 TO A`, `ADD ,5`, `ADD -,5`, `ADD +,5`, `ADD 1 ,5`, `ADD 1, 5`, `ADD 1,5E+0`, with DECIMAL-POINT IS COMMA | taken: 1,50, 0,50, -0,50, 0,50, 1,50, 6,00 and 1,50 |
| `ADD 1,5,3 TO A`, with DECIMAL-POINT IS COMMA | taken: adds 1,5 and ,3 (1,80) |
| `ADD 1.5 TO A`, `ADD 1,5.3`, `ADD 1.5E+0`, with DECIMAL-POINT IS COMMA | refused: "unexpected ." |
| `ADD 1,5 TO A` in a program contained in one with DECIMAL-POINT IS COMMA; in the next program after its `END PROGRAM` | 1,50; 6.00 |
| `DISPLAY 'A'- 'B'`, `"A"-'B'`, `'A'-X'42'`, `'A'-'B'-'C'`, `'A'-'B'&'C'`, `'A'&'B'-'C'`, `'A'-QUOTE` | taken: AB, AB, AB, ABC, ABC, ABC and A" |
| `DISPLAY 'A' -'B'`, `'A' - 'B'`, `X'41'-'B'`, `Z'A'-'B'`; `'A'-ZERO`, `'A'-N'B'` | refused: syntax errors; "only literals with the same category can be concatenated" |
| `COMPUTE A = C*2`, `C/2`, `C**2`, `C*C`, `C +C`, `C *C`, `C* 2`, `C+ 2`, `C- 2`, `C -C`, `(C)*2`, `(C)+C` | taken |
| `DISPLAY 'A'-  'B'`, `'A'- X'42'`, `NC'A'-N'B'`, `'AB'-'C'- 'D'`, `DISPLAY'A'-'B'`, `VALUE'A'-'B'`, `'A'- *> c` with `'B'` on the next line (2026-12-25) | taken: AB, AB, AB, ABCD, AB, AB and AB |
| `DISPLAY NX'41'-N'B'`, `X'41'- 'B'`; `MOVE ALL'A'-'B' TO B`, `MOVE ALL 'A' & 'B' TO B` (2026-12-25) | refused: "unexpected -"; "unexpected &" |
| `DISPLAY 'A' & ZERO`, `'A'&ZERO`, `'A'-ZEROS`, `'A' & ZEROES`, `ZERO & 'A'`; `'A' & SPACE`, `'A' & QUOTE`, `'A' & HIGH-VALUE` (2026-12-25) | refused: "only literals with the same category can be concatenated"; taken |
| `COMPUTE A = C-  C`, `(C- 2) * 3`, `A1- 2`, `MOVE 1 TO E(C- 1)`; `DISPLAY C- 2` (2026-12-25) | taken; refused: "unexpected -" |
| `IF C=5`, `C>4`, `C= 5`, `C<>4`, `C>=5`, `C NOT=4` (2026-12-25) | taken |
| `MOVE 'Q' TO E(C+1)`, `E(C +1)`, `E(C+C+1)`, where E has one dimension | refused: "'E' requires one subscript" |
| `MOVE 'Q' TO E(C+ 1)`, `E(C + 1)`, `E(C+C)`; `E2(C+1)`, where E2 has two dimensions | taken; `E2(C, 1)` |
| `COPY ... REPLACING V BY 1,5`, `BY 1.5`, `BY ,5`, of a copybook with `ADD V TO A`, with DECIMAL-POINT IS COMMA | taken as text: 1,50; refused, as `ADD 1.5` is; 0,50 |
| The same without DECIMAL-POINT IS COMMA; `REPLACING 1,5 BY 2,5` of `ADD 1,5 TO A`, without it and with it | taken as text: 6.00, 1.50 and 5.00; 7.00 and 2,50 |


The period is the decimal point of the literals of COPY statements, with DECIMAL-POINT IS COMMA as well: `COPY ... REPLACING 1.5 BY 2` is taken in such a program and `1,5` is reported there.

- ISO/IEC 1989:2002 12.2.6, the note to general rule 14 (p. 205): the clause "is not processed until after the text manipulation stage of the compilation process and therefore does not impact literals specified in compiler directives, COPY statements, or REPLACE statements".
- Micro Focus: translating a compilation group with COPY statements is logically the same as processing all of them first and then the compilation group which results (HRLHLHCOMP02, general rules).
- The statement ends at its period with a space after it, outside of pseudo-text, or at the END-COPY of RM/COBOL (p. 44). It is so where the preprocessor parses the statement, and where the parser does, as the COPY was not expanded; the parser reads the clause for the rest of the program as before.
- REPLACE has no literals but in pseudo-text (ISO/IEC 1989:2002 7.1.3.1). The directives of the standard take their numbers with a period (`cdfNumber` of `Directives.kg`), and a numeric literal of `$IF` of Micro Focus is zero or a positive integer (HRLHLHCOMP0N, syntax rule 2).
- `GC` takes either point there, as cobc 3.2 takes the literals of `COPY ... REPLACING` as text (table above).
- Test: `the_decimal_point_of_copy_and_directives_is_the_period` in `crates/cobaltite-parser/tests/dialects.rs`.

`GC` concatenates at a minus sign right after the closing quote of a literal without a prefix, or with N, as cobc 3.2 does. No other dialect has it: the minus sign is no separator after a closing quote (HRLHLHCLANU904; ISO/IEC 1989:2002 8.3.2).

- So `DISPLAY 'A'-'B'` shows AB in `GC`, `'A'-'B'-'C'` ABC, and `DISPLAY 'A'-1` is refused when the program is lowered, as a concatenation expression with a number is, where `GC` took it before as two literals.
- `'A' -'B'`, `X'41'-'B'` and `Z'A'-'B'` are refused, as cobc refuses them (table above).
- `'A'- 'B'` shows AB too, as cobc shows it. A minus sign right after a closing quote is a floating literal continuation indicator only at the end of its line: the line "terminates within" the literal there, and no inline comment may follow the indicator (ISO/IEC 1989:2002 6.2.4 and 6.1.2.1, syntax rule 2b). Before, the minus sign and the space after it were taken for one wherever they were, and the rest of the line was lost.
- A word right before the opening quote, as in `VALUE'A'-'B'` and `DISPLAY'A'-'B'`, is no prefix, and `NC` is a national prefix like `N`. Other prefixes, as `X` and `NX`, refuse the minus sign, as cobc does.
- `ALL` takes no concatenation expression in `GC`: strict mode reports `MOVE ALL'A'-'B' TO B` and `MOVE ALL 'A' & 'B' TO B`, which cobc refuses.
- Tests: `a_minus_sign_after_a_closing_quote_concatenates_for_gnucobol` in `crates/cobaltite-parser/tests/dialects.rs`, `a_minus_sign_after_a_closing_quote_concatenates` and `a_minus_sign_with_a_space_after_it_and_zero_in_a_concatenation_for_gnucobol` in `crates/cobaltite-interp/tests/programs.rs`, and `a_minus_sign_after_a_closing_quote` in `crates/cobaltite-java/tests/gnucobol.rs`, the same in Java; `separation` in `crates/cobaltite-core/src/sources/separation.rs`.

`GC` refuses ZERO, ZEROS and ZEROES in a concatenation expression when the program is lowered, as cobc 3.2 does ("only literals with the same category can be concatenated").

- So `'A' & ZERO`, `'A'-ZERO` and `ZERO & 'A'` are refused; SPACE, QUOTE and HIGH-VALUE are taken, as cobc takes them (table above).
- Micro Focus takes ZERO as a character of the other operands' class (HRLHLHCLANU014F006): `DISPLAY ZERO & ZERO` shows 00.
- Tests: `a_minus_sign_with_a_space_after_it_and_zero_in_a_concatenation_for_gnucobol` in `crates/cobaltite-interp/tests/programs.rs`, and `a_minus_sign_with_a_space_after_it_and_zero_in_a_concatenation` in `crates/cobaltite-java/tests/gnucobol.rs`, the same in Java, with `'A'- 'B'`, `C- 2` and `C=5`.

A binary arithmetic operator has a space before and after it, whatever is next to it, and so has the operator of a relative subscript. Strict mode reports `C+C`, `C+ 2`, `C +C`, `C*2`, `(C)*2` and `E(C+ 1)` in every dialect but `GC`.

- ISO/IEC 1989:2002 8.7.1 (p. 120): the operators "shall be preceded by a space and followed by a space except that no space is required between a left parenthesis and a unary operator or between a unary operator and a left parenthesis"; Micro Focus HRLHLPDF603S001; IBM Enterprise COBOL 6.4 Language Reference, p. 267, and for relative subscripts, "The operators + and - must be preceded and followed by a space" (p. 74); the pages of the other vendors listed above for a sign with digits.
- cobc 3.2 takes them all (table above), so `GC` takes them.
- `C- 2` is `C` minus 2, as cobc reads it, and strict mode of the others reports it. A word does not end with a hyphen (ISO/IEC 1989:2002 8.3.1.1), so a hyphen at the end of a word, with a space after it, is a separator. So it is at the end of a line: `C-` with `2` on the next line subtracts, as in cobc. A word continued in fixed form after its hyphen, as `CONT-` with `INUED` on a continuation line, is still the one word `CONT-INUED`: the parser joins the parts of a word over the continuation, the hyphen with them. Before, the parser read `C-` as one word, which it then refused.
- `E(C+1)`, without a space on either side, is reported in every dialect but `GC`.
- Test: `an_arithmetic_operator_has_a_space_before_and_after_it`.

A relational operator of characters has a space before and after it, and strict mode reports `C=1`, `C= 1`, `C =1`, `C>=1`, `C NOT=1` and `(C)=1` in every dialect but `GC`.

- ISO/IEC 1989:2002 8.7.5 (p. 120): "A space shall precede and follow each reserved word of the relational operator", where `>`, `<`, `=`, `>=` and `<=` are reserved words (8.3.1.1.3.1); Micro Focus HRLHLHPDF60A; IBM Enterprise COBOL 6.4 Language Reference, p. 273: "Each relational operator must be preceded and followed by a space". For the other vendors a relation character is no separator (the pages listed above for a sign with digits).
- `1=C` and `'A'=B` were reported before; a name or a right parenthesis before the operator was not.
- A left parenthesis may come right before it, as in `IF A (= 'X' OR > 'Y')` of OS/VS COBOL (HRLHLHPDF60Q), as a space after a separator is optional (ISO/IEC 1989:2002 8.3.2, rule 9); test `micro_focus_has_these_with_the_words_of_ibm`.
- cobc 3.2 takes them all (table above), so `GC` takes them.
- Test: `a_relational_operator_has_a_space_before_and_after_it`.

For `GC`, a sign with digits right after a name starts a literal, so `E(C+1)` has the two subscripts `C` and `+1`, as cobc 3.2 reads it.

- The dialect decides it, as the command line and the backend parse with it: a table of one dimension is then refused ("E needs 1 subscripts, not 2"), and `E2(C+1)` of one of two dimensions is `E2(C, 1)`. `E(C+ 1)` is a relative subscript there, as for cobc.
- The other dialects, and a parse without a dialect, have a relative subscript there, which strict mode reports for the missing spaces.
- Tests: `a_sign_with_digits_after_a_name_is_a_subscript_for_gnucobol` in `crates/cobaltite-parser/tests/dialects.rs` and `a_sign_with_digits_after_a_name_is_another_subscript_for_gnucobol` in `crates/cobaltite-interp/tests/programs.rs`.
- Not yet in Java: the Java cross-check parses its sources without a dialect (`crates/cobaltite-java/tests/common/mod.rs`), so there `E(C+1)` is a relative subscript and not `GC`'s two subscripts. The translation starts from the same lowered program as the interpreter, so only the harness is missing.

## Note 24: what follows GIVING and RETURNING of GOBACK

`GIVING` and `RETURNING` of `GOBACK` take one operand, not an arithmetic expression, in every dialect whose manual or compiler says what they take. Strict mode reports `GOBACK GIVING 1 + 2` for `MF`, `GC` and `ACU`, and the phrase itself for `RM` and `FUJITSU`.

| Dialect | What it takes | Source |
| --- | --- | --- |
| `MF` | an integer, `ZERO`, an identifier, `ADDRESS OF` | GOBACK, HRLHLHPDF908; `H"nn"` as a numeric literal, HRLHLHCLANU014F002; `ZERO` for one, HRLHLHCLANU014F004; 0 in an example, GUID-3F646409 |
| `ACU` | a numeric literal or a data item, with or without `RETURNING` or `GIVING`; no `RAISING` | ACUCOBOL-GT 8.1.3 Reference Manual, p. 6-229, syntax rule 2 |
| `GC` | a literal of any class, a figurative constant, an identifier; `RAISING` | cobc 3.2, measured 2026-12-23 |
| `RM` | no phrase, and no `RAISING` | RM/COBOL 12 Language Reference Manual, p. 328 |
| `FUJITSU` | no `GOBACK` statement at all | NetCOBOL V11.1 Language Reference (B1WD-3304-05ENZ0), 6.4 |
| `HITACHI` | not known: only the extensions volume of the language manual is here (3021-3-605), without `GOBACK` | – |

What cobc 3.2 does with `GOBACK RETURNING` (the same with `GIVING`):

| Operand | cobc 3.2 |
| --- | --- |
| `1`, `1.5`, `-1`, `+1`, `"1"`, `X"01"`, `H"07"`, `ZERO`, `A`, `A(1:1)`, `FUNCTION LENGTH(A)`, `LENGTH OF A` | taken |
| `1 + 2`, `A + 1`, `A * 2`, `-A`, `(1)` | refused: "syntax error" |
| `ADDRESS OF A`, a pointer | parsed, then refused as a `MOVE` to `RETURN-CODE` |
| `GOBACK 1` (no keyword) | refused, under `-std=acu` too |

Without a dialect the parser still takes an expression there, as Koopa did, and now also an alphanumeric literal or a figurative constant (`GOBACK GIVING "foo"`), as GnuCOBOL does; Hitachi has no mark, so no literal is reported for it. That NetCOBOL has no `GOBACK` at all is not reported yet. Test: `goback_gives_one_operand` in `crates/cobaltite-parser/tests/dialects.rs`.

For `MF` and `GC`, `EXIT PROGRAM` and `STOP RUN` take the same operands after `GIVING` and `RETURNING`:

- `MF`: HRLHLHPDF907 and HRLHLHPDFC06. The pictures have `ADDRESS OF` with `OF` underlined at every level (HRLHLHPDF911IMG, HRLHLHPDFC20IMG), so strict mode reports `ADDRESS` without it. `STOP RUN` also has `SIZE` after an integer.
- `GC`: cobc 3.2 takes a literal of any class and `ZERO` after all three statements, and no `SIZE`.
- Tests: `exit_program_gives_one_operand_hrlhlhpdf907` and `stop_run_gives_one_operand_hrlhlhpdfc06` in the same file.
