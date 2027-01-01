# Versions of dialects: how it works and where it comes from

How versions of dialects work in the code, and where their rules come from.

Related: [compatibility](compatibility/README.md) · [dialect-history](dialect-history.md) · [syntax-diagrams](syntax-diagrams.md) · [all docs](../README.md)

For those who work on it. What can be chosen is in the [README](../../README.md#versions), what is supported in [compatibility.md](compatibility/README.md). When each version came out is in [dialect-history.md](dialect-history.md).

## In the code

- `crates/cobaltite-rules/releases/*.toml`: the versions of each dialect, oldest first, with the parent of each and, for Micro Focus, its level, its table of reserved words and its title (see [semantic-rules](../execution/semantic-rules.md#releases-of-compilers)). Without a version a name means the latest.
- `crates/cobaltite-grammars/src/dialects.rs`: the dialects.
- `crates/cobaltite-grammars/kg/Cobol.kg`: marks before a part of a rule, such as `%only(MF GC)`, `%except(ISO<2002)`, `%only(IBM>=6.1)`. A version after a comparison has to be one of those files, or a level of Micro Focus.
  - `OSVS`, `DOSVS` and `VSC2<3` are Micro Focus with that directive, which reserves the words of IBM's old compilers; such syntax is only there with it, also in `%except(MF OSVS)`.
  - The directives only reserve words (HRLHLHNOTN), so syntax marked `OSVS` in the manual which needs none of these words is `%only(MF)`, such as `= TO`, `> THAN`, `A (= B OR > C)` and headers of sections and paragraphs without a period.
  - `$SET` reads `VSC2(2)` as `VSC2"2"`, as parentheses can take the place of quotes (HRCDRHCDIR0X).
- `crates/cobaltite-grammars/words/MF-OSVS.txt`, `MF-DOSVS.txt`, `MF-VSC2.txt`, `MF-COBOL370.txt`, `MF-ENTCOBOL.txt`, `MF-MVS.txt`, `MF-OS390.txt`, `MF-SAA.txt`, `MF-ISO2002.txt`, `MF-BS2000.txt`, `MF-XOPEN.txt`, `MF-MS.txt`: what these directives reserve, from the table of Visual COBOL 8.0 (`WORD 1 2` for the levels of VSC2, COBOL370, SAA and MS; `C370,(2)` of `RETURNING`, in all versions, is read as `C370(2)`). Its column `DG` is not taken, as `DG` reserves no words (see compatibility.md).
  - `MF-ANS85.txt` and `MF-ANS74.txt` are its columns `85` (directive ANS85) and `74` (no directive). They count at every level, as the level (`MF"n"`) only changes the words of Micro Focus itself (HRCDRHCDIR4E) and ANS85 is on by default (HRCDRHCDIR18): so `BINARY`, which `words/mf` has from level 7, is reserved from level 1. At level 22 `words/mf` has them all.
  - With `NOMF`, which `DIALECT"OSVS"`, `"DOSVS"`, `"VSC21"` to `"VSC24"` and `"ANS85"` set, only they count.
  - With `NOMF` or `NOANS85`, strict mode reports keywords which are no longer reserved, as syntax which needs a word is only there where it is reserved. Not in `EXEC ... END-EXEC`: its text can be anything without `END-EXEC`, and goes to the preprocessor or another component (HRLHLHPDF905).
  - `$SET` and `DIALECT` set these directives, and the syntax which needs their words follows them (`WordDirectives` in `crates/cobaltite-grammars/src/dialects.rs`; tests `micro_focus_has_these_with_the_words_of_ibm`, `micro_focus_without_its_own_words` and `notes_of_os_vs_cobol` in `crates/cobaltite-parser/tests/dialects.rs`).
  - All these files leave out `CHAR-VARYING`, the name of an SQL type; `words/mf` has it, with the other names of SQL types, up to 5.0 only (below).
  - To make them again, take the rows of the first table of `HRLHLHARES01U005.html`: the first cell is the word (without the `[ ]` of `[EVALUATE]` and the number of `1. SELF`), then come the columns MF, 74, 85, I2, XO, SAA, OS, DVS, VS, C370, MVS, RM, MS, DG, BS, OS390, ENT, MGD and ACU; `...` is an empty cell.
  - `FILE-LIMIT`, `TRACK-AREA`, `TRACK-LIMIT`, `ACTUAL KEY` and `TOTALING` are reserved by `OSVS`, but no manual of Micro Focus has syntax with them, so the grammar keeps them from Micro Focus:
    - from Object COBOL 4.1 to Visual COBOL and Enterprise Developer 11.0 these words are only in the tables of reserved words (lrares, HRLHLHARES01U005), and `ACTUAL` only in `ACTUAL-PARAMS`;
    - prlimi of Object COBOL 4.1 says that `NOMINAL KEY` is not supported.
- `crates/cobaltite-grammars/words/MF-WINDOW1.txt`: the words which `PREPROCESS"window1"` reserves for the window syntax of ACUCOBOL-GT (BKUIUIWNSYS004 of Visual COBOL 11.0); COLOR given to that preprocessor before `ENDP` reserves COLOR too. The syntax is marked `WINDOW1`, and is there for Micro Focus only with the directive.
- `PREXML`: the mark of the XML syntax of Micro Focus (`ORGANIZATION IS XML`, `XD`, `COUNT IN`, `NAMESPACE`, `PROCESSING-INSTRUCTION`, `IS ATTRIBUTE`, `DOCUMENT-TYPE`, `CHECK VALIDITY` and the streams of `ASSIGN`), which Micro Focus has only with `PREPROCESS(PREXML)` (BKDIDIXMLOS002, HRLHLHXMLS16); without it strict mode reports the syntax.
  - The phrases `KEY` of `DELETE`, `REWRITE`, `START` and `WRITE` are not marked, as JVM COBOL has `KEY` for its dictionaries too.
  - No page lists words which the preprocessor reserves.
- NOTE of OS/VS COBOL (HRLHLHPDFA05, lrpdfa of Object COBOL 4.1), where `OSVS`, `DOSVS` or `VSC2` 1 or 2 reserve it, and of Fujitsu: its text up to the period is a comment, and so are the paragraphs it starts in fixed format.
  - A quote in that text starts no literal, also for `COPY` and `REPLACE`: `NOTE DON'T. COPY A.` copies `A`.
  - In free format it only comments up to the period, also as the first sentence of a paragraph, as there is no area A: no manual tells of NOTE in free format (the sections "Free Format" of lrintr of Net Express 3.0 to 4.0, Server Express 2.0 and Object COBOL 4.1 only say that areas A and B are not told apart).
  - Its text is split into tokens first, so the dialect of the sources has to be given for this.
  - This is only in the procedure division, or before any division, as in a copybook: elsewhere NOTE is a name, as in `CLASS NOTE IS 'A'`, which strict mode reports where NOTE is reserved.
- `crates/cobaltite-grammars/words/*.txt`: reserved words. `WORD 6.1` is reserved since that version, `WORD 12 21` from 12 to before 21, `WORD` in all. ISO has a file for each standard.
- `crates/cobaltite-parser/tests/dialects.rs`: tests, such as `versions_of_compilers`.
- Projects: `dialect` chooses the record layouts, and `syntax` the dialect of strict mode if it is another one.
- Storage rules of a version: a version takes the built-in storage rules of its dialect only where they are known to hold there (`checked` in `releases/*.toml`). `layout`, `run` and `rules` refuse any other version, on the command line and through a project (`dialect` with `syntax`) alike, with a message that names `--rules` or `rules`; `check` goes on with the rules of the dialect.
  - Known: `MF:VC-11.0` and `IBM:6.4`, whose manuals MF.toml and IBM.toml cite; `MF:VC-12.0`, whose storage pages are those of 11.0 ([note 6](compatibility-notes/README.md#note-6)); `FUJITSU:10.2`, as FUJITSU.toml rests on the COBOL文法書 of V10.2 (B1WD-1361-03Z0: 1.3.5, 5.4.12, 5.4.15; BINARY of 2, 4, 8 bytes, INDEX and POINTER 4, SYNCHRONIZED on 2 and 4 bytes); `MF:VC-2.1`, `MF:VC-2.2`, `MF:VC-2.2-U1`, `MF:VC-2.2-U2`, `MF:VC-2.3`, `MF:VC-2.3-U1`, `MF:VC-2.3-U2` (and the levels 16 to 18, which stand for them), whose storage pages say what MF.toml says (first table below); `MF:VC-8.0`, `MF:VC-9.0` and `MF:VC-10.0` (and the levels 22 and 23, which stand for 9.0 and 10.0), whose storage pages say the same (second table below).
  - Not known: the other levels of Micro Focus (before 2.1, 3.0 to 7.0), IBM before 6.4, Fujitsu after V10.2. From 4.0 on USAGE BINARY takes a number of bytes (HRLHLHPDF40Q), which shows that the layouts of a dialect can change between versions.
  - `dialect = "MF:VC-2.3-U2"` in `cobaltite.toml` is `dialect = "mf"` with `syntax = "MF:VC-2.3-U2"`; `ibm:` and `fujitsu:` likewise.
  - What differs at a known version is in `since` of `rules/MF.toml` and `rules/MF-run.toml`, as the Net Express truncation table, and that binary items have at most 18 digits up to 2.2 Update 1 without `INTLEVEL"4"` ([evidence](../evidence/micro-focus.md#mf-long-binaries)).
  - `check` at such a version warns once a file (`check.dialect.storage-unchecked`, kind `uncertain`) and goes on with the rules of the dialect. `layout` does not take `--project`.
  - The language server and the desktop application show no offsets or lengths at such a version. The names, clauses and rows of the records stay; one warning for the file says why.
    - Hover on a data item says "Offset and length not shown" with the reason.
    - The inspector and the table of layouts in the desktop application show the reason instead of the bytes.
    - Tests: `storage_rules_not_known_at_a_version_withhold_offsets_hrlhlhpdf40q` (backend), `hover_withholds_layouts_where_the_storage_rules_are_not_known_hrlhlhpdf40q` (language server), each at `MF:VC-3.0`, whose rules are not known, and at `MF:VC-8.0` to `MF:VC-11.0`, whose rules are known.
  - The graph export of `analyze`, which indexers read, has no offsets, lengths or group sizes at such a version either; each `Program` has the reason as `storage_unknown` and each `DataItem` `unknown: ["storage-rules"]` ([graph export](../ai/graph-export/README.md#storage-rules-not-known)). Test: `storage_rules_not_known_at_a_version_withhold_offsets_hrlhlhpdf40q` in `apps/cobaltite-cli/tests/graph.rs`, at `MF:VC-3.0`, whose rules are not known, and at `MF:VC-8.0` to `MF:VC-11.0`, whose rules are known.

The storage pages of Micro Focus 2.1 to 2.3 Update 2 (Japanese Enterprise Developer books of each, and Visual COBOL 2.3 Update 2). Each says the same in all seven, and what MF.toml has:

| Page | What it says | Rule |
| --- | --- | --- |
| HRCDRHCDIR61 | default SIGN"ASCII"; from 2.3 Update 1 the default also has SIGN"TRAILING" | `storage.embedded-sign`, `storage.default-sign` |
| HRLHLHCLANU933 | a signed item without a SIGN clause has the sign in the trailing digit | `storage.default-sign` |
| HRCDRHCDIR1T | default CHARSET"ASCII" | `storage.charset` |
| HRCDRHCDIR83 | default NOMFSYNC | `storage.sync` |
| HRLHLHPDF40N | SYNCHRONIZED is documentary without IBMCOMP | `storage.sync` |
| HRLHLHCLANU935 | byte-storage sizes of COMP: 1 to 16 bytes for up to 38 digits, the same table in all | `storage.binary`, `storage.comp-5` |
| HRLHLHPDF40Q | an object reference has 4 bytes; COMP-X of 1 to 8 bytes for 2, 4, 7, 9, 12, 14, 16, 18 digits; no USAGE BINARY with a number of bytes | `storage.usage.OBJECT-REFERENCE`, `storage.comp-x` |
| HRLHLHCLANU943, HRCDRHCDIR3T | COMP-5 and COMP-X of up to 38 digits or X(16), up to 2.2 Update 1 only with `INTLEVEL"4"`, else 18 digits or X(8); from 2.2 Update 2 on `INTLEVEL` is always 7 | `storage.binary`, `storage.comp-5`, `storage.comp-x` |
| HRCDRHCDIR4N | default NOODOSLIDE | `storage.after-variable-table`. From 5.0 on the page has a note on boolean data items, see [effects](compatibility/option-effects.md) |
| HRLHLHEDBC0O | NCHAR pictures have only N, B, / and 0; SYNCHRONIZED is ignored | `storage.usage.NCHAR` |

`storage.binary.given-bytes` is about USAGE BINARY with a number of bytes, which 2.x does not have.

The storage pages of Micro Focus 8.0, 9.0 and 10.0:

| Release | Pages which were read | What they show |
| --- | --- | --- |
| 8.0, 9.0 | HRCDRHCDIR61, HRCDRHCDIR1T, HRCDRHCDIR83, HRCDRHCDIR3T, HRLHLHPDF40N, HRLHLHPDF40Q, HRLHLHCLANU935, HRLHLHCLANU943, HRLHLHEDBC0O (Japanese) | the text of 11.0 |
| 10.0 | in English, from docs.rocketsoftware.com: SIGN `1U3j1G6nhak1523L~VSFDw`, CHARSET `8EGNbV3pZV81aLSsNi05VQ`, MFSYNC `_KVHXWchv22AT6vWyjAYeA`, SYNCHRONIZED `LB42amr2UjmCPsqZYCDhDw`, USAGE `orn0QZ4XgkL2ETAB_kfGIw`, Computer Memory Natural Boundaries `Db5HBKCaSkXQZ2eBDb04gA` | what 12.0 says |

The Japanese pages of 10.0 are the files of 8.0 and 9.0, so they do not count for 10.0.

Everything is parsed whatever the version; versions only matter for strict mode. A warning names the version only where versions of that dialect differ.

The grammar has syntax of all dialects, so a word can be a keyword of one and a name of another: `COLOR` for IBM, for example. A word is taken for a name if

- the source declares it, after a level number, `FD`, `SD`, `SELECT` or `INDEXED BY`, and
- the dialect is known not to reserve it.

Syntax which is marked as that of other dialects cannot start with such a word then. So `WAIT` is still a statement in sources which have no item of that name, and strict mode warns about it. A copybook counts only if it is expanded.

## How detect decides

`cobaltite detect` (`crates/cobaltite-parser/src/detect.rs`) has three kinds of evidence, without any weights:

1. What excludes dialects or versions: syntax which they do not have, by the marks in the grammar, and names which they reserve.
2. What only one has: such syntax, some directives, and the project files of Visual COBOL (`.cblproj`, `.cobolProj`, `.project`), which tell what the sources are compiled with.
3. Hints, which are usual with one compiler but possible with others: a comment, a library routine, the name of the computer, or the command of a compiler in a makefile, a script or JCL.

Project files and scripts only count if a folder is given. Routines which GnuCOBOL has as well, by `cobc --list-system`, are a hint for both, the rest of `CBL_` for Micro Focus.

The sources are read with one tab length, and tab stops every 4 columns only when they are given: they are the default of the IDE of Micro Focus, while its command line, which builds use, has 8 (HRCDRHCDIRCE).

- Without `--dialect MF`: that of `--tab-length`, 8 by default, and `--tab-stops`. With `--dialect GC` a tab is [spaces up to its stop](../using/other-results.md#a-tab-in-a-literal-of-gnucobol).
- With `--dialect MF`: that of `SOURCETABSTOP` in the directives from outside the source, from `cobol.dir`, from `directives.mf` (from 9.0 on), from `$COBDIR/etc/cobopt` and `COBOPT` (UNIX only), and from `--directives`, the last one counting; `"8"` without it, and one column with `NO-SOURCETABSTOP`.
- With `--dialect MF`, a `--tab-length` which differs from that of `SOURCETABSTOP` (an explicit 8 included, where `SOURCETABSTOP"4"` is given) and any `--tab-stops` are refused, with exit code 2: Micro Focus has no tab length of the project, only `SOURCETABSTOP`. `check`, `run` and every other command refuse them in the same way, as they read MF sources with the same stops.

| Answer | When |
| --- | --- |
| the dialect | something in the sources is only for this one |
| probably | the others are excluded, or hints tell it |
| not clear | several are left, which it lists |
| common COBOL | nothing tells any compiler apart |

A folder gets one answer, so give it one project. A collection of sources for several compilers has no right answer.

It is only as good as the marks: what the grammar wrongly keeps to one dialect leads to the wrong one. So what is found is listed, with the first place of each.

## Sources

What we have of these is in the table of [compatibility.md](compatibility/README.md#dialects-and-versions).


| Dialect | Source | What it does not tell |
| --- | --- | --- |
| ISO | for 1985, its intrinsic function module, ANSI X3.23a-1989 as FIPS PUB 21-3 (42 functions, sections 2.5 to 2.46); for 2014, the drafts CD 1.2 (2009) with its list of changes and FCD 1.0 (2010, SC22 N4561), whose reserved words (8.9) and 87 functions (clause 15, 15.7 to 15.93) are those of CD 1.2; GnuCOBOL 3.2 with `-std=cobol85`, `2002`, `2014` | 2014 as published: FCD 1.0 is the newest open text. 2023: only a published list of new features (COBOL Consortium, 2024), without reserved words, functions or directives ([evidence](../evidence/README.md#versions-and-iso-t0015)) |
| IBM | Enterprise COBOL language references 4.2, 5.2, 6.1 to 6.4, and the migration guide of 6.4 | 5.1 only by lists of changes. What a PTF added counts as there from the start of its version |
| Micro Focus | tables of reserved and of context-sensitive words, with the level of `MFLEVEL` for each, of Object COBOL 4.1, Net Express 3.0, 3.1, 4.0, 5.0 and 5.1 WrapPack 1, Server Express 2.0 and 4.0 SP2, Enterprise Developer 2.1 to 2.3, Enterprise Developer 2.3 Update 1, Visual COBOL and Enterprise Developer 2.3 Update 2 and 3.0 to 11.0 (the Japanese ones through the index `manuals.asp`, [below](#japanese-manuals-of-micro-focus)); release notes | the tables of the products of levels 1 to 9 (but that of COBOL 3.2 for HP MPE/iX 5.0) and 13 to 15 (but the words they added) |
| ACUCOBOL-GT | Reference Manual 8.1.3 | functions, which are in another book; reserved words are in Appendix B (8.1.3, 9.2.5, 10.0, 10.0.1, 10.2), which the grammar does not follow yet; GnuCOBOL 3.2 with `-std=acu` knows some of the words, but that is no evidence |
| RM/COBOL | Language Reference Manual 12 and its supplement 12.14 | nothing; its words are also reserved if only the option for version 2.0 makes them names |
| Fujitsu | COBOL文法書 of NetCOBOL V10.2 and V10.5 (B1WD-1361-03Z0, -06Z0), Language Reference of V11.0 to V12.2 (B1WD-3304-01ENZ0 to -05ENZ0, B1WD-3477-01ENZ0 to -04ENZ0), COBOL文法書 of V12.2 (B1WD-3442-06Z0, 2020), release notes of V12 for Linux and V13 for Windows, the software description of V13 for Linux (J2UL-S566-01Z0) | reserved words of V10.4 as a list, and those V13 added, if any: the COBOL文法書 of V13 is only on the product CD-ROM (J2UL-S566-01Z0, 3.1; [evidence](../evidence/README.md#netcobol-acu-hitachi-t0009)) |

#### Dialects without versions

Dialects without versions, and what `reference/` has for them (2026-12):

- ILE COBOL: the Language References of IBM i 7.3 and of V6R1 (SC09-2539-06, 2008); COBOL/400 V3R0M5 is the compiler before ILE. ILE COBOL is still one version here: V6R1 is not yet used to mark versions.
  - Appendix E of V6R1 (p. 637) marks `COMP-5` and `COMPUTATIONAL-5` as not supported; 7.3 marks them as IBM extensions.
  - "What's New" of 7.3 (pp. 5-7) lists what 7.1, 7.2 and 7.3 added.
  - V5R3 and V5R4 are on the same IBM server, V7R1 is not ([evidence](../evidence/README.md#versions-and-iso-t0015)).
- ACUCOBOL-GT: the Reference Manual of 8.1.3 and the release notes of extend 9.0, 9.1, 9.2 with 9.2.1 to 9.2.5, 10.0 with 10.0.1, 10.1 with 10.1.1, and 10.2 with 10.2.1 (`reference/acucobol/`). What each version added to the language, by its notes (with their ECN numbers):
  - 9.0: `DISPLAY ... UPON ENVIRONMENT-VALUE` (ECN-3984; 8.1.3 has only `UPON ENVIRONMENT-NAME`, format 17 of `DISPLAY`); `>>IMP MARGIN-R IS AFTER END OF RECORD` and the option `-Sl` (ECN-3892); continuation lines and complex conditions of `WHEN` in `$XFD` (ECN-3953, ECN-3973); inline `DISPLAY` of .NET components (ECN-3983) and .NET objects (ECN-4031).
  - 9.1: `EXIT PROGRAM` is implied at the end of a program (ECN-4042); `INQUIRE` of the properties of a grid (ECN-4059).
  - 9.2: the properties `FOREGROUND-RGB`, `BACKGROUND-RGB`, `ITEM-COLOR`, `SELECTION-COLOR`, `TRANSPARENT-COLOR` and `SORT-TYPES` (ECN-4218); `LOCK MODE AUTOMATIC WITH LOCK ON RECORD WITH ROLLBACK` is parsed, a fix (ECN-4181); `CALL ... RETURNING` of a non-numeric item, which only RM/COBOL had, is no longer taken (ECN-4204). 9.2.1 to 9.2.5: fixes only.
  - 10.0: `SORT` of a table with a collating sequence (ECN-4279); the properties `AUTOFILL-*` (ECN-4341); the option `-Wu` (ECN-4348). 10.0.1: fixes only.
  - 10.1: the Unicode run time (ECN-4363); nothing in the syntax.
  - 10.1.1: only ECN-4483 (OEM data, `TRANSLATE-TO-ANSI` again); the rest are fixes. Nothing in the syntax.
  - 10.2: `$` in place of `FUNCTION` (ECN-4489); the functions `INTERVAL-TIMER`, `COUNT-LEADING`, `COUNT-TRAILING` and `TRIM` of a character (ECN-4487, ECN-4490); the properties `ATW-CSS-CLASS` and `ATW-CSS-ID` (ECN-4484).
  - 10.2.1: ECN-4540 (`RETURN-CODE` and `RETURN-UNSIGNED` kept per thread), ECN-4552, ECN-4560, ECN-4577, ECN-SQL160 and ECN-SQL161. Nothing in the syntax.

  None of these changes a format of the manual of 8.1.3, so each syntax diagram of it (`crates/cobaltite-parser/tests/diagrams/acucobol/`) is of all versions, `versions: 8.1.3-10.2`. Tested: `acucobol_10_1_1_and_10_2_1_add_no_syntax_ecn_4483_4540`.

  ACUCOBOL-GT is one version here: of what 9.0 to 10.2 added Cobaltite has only `TRIM` of a character, as extend 11.0 has it, so there is nothing for versions to tell apart.

  The release notes of 10.1.1 and 10.2.1 are copies of the Wayback Machine; Appendix C of the documentation of 10.5.1 and 11.0 on docs.rocketsoftware.com lists the same changes ([evidence](../evidence/README.md#versions-and-iso-t0015)).
- RM/COBOL: the Language Reference of 12 and the supplement of 12.14, whose compiler entries from 12.01 to 12.14 are fixes and change no syntax: 12 is one version here.
  - `reference/` also has the manuals of earlier versions: the Language Reference, Syntax Summary and User's Guide of 7.5 and 8.0, those of the first edition for 9, the readme of 10.01 for 10, Supplement A for 11, the User's Guide of 12 and the supplements of 12.07 to 12.13.
  - The diagrams are not marked by version yet.
- Hitachi COBOL2002 is one version here, 04-70, so it has what every edition before added. Its change histories tie each change to a platform as well as a version, so there are no versions by edition; tests pin that the functions and formats listed below are in 04-70, all but the `STRING` rule of 04-70, which has no format: `hitachi_functions_by_edition_gd450576_gd450588` and `hitachi_syntax_by_edition_gd450576_gd450588`.
  - Sources: the 拡張仕様編 3021-3-605-40, -50 and -60 (04-00 to 04-70) and 3020-3-D45-Q0 (01-00 to 03-05), with their change histories in Japanese as HTML from itpfdoc.hitachi.co.jp: "変更内容" of each edition, 付録D of -60 (3021-3-605 to -50) and 付録C of D45-Q0 (A0 to P0). The PDFs need poppler-data for the Japanese text; the HTML does not ([evidence](../evidence/README.md#versions-and-iso-t0015)).
  - Functions: `COUNT-CHAR`, `DISPLAY-OF`, `LENGTH-OF-SUBSTRING`, `NATIONAL-OF` and `SUBSTRING` with surrogates and IVS in 03-05, and UCS-4 on AIX and Linux; the history for Windows says these functions were added ("追加した"), those for AIX and Linux that they were supported ("対応した"). `COUNT-CHAR`, `LENGTH-OF-SUBSTRING` and `SUBSTRING` for Japanese EUC with 04-00. `CONVERT-CODE` on Linux x64 with 04-60.
  - Syntax: the format of `SPECIAL-NAMES` for the command line (03-00); `ALTERNATE RECORD KEY` of `FILE-CONTROL` and `APPLY FILE-SHARE` of `I-O-CONTROL` (03-01); dynamic-length elementary items and Japanese group items (in the histories of 03-01 for Windows and Linux and of 03-02 for AIX); a syntax rule of `STRING`, for the longer numeric items (04-70), which has no format here: `STRING` is in the 標準仕様編.
  - The rest are platforms, options and run-time behaviour, such as the option `-FunctionECSup,CodeConvErr`, which keeps `CONVERT-CODE`, `DISPLAY-OF` and `NATIONAL-OF` from raising `EC-ARGUMENT-FUNCTION` on a conversion error (04-70).
- NonStop COBOL: one manual (862332-003, 2018), and no other release published by HP or HPE was found, so two editions of the reserved words cannot be compared ([evidence](../evidence/README.md#versions-and-iso-t0015)).
  - 520347-006 (2010) exists only as a copy on a third-party site; it is not used.
  - HP's own copies of 520347-003 and -004 (Wayback Machine, 2008) are cut short and do not open.
  - HPE's c02126620 is 862332-001 (2016), the first edition of the manual we have.
- GnuCOBOL: cobc 3.2 itself, the manual of 3.2-dev, and the `NEWS` of the sources of 3.2 (not in `reference/`), which lists the new syntax of each release since OpenCOBOL 1.0. The reserved words of releases before 3.2 are not there.

#### What strict mode checks of the standard

Of the standard, strict mode also checks what the grammar cannot tell (2026-12):

- `OCCURS` at level 01 or 77 is refused by all of them: 5.8.3 rule (1)a of ANSI X3.23-1985 (FIPS 21-2), 13.16.36.2 rule 1a of the FCD of 2001, 13.18.37.2 rule 1a of the CD 1.2 of 2009, for levels 01, 66, 77 and 88. Other dialects are not checked for it.
- Debugging lines: `>>D` is reported for 1985, both for 2014 and 2023.
  - The standard of 1985 has the `D` in the indicator area (7.3).
  - That of 2002 also the floating `>>D` and calls both obsolete (6.2.7 of the FCD).
  - That of 2014 has removed them, with `WITH DEBUGGING MODE` (Annex D.2 of the CD 1.2 of 2009).

For 2023 we only have sample pages of the standard, so we assume it did not bring back what 2014 removed.

#### NetCOBOL

Known of NetCOBOL:

- `LOCAL-STORAGE` and `RECURSIVE` came with V10.4, by the release notes (V10.5, for other systems, has neither: its words are those of V10.2).
  - V11.0 has five more words, which we take to be of that version, as they go with UTF-32 and conversion of characters.
  - The list of V10.4 itself was not found.
- `COMP-6` was only for .NET in V11.1 and came to the others with V12.0. Its list of words has it, and `COL`, since V11.1. The lists of V12.0 and V12.2 are the same.
- The syntax diagrams of the Language References V11.0, V11.1 and V12.2, compared section by section:
  - V11.1 brought `ASCII` in `ALPHABET`, `COL` for `COLUMN`, `ON ESCAPE` and `NOT ON ESCAPE`, and `AUTO-SKIP`, `BEEP`, `LENGTH-CHECK`, `EMPTY-CHECK`, `NO-ECHO`, `FOREGROUND-COLOUR` and `BACKGROUND-COLOUR` in `ACCEPT` and `DISPLAY` of chapter 10, besides `EQUAL` and `EQUALS` of `COMPUTE` and `LOCK` after `REEL` and `UNIT` of `CLOSE`.
  - V12 brought `IS <>`, and the parentheses around a subscripted pointer before `->`, which V11.0 and V11.1 draw without (1.4.4).
  - The tests are the variants `@11.0` and `@11.0-11.1` of the Fujitsu diagrams in `crates/cobaltite-parser/tests/diagrams/fujitsu`.
- The COBOL文法書 of V10.2 and V10.5, compared with the Language Reference V11.0 section by section, are the same but for what V11.0 brought:
  - `FOR ALPHANUMERIC`, `FOR NATIONAL`, more than one alphabet-name, `SJIS`, `UTF8` and the UTF names in `ALPHABET` (p. 89 of both);
  - the `ENCODING` clause;
  - `WITH FILLER` of `INITIALIZE`;
  - format 4 of `READ` in 6.4.34 (which V10.2 has in 10.5.1.1, of the functions of Micro Focus, p. 474);
  - `MOVE CONVERSION`;
  - `ENCODING` of `COPY`;
  - the `CONTROL` phrase of `ACCEPT` and `DISPLAY` of chapter 10;
  - the `CONTROL` clause of chapter 10 (which the screen entry of V10.2 names but no section draws);
  - and `FIRST` and `LAST` of `FETCH` (V10.5 has them for .NET only; the grammar of embedded SQL has no version marks, so they are not reported).

  `RECURSIVE` and `LOCAL-STORAGE` came with V10.4. Chapter 12, of .NET, is not in either. V10.5 differs from V10.2 only in that `FETCH`. The tests are the variants `@10.2-10.5`, `@10.2-11.0` and `@10.2-11.1`, and `before: flagged` in the specs of `ENCODING`.
- V13.0 added:
  - parts of words in `COPY` and `REPLACE`;
  - groups with items which are not numeric in `ADD` and `SUBTRACT CORRESPONDING`;
  - a `TRAILING` phrase of `INSPECT`;
  - integer and numeric functions as the source of `MOVE`;
  - `LENGTH` wherever there can be an integer;
  - `COMMAND-LINE` for `ACCEPT` and `DISPLAY`;
  - and user-defined words and zoned decimals as other compilers have them.

  The release notes say nothing of reserved words, and the option `RSV` names no set for V12 or V13, which proves nothing: it has none for the words of V11.1 either.

#### Levels of Micro Focus

Levels of `MFLEVEL`, by:

- the page about that directive (called `LANGLEVEL` since 11.0, HRCDRHCDIR4E of Visual COBOL 11.0);
- for 1 to 9 by the legend of the tables of reserved words (`lhares01.htm` of Server Express 4.0 SP2, Net Express 5.0 and REUZE Developer 6.0d);
- and for 11 and 12 by the tables of reserved words of Net Express 5.0 and 5.1 and Server Express 4.0 SP2 (`lhares01.htm`):

| Level | Product | Level | Product |
| --- | --- | --- | --- |
| 1 | LEVEL II COBOL, LEVEL II COBOL/ET, Professional COBOL | 6 | COBOL/2 V2.4, COBOL/2 Workbench V2.4 |
| 2 | VS COBOL Workbench V1.2 | 7 | COBOL/2 V2.5, COBOL/2 Workbench V2.5 |
| 3 | VS COBOL Workbench V1.3 and V2.0, Professional COBOL V2.0, Micro Focus V1.5 | 8 | COBOL V3.0, COBOL Workbench V3.0 |
| 4 | COBOL/2 V1.1, Microsoft COBOL V3.0, IBM COBOL V2 | 9 | COBOL V3.1, COBOL Workbench V3.1 |
| 5 | COBOL/2 V1.2, COBOL/2 Workbench V2.3 | | |
| 10 | COBOL 3.2 | 18 | Visual COBOL and Enterprise Developer 2.2 Update 2 |
| 11 | Net Express 3.0, Visual Object COBOL 1.0 | 19 | 3.0, 4.0 |
| 12 | Net Express 4.0 to 5.1, Server Express 4.0 to 5.1, Mainframe Express 3.0 and 3.1 | 20 | 5.0 |
| 13 | Net Express 5.1 with WrapPack 2 | 21 | 6.0, 7.0 |
| 14 | Net Express 6.0 | 22 | 8.0, 9.0 |
| 15 | 6.0 with service pack 1, 5.1 with WrapPack 5, Visual COBOL R1 | 23 | 10.0 |
| 16 | Visual COBOL R3, Enterprise Developer 2.0 | 24 | 11.0 |
| 17 | Visual COBOL and Enterprise Developer 2.2 Update 1 | | |

Levels 23 and 24 are 10.0 and 11.0, and `MF` without a version is 12.0 at its default level, `LANGLEVEL"24"`:

- The page of `LANGLEVEL` of 12.0 (`~E4ZeWhLTSvyOkPcN7EanA`) gives 23 as 10.0, 24 as 11.0 or later, and `LANGLEVEL"24"` as the default; that of 11.0 (HRCDRHCDIR4E) the same.
- Their words are those of the English Reserved Words Tables of 10.0 to 12.0 (docs.rocketsoftware.com): 10.0 adds words at 16 and 21 to 23, 11.0 `CONDITION-VALUE` and `IGNORING` at 24 (below).
- The Japanese tables of 10.0 and 11.0 on amc are the file of 8.0, with no word at 23 or 24, so they are not taken ([docs/dialects/compatibility-notes/strict-mode.md, note 5](compatibility-notes/strict-mode.md#note-5)).
- The rules take `MF` alone for the last level too (`Rules::level_of_micro_focus` gives none), so the parser, the language server and the rules agree.
- `MFLEVEL"n"` (`LANGLEVEL`) in the source or from outside chooses the words of the table of the version up to n. Without a version that is the table of 12.0, not that of the product of level n: `MF"10"` reserves no `FORMAT`, which Object COBOL 4.1 does.
- Test: `micro_focus_without_a_version_e4zewhltsvyokpcn7eana` in `crates/cobaltite-grammars/src/dialects.rs`.

Visual COBOL 12.0 (October 2026) has no level of its own:

- Its "Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0" (docs-be.rocketsoftware.com, `visualcobol_rn12_120_pdf`) puts `LANGLEVEL"23"` in 10.0 and `"24"` in 11.0, as the manuals do.
- The same notes put in 11.0, not 12.0, the renaming of `MFLEVEL` to `LANGLEVEL` and of the value `"MF"` to `"ROCKET"` in `ARITHMETIC`, `COPYSEARCH`, `DIALECT`, `FLAG`, `FP-ROUNDING`, `PERFORM-TYPE` and `SIGN`.
- The notes name no reserved words for 12.0.

What 12.0 changes for programs, by "What's New in Visual COBOL 12.0" (pages 22, 23 and 25) and "Significant Changes in Release 12.0" (page 105):

- Control literals: a new kind of literal whose escaped characters stand for controls such as new line and tab. The notes do not give their syntax, so they are not supported.
- `CHECKDIV"ILZERO"`: a division by zero without `ON SIZE ERROR` gives 0. `TRUNC"ACU"`: decimal truncation when `MOVE` goes to a `COMP-5` item. The first is refused here; the second is taken, as an open rule (see [compatibility](compatibility/options.md#options-in-the-source)).
- `JVMGENERICREFERENCE`, new, is for JVM COBOL only.
- The run-time system now takes hard links to one file for the same file when it locks files, and a file replaced while open for a new one.

So 12.0 is a version here with the level of 11.0, 24, and the table of 11.0, as their English tables are the same.

#### Reserved words of each version of Micro Focus

Each version of Micro Focus takes the table of reserved words of its own product (`words/mf`), and `MF"n"` in the source chooses the words of that table up to that level (HRCDRHCDIR4E: the level "enables the reserved words" of that level). The tables are:

- Appendix D of the Language Reference of COBOL 3.2 (HP's reprint for MPE/iX 5.0), as `changes.1` corrects it, for COBOL 3.2 (level 10, `MF:COBOL-3.2`);
- `lrares` of Object COBOL 4.1 (level 10), Net Express 3.0 and 3.1 and Server Express 2.0 and 2.2 SP1 (11) and Net Express 4.0 (12);
- `lhares01` of Net Express 5.0 and 5.1 WrapPack 1 and Server Express 4.0 SP1, SP2 and 5.0 (12);
- HRLHLHARES01U005 with HRLHLHARES04 of Enterprise Developer 2.1 and Visual COBOL and Enterprise Developer 2.2, 2.2 Update 1 and 2 and 2.3, and of 3.0 to 9.0;
- and the Reserved Words Tables of 10.0 to 12.0 (docs.rocketsoftware.com).

Levels and versions:

- Each product's level is the highest of its table, and for 2.1 to 2.3 that of the page of `MFLEVEL` of 2.2 Update 2, the first which names levels 13 to 18: 16 is "Visual COBOL R3 or later; Enterprise Developer 2.0", 17 2.2 Update 1, 18 2.2 Update 2 (default `MF"18"`), so 2.1 and 2.2 are 16; earlier pages, those of 2.1, 2.2 and 2.2 Update 1, name only 1 to 12.
- Products of one level whose tables differ are versions apart (`MF:NE-3.0`, `MF:NE-3.1`).
- A level with products is the latest of them: `MF:LEVEL-10` is `MF:OC-4.1`, `MF:LEVEL-11` `MF:SX-2.2`, `MF:LEVEL-12` `MF:NE-5.1`, `MF:LEVEL-16` `MF:VC-2.2`, `MF:LEVEL-17` `MF:VC-2.2-U1`, `MF:LEVEL-18` `MF:VC-2.3-U2`, `MF:LEVEL-19` `MF:VC-4.0`, `MF:LEVEL-20` `MF:VC-5.0`, `MF:LEVEL-21` `MF:VC-7.0`, `MF:LEVEL-22` `MF:VC-9.0`, `MF:LEVEL-23` `MF:VC-10.0` and `MF:LEVEL-24` `MF:VC-12.0`, the default (12.0 adds no level; 11.0 is `MF:VC-11.0`).
- Levels 1 to 9 take the table of Appendix D of the Language Reference of COBOL for UNIX for HP MPE/iX 5.0, and 13 to 15 that of Net Express 5.0 with the words added at 14 and 15 (below), as no table of their products was found.
- A level above that of the version is refused, as no manual says what it does there.

How the tables differ:

- Level 11: Net Express 3.0 reserves `FORMAT` (MF7); 3.1 and Server Express 2.0 and 2.2 SP1, whose tables are otherwise the same, do not.
- Level 12:
  - Net Express 4.0 reserves the words of object orientation only with `MF-OO` (below), not the names of SQL types, `END-XML`, `EXTERNAL-FORM`, `FUNCTION-POINTER`, `GET`, `IMPLEMENTS`, `NESTED`, `SIGNED` and the words of screens (`AUTO`, `BELL` and the others), and reserves `FORMAT`.
  - Server Express 4.0 SP1 is Net Express 4.0 with `NESTED`, and has the words of object orientation at level 11.
  - Server Express 4.0 SP2 and Net Express 5.0 reserve all those but `FORMAT`, and differ in `INTRINSIC`, which only Net Express 5.0 and 5.1 WrapPack 1 reserve.
  - Server Express 5.0 has the table of Net Express 5.0 (`lhares01.htm` of `sx50` on supportline, by the Wayback Machine); the Japanese `lhares01.htm` of `SE50` and `SE51` on the amc mirror ("V1.3.12 060827") are the table of Net Express 4.0, without the `NESTED` of 4.0 SP1, so not brought up to date.
  - Server Express 4.0 without a service pack and 5.1 have no table here: the Wayback Machine has none of `sx40`, `sx40sp1`, `sx51` and `sx51ws02`.
- Levels 16 to 18: 2.1, 2.2 and 2.2 Update 1 have the same tables; 2.2 Update 2 and 2.3 have the same main table, and their table of context-sensitive words has `ELEMENT`, `NAME` and `NONNUMERIC` in place of `ATTRIBUTE`, so that `NAME` is no longer reserved. Their levels stop at `MF15`, which adds `OBJECT-REFERENCE`.
- 2.3 Update 1 and 2: their main table (HRLHLHARES01U005 of `ED23U1` and `VC23U2`, the same) is that of 3.0 without `ALLOCATE`, `FREE`, `JSON` and `END-JSON`, which 3.0 reserves at 19, and their table of context-sensitive words is that of 2.3; so up to 18 they take the table of 3.0. Unlike 2.3 they reserve `JOINING` at 13, `BIT`, `BOOLEAN` and `GROUP-USAGE` at 14, `DATE-AND-TIME` at 17 and `ATTRIBUTE` at 18, and not `TRANSACTION`.
- 2.3 Update 1 and 2 differ from 2.3 in their directives too (pages of `ED23`, `ED23U1` and `VC23U2` on amc; `ED23U2/html/` answers 404, as that edition has a folder per IDE):
  - `DBSPACE"MIXED"` first in 2.3 Update 1 (HRCDRHCDIR2J); refused with `MF:VC-2.3` and before.
  - `$SET DBSPACE` and `NODBSPACE` may be anywhere up to 2.3 ("$SET: 任意"), and are Initial from 2.3 Update 1 on ("初期", HRCDRHCDIR2J); see "Report pages and Initial directives" in compatibility/options.md.
  - `CHECKREFMOD` has no restriction in 2.3, is for managed COBOL only from 2.3 Update 1 to 5.0, and for JVM COBOL only from 6.0 (GUID-874F9C72, HRCDRHCDIR0D); refused at every level, with the reason of its product; up to 2.3, where the page does not tell what a failed check does, it is the point `UDI008` of unspecified-behaviour.md.
  - `NATIONAL`, `COMMAND-LINE-LINKAGE` and `EBC-COL-SEQ` first in 2.3 Update 2 (its list of the directives, HRCDRHCDIR0W).
  - From 2.3 Update 1 on, a directive of `cobol.dir` which the compiler rejects stops compilation, as from 3.0 on (HHBUCHCOMP09); 2.3 and before go on without it.
  - The page of `DBCS` gives `DBCS"3"` for Net Express 5.1 and REUZE Developer 6.0d (Windows) and `NODBCS` for Server Express (UNIX) (rhcdir2i); that of 2.1 to 4.0 gives `NODBCS` on every platform; from 5.0 on `DBCS"3"` on Windows and `NODBCS` on UNIX (HRCDRHCDIR2I). On UNIX, and with 2.1 to 4.0 on every platform, this is against `DIALECT"MF"`: the point `UDI007` of unspecified-behaviour.md.
  - Before level 12: `NODBCS` at level 11 on UNIX, as `DIALECT"ANS85"`, the default there, has it too; `UDI007` at level 11 on Windows and at levels 8 to 10 on every platform, as the default of `MF` sets `DBCS"3"` (cyadir; System Reference Volume 2, B2433-90046; mcdire of Net Express 3.0 and 3.1); refused up to level 7.
- The defaults of 2.1 to 2.3 Update 2 follow their own pages (tests in `options.rs` and `micro_focus_defaults.rs` of cobaltite-interp):
  - `NOPRESERVECASE` up to 2.3, `PRESERVECASE` from 2.3 Update 1 (HRCDRHCDIRC9); with `DIALECT"ENTCOBOL"` it is `PRESERVECASE` in every version, unless `NOPRESERVECASE` is given;
  - `NOFASTINIT` up to 2.3 Update 2, `FASTINIT` from 3.0 (GUID-4ADDAE29); before level 16 as `NOFASTINIT` (no `FASTINIT` in cyadir up to level 12, levels 13 to 15 as 12 and 16; evidence/micro-focus.md);
  - `SOURCE-ENCODING"OEM"` up to 2.3 Update 1, `"ANSI"` from 2.3 Update 2 (GUID-8D8BB85B);
  - `ARITHMETIC` in no `$SET` in 2.2 and 2.2 Update 1 ("$SET: 不可", HRCDRHCDIR1A).
- What `DIALECT` sets follows the pages of each product from 2.1 to 5.0; those of 6.0 to 10.0 are those of 11.0 (HRCDRHCDIRB0 to HRCDRHCDIRBC, GUID-890698BF for DOSVS, tests `micro_focus_dialect_sets_by_product_hrcdrhcdirb0_bc` in `options.rs` and `micro_focus_dialects.rs` of cobaltite-interp):
  - `DIALECT"MF"` sets `FASTINIT` only from 3.0 on (HRCDRHCDIRB7), so in 2.1 to 2.3 Update 2 a `FASTINIT` or `NOFASTINIT` before it stays; in 2.1 to 2.2 Update 1 it also sets `COMP5-BYTE-ORDER"NATIVE"`, the default, which changes nothing (HRCDRHCDIRCD);
  - `DIALECT"ANS85"` sets `COMS85` up to 4.0 (HRCDRHCDIRB0) and is taken in every version; from level 13 on a program with the communication module is refused with it as without it (COBCH1895);
  - `DIALECT"DOSVS"` is refused in 2.1 and 2.2: their DIALECT page links HRCDRHCDIRB4, which is not there, and they have no GUID-890698BF;
  - the mainframe dialects differ in more items (`HOSTNUMMOVE"2"`, `COMS85`, `RECMODE"COB370"` and others). Those of VS COBOL II release 3 and later but `MVS` run with the list of each version ([what is done](compatibility/option-effects.md#dialects-of-the-mainframe-which-run)): `DISPSIGN`, by which `DISPLAY` shows their signs, is there from 4.0 on, and `STICKY-LINKAGE` has no value in the lists of `VSC23`, `VSC24` and `COBOL370` to `COBOL372` up to 2.2 Update 1; `BS2000` is refused for the directive `BS2000` it also sets (HRCDRHCDIR1K);
  - the dialects of COBOL/370 are `COBOL370` in the list of the DIALECT page of 2.1 to 2.3 (HRCDRHCDIR2P) and `COB370`, `COB371` and `COB372` on their own page in 2.1 to 2.3 Update 2 (HRCDRHCDIRB3): both names are taken there; at the other levels `COB370` is refused for its name;
  - `RECMODE"COB370"` is taken in 2.1 to 2.3 and `COBOL370` from 2.3 Update 1 on (HRCDRHCDIR5H); `PERFORM-TYPE"COB370"` in 2.1 to 4.0, `COBOL370` from 3.0 on (HRCDRHCDIR53, that of 3.0 in English) and `OS390` from level 12 on, whose `DIALECT"OS390"` sets it (rhcdirb9 of REUZE Developer 6.0d, HRCDRHCDIRB9; [evidence](../evidence/micro-focus.md#mf-perform-type-section-ends)); each is refused at the other levels.
  - `FP-ROUNDING"COB370"` is taken from level 11 (the list of the dialect `COBOL370` in cyadir of Server Express 2.0) to 4.0, `COBOL370` from 5.0 on, and `ISO2002` from 2.2 Update 2 on (HRCDRHCDIR8R; test `fp_rounding_by_release_hrcdrhcdir8r` in `options.rs`). `ENTCOBOL`, `MVS` and `OS390` came with level 12, as with `RECMODE` and `PERFORM-TYPE` below.
  - `SSRANGE"3"` is taken from 3.0 on, which brought it (Cumulative Changes of 12.0). Whether `SSRANGE"2"` is there before 3.0 is the point `UDI073`: the page lists only `"1"` up to 2.3 Update 2 (HRCDRHCDIR6Q), but the list of changes of 3.0 names only `"3"` as new;
  - `COMP-6"3"` is taken from 2.2 Update 2 on, whose list of `ACU` is the first to name it (GUID-338E190E); the page of COMP-6 has it from 5.0 on (HRCDRHCDIR21). Whether it is there before is the point `UDI074`. Both points are refused by default, and `unguaranteed` takes the value with a warning ([evidence](../evidence/micro-focus.md#mf-values-of-ssrange-and-comp-6));
  - `DEFAULTBYTE"255"` is refused at every level: 5.0 and later say that 255 cannot be used, and the pages before give no range (HRCDRHCDIR2L);
  - `PROTECT-LINKAGE` is refused at every level; from 5.0 on, for UNIX, because it is not supported there (HRCDRHCDIR5A);
  - `IDXFORMAT"16"` is documentary from 6.0 on, without the format which the file then has (HRCDRHCDIR3N): opening an indexed file with it is refused at every level.
  - Test: `values_by_product_hrcdrhcdir6q_hrcdrhcdir21_guid_338e190e_hrcdrhcdir2l_hrcdrhcdir5a` in `options.rs`, `index_format_hrcdrhcdir3n` in `mf_run_time_directives.rs`.
- Before level 16, `DIALECT"MF"` and `DIALECT"ANS85"` set the lists of the books of their products (tests `micro_focus_dialects_before_16_rhcdirb7_rhcdirb0` in `options.rs` and `dialect_mf_and_ans85_before_level_16_rhcdirb7_rhcdirb0` in `micro_focus_dialects.rs` of cobaltite-interp; [evidence](../evidence/micro-focus.md#mf-dialect-before-16)); those of the mainframe are refused there:
  - levels 13 to 15, level 12 alone and Net Express 5.1: the online help of Server Express 5.1, 5.1 WrapPack 2, Net Express 5.1 WrapPack 1 and REUZE Developer 6.0d, word for word the lists of 2.1 (HRCDRHCDIRB7, B0). `DIALECT"MF"` sets the defaults again and no `FASTINIT`; `DIALECT"ANS85"` is taken at each of these levels;
  - Server Express 4.0, 4.0 SP1, 4.0 SP2 and 5.0, Net Express 4.0 and 5.0: the online help of Server Express 4.0, 4.0 SP2 and 5.0 and of Net Express 5.0, the same lists with `NOAMODE` and without `COMP5-BYTE-ORDER"NATIVE"` and `DPC-IN-SUBSCRIPT`; both dialects are taken;
  - level 11 (Server Express 2.0 and 2.2): the table of cyadir. With `DIALECT"MF"` a program does the same as without it: its `NOAPOST` is the `QUOTE` which the table has too, and by itself `NOAPOST` is refused, as the page of `APOST` has no `NO` form (test `quote_with_dialect_mf_of_level_11_cyadir`). Its `MF"11"` is not the default (`MF"10"`) but changes nothing, as these products are read with the words of level 11 with or without it ([evidence](../evidence/micro-focus.md#mf-dialect-before-16)). `DIALECT"ANS85"` is refused, as it sets `CURRENT-DATE"MMDDYYYY"`. Net Express 3.0 and 3.1, of which no book of the directives is here, are refused;
  - up to level 10 there is no `DIALECT` (cyadir of Object COBOL 4.1): every `DIALECT` is refused;
  - the cyadir of Server Express 4.0 SP2, 5.0 and 5.1 repeats the table of 2.2 SP1 (with `MF"11"` and `SEG`), but its page of `MF` there still ends at level 11, while the online help of the same products has level 12: it is not followed.
- `RECMODE"COB370"` and `PERFORM-TYPE"COB370"`, and the other values of the mainframe dialects (`ENTCOBOL`, `VSC2`; `MVS`, `OS390`, `VSC21`, `VSC22`, `VSC24`), came with level 12 (rhcdir5h and rhcdir53 of Server Express 4.0 to 5.1, REUZE Developer 6.0d): they are taken at levels 12 to 15 and refused up to level 11 (tests `recmode_cob370_up_to_2_3_hrcdrhcdir5h` and `perform_type_cob370_up_to_4_0_hrcdrhcdir53` in `micro_focus_dialects.rs`):
  - the RECMODE page of cyadir up to level 11 (Object COBOL 4.1, Server Express 2.0, 2.0.11 SP1 and 2.2 SP1) gives `F`, `V` and `OSVS` as parameters and describes `VSC23` under Comments, with the rule of rhcdir5h: `RECMODE"VSC23"` is taken there;
  - its PERFORM-TYPE page describes only `MF`, `OSVS` and `RM`; the DIALECT tables of the same books set `PERFORM-TYPE"VSC2"` and `"COB370"`, which none of their pages describes, so they stay refused when given.
  - with `OSVS` the end of a section is the same place as that of its last paragraph up to level 11 and in Net Express 4.0 and Server Express 4.0 SP1, and a separate one from Server Express 4.0 SP2 on ([evidence](../evidence/micro-focus.md#mf-perform-type-section-ends); test `perform_type_ends_of_sections_hrcdrhcdir53`).
- `COMP5-BYTE-ORDER` is a directive of 2.1 to 2.2 Update 2 only (HRCDRHCDIRCD; test `comp5_byte_order_of_2_1_to_2_2_update_2_hrcdrhcdircd` in `micro_focus_dialects.rs`):
  - `NATIVE`, its default, is taken and changes nothing;
  - `PORTABLE`, COMP-5 big-endian whatever the machine, is refused, as COMP-5 items are kept in the order of the bytes of the machine;
  - from 2.3 on, and at level 18 alone, which stands for 2.3 Update 2, the directive is refused: its page is gone (`tools/mf-manuals/ja-editions-directives.tsv`); the other levels do not have it either.
- Values and forms which came after 2.3 are refused at the products before them and at the lower levels, from outside the source too (tests in `options.rs` and in `micro_focus_values.rs` of cobaltite-interp):
  - from 2.3 Update 1: `NO-SOURCETABSTOP` (HRCDRHCDIRCE), the dialect and mode values of `SIGN` (HRCDRHCDIR61; 2.3 has only `ASCII` and `EBCDIC`), `RECMODE"RMCOBOL"` (HRCDRHCDIR5H), `DIALECT"ACU"` (HRCDRHCDIR2P) and `NOPRINT-EXT` (HRCDRHCDIR58);
  - from 2.3 Update 2: `COMP"opt"` (HRCDRHCDIR1Z);
  - from 4.0: `CHECKDIV"ACOS"` and `"ISO2002"` (HRCDRHCDIR1U);
  - from 11.0: the parameter `ROCKET`, the new name of `MF`, of `SIGN`, `DIALECT`, `ARITHMETIC`, `PERFORM-TYPE` and `FLAG` ("What was new in 11.0", p. 28 of the Cumulative Changes of 12.0).
- Levels 19 to 22:
  - 3.0, 4.0 and 5.0 have the same table, but for that of Enterprise Developer 3.0, which has no `JSON`, `END-JSON`, `ALLOCATE` and `FREE`, though its pages have the statements (`JSON GENERATE`, `ALLOCATE`): it is taken as incomplete.
  - 6.0 and 7.0 have the same table; 8.0 adds `POINTER-32`.
  - 9.0 has `FIXED` only among the context-sensitive words, which 8.0 reserves from level 3, and so have 10.0 to 12.0.
- Levels 23 and 24: the English tables of 10.0 and 11.0 (docs.rocketsoftware.com), as the Japanese ones of amc for them are the file of 8.0 (docs/dialects/compatibility-notes/strict-mode.md, note 5):
  - 10.0 adds `VALIDATING` (16), `CONSTANT`, `LOC` and `UTF-8` (21), `BOOL` and `BYTE-LENGTH` (22) and `CODEPAGE` (23);
  - 11.0 `CONDITION-VALUE` and `IGNORING` (24);
  - 12.0 has the table of 11.0.
- The tables of 3.0 on date words back to levels whose own products did not reserve them: 3.0 gives `JOINING`, `DISJOINING`, `PREFIXING` and `SUFFIXING` the level 13, `BIT`, `BOOLEAN` and `GROUP-USAGE` 14, the words of XML 16, `DATE-AND-TIME` and `DAY-AND-TIME` 17 and `ATTRIBUTE` 18; so `MF"13"` reserves `JOINING` with 11.0, and `MF:VC-2.3` never does.

<a id="japanese-manuals-of-micro-focus"></a>

#### The Japanese manuals of Micro Focus

The Japanese books of Visual COBOL and Enterprise Developer 2.1 to 11.0 come from one index, `https://www.amc.rocketsoftware.co.jp/support/manuals.asp`. It is the only place that has 2.3 Update 1 and 2. Search record and coverage of each edition: [evidence](../evidence/micro-focus.md#mf-amc-ja-editions).

- A page has the same ID in every edition, so a page of 11.0 can be looked up in 2.3 or its Updates by the same name.
- Three layouts: one `html/` folder a book for 2.1 to 2.3 Update 1 (2.3 and 2.3 Update 1 add `html2/`, the Visual Studio book); a folder per IDE from 2.3 Update 2 on (`Eclipse/`, `VS2012/` …, `VS2022/`).
- Cobaltite cites the Eclipse books. The Visual Studio books list the same pages; where their text differs, it is mostly about .NET (ILGEN) where Eclipse says JVM; those pages were not read page by page.
- The directive pages change in 346 of 351 pages between 2.1 and 11.0, most at 2.3 Update 1 (a new translation), 5.0 and 6.0. Only those of 2.3 and its Updates were read; their rules are above.
- No edition has the table of the double-byte characters which `MOVE` to an NCHAR item uses, nor a rule of `NCHAR"1"` other than the expansion of X"2020" ([national-dbcs.md](compatibility/national-dbcs.md)).

#### Context-sensitive words

Words which a table calls context-sensitive are names elsewhere, so they are not in the files, though the tables of 2.1 to 5.0 have them among the reserved words too.

- From 6.0 on the two tables overlap in a few words in different senses (`BINARY`, `NO-ECHO`), and only the first counts.
- 6.0 has moved `PARSE`, `ENCODING` and others, and the names of SQL types (`BLOB`, `CHAR`, `SQL`, ...), which Server Express 4.0 SP2, Net Express 5.0 and 5.1 and 2.1 to 5.0 reserve from level 1 for every dialect, to the context-sensitive words.
- Its table still gives `CHAR-VARYING` to every dialect, also to the standards of 1974 and 1985, which do not reserve it, but it is an SQL type as the others are (GUID-4F4D6B22 of 11.0: `SQL [TYPE] [IS] CHAR-VARYING(n)`, OpenESQL only) and the only one which the context tables of 6.0 to 11.0 leave out: so it is taken as a mistake, and from 6.0 on `CHAR-VARYING` is a name.
- The table of 2.1 writes `NCHAR` "N CHAR", where `NCHAR` sorts.

#### Object orientation

Up to Net Express 4.0 the words of object orientation are only reserved with the directive `MF-OO` (`MFOO`; "MF-OO sets MF immediately", default NOMF-OO, cyadir of Object COBOL 4.1), marked `OO` in the files:

- 16 in the table of Object COBOL 4.1;
- 17 in those of Net Express 3.0 and 3.1 and Server Express 2.0 and 2.2 SP1;
- and 14 in that of 4.0.

From Server Express 4.0 SP1 on they have levels: 11, and from 4.0 SP2 on 10 for `OOSTACKPTR`, `SELF`, `SELFCLASS` and `SUPER`.

<a id="cobol-32-and-32j"></a>

#### COBOL 3.2 and 3.2J

Micro Focus COBOL 3.2 is the compiler of 1994 for UNIX, at level 10. "3.2J" follows the way Micro Focus Japan named its Japanese editions, as "V3.1J for UNIX". No manual of the Japanese edition was found. Cobaltite has it as the version `MF:COBOL-3.2` ([below](#mf-3-2-version)); `MF:LEVEL-10` stays Object COBOL 4.1 (`MF:OC-4.1`), the latest product of the level.

- The release notes of Micro Focus COBOL V3.2.20 for Solaris 2.3 (SunOS 5.3) on SPARC (`main.1`, typewritten.org) list the printed manuals of 3.2. Among them are the Language Reference (Issue 14, April 1994), the Language Reference - Additional Topics (Issue 2, April 1994) and the COBOL System Reference (Issue 2, April 1994).
- HP's reprint of the Language Reference for MPE/iX 5.0 says "Issue 14 April 1994" (`language-reference-2.htm`). It is therefore the Language Reference of 3.2, and its Appendix D is the table of reserved words of 3.2 (`MPE5.0`).
- `MPE5.0` and the table of Object COBOL 4.1 differ up to level 10. Object COBOL 4.1 has `MODIFIED` (7), and `COMP-6`, `COMPUTATIONAL-6` and `TYPEDEF` (10). `MPE5.0` has `INVOKED` as an early-release word. The notes of 3.2 (`changes.1`, "Compatibility issues in release V3.2") add `TYPEDEF`, `REPEATED` and `OMITTED` at `MF(10)`, the new default. The words of object orientation are reserved only with `MFOO`.
- Other defaults that changed in 3.2 (`changes.1`): the run-time tunable `lock_mode` went from 0 to 2, and `COBNOFED` was dropped.
- The Japanese extension is chapter 6 of the Additional Topics, "Micro Focus Extensions for Double-Byte Character Support" (`additional-topics-38.htm` to `-49.htm`). The directive NCHAR or JAPANESE turns it on. It "incorporates every implementation of Japanese language support from earlier Micro Focus products". Its rules agree with those of the later pages (HRLHLHEDBC01 and those after it) that Cobaltite implements for `NCHAR"2"`. There are two exceptions:
  - The class condition `JAPANESE` ("true if all characters ... are valid single-byte Katakana or double-byte characters, or if the data item contains all spaces", `additional-topics-49.htm`; `lhedbc0u.htm` of Net Express 5.0). The grammar takes it only from level 19.
  - `INITIALIZE ... REPLACING NCHAR` or `JAPANESE` (`additional-topics-49.htm`, HRLHLHEDBC0W). This is not in the grammar.
- The code set comes from the installation, not the platform. The product type identifier in `$COBDIR/cobver` is "Kanji-EUC" or "Kanji-SHIFTJIS" (`main.1`, "Configuration"). In EUC the DBCS space is X"A1A1", and in Shift JIS it is X"8140" (`additional-topics-46.htm`). Run with `--encoding EUC-JP` or `Shift_JIS` to match.
- Byte order: COMP-X is stored "with the most significant byte first", and COMP-5 and POINTER "in native byte format" (User Guide, "Interfacing - The Environment", `user-guide-23.htm`). SPARC stores the most significant byte first. Programs from Solaris therefore need `byte-order = "big-endian"` and `platform = "unix"` in a rule file. `MF-run.toml` assumes Windows on Intel.
- `NCHAR"1"`, "compatibility with previous versions of Nihongo Micro Focus products" (`cyadir` of Object COBOL 4.1, HRCDRHCDIR4J), is still refused. Its only documented difference is that X"2020" is expanded to one DBCS space. The notes of 3.1 say: "For compatibility with previous products use NCHAR(1) NODBSPACE" (`changes.1`).
- Not found: the COBOL System Reference of 3.2, with its directives and their defaults, and any manual of 3.2J. The table of directives of the Compatibility Guide gives `DBCS` for language levels 1.3 to 1.5 as "Feature absent; no directive", but "Y for the Japanese market" (present with no directive), and from 2.0 on as off by default (`compatibility-guide-90.htm`, `-91.htm`). So the Japanese edition may have had other defaults. The directives a program was compiled with must come from its `cobol.dir` and `$SET` lines. The search record is in [evidence.md](../evidence/micro-focus.md#mf-cobol-32j).

<a id="mf-3-2-version"></a>

`MF:COBOL-3.2` is level 10 with the table of Appendix D as the release notes of 3.2 correct it (`words/mf/3.2.txt`). So it reserves `TYPEDEF`, but not `MODIFIED` or `COMP-6`, which `MF:OC-4.1` reserves.

- Level 10: MF(10) is "9 plus additional features in Micro Focus COBOL Version 3.2" (Appendix D, `language-reference-81.htm`), and "The default setting of the MF directive is now MF(10)" (`changes.1`, "Compatibility issues in release V3.2").
- Appendix D has an eleventh column, without a heading in HP's reprint, which marks `ER` the words of early release: `AS`, `COMP-6`, `COMPUTATIONAL-6`, `TYPEDEF` and the words of object orientation. In the column of MF, `INVOKED` is `MFER` and `SELFCLASS` is `MFOO` (`language-reference-81.htm` to `-83.htm`).
- `TYPEDEF` is reserved from level 10: `changes.1` lists it with `REPEATED` and `OMITTED` as new at MF(10). `REPEATED` is MF10 in Appendix D too; `OMITTED` is a word of the standards of 1974 and 1985 anyway.
- With `MFOO`, the fourteen words that `changes.1` lists: `SELF`, `SELFCLASS`, `OOSTACKPTR`, `SUPER`, `FACTORY`, `METHOD`, `OBJECT`, `INHERITING`, `OBJECT-STORAGE`, `PRIVATE`, `PUBLIC`, `INVOKE`, `END-INVOKE` and `INVOKED`. `AS` and `CLASS-OBJECT`, which Object COBOL 4.1 reserves with MF-OO, are not among them.
- Not reserved: `MODIFIED` (not in Appendix D; MF7 in Object COBOL 4.1), and `COMP-6` and `COMPUTATIONAL-6` (`ER`). The notes of 3.0 in `changes.1` say that COMP-6 needs the directives `COMP-6` and `ADDRSV(COMP-6)`; with `ADDRSV"COMP-6"` it is reserved here too. Without it, strict mode reports `USAGE COMP-6` at `MF:COBOL-3.2`, as the syntax is only there with the word; the same goes for every word that `words/mf/3.2.txt` marks `ER`.
- The new default of the run-time tunable `lock_mode`, 2, changes nothing here: Cobaltite takes any `lock_mode`, which only tells how locks are put in the files for other processes (HRRTRHRTCF0C).
- Test: `micro_focus_3_2_changes_1_and_mpe_appendix_d` in `crates/cobaltite-parser/tests/dialects.rs`.

#### Levels 1 to 9 and 13 to 15

Levels 1 to 9: the table of Appendix D (pp. 81 to 83) of the Language Reference of Micro Focus COBOL for UNIX as HP printed it for MPE/iX 5.0 gives the level of MF(1) to MF(10) (COBOL 3.2) of each word, `MPE5.0` in the files. It is that of Object COBOL 4.1 on these levels but

- without `MODIFIED`,
- with `RIGHT-JUSTIFY` marked `MF` without a number (here 3, as `LEFT-JUSTIFY`),
- and with MFOO for `SELFCLASS` only.

Levels 13 to 15: the guides "Upgrading to Visual COBOL" of 2.0 and 10.0 (pp. 5 and 6) list the words added at

- 14 (Net Express and Server Express 6.0: `BIT`, `BOOLEAN`, `GROUP-USAGE`),
- 15 (6.0 WrapPack 2 and 5.1 WrapPack 5: `DATA-POINTER`, `OBJECT-REFERENCE`)
- and 16 (Visual COBOL R4: `ATTRIBUTES`, `ENCODING`, `NAMESPACE`, `NAMESPACE-PREFIX`, `VALIDATING`, `XML-DECLARATION`, `XML-SCHEMA`).

13 to 15 take the table of Net Express 5.0 with the first five (`NX6.0WP2` in the files), and the tables of 2.1 to 2.3, which have no column above MF15 and list five of the last seven with no mark, have these seven at 16.

The table of REUZE Developer 6.0d (`lhares01.htm` on microfocus.com), whose levels go up to 14, "Net Express 6.0 and Server Express 6.0", is that of Net Express 5.0 but for a second row of `BINARY`, and none of its words has 13 or 14; the tables of 3.0 on have `BIT`, `BOOLEAN` and `GROUP-USAGE` at 14, as the guides.

No other table was found of Net Express 5.1 WrapPack 2 to 6.0 SP1, Server Express 5.1 WrapPacks and 6.0, Studio Enterprise Edition 6.0, Visual COBOL R1 to R4 or Enterprise Developer 2.0:

- Wayback Machine, `supportline.microfocus.com/documentation/books/` with `nx51ws02` to `nx51ws06`, `nx60`, `nx60sp1`, `nx60sp2`, `sx51ws02`, `sx51ws05`, `sx60`, `sx60sp1`, `se60`, `see60`, `studio60`, `vcr1` to `vcr3`, `vc20` to `vc22`, `ed20`, `ed21`, `mx31` to `mx40` and the pages `lhares01.htm` and `HRLHLHARES01.html`;
- the infocenter `com.microfocus.eclipse.infocenter.studee60ux`, which has other pages of Studio Enterprise Edition 6.0;
- amc: `ED21`, `ED22`, `ED22U1`, `ED22U2` and `ED23` only, `ED24`, `VC20` to `VC22`, `VCR3`, `NX60` and `SX60` are not there. The index `manuals.asp` adds only the Updates of 2.3 (`ED23U1`, `ED23U2`, `VC23U2`), which are level 18.

Tests: `micro_focus_versions_of_reserved_words`, `micro_focus_levels_within_a_version`, `micro_focus_object_orientation_directive`, `micro_focus_3_2_changes_1_and_mpe_appendix_d` and `levels_of_micro_focus` in `crates/cobaltite-parser/tests/dialects.rs`.

#### Words which the dialect does not reserve

A word which the dialect does not reserve, though other dialects start syntax with it, is a name where the source defines it as one, so that syntax is not looked for:

- names of data, files and indexes,
- and since 2026-12 also of paragraphs and sections, a word between two periods or before `SECTION` in a procedure division.

For Micro Focus these are `ERASE`, `EXAMINE`, `NOTE`, `SERVICE`, `TRANSFORM` and `INITIALISE` (not in `words/mf`; `EXAMINE`, `NOTE`, `SERVICE` and `TRANSFORM` only with `OSVS`, `DOSVS` or `VSC2`).

`DEFAULT` is reserved from level 11 on, and `INITIALIZE ... TO DEFAULT` came with level 12: the `INITIALIZE` of Net Express 4.0 has the phrase, those of Net Express 3.0 and 3.1 (level 11), Object COBOL 4.1 and Server Express 2.0 do not (`lrpdf9.htm`). So below level 11 `INITIALIZE DEFAULT OF G` is about an item `DEFAULT`.

Pro\*COBOL adds no words here: its keywords are not refused.

- Appendix B of its Programmer's Guide (10.1 to 26; C in 8.1.5 to 9.2) lists its keywords, among them `DEFAULT` and `ERASE`, and says they cannot be variables,
- but the same guide uses `HOUR` and `MINUTE` of that list as host variables (a host structure in chapter 4),
- and the Precompilers guide 1.8 (Appendix B) calls Oracle keywords words which can be redefined.

#### INITIALIZE where the reserved words are not known

Dialects whose reserved words are not known here (ACUCOBOL-GT, Hitachi) have no such names. Their `INITIALIZE` was looked up instead (2026-12):

- ACUCOBOL-GT 8.1.3 (Reference Manual, INITIALIZE Statement, 6-232) has `WITH FILLER` and `REPLACING`, but neither `ALL TO VALUE` nor `TO DEFAULT`; the release notes of extend 9.0 to 10.2 add nothing to it. So both phrases are foreign to `ACU`, and strict mode warns about `INITIALIZE DEFAULT OF G` there. It is still read as the phrase: the grammar does not follow the reserved words of ACUCOBOL-GT yet (Appendix B, which `reference/` has for 8.1.3, 9.2.5, 10.0, 10.0.1 and 10.2), so `DEFAULT` cannot be a name.
- NonStop COBOL (manual 862332-003 for TNS/E and TNS/X, 2018, INITIALIZE) has only `REPLACING`, so `WITH FILLER`, `ALL TO VALUE` and `TO DEFAULT` are foreign to `TANDEM`; `DEFAULT` is not in `TANDEM.txt` and is a name where the source defines it.
- For Hitachi we only have the extensions volume of COBOL2002 (言語 拡張仕様編, 3021-3-605-40/50/60 and 3020-3-D45-Q0); the syntax of `INITIALIZE` is in the volume of the standard (標準仕様編), which we do not have. COBOL2002 follows ISO 2002 there, which has all three phrases, so they are kept.

#### Mnemonic names

A reserved word is no mnemonic name, also not after the name of a device, as `PRINTER` in `SYSOUT IS PRINTER`: it is reported.

- A mnemonic name is a user-defined word (HRLHLHPDF205 of Visual COBOL and Enterprise Developer 3.0 to 11.0, lhpdf205 of Server Express 5.0, lrpdf2 of Net Express 3.0 to 4.0, Server Express 2.0 and Object COBOL 4.1), and reserved words are apart from user-defined words, system names and function names (HRLHLHCLANU005, lrclan).
- That a function name can stand where a mnemonic name is used does not let it define one.
- `PRINTER`, `CONSOLE` and `SYSOUT` are in the tables of reserved words from Object COBOL 4.1 on (lrares; MF3, MF1 and `OSVS` in HRLHLHARES01U005), so where they are reserved they are no mnemonic names. `CONSOLE IS CRT` is a clause of its own.
- Where the word is not reserved, as `PRINTER` with `MF"2"`, it is a name there, and not reported as a keyword which is no longer reserved.

The other dialects have the same rule, and it is reported for them too:

- Enterprise COBOL 6.4 and ILE COBOL 7.3 ("COBOL words", `SPECIAL-NAMES`), NetCOBOL 11.1 (1.2.2.3), ACUCOBOL-GT 8.1.3, RM/COBOL 12, HPE COBOL for NonStop and the standard of 1985 say both.
- cobc 3.2 refuses `SYSOUT IS COMMAND-LINE`, and `SYSOUT IS PRINTER` with the words of `-std=mf` or `realia`, but takes those which its words do not reserve.

So `CONSOLE` is reported for ILE COBOL; IBM, Fujitsu and HP NonStop COBOL reserve none of these names.

#### Before doing more

Where the manuals are (2026-12):

- Micro Focus: `https://www.amc.rocketsoftware.co.jp/manuals/<product>/Eclipse/`, with `HRLHLHARES01U005.html` (reserved words), `HRLHLHARES04.html` (context-sensitive words) and `HRCDRHCDIR4E.html` (levels); products are `VC40`, `VC60`, `VC80`, `VC100`, `VC110`, `ED30` and others. Changes of all versions are in "Cumulative Changes from Server Express to Visual COBOL" at docs-be.rocketsoftware.com. These can be read by programs.
- Fujitsu: `https://resources.global.fujitsu/software/manual/<number>/<edition>/`, such as `b1wd-3477/04enz000/b1wd-3477-04enz0.pdf`. These, too.

Worth knowing before doing more:

- The tables of words in the PDFs of IBM lose their columns unless extracted with `pdftotext -table`.
- The table of Micro Focus gives names of SQL types (`CHAR`, `BLOB`, ...) to all dialects. They were left out, as they are used as names in the NIST programs.
- In the table of Visual COBOL 8.0:
  - `XML` has all the columns, also 74, OS and DVS, though it is a word of neither standard; it is left out of `MF-ANS74.txt` and `MF-ANS85.txt`, or it would be reserved at every level, where `words/mf` has it from 12 on.
  - DVS does not have `OUTPUT`, `LENGTH`, `TABLE`, `LINAGE-COUNTER` and the words of communication, which 74 has; 74 needs no directive (the table says "none"), so these stay reserved with `DOSVS` too.
  - `EVALUATE` is written `[EVALUATE]`, which once made it go missing from `MF-VSC2.txt`.
- microfocus.com and docs.rocketsoftware.com (manuals of Visual COBOL) do not want to be read by programs, and software.fujitsu.com checks for robots. All can be read with a browser.
- The columns of systems in Fujitsu's lists of words are only in the right place with `pdftotext -table`. Marks in the columns of CODASYL and ANSI are not words of NetCOBOL.
- NEWS of GnuCOBOL says that 3.2 changed the reserved words, but names none. There is a Programmer's Guide of 2.2 at gnucobol.sourceforge.io/guides whose list could be compared.
- GnuCOBOL is under the GPL: take facts from it, not its text or code.

## What was compared

With GnuCOBOL 3.2 on the programs of its test suite, before the versions of the other dialects were added. The numbers are programs.

| Standard | Both accept | Both refuse | Only Cobaltite accepts | Only GnuCOBOL accepts |
| --- | --- | --- | --- | --- |
| 1985 | 364 | 1004 | 191 | 30 |
| 2002 | 811 | 485 | 243 | 48 |
| 2014 | 862 | 476 | 195 | 54 |

The 510 files of the NIST suite for COBOL 85 in strict mode: with `ISO:1985` only placeholders (`XXXXX`) are reported, with `IBM:4.2` also the communication facility, and with `FUJITSU:10.2` and `MF:LEVEL-12` nothing.

18 of the 510 files are not parsed completely, none of them for lack of syntax:

- 5 of the 459 programs (`IX302M`, `RL302M`, `SQ302M`, `NC174A`, `NC254A`) have placeholders such as `XXXXX053` in place of a clause or a literal, which have to be filled in for each compiler.
- 13 of the 51 copybooks are no COBOL on their own: they start or end within a data description, a file description or an `IF` (`K101A`, `K1FDA`, `K1P01`, `K1PRC`, `K1W01`, `K1W02`, `K1W03`, `K3SML`, `K5SDA`, `K5SDB`, `KP009`), or have nonsense which `REPLACING` takes out (`KP004`, `KP010`). In the programs which copy them (`--preprocess -I`) all of their text is parsed.

No version of IBM, Micro Focus or Fujitsu was compared with the compiler itself. This [will not be done](compatibility/README.md#compilers-which-are-not-compared), as the vendors do not permit it.
