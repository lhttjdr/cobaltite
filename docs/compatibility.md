# Versions and what is supported

English · [简体中文](zh/compatibility.md) · [日本語](ja/compatibility.md)

Which dialects, versions and features are supported, with the source of each cell.

Related: [compatibility-notes](compatibility-notes.md) · [dialect-versions](dialect-versions.md) · [dialect-history](dialect-history.md) · [evidence](evidence.md) · [all docs](README.md)

State of 13 December 2026. The [README](../README.md) has a summary.

| Sign | Meaning |
| --- | --- |
| ✔ | supported |
| ◐ | in part; for a version: supported, but by the rules of another version or an incomplete list, so it may be off |
| ✘ | not supported |
| – | does not apply |

## Dialects and versions

Look up your compiler and its version. Where the table has a **name**, strict mode
goes by the rules of that version, as with `--dialect IBM:6.2`; without a version
it is the latest. All other versions of a dialect get the same rules, which come
from the versions with a source in the table. Record layouts never depend on the
version. Programs for versions which are not listed are parsed all the same, and
text which the grammar does not know is skipped and reported. How old each version is can be found in
[dialect-history.md](dialect-history.md).

- **Syntax after**: where our knowledge of its syntax comes from; *nothing* if we
  did not look at that version.
- **Strict mode**: warnings about syntax which the dialect does not have.
- **Reserved words**: strict mode also reports names which are reserved.
- **Layouts**: offset and length of data items.
- **Compared**: with the results of the compiler itself. `–` is where the
  vendor [does not permit that](#compilers-which-are-not-compared), or there is no compiler.
- **Reference**: whether we have a manual of that version, with a link to it: ✔ the whole,
  ◐ a part, a draft, or another kind of document, ✘ none. It can be newer than what the
  syntax was written after. The files and their editions are in [reference](../reference/README.md).

| Dialect | Version (name) | Syntax after | Strict mode | Reserved words | Layouts | Compared | Reference |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **IBM** | | | | | | | |
| Enterprise COBOL for z/OS | 3.x, 4.1 | nothing | ◐ | ◐ | ◐ | – | ◐ the language references of [3.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr10.pdf) (SC27-1408-01), [3.4](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr30.pdf) (SC27-1408-03) and [4.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr40.pdf) (SC23-8528-00); none of 3.1 and 3.3, no programming guide |
| `IBM` | 4.2 (`IBM:4.2`) | manual | ✔ | ✔ | ✔ | – | ✔ [language reference](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr50.pdf) |
| | 5.1 (`IBM:5.1`) | lists of changes | ✔ | ✔ | ◐ | – | ✘, only the [migration guide of 6.4](https://publibfp.dhe.ibm.com/epubs/pdf/igy6mg40.pdf) |
| | 5.2, 6.1, 6.2, 6.3 (`IBM:5.2` ...) | reserved words, lists of changes ¹ | ✔ | ✔ | ◐ | – | ✔ [5.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy5lr20.pdf), [6.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr10.pdf), [6.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr20.pdf), [6.3](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr30.pdf) |
| | 6.4 (`IBM:6.4`) | manual, in part; lists of changes ¹ | ✔ | ✔ | ✔ | – | ✔ [language reference](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr40.pdf) |
| | 6.5 | nothing | ◐ | ◐ | ◐ | – | ◐ the [language reference in Japanese](https://web.archive.org/web/20260608225319/https://www.ibm.com/docs/ja/SS6SG3_6.5/pdf/lrmvs.pdf) (2025) and the [migration guide](https://web.archive.org/web/20260607084029/https://www.ibm.com/docs/en/SS6SG3_6.5/pdf/mg.pdf) (GC27-8715-04); not the English language reference ([evidence.md](evidence.md#ibm-6-5-manuals)) |
| COBOL for OS/390 & VM, COBOL for VSE/ESA | 2.2; 1.1 | nothing | ◐ | ◐ | ◐ | – | ✔ OS/390 & VM 2.2: [language reference](https://publibfp.dhe.ibm.com/epubs/pdf/igylr205.pdf) (SC26-9046-04), [programming guide](https://publibfp.dhe.ibm.com/epubs/pdf/igypg205.pdf) (SC26-9049-05), [migration guide](https://publibfp.dhe.ibm.com/epubs/pdf/igymg202.pdf) (SC28-1939-02); VSE/ESA 1.1: [language reference](https://public.dhe.ibm.com/s390/zos/vse/pdf3/manuals/sc268073.pdf) (SC26-8073-02), [programming guide](https://public.dhe.ibm.com/s390/zos/vse/pdf3/manuals/sc268072.pdf) (SC26-8072-02) |
| ILE COBOL | IBM i 7.3 | manual | ✔ | ✔ | ✘ | – | ✔ [language reference](https://www.ibm.com/docs/en/ssw_ibm_i_73/rzasb/sc092539.pdf) |
| `ILE` | others | nothing | ◐ | ◐ | ✘ | – | ◐ [COBOL/400 of 1994](https://fenix.tecnico.ulisboa.pt/downloadFile/3779575735022/COBOL%20IBM.pdf) |
| OS/VS COBOL, VS COBOL II | | single clauses | ✘ | ✘ | ✘ | – | ◐ OS/VS COBOL: [IBM VS COBOL for OS/VS 2.4](https://mirrorservice.org/sites/www.bitsavers.org/pdf/ibm/370/OS_VS/cobol/GC26-3857-3_IBM_VS_COBOL_for_OS_VS_Rel_2.4_Aug83.pdf) (GC26-3857-3, 1983, scanned); none of VS COBOL II |
| **Micro Focus** | | | | | | | |
| Micro Focus COBOL | levels 1 to 9 (`MF:1` to `MF:9`) ² | reserved words, manual, in part ³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ the Language Reference of LEVEL II COBOL (level 1; 1984 and 1985), the Language Reference of COBOL for UNIX for HP MPE/iX 5.0 (COBOL 3.2, Issue 14 of April 1994; its reserved words give levels 1 to 9) with its Additional Topics, User Guide, Getting Started and Compatibility Guide, and the release notes of COBOL 3.2.20 for Solaris 2.3 and DG/UX ([dialect-versions.md](dialect-versions.md#cobol-32-and-32j)): see [reference](../reference/README.md) |
| `MF` | COBOL 3.2 and 3.2J (`MF:3.2`) | reserved words, manual, in part ³ | ◐ ⁴ | ✔ ⁵ | ◐ ⁶ | – | ◐ the Language Reference of 3.2 as HP printed it for MPE/iX 5.0 (Issue 14, April 1994) and the release notes of 3.2.20 for Solaris 2.3; no manual of 3.2J ([dialect-versions.md](dialect-versions.md#mf-3-2-version)) |
| | Object COBOL 4.1 (`MF:OC4.1`, `MF:10`) | manual, in part ³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ the Language Reference and other books of Object COBOL 4.1 and 4.1.20: see [reference](../reference/README.md) |
| | Net Express 3.0 (`MF:NE3.0`) | manual, in part ³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ the Language Reference: see [reference](../reference/README.md) |
| | Net Express 3.1, Server Express 2.0 and 2.2 SP1 (`MF:NE3.1`, `MF:SX2.0`, `MF:SX2.2`, `MF:11`) | manual, in part ³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ the Language References, and other books of Server Express 1.0 and 2.0: see [reference](../reference/README.md) |
| | Net Express 4.0 (`MF:NE4.0`) | manual, in part ³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ the Language Reference: see [reference](../reference/README.md) |
| | Server Express 4.0 SP1 (`MF:SX4.0SP1`) | manual, in part ³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language Reference, in English and in Japanese: see [reference](../reference/README.md) |
| | Server Express 4.0 SP2 (`MF:SX4.0SP2`) | manual, in part ³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ the Language Reference (in Japanese), pages of those of Server Express 4.0, 5.0 and 5.1: see [reference](../reference/README.md) |
| | Net Express 5.0 and 5.1, Server Express 5.0 (`MF:NE5.0`, `MF:SX5.0`, `MF:NE5.1`, `MF:12`) | manual, in part ³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ◐ the Language Reference of 5.0, pages of that of 5.0 WrapPack 3, the reserved words of 5.1 WrapPack 1, the Language References of Server Express 5.0 and 5.1 (in Japanese), the Language References of Net Express 5.1 WrapPack 1 and Server Express 5.1 WrapPack 2 (in English): see [reference](../reference/README.md) |
| | Net Express 5.1 WrapPack 2 to 6.0 SP1, Visual COBOL R1 (`MF:13` to `MF:15`) | reserved words added at each level, manual, in part ³ | ◐ ⁴ | ◐ ⁵ | ◐ ⁶ | – | ◐ pages of the Language References of Net Express 6.0, Server Express 6.0 and Studio Enterprise Edition 6.0: see [reference](../reference/README.md) |
| | Enterprise Developer 2.1, Visual COBOL and Enterprise Developer 2.2 (`MF:2.1`, `MF:2.2`, `MF:16`) | reserved words, manual, in part ³ | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language References of Enterprise Developer 2.1 (in English, 426 pages, and in Japanese) and 2.2 (in Japanese): see [reference](../reference/README.md) |
| | 2.2 Update 1 (`MF:2.2U1`, `MF:17`) | reserved words | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language Reference, the reserved words and `MFLEVEL` (in Japanese): see [reference](../reference/README.md) |
| | 2.2 Update 2 and 2.3 (`MF:2.2U2`, `MF:2.3`, `MF:18`) | reserved words | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language Reference, the reserved words and `MFLEVEL` (in Japanese): see [reference](../reference/README.md) |
| | 3.0 and 4.0 (`MF:3.0`, `MF:4.0`, `MF:19`) | manual ⁷, reserved words | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language References, in Japanese: see [reference](../reference/README.md) |
| | 5.0 (`MF:5.0`, `MF:20`) | manual ⁷, reserved words | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language References, in Japanese: see [reference](../reference/README.md) |
| | 6.0 and 7.0 (`MF:6.0`, `MF:7.0`, `MF:21`) | manual ⁷, reserved words | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language References, in Japanese: see [reference](../reference/README.md) |
| | 8.0 (`MF:8.0`) | manual ⁷, reserved words | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language References, in Japanese, of [8.0](https://www.amc.rocketsoftware.co.jp/manuals/VC80/Eclipse/): see [reference](../reference/README.md) |
| | 9.0 (`MF:9.0`, `MF:22`) | manual ⁷, reserved words | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language References, in Japanese: see [reference](../reference/README.md) |
| | 10.0 (`MF:10.0`, `MF:23`) | manual ⁷, reserved words | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language Reference, in Japanese, pages of the English one (Qualification, Pointer Dereferencing, USAGE, OCCURS) and the reserved words in English: see [reference](../reference/README.md) |
| | 11.0 (`MF:11.0`) | manual ⁷, reserved words | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language Reference, in Japanese, and the reserved words in English: see [reference](../reference/README.md) |
| | 12.0 (`MF:12.0`, `MF:24`; `MF`) | manual ⁷, reserved words of 11.0 | ◐ ⁴ | ✔ ⁵ | ✔ ⁶ | – | ✔ the Language Reference, in English: see [reference](../reference/README.md); [Cumulative Changes 12.0](https://docs-be.rocketsoftware.com/bundle/visualcobol_rn12_120_pdf/raw/resource/enus/visual_cobol_cumulative_changes_sx_to_vc_eclipse_vvc120.pdf) |
| ACUCOBOL-GT | 6 | manual, in part ³ | ◐ | ✘ | ✘ | – | ✘ |
| `ACU` | 8.1.3 | manual ⁸, its 275 [diagrams](compatibility-notes.md#acucobol-diagrams) | ◐ | ✘ | ✘ | – | ◐ [reference manual](http://web.archive.org/web/2022/https://supportline.microfocus.com/documentation/books/acu/813/acugt_reference_manual_v813.pdf), without its appendices |
| | 9.0 to 10.2 | release notes; as 8.1.3 ([notes](compatibility-notes.md#acucobol-diagrams)) | ◐ | ✘ | ✘ | – | ◐ release notes; what each version added: [dialect-versions.md](dialect-versions.md); not found: 10.1.1, 10.2.1 |
| RM/COBOL, `RM` | 12 ⁹ | manual ⁸ | ✔ | ✔ | ◐ ⁹ | – | ✔ [12](http://web.archive.org/web/20260927113603/https://supportline.microfocus.com/documentation/books/Relativity/v12/rmlangref_e02_v12.pdf) |
| **Fujitsu** | | | | | | | |
| NetCOBOL | 10.2 (`FUJITSU:10.2`) | manual ⁹ | ✔ | ✔ | ✔ | – | ✔ [language reference](https://resources.global.fujitsu/software/manual/b1wd-1361/03z001/b1wd-1361-03z0.pdf) |
| `FUJITSU`, `FUJITSU64` | 10.4, 11.0, 11.1, 12 (`FUJITSU:10.4` ...) | reserved words, release notes, syntax diagrams of 11.0, 11.1 and 12.2 | ✔ | ◐ | ◐ | – | ✔ [11.0](https://resources.global.fujitsu/software/manual/b1wd-3304/01enz000/b1wd-3304-01enz0.pdf), [11.1](https://resources.global.fujitsu/software/manual/b1wd-3304/05enz000/b1wd-3304-05enz0.pdf), [12.2](https://resources.global.fujitsu/software/manual/b1wd-3477/04enz000/b1wd-3477-04enz0.pdf); ✘ 10.4 |
| | 13 (`FUJITSU:13`) | user's guide ⁹ | ◐ | ◐ | ◐ | – | ◐ [user's guide](https://resources.global.fujitsu/software/manual/b1wd-3698/01z000/b1wd-3698-01z0.pdf) |
| NetCOBOL for .NET | | single clauses | ✘ | ✘ | ✘ | – | ✘ |
| **Hitachi** | | | | | | | |
| COBOL2002, `HITACHI`, `HITACHI64` | not noted ⁹ | manual, syntax diagrams of 拡張仕様編 04-70 | ✔ | ✘ | ✔ | – | ◐ extensions only: [04-70](https://itpfdoc.hitachi.co.jp/manuals/3021/3021360560/H0360560.PDF), [01-02 to 03-05](https://itpfdoc.hitachi.co.jp/manuals/3020/30203D45Q0/B03D45Q0.PDF) |
| **HP** | | | | | | | |
| NonStop COBOL | TNS/E | manual | ✔ | ✔ | ✘ | ✘ | ✔ [manual](https://support.hpe.com/hpesc/public/api/document/a00022741en_us) |
| `TANDEM` | TNS, TNS/X | nothing | ◐ | ◐ | ✘ | ✘ | ✔ TNS/X: the same; ✘ TNS |
| **Open source** | | | | | | | |
| GnuCOBOL | OpenCOBOL 1.1, GnuCOBOL 2.0 | manual, in part | ◐ | ◐ | ◐ | ✘ | ◐ [1.1](https://gnucobol.sourceforge.io/guides/OpenCOBOL%20Programmers%20Guide.pdf), [grammar of an early 2.0](https://gnucobol.sourceforge.io/guides/grammar.pdf) |
| `GC` | 3.2 | manual and compiler | ✔ | ✔ | ✔ | ✔ ¹⁰ | ✔ [manual](https://gnucobol.sourceforge.io/), of 3.2-dev |
| | others | nothing | ◐ | ◐ | ◐ | ✘ | ✘ |
| **Standard** | | | | | | | |
| ISO COBOL | 1968, 1974 | nothing | ✘ | ✘ | – | – | ✘ |
| `ISO` | 1985 (`ISO:1985`) ¹¹ | NIST test suite, draft of 2014 | ✔ | ◐ ¹² | ◐ ¹¹ | ◐ ¹³ | ✔ [as FIPS 21-2](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf) |
| | 2002 (`ISO:2002`) | draft of 2014 | ✔ | ✔ | – | ◐ ¹³ | ◐ [draft of 2001](http://web.archive.org/web/2002/http://www.ncits.org/tc_home/j4htm/iso_iec_fcd1989.pdf) |
| | 2014 (`ISO:2014`) | draft | ✔ | ✔ | – | ◐ ¹³ | ◐ [draft of 2009](http://web.archive.org/web/20110721193009/http://www.cobolstandard.info/j4/files/std.zip) |
| | 2023 (`ISO:2023`) | published lists of changes | ◐ | ✘ | – | ✘ | ◐ [sample](https://cdn.standards.iteh.ai/samples/74527/8c3bd1fa28cd4ba8b3786298facf714a/ISO-IEC-1989-2023.pdf), contents only |

`IBM` and the like is what `--dialect` takes.

Manuals used only as supporting evidence, not as versions of a dialect: IBM COBOL for Linux on x86 1.2, Language Reference SC28-3117-01 and Programming Guide SC28-3118-01 (in [reference](../reference/README.md)). Its glossary makes a column a byte position (p. 648) and it compiles UTF-8 sources (pp. 201 and 205), which backs the byte columns of a UTF-8 source ([input.md](input.md#the-encoding-of-the-source)). It is not the `IBM` dialect, which is Enterprise COBOL for z/OS.

¹ From the language references and the migration guide, with what updates (PTFs)
added to each version. What came with an update is taken to be there from the start.

² The levels of the directive `MFLEVEL` (`LANGLEVEL` since 11.0; HRCDRHCDIR4E). Each product with a table of
reserved words of its own is a version (`MF:NE4.0`); a level stands for its latest product (`MF:12` is
`MF:NE5.1`) or the nearest one. List: [dialect-versions.md](dialect-versions.md); details:
[compatibility-notes.md](compatibility-notes.md#note-2).

³ The rest is common knowledge, so there are fewer warnings than there should be.

The transcribed syntax diagrams of each dialect, by part of its manual, with the page, the versions, the specification and what strict mode checks of each: [syntax-diagrams.md](syntax-diagrams.md).

For Micro Focus, the grammar follows the Language References here: for 3.0 to 11.0 every diagram is compared
with the grammar and transcribed into specs which the test `diagrams_of_micro_focus` checks; before 3.0 it
stays "in part": their Language References are here in part, and their diagrams are images only, none
transcribed yet. Which books are here or missing, and what each diagram changed:
[compatibility-notes.md](compatibility-notes.md#micro-focus-diagrams).

The syntax diagrams of the Language References of IBM Enterprise COBOL for z/OS (4.2, 5.2 and 6.1 to 6.4) are transcribed the same way and checked by the test `diagrams_of_ibm`. Transcribed: 298 of 300 (99.3%, 2026-12-18), all nine parts and the appendixes; the 2 left are `no-rule`. The arguments of `NUMVAL` and `NUMVAL-F`, the assignment-names and the contents of the environment variables of files are checked against the run time. How, and what the grammar took from them: [compatibility-notes.md](compatibility-notes.md#ibm-diagrams).

The formats of "COBOL2002 言語 拡張仕様編" 04-70 (3021-3-605-60) are transcribed the same way and checked by the test `diagrams_of_hitachi`. Transcribed: 348 of 348 (100%, 2026-12-18), chapters 1 to 25. The book has the extensions only; the standard part, "COBOL2002 言語 標準仕様編", is issued on CD-ROM alone and is not to be had, so its formats are not counted. How, and what the grammar took from them: [compatibility-notes.md](compatibility-notes.md#hitachi-diagrams).

⁴ ◐ for every version. Strict mode goes by each level. The tests of the diagrams measure levels 19 to 22 (3.0 to 9.0) and `MF`, the latest level, for 10.0 to 12.0; level 23, which 10.0 alone has, is not measured apart: each level must report the sentences which only the diagrams of later or other versions make, by the versions of the specifications and the lists of changes. No level of 3.0 to 12.0 reports all of them yet. The test `diagrams_of_micro_focus` prints what each level reports and pins it (`MF_STRICT` in `crates/cobaltite-parser/tests/diagrams.rs`, 2026-12-22):

| Versions | Level | Strict mode | Checks reported | Sourced exceptions | Gaps |
| --- | --- | --- | --- | --- | --- |
| 3.0, 4.0 | `MF:19` | ◐ | 296 / 542 (54.6%) | 169 | 77 |
| 5.0 | `MF:20` | ◐ | 216 / 389 (55.5%) | 100 | 73 |
| 6.0, 7.0 | `MF:21` | ◐ | 165 / 350 (47.1%) | 140 | 45 |
| 8.0, 9.0 | `MF:22` | ◐ | 107 / 296 (36.1%) | 152 | 37 |
| 10.0, 11.0, 12.0 | `MF` | ◐ | 26 / 106 (24.5%) | 71 | 9 |

- A check is a sentence which the versions of other levels make and those of this level do not; a sentence counts once for each level.
- Since 2026-12-22 (T0102) the checks of each level include 3 sentences which only the pictures of Enterprise Developer 2.1 to 2.3 make (the specs `@2.1-…`, `@2.2U2`, `@2.3`), all sourced exceptions: several type specifiers after INHERITS, FOR interface-name, NUMERIC SIGN IS TRAILING SEPARATE. The 2.x specs write their operands with the names of 3.0 where the text of 2.1 means the same items (HRLHLHPDF60B and 60C), and read the brace of the chapter for RM/COBOL version 2.0 as 3.0 does (the phrases follow identifier-1), so that no check differs by naming or by drawing alone.
- A sourced exception is a sentence which the level does not report on purpose, with the page in its `known:` line:
  - `flagged (sourced)`: another page, a rule, an example or a list of changes of the level has the syntax which its drawing lacks (the managed COBOL reference of the same version, Cumulative Changes 12.0, the general rules of `CALL`, HRLHLHPDF804);
  - `flagged (elsewhere)`: the analysis reports it (qualification with `::`, pointer dereferencing), or the program cannot have it without a sentence which is reported (a cd-name, as the communication section is refused).
- The gaps (open in [todo.md](todo.md)) are syntax which the level takes, though no page of its versions has it:
  - managed syntax drawn only by the JVM COBOL reference of 12.0, or of 9.0 (`PERFORM … UNTIL EXIT`, `PERFORM USING`), at the levels before;
  - `INSPECT … BEFORE x OR y` of 7.0 at levels 19 and 20;
  - `ADD` without `TO`, which only 3.0 and 4.0 draw (in a box of ANS85), at levels 20 and later;
  - `IMPLEMENTS` of `OBJECT` without its period (12.0), and `CONTENT` in the suppress phrase of `XML GENERATE` (IBM), at the levels before;
  - what 5.0 draws, at level 19: `COMPUTE … EQUALS`, `EXHIBIT` without `NAMED`, a boolean subject of `EVALUATE`, a mnemonic-name in `ENTRY`, `GOBACK GIVING ADDRESS` without `OF`, `SUPPRESS` identifier-8 without `WHEN` in `XML GENERATE`; and `STATIC` or `VOLATILE` in a file description.
- Not counted: the checks of `FLAG`, which are of the dialects of `FLAG`, not of the level; the partial levels 16 to 18.
- Before 3.0 the Language References are here in part and their diagrams are images only, so the levels go by the reserved words, the lists of changes and some marks of the grammar.
- Strict mode is ✔ where a level has no gap. The test fails when a number changes, so this table changes with it. Details: [compatibility-notes.md](compatibility-notes.md#note-4).

⁵ Each version takes the table of reserved words of its own product (`words/mf`), and `MF"n"` chooses the
words up to that level (HRCDRHCDIR4E). Levels 1 to 9 take the table of Appendix D
of the Language Reference of COBOL for UNIX for HP MPE/iX 5.0, which gives the level of each word; 3.2 that table with what its release notes (`changes.1`) add and take away; 10.0 to 12.0 the English ones
of their Language References, as those of amc for 10.0 and 11.0 are that of 8.0. ◐: 13 to 15 take that of Net Express 5.0 with the words which the guides
"Upgrading to Visual COBOL" list as added at 14 and 15, as no table of their own was found in any manual or archive
checked. Details:
[compatibility-notes.md](compatibility-notes.md#note-5).

⁶ `THREAD-POINTER` is as long as an address; items with `FUNCTION-POINTER`, `EVENT-POINTER`,
`MONITOR-POINTER`, `MUTEX-POINTER` or `SEMAPHORE-POINTER` are refused, as no manual gives their size. ◐:
levels 1 to 9 and 13 to 15, which have no Language Reference of their own, take the layouts of the nearest one; the Language Reference of 3.2 was not compared for layouts. Details:
[compatibility-notes.md](compatibility-notes.md#note-6).

⁷ All diagrams of the Language References of 3.0 to 11.0 are compared with the grammar (2026-12-17, see
[compatibility-notes.md](compatibility-notes.md#micro-focus-diagrams)), but for 10 images which are not to
be had (6 of Enterprise Developer 5.0,
one of Visual COBOL 8.0, 3 which are not images).

9.0 to 12.0 are complete: their levels take every sentence of their diagrams but the sourced exceptions. 3.0 to 8.0 still have gaps, sentences of their own diagrams which their level does not take, or images missing. The test `diagrams_of_micro_focus` prints the coverage of each version and pins it (`MF_COVERAGE` in `crates/cobaltite-parser/tests/diagrams.rs`, 2026-12-22):

| Version | Level | Syntax | Diagrams without a gap | Sentences taken | Sourced exceptions | Gaps | Images missing |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 3.0 | `MF:19` | ◐ | 584 / 586 | 4479 / 4578 (97.8%) | 84 | 15 | 1 |
| 4.0 | `MF:19` | ◐ | 507 / 509 | 4061 / 4132 (98.3%) | 56 | 15 | 3 |
| 5.0 | `MF:20` | ◐ | 600 / 601 | 4573 / 4658 (98.2%) | 83 | 2 | 6 |
| 6.0 | `MF:21` | ◐ | 613 / 614 | 4671 / 4755 (98.2%) | 82 | 2 | 0 |
| 7.0 | `MF:21` | ◐ | 617 / 618 | 4711 / 4795 (98.2%) | 82 | 2 | 0 |
| 8.0 | `MF:22` | ◐ | 625 / 625 | 4815 / 4897 (98.3%) | 82 | 0 | 1 |
| 9.0 | `MF:22` | ✔ | 631 / 631 | 4827 / 4908 (98.3%) | 81 | 0 | 0 |
| 10.0 | `MF` | ✔ | 629 / 629 | 4830 / 4912 (98.3%) | 82 | 0 | 0 |
| 11.0 | `MF` | ✔ | 687 / 687 | 5593 / 5682 (98.4%) | 89 | 0 | 0 |
| 12.0 | `MF` | ✔ | 647 / 647 | 4950 / 5032 (98.4%) | 82 | 0 | 0 |

- A sourced exception is a sentence which the level does not take on purpose, with the page that says why in its `known:` line:
  - syntax which the page gives only with a directive (`OSVS`, `DOSVS`, `VSC2`, `PREPROCESS(BASIS)`, `LIBRARIAN` or `PANVALET`): the test checks that the level takes it after `$SET OSVS`;
  - a slip of the drawing which other pages correct, or a sentence which only the drawing makes and a rule forbids (as `INSERT` with its statements on one line, `BASIS`, `DELETE` and `INSERT` in free format, which the BASIS mechanism does not have, or `++INCLUDE` in free format, which has no column 8).
- The gaps (open in [todo.md](todo.md)):
  - 3.0 and 4.0, 15 sentences: `STRING` without `DELIMITED` and `REWRITE … FROM` a literal, as the managed COBOL reference draws them (GUID-F9CE37EA, GUID-7FC564F6); strict mode goes by level and cannot tell managed code from native;
  - 5.0 to 7.0, 2 sentences: a working-storage entry with neither the header of the data division nor that of its section (GUID-CDE1F36E).
- Not counted: sentences which a rule of their page refuses (`known: … | refused`), and strings given at run time (`check:`). "Images missing" leaves out rows of the lists which name no image (a button, `about:blank`, a script).
- Syntax is ✔ where a version has no gap and no image missing. The test fails when a number changes, so this table changes with it.

⁸ What the manual does not mention is marked as missing. That of ACUCOBOL-GT has its functions
and reserved words in another book, which we do not have, so there are no warnings about these.
Windows and controls of ACUCOBOL-GT are only understood in part.

⁹ The manuals are:

- RM/COBOL: Language Reference Manual, second edition, and the Syntax Summary of Micro Focus.
- Fujitsu: COBOL文法書 of NetCOBOL V10.2 (B1WD-1361-03Z0) and ユーザーズガイド of V13 (B1WD-3698).
- Hitachi: 言語 拡張仕様編 (3021-3-605-60) and 使用の手引.

Layouts of RM/COBOL are from Appendix C of its User's Guide, second edition (the rules `RM`):

- `COMP` with a digit in each byte and a byte for the sign.
- `COMP-1` of two bytes.
- `COMP-6` with two digits in each byte and no sign.
- Items with `SYNCHRONIZED` are refused, as it pads items of any usage to an even length (Language Reference
  Manual, pp. 139-140), which the rules cannot say.

The special registers of RM/COBOL are there (pp. 14-21):

- `COUNT`, `COUNT-MAX` and `COUNT-MIN` of a table.
- `HIGHEST-VALUE` and `LOWEST-VALUE` by the picture, `MAX-VALUE` and `MIN-VALUE` by the bytes.
- `INITIAL-VALUE`. `INITIAL-VALUE` of a group without `VALUE`, and of a numeric-edited item without it, is
  refused: the manual does not tell what it is.
- `PROCEDURE-NAME`, `PROGRAM-ID`.
- `WHEN-COMPILED` ("hh.mm.ssMmm dd, yyyy", the default of p. 334 of the User's Guide; not in `VALUE` clauses).
- `IN` as well as `OF` after `ADDRESS` and `LENGTH`.

The `LIKE` condition of RM/COBOL is there (pp. 209-217):

- With a pattern in a literal or an alphanumeric item, whose trailing spaces are not part of it (User's
  Guide, p. 355).
- Not with one in a pointer, which only `C$CompilePattern` makes, and not in `START ... WHILE`.
- The characters are the Unicode code points 00h to FFh.
- A run ends with an error where the result depends on what the manuals do not tell: whether
  `CASE-INSENSITIVE` takes the letters from 80h to FFh as those of the other case, and which version of
  Unicode gives the categories of A7h, AAh, ADh, B6h and BAh, which changed in Unicode 4.0 and 6.1.

Symbolic characters of `SYMBOLIC CHARACTERS` (pp. 26, 73) are figurative constants, also after `ALL`, in all dialects:
the character at that place, from 1 on, in the order of the bytes or in the alphabet after `IN`.

¹⁰ With its default configuration, 64-bit. Not with `-std=ibm`, `-std=mf` and
others, which store binary items in other sizes.

¹¹ Programs can be executed by this standard. It leaves layouts to compilers, so they are those of
GnuCOBOL, and `cobaltite layout` marks what depends on that with `!`. The rules, and how each is
known, are in [ISO1985.toml](../crates/cobaltite-rules/rules/ISO1985.toml).

¹² Those on which GnuCOBOL and the manual of IBM agree.

¹³ With GnuCOBOL 3.2 and its options `-std=cobol85`, `-std=cobol2002` and
`-std=cobol2014`, on the programs of its test suite. Most of the differences are
syntax which the standard does not have and strict mode does not report.

### Precompilers

How precompilers, compilers, dialects and databases relate is drawn in [precompilers.md](precompilers.md).

Pro\*COBOL of Oracle is taken with `--sql oracle` (`sql = "oracle"`); `--sql oracle:8.0.5` (`sql = "oracle:8.0.5"` or `pro-cobol = "8.0.5"`) chooses a version for
strict mode (note ¹⁵), and otherwise the SQL of all versions is taken, so
each row tells how far that version's programs are understood. The columns are those above, and
**Running**: how far `--input` executes its SQL, with answers from a [description](input.md#sql).

| Precompiler | Version | Syntax after | Strict mode | Reserved words | Running | Reference |
| --- | --- | --- | --- | --- | --- | --- |
| Pro\*COBOL | 1.8 (Precompilers 1.8) | manual, in part ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ supplement and programmer's guide, HTML ([reference](../reference/README.md)) |
| | 8.0.5, 8.1.5, 8.1.6 and 8.1.7 ¹⁸ | manual of 10.2; this one for some points ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../reference/README.md) |
| | 9.0, 9.2 | manual of 10.2; this one for some points ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../reference/README.md) |
| | 10.1, 10.2 | manual ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../reference/README.md), also in Japanese |
| | 11.1, 11.2 ¹⁸ | manual of 10.2; this one for some points ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../reference/README.md); in Japanese 11.2, and 8 chapters of 11.1 |
| | 12.1, 12.2 | manual of 10.2; this one for some points ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../reference/README.md), also in Japanese, with release notes |
| | 18, 19 | manual of 10.2; this one for some points ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../reference/README.md), also in Japanese, with release notes |
| | 20, 21 | manual of 10.2; this one for some points ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../reference/README.md); 20 also in Japanese, 21 with release notes |
| | 23 | manual of 10.2; this one for some points ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../reference/README.md), with release notes |
| | 26 | manual of 10.2; this one and its syntax diagrams for some points ¹⁴ | ✔ ¹⁵ | ✔ ¹⁶ | ◐ ¹⁷ | ✔ [reference](../reference/README.md), also in Japanese |
| COBSQL of Micro Focus (`PREPROCESS(cobsql)`) | Visual COBOL and Enterprise Developer 3.0 to 12.0 | that of Pro\*COBOL | that of Pro\*COBOL | that of Pro\*COBOL | ◐ as Pro\*COBOL with the options between END-C and ENDP (qfm1742952511753); refused: items of USAGE COMP, COMP-4 and BINARY (fcx1742952535182, wsr1742952511382), NOMAKESYN and KEEPCOMP (vue1742952535100), the bytes of the SQLCA, ORACA and SQLDA, and what [COBSQL](#cobsql-of-micro-focus) lists | ✔ pages of Visual COBOL 12.0 ([reference](../reference/README.md)) |

¹⁴ The grammar and what is executed follow the Programmer's Guide of 10.2, whose pages the documents cite
(G). Where it is unclear or silent, the other versions were read, and [input.md](input.md)
names them at each point: for example the pseudotypes, `WHENEVER ... DO CALL`, and
`COMMIT ... RELEASE`, which follows the syntax diagram of 26. Precompilers 1.8 was read only for such
points.

¹⁵ With `--strict`, `--sql oracle:V` (`sql = "oracle:V"` or `pro-cobol = "V"` in a `cobaltite.toml`) reports what came after
version V, with the page which says so (the test `versions_of_pro_cobol` of the parser). `--sql oracle` alone is 26.
What is reported:

- The statements, clauses and pseudotypes which the appendix of embedded SQL statements of each guide and
  its lists of new features name.
- `WITH HOLD` of `DECLARE CURSOR` (8.0.5).
- The joins of SQL99 (11.1).
- The forms of SQL99 of the appendix "Oracle and Standard SQL" of the SQL Language Reference 11.1, by the
  SQL Reference of the release which first has each, and `SUBSTRING`, `POSITION` and `AS` before the alias
  of a table in all ([input.md](input.md#sql99-in-the-sql-of-procobol); test `forms_of_sql99_of_pro_cobol`).
- Oracle's own SQL in the same statements, from `SAMPLE` (8.1.5) to `QUALIFY` (26), and also `REGEXP_LIKE` (10.1), `LISTAGG` (11.2), `CONTAINERS` (12.1), the JSON functions with clauses and `JSON_EQUAL` (12.1, 12.2, 18, 19, 20), `SHARDS` (18), the analytic views (12.2, 18) and `BOOLEAN`, `VECTOR_EMBEDDING` and the vector distance operators (23), by the SQL Reference of the release which first has each ([input.md](input.md#oracles-own-sql-in-procobol); test `oracle_sql_of_pro_cobol`).
- `JSON_VALUE`, `JSON_QUERY` and `JSON_EXISTS` with each of their clauses, by the release whose SQL
  Language Reference first has it, from 12.1 to 23; in blocks of PL/SQL from 12.2.
- In blocks of PL/SQL, what each release of PL/SQL added, from 8.0 (nested tables, VARRAYs, the LOB
  types) to 23 (lists of values in `CASE`, `VECTOR`), and in every version what an anonymous block
  cannot have, as `PIPELINED` or `PRAGMA SERIALLY_REUSABLE`
  ([compatibility-notes.md](compatibility-notes.md#blocks-of-plsql-by-version)).
- Every other function of chapter 7 of the SQL Language Reference 26 with clauses of its own, as `EXTRACT`
  (9.0), the XML functions (9.2 to 11.1), the data mining functions (10.2 to 12.2), `IGNORE NULLS` and
  `RESPECT NULLS` (10.1, 11.2), `ON CONVERSION ERROR` (12.2) and `GRAPHQL` (26), by the same rule (same
  test).
- `BOOLEAN` of `VAR` (23), `REQUEST BEGIN` and `REQUEST END` (23.6).
- The built-in data types of Oracle in the columns of `DECLARE TABLE`, by the SQL Reference of the release
  which first has each (`MLSLABEL` only up to 8.0.5).
- Names of database objects longer than 30 bytes before 12.2, 128 from it, also one in quotation marks
  where the grammar takes a string, as in the list of a SELECT ("Delimiters", 2-10 of the guide 10.2; not
  the subprogram of `WHENEVER ... DO CALL`, 8-13; test `names_in_quotation_marks_of_pro_cobol`).

Also:

- Without `--sql oracle` the pseudotypes are reported, whatever the dialect.
- From 11.1 on a join, and a form new in SQL99, is reported without COMMON_PARSER=YES, whose default is NO
  (2-8, 14-13 of the guide 11.1), as `precompiler-options` and `--precompiler-option` give it.
- COMMON_PARSER is refused before 11.1, and in EXEC ORACLE OPTION, where it cannot be (test
  `options_of_pro_cobol_in_strict_mode`).
- ✔: nothing of this note is left to do. Not reported, by decision, as they cannot be told from names or
  functions of the user; the precompiler takes them and the database judges them
  ([input.md](input.md#oracles-own-sql-in-procobol)):
  - calls of functions with only expressions in their parentheses, which may be functions of the user;
  - `CONNECT_BY_ISCYCLE` and `CONNECT_BY_ISLEAF` before 10.1, and `TRUE` and `FALSE` as values before 23,
    which may be names;
  - `GROUP BY` by an alias or a position (23), whose syntax, a name or a constant, is that of the older
    releases;
  - the call of a SQL macro, which is that of any function. Its declaration, `SQL_MACRO` in a `CREATE
    FUNCTION` which the program embeds, is reported (19, and with `SCALAR` or `TABLE` 21).
- The other SQL/JSON functions and conditions, as `JSON_TABLE` and `IS JSON`, are reported with each of
  their clauses by the release that first has it. In blocks of PL/SQL, also what the PL/SQL Language Reference of the version
  forbids in expressions (2-46 of 12.2 to 3-46 of 21;
  [compatibility-notes.md](compatibility-notes.md#the-other-sqljson-functions)).
- SQL which the grammar does not know is skipped and reported, as for other precompilers.

What came with which version: [compatibility-notes.md](compatibility-notes.md#note-18).

¹⁶ Checked in all versions ([input.md](input.md#keywords-of-procobol-as-names)):

- The keywords of Pro\*COBOL (appendix B or C) are not refused as names, as the guides of 8.1.5 to 26 which
  forbid it have host variables with these names themselves.
- The reserved words of PL/SQL of the same release are reported with `--strict` where SQL names a database
  object without double quotes, as Pro\*COBOL refuses them there, also as a column of an expression, though
  not the pseudocolumns which are reserved words, as SYSDATE (SQLCHECK, 14-28 of the guide 10.2; the test
  `reserved_words_of_pro_cobol` of the parser).
- SQLCHECK of `precompiler-options`, `--precompiler-option` and EXEC ORACLE OPTION, from where it is on, is
  followed: with SQLCHECK=NONE of 1.8 and 8.0.5 they are not reported, and NONE is refused from 8.1.5 on,
  which does not have it (7-35 of the guide 8.0.5; 14-28 of 10.2).
- With SQLCHECK=SYNTAX, the default, a block of PL/SQL is reported, as "PL/SQL blocks are not allowed"; with SEMANTICS the tables and columns of SELECT, INSERT, UPDATE, DELETE and the query of a cursor are checked against DECLARE TABLE, and without USERID a table which none declares is reported (14.7.54, GUID-314BF652; D.3.1.2, GUID-5667B44F; [input.md](input.md#sqlcheck-of-procobol), test `sqlcheck_semantics_of_pro_cobol`).
- The list of PL/SQL 9.0.1, which breaks off after TYPE, has the words of 8.1.6 and 9.2 after it (test
  `options_of_pro_cobol_in_strict_mode`).

¹⁷ The same for each version:

- Queries, cursors, host tables, dynamic SQL, transactions, LOBs, contexts, the SQLCA and ORACA and the
  [options](input.md#options-of-procobol) are executed with the answers of the description.
- Each option of chapter 14 of the guides has its own decision: those which only change the listing, the generated code, checks at precompile time or speed do nothing; of AUTO_CONNECT, CHARSET_PICX, CHARSET_PICN, DATE_FORMAT, DB2_ARRAY, HOST, MAX_ROW_INSERT, NLS_LOCAL and PICN_ENDIAN only the default is taken; INCLUDE gives the folders of `EXEC SQL INCLUDE` ([INCLUDE](input.md#procobol-include-option)); every other value, INAME and CONFIG are refused with their reason and page, and so are names which are no option and ambiguous abbreviations, while one which is not ambiguous is the option it stands for, and an option of YES or NO also takes TRUE, FALSE, 1 and 0 (26, 14.3, 14.7, 14.8; [the table](input.md#options-of-procobol)). The options which do nothing take only the values of their pages (19c, 14.7; test `values_of_the_options_which_do_nothing`).
- Or with an Oracle Database: CONNECT, queries and cursors fetched row by row, DML, COMMIT and ROLLBACK,
  blocks of PL/SQL with cursor variables, dynamic SQL of methods 1 to 4 and the descriptors of ANSI dynamic SQL, in the
  interpreter and compiled programs
  ([A database for Pro\*COBOL](input.md#a-database-for-procobol)).
- With a database each session has the language and territory of NLS_LANG of the description, or of the instance without it, not those of the process or the JVM (GUID-86A29834, GUID-1344B558). SQLERRMC, SQLERRML and `CALL "SQLGLM"` count bytes of the character set of NLS_LANG (19, 8.3.4.4, 8-11). Cobaltite connects in that set, as OCI does, and sends and gets the bytes of host variables as they are, which a database of the same set keeps (GUID-372A5104); with the interpreter of PL/SQL bytes which would not stay the same there are refused. A first byte of JA16SJIS without its second, which the interpreter of PL/SQL and the answers take as characters, is converted as Oracle converts it through OCI, measured for each of the 55 first bytes: with a byte which cannot follow it one U+FFFD, at the end of the text dropped; one alone is refused, and one before the blanks at the end of a `PIC X` with PICX=VARCHAR2 is at the end, as the blanks are taken away from the bytes first, as Pro\*COBOL does (PICX=VARCHAR2, 14-25, T0342) (T0335, [input.md](input.md#character-sets)); the same in Java, which sends characters and so refuses one alone also at a database of another set, where Oracle makes it NULL (T0337). At a database in AL32UTF8 Java sends them as an oracle.sql.CHAR (T0292, also bytes which are no character, T0323) and gets them by `getBytes` (T0314, [evidence](evidence.md#jdbc-bytes)) as `run` does, but refuses those which would change in host variables and host tables of blocks of PL/SQL ([the same character set as the database](input.md#the-same-character-set-as-the-database)). At one in JA16SJIS the JDBC driver converts them, so Java sends characters there and refuses bytes which do not come back from their characters; it gets the CHAR and VARCHAR2 columns of queries as their stored bytes from the server (UTL_RAW.CAST_TO_RAW, GUID-E837A246, T0337), the texts of RETURNING and what a block gives back in a host variable or a host table as their bytes too (DUMP, UTL_RAW.CAST_TO_RAW, T0353, T0358), and refuses characters of more than one code in messages and names of columns; a CLOB and national data come back with Oracle's one code, as in `run` (T0293, T0323, tests/oracle-sjis). LONG columns and cursor variables come as their bytes in Java too, read through DBMS_SQL (TO_CURSOR_NUMBER, COLUMN_VALUE, T0357), up to 32767 bytes of a LONG. Refused in Java: a LONG of more than 32767 bytes, of a scrollable cursor or beside a column of another type than CHAR, VARCHAR2, LONG and NUMBER, CHAR data of a cursor variable beside such a column, a host table which a block uses whole and CALL with a text, which the JDBC driver gives only as characters, from which the server drops a first byte of JA16SJIS at the end (GUID-B53EF51C, T0328, T0353, [evidence](evidence.md#ja16sjis-round-trip)). At such a database a statement is refused whose text has a character of more than one code of the encoding of the source, such as ≒ (X'81E0' and X'8790' of Shift_JIS), as Pro\*COBOL sends the bytes of the source; the same in Java.
- PICX decides how a `PIC X` host variable is sent: with CHARF, the default, with its trailing blanks, and to a database as a CHAR of the size of the item, which Oracle compares blank-padded with a CHAR; with VARCHAR2 without them, as a VARCHAR2 (Pro\*COBOL Programmer's Guide 10.2, 4-23, 14-25; T0352). The elements of a host table go the same; TYPE of an ANSI descriptor and BNDDVTYP of the SQLDA decide it for their values (VARCHAR2 (1) strips the blanks, LONG (8) and CHARF (96) keep them, CHARF as a CHAR). The same in Java (setFixedCHAR; where the bytes go as they are, a cast to `CHAR(n BYTE)` in the text of the statement, refused above 2000 bytes and for bytes ending with a JA16SJIS first byte alone). Not yet so: in a block of PL/SQL a scalar goes with its blanks but as a VARCHAR2 (todo.md). CONNECT takes the user and the password without them.
- A `PIC N` host variable goes to the database as an NVARCHAR2, as CHARSET_PICN=NCHAR_CHARSET, the default, converts it by the national character set of the server (26, 14.8.5; 12.2, 4.9.6.2, 4-34): each of its characters reaches the database, also one which the set of NLS_LANG does not have, in the interpreter, compiled programs, the interpreter of PL/SQL and Java alike. Refused: a host table of `PIC N` in a block of PL/SQL. What the database gives into `PIC N` comes in the national character set too: SELECT INTO, FETCH, also of a cursor variable at its first FETCH (10.2, 6-25), and RETURNING define the column as national (14.8.5), so no character becomes the replacement of NLS_LANG; refused: a LONG, LONG RAW or CLOB into `PIC N`, a FETCH into `PIC X`, an ANSI descriptor or an SQLDA of a column which another FETCH puts into `PIC N`, a later FETCH of a cursor variable which puts a column otherwise than its first, and CHAR data of an ANSI descriptor by GET DESCRIPTOR into `PIC N` where NLS_LANG lacks characters of the database ([character sets](input.md#character-sets), T0282, T0324, T0332). Java gives a DATE, RAW, BINARY_FLOAT or BINARY_DOUBLE of a cursor variable the same texts, into `PIC N` and `PIC X`, although the JDBC driver does not define its columns again ([java.md](java.md), T0344).
- `CALL "SQLROWIDGET"` also in the default runtime context, as a null address (`NULL` where the dialect allows it, as GnuCOBOL, or `OMITTED`) or 0 `BY VALUE` (G 10.2, 4-27), in the interpreter and compiled programs, not yet in Java ([input.md](input.md#sqlrowidget)).
- The text of statements goes to the database with its bytes in the character set of NLS_LANG: X'8790' as it is, not as X'81E0' (4-33, GUID-372A5104), for dynamic SQL those of the host variable, for static SQL those of the source. Bytes which are no character are refused; two codes of one character in one text only at a database of the set of NLS_LANG, which keeps them apart. Java does the same where the database has another character set, which converts each code to its character; where it has the set of NLS_LANG, Java refuses a text with such a code, as JDBC takes the text of a statement only as a String ([the same character set as the database](input.md#the-same-character-set-as-the-database)).
- The text of a static statement is not converted from the encoding of the source: with a character other than ASCII it runs only where NLS_LANG has the bytes of the source (JA16SJIS(TILDE) for Shift_JIS, JA16EUC(TILDE) for EUC-JP); it is refused with UTF8 and AL32UTF8 for any source (GUID-E8EED541), with any other set (GUID-50BE1BB8, no page tells what happens) and without NLS_LANG, in the interpreter, compiled programs and Java alike ([input.md](input.md#the-same-character-set-as-the-database), T0301).
- The lines of the source and of the members of `EXEC SQL INCLUDE` (not of copybooks of COPY, GUID-0499C071) are read as FORMAT and IRECLEN of Pro\*COBOL say: with FORMAT=ANSI, the default, only in the format
  FIXED, with FORMAT=VARIABLE (from 11.1 on) in the format VARIABLE, and no text after column IRECLEN; another
  program is not executed. Columns and IRECLEN count bytes of `--encoding` (indirect evidence, decided by the user
  on 2026-12-22; an EUC katakana of half width takes two columns, test `pro_cobol_columns_of_euc_and_shift_jis`); a source in UTF-8 has only ASCII from 11.1 on, comments included (GUID-E8EED541). In a block, a character across 6/7, 7/8 or 72/73 and a tab are refused, but not in comment lines after column 7, nor across 11/12 (PCB-00403), nor across 72/73 in an SQL comment (GUID-EA15DD4C; [area ends in a block](input.md#procobol-block-area-ends)). FORMAT=TERMINAL
  and COMP5 are refused ([COMP5 and FORMAT](input.md#comp5-and-format); tests `pro_cobol_format_and_ireclen`, `pro_cobol_line_rules_in_include_members` and
  `input_line_problems_by_counting`).
- A block of `EXEC SQL` in a copybook of COPY, also of a member, is refused, and so is a host variable declared there which an SQL statement uses, as Pro\*COBOL does not read copybooks; an item there makes no host name ambiguous where the generated `item IN group` names the entry uniquely for the compiler (README bug 634854; HRLHLHCLANU045F001), and is refused otherwise (GUID-0499C071; 8.1.6, 2-14; 8.0.5, 2-12; [input.md](input.md#procobol-exec-sql-in-copy), tests `pro_cobol_exec_sql_in_a_copybook_of_copy`, `pro_cobol_host_variables_in_a_copybook_of_copy`).
- ◐: a block of PL/SQL runs by the database, by its answer, or with `plsql = "interpreter"` by the
  [interpreter of PL/SQL](input.md#the-interpreter-of-plsql) of Oracle 19, 21, 23 or 26, which does part of
  the language yet; its statements of SQL go to the database, or get the answers of the description. Some statements
  are [refused](input.md#statements-of-procobol-which-are-refused).

Details: [compatibility-notes.md](compatibility-notes.md#note-17).

¹⁸ The versions differ: 8.0.5 has no LOBs, contexts or ANSI dynamic SQL, 8.1.5 no threads (`ENABLE THREADS`
came with 8.1.6), and from 11.1 on `COMMON_PARSER=YES` refuses a host variable without a colon in `INTO`;
FORMAT=VARIABLE came with 11.1 and is refused before it (Programmer's Guide 11.1, 14-17).
An option of a later release is refused: PREFETCH before 8.1 (9.2, xli), CHARSET_PICX and CHARSET_PICN before
10.2, DB2_ARRAY, FILE_ID, IMPLICIT_SVPT, MAX_ROW_INSERT, OUTLINE, OUTLNPREFIX, PICN_ENDIAN, RUNOUTLINE and
STMT_CACHE before 11.1, CWH_SQL99 before 11.2, the PLAN_ options and MEMFORPREFETCH before 12.1 (test
`options_by_release`).
From 11.2 on ROLLBACK closes cursors WITH HOLD too, unless CWH_SQL99=NO; before 11.2 they stay open
(11.2, What's New xxvii; 26, E.14; tests `cwh_sql99_rollback_closes_held_cursor`, `pro_cobol_release_of_the_command_line`).
Details: [compatibility-notes.md](compatibility-notes.md#note-18).

OpenESQL, the precompiler of Micro Focus, is chosen with `sql = "openesql"` (`--sql openesql`); its SQL is
parsed whatever `--sql` says.

| Precompiler | Version | Syntax after | Strict mode | Reserved words | Running | Reference |
| --- | --- | --- | --- | --- | --- | --- |
| OpenESQL (Micro Focus) | Visual COBOL 11.0; the diagrams of Visual COBOL 3.0 to 12.0 and Enterprise Developer 2.1 to 12.0 | manual ¹⁹ | ✔ ¹⁹ | ✔ ¹⁹ | ✔ ¹⁹ with `sql = "openesql"` or the directive `SQL` | ✔ 埋め込み SQL 文, Japanese HTML ([reference](../reference/README.md)) |

¹⁹ Each statement of 埋め込み SQL 文 (HRDBRHESQLOE01) is parsed with the formats and examples of its pages (test
`openesql`), and with `--strict` checked against their syntax diagrams in every version (87 specs), their keywords reserved as names in SQL
(test `diagrams_of_open_esql`); the statements of other precompilers, as `VAR` and `ARRAYLEN`, are reported
(test `other_precompilers_in_open_esql`). With `sql = "openesql"` or the directive `SQL` they are executed with the answers of the
description; what the pages leave open is refused. Details:
[compatibility-notes.md](compatibility-notes.md#note-19).

<a id="cobsql-of-micro-focus"></a>

#### COBSQL of Micro Focus

`PREPROCESS(cobsql)` (short `P(cobsql)`) is read and its options are checked, and its programs run as programs of Pro\*COBOL, except those listed below as refused. With it the Micro Focus compiler runs Pro\*COBOL itself while it compiles, so that a program of Oracle carries its precompiler in a `$SET` line. The manuals describe most of what running such a program as `sql = "oracle"` needs, but leave some points open. What is left is in [todo.md](todo.md); the search and the open points are in [evidence.md](evidence.md#mf-cobsql).

What is done (tests in `crates/cobaltite-rules/tests/cobsql.rs` and `crates/cobaltite-interp/tests/cobsql.rs`):

- The directive is split as the page says: options of COBSQL up to END-COBSQL, END-C or END, options of Pro\*COBOL up to ENDP, and directives of the compiler before the directive and after ENDP. Without ENDP COBSQL takes the rest, which then does not reach the compiler. Tests `cobsql_end_markers`, `cobsql_without_endp` (qfm1742952511753).
- `NAME=value` is read in a `$SET`, also with values and names of more than one token (`csqlt=oracle8`, `declare_section=yes`); before, such a line was left out without a word. A `$SET` that the grammar still cannot read is kept as text and refused as not understood, never dropped. Where no PREPROCESS(cobsql) takes `NAME=value`, it is refused as not understood; for GnuCOBOL this is what cobc 3.2 does ("syntax error, unexpected =" with `-std=default` and `-std=mf`, [evidence.md](evidence.md#mf-cobsql)). Tests `cobsql_options_with_values_are_read`, `cobsql_values_of_more_tokens`, `unreadable_set_is_refused`, `name_equals_value_in_set_of_gnucobol`.
- The short names CSQLT, CST, CSP, DEB and DIS, with NO where the page of the option has it (`cobsql_short_names`, vso1742952352784).
- COBSQLTYPE: ORACLE, ORACLE8, none, or a wrong value choose Oracle; only the last one counts, and a wrong last one is kept for the remark of CSQL-I-003. ORA and ORA8 count as wrong values, as the page lists only ORACLE, ORACLE8, SYBASE and INFORMIX-NEW, although the example of PREPROCESS(cobsql) writes `csqlt=ora` and Oracle's guide `CSQLT=ORA8`; they still choose Oracle. SYBASE and INFORMIX-NEW are refused, as their precompilers are not here. Tests `cobsql_type_chooses_oracle`, `cobsql_last_type_counts`, `cobsql_sybase_informix_refused` (pbg1742952534367, xqe1742952536056, qfm1742952511753).
- The options between END-C and ENDP are checked as `--precompiler-option` is ([input.md](input.md#options-of-procobol)), so that COMP5, FORMAT=TERMINAL, unknown options and PREFETCH of 10000 to 65535 are refused; an option of a later release is refused where the release is known. Tests `cobsql_options_reach_pro_cobol`, `cobsql_prefetch_range_and_abbreviations` (qfm1742952511753).
- Options that do nothing here, as they only change listings, messages, debug files or the build: CSTART, DEBUGFILE, DISPLAY, HSFTRACE (SMFTRACE), KEEPCBL, SQLBGP, SQLDEBUG, STOPCHK, TRACE, VERBOSE, and BELL, BRIEF, CONFIRM, LIST, WARNING. Refused: XAID (Enterprise Server), NO forms that the pages do not have, LIST and WARNING with `=` (ysj1742952534248 shows none), and anything else. MAKESYN and KEEPCOMP are kept for the conversion to COMP-5. Test `cobsql_options_which_do_nothing`.
- CSTOP and CSP are refused: no test yet shows that every way of running a program (Rust with ODPI-C, Java with JDBC, the description) rolls back when it ends abnormally (kzt1742952534548). Test `cobsql_cstop`.
- `==` (as in `csqlt==ora`) is refused: the pages show it only in `cob` command lines on UNIX.
- The directive chooses Pro\*COBOL before the source is parsed, as `--sql oracle` does, in the CLI and in projects (`Project::settings_for`, which the LSP and the desktop application use too). Its options between END-C and ENDP become the lowest level of the options for Pro\*COBOL (qfm1742952511753). Tests `cobsql_pre_scan_of_the_start`, `cobsql_chosen_before_parsing`, `cobsql_options_named_twice`, `cobsql_pre_scan_bytes_and_formats`, `cobsql_with_nopreprocess` (rules), `cobsql_chooses_pro_cobol`, `cobsql_conflicts`, `cobsql_in_free_format_by_directives` (project), `cobsql_chooses_pro_cobol` (CLI `tests/input.rs`).
  - Where it is looked for: the directives from outside the source first (`--directives`, `cobol.dir`, `directives` of a project), then the `$SET` lines at the start of the source, as the compiler takes them (GUID-BC811861 of Visual COBOL 8.0). SOURCEFORMAT of the outside directives tells how the first lines are read, and a `$SET` with SOURCEFORMAT how the next ones are; SOURCEFORMAT in a literal counts for nothing. The `$` is in column 7 in fixed and variable format (HHBUCHCOMP08 of Visual COBOL 11.0); in free format only column 1 counts. Columns are bytes, as Micro Focus counts them, so in fixed format the text ends at byte 72.
  - Where the look ends: at the first line that is not blank, a comment, `$SET` or `$DISPLAY`. So a `$SET` in the program, in a copybook, or after `$IF` or `>>` does not choose Pro\*COBOL; such a program is refused where its directives are checked.
  - Refused: `--sql` of another precompiler, `none` too; `sql` of another precompiler than `none` in a project, as `none` is the default there, which a proposed `cobaltite.toml` writes too. An option for Pro\*COBOL named both between END-C and ENDP and in `--precompiler-option` or `precompiler-options`, as no page tells which counts (DEFINE may be in both, as each adds a symbol, Pro\*COBOL 26ai, 14-14). NOPREPROCESS with the directive, before or after it: it cannot be in `$SET` ("$SET: No (with NOPREPROCESS)", HRCDRHCDIR56 of Visual COBOL 11.0, and cyadir of Server Express 2.0), and no page tells what it does with PREPROCESS(cobsql) from outside the source. In the CLI, sources of which some have the directive and some do not, or which pass other options, as the precompiler is chosen once for all sources given (a project chooses it for each file).
  - A project gives such a file settings with the reason in `refused`; reading the file with them fails with it, in the CLI, the LSP and the desktop application alike (`cobaltite_backend::session::options`).
- A program with the directive runs as a program of Pro\*COBOL with the options between END-C and ENDP, unless it is refused below: tests `cobsql_without_binary_items_runs` (interp) and `cobsql_runs_with_its_options` (CLI, against a description: END_OF_FETCH=100 gives SQLCODE 100 for no row) and `cobsql_end_of_fetch` (sql/cases.rs, so Java runs it too and gives the same). Refused: an item of USAGE COMP, COMP-4 or BINARY in any section and in copybooks (`cobsql_comp_items_refused`, `cobsql_items_in_copybooks`); NOMAKESYN and KEEPCOMP (`cobsql_keepcomp_nomakesyn_still_refused`); outside SQL statements, the bytes of any item of the SQLCA or ORACA that holds a binary item (the areas, SQLERRM: MOVE, DISPLAY, REDEFINES, reference modification), and any SQLDA, while binary fields are read by value; no page gives a SQLCA of COMP-5 for COBSQL to take instead (`cobsql_sqlca_bytes_refused`). See the next paragraph for why.
- Where the directives of the parsed source are checked, PREPROCESS(cobsql) gets its own reason, in place of the general one, when the look before parsing did not find it: in a copybook, after `$IF` or `>>`, after the first line of the program, or with its `$` elsewhere than in column 7, where "the $ character must be in column 7" (HHBUCHCOMP08 of Visual COBOL 11.0; in free format only column 1 is taken; inside the program it is already refused as a directive allowed only before it, HRCDRHCDIR56). It is refused too where Pro\*COBOL was not chosen. As a check, the directive as the parsed source gives it must be the one read before parsing; both use one rule for the column of the `$` (`cobsql::dollar_column`). COBSQL is set on the first line of the program or outside it (vpw1742952351254). Tests `cobsql_found_late` (interp) and `cobsql_chooses_pro_cobol` (CLI, the copybook).
- Nested programs, classes and methods with the directive are refused: COBSQL does not take object-oriented or nested programs (COBSQL (Known Issues), qzy1742952329320; pda1742952467598). Test `cobsql_refused_programs`.
- Refused with the directive, each with its page (`crates/cobaltite-semantics/src/cobsql.rs`, test `cobsql_refused_items_and_lines`): the format FREE (CSQL-F-047, zak1742952538582); outside copybooks, what Pro\*COBOL 8 and later reject: pointer items, level-88 items, external-form items, the Local-Storage and Thread-Local-Storage Sections (usv1742952511467; only the copybooks of COPY are exempt, as Pro\*COBOL opens the files of EXEC SQL INCLUDE, test `cobsql_items_in_copybooks` of the CLI); in the Data Division, comments starting with `*>` and SQL statements without a period (wsr1742952511382); an embedded SQL statement with text in columns 73-80 and no period, as Pro\*COBOL then comments out the next line (CSQL-W-040, qzy1742952329320). Pro\*COBOL alone ignores columns 73-80 ("columns 73 through 80 are ignored", Pro\*COBOL Programmer's Guide 8.0.5, 3-2), so this last rule holds only with COBSQL. A `cobsql.dir` in the folders of the directives (the current one, then that of the COBOL system) is refused, as it is not read here (vpw1742952351254, test `cobsql_dir`). The "constants in a Value clause" of the same page are not explained; literals cannot be meant, as the host variables of Oracle's guides have VALUE literals, so both names of constants (level 78) in a VALUE clause and level-78 definitions are refused outside copybooks ([evidence.md](evidence.md#mf-cobsql), test `cobsql_constant_in_value_refused`).
- A wrong value of the last COBSQLTYPE gives the remark of CSQL-I-003 (xqe1742952536056) as lint rule `SQL007` (`lint.sql.cobsql-type`, [lint.md](lint.md)); ORA and ORA8 get it too, as the page of COBSQLTYPE (pbg1742952534367) does not list them. Test `cobsql_wrong_type_remark`.

<a id="cobsql-comp-items"></a>
Binary items under COBSQL: no page describes the conversion to COMP-5 exactly enough to implement it, but every page limits it to items of USAGE COMP, COMP-4 and BINARY. So only programs that have such an item are refused, and every other program runs as plain Pro\*COBOL. A converted item is stored in machine order, so the program sees other bytes in REDEFINES, group moves and records. The search is in [evidence.md](evidence.md#cobsql-comp-items).

- The pages disagree on what is converted:
  - all COMP and COMP-4 items of Working-Storage (MAKESYN, fcx1742952535182, Visual COBOL and Enterprise Developer 3.0 to 12.0);
  - "all variables (not just host variables) defined as COMP or COMP-4", while the same page gives NOMAKESYN as the default (Server Express 4.0 SP2, `dbcsql.htm`);
  - all COMP, BINARY or COMP-4 items with DECLARE_SECTION=NO (wsr1742952511382); BINARY items with `comp5=yes` (znh1742952511316);
  - "All COMP data items (if they are potential host variables)" with COMP-5=yes (Pro\*COBOL Getting Started for Windows 10.2, A96113-04, 2-2).
- Why the bytes differ: "MERANT Micro Focus COBOL stores binary numbers in Big Endian format. Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)". Hence the compiler directive `MAKESYN "COMP-5" = "COMP"`, which with COBSQL "is provided automatically" (Pro\*COBOL Developer's Guide 26ai, G44201-03, F.1 and F.1.2).
- Without the conversion (NOMAKESYN, or KEEPCOMP) COMP host variables "are incompatible with the native byte order expected by Oracle" on x86 (wsr1742952511382; vue1742952535100). Such programs are refused too.
- The SQLCA, ORACA and SQLDA copybooks have COMP items (Server Express 4.0 SP2, `dbcsql.htm`). Reading their fields by value gives the same values; a program that uses their bytes has to be refused too.
- No page converts COMP-5 or any other usage. Which COMP5 value Pro\*COBOL takes from `pcbcfg.cfg` is an open point of plain Pro\*COBOL ([input.md](input.md#comp5-and-format)), not of COBSQL.

What the manuals say (Visual COBOL 12.0 for Visual Studio, in English, unless another is named):

- Syntax: `{PREPROCESS | P}(cobsql) [COBSQL options] END-C [precompiler options] ENDP [compiler directives]`. What is before END-C goes to COBSQL, what is between END-C and ENDP goes through COBSQL to the precompiler, and what is after ENDP to the compiler. END-COBSQL, END-C and END all end the COBSQL options. Without ENDP, COBSQL takes the directives that follow, which then do not reach the compiler (PREPROCESS(cobsql), qfm1742952511753; vso1742952352784). Example: `p(cobsql) csqlt=ora makesyn end-c xref=yes mode=ansi endp list()`.
- The precompiler: `{COBSQLTYPE | CSQLT}={ORACLE | ORACLE8 | SYBASE | INFORMIX-NEW}`, default ORACLE8; ORACLE and ORACLE8 both mean Oracle 8 and later (COBSQLTYPE, pbg1742952534367). A value that is missing, wrong or obsolete makes COBSQL use Oracle. CSQL-I-003 is shown when the last COBSQLTYPE has a wrong value, so only the last one counts (xqe1742952536056). Oracle's own guide writes `CSQLT=ORA8`, and ORACLE or ORA before Pro\*COBOL 8.0 (Pro\*COBOL Developer's Guide 26ai, G44201-03, F.1.4).
- Where it is set: a `$SET` on the first line of the program (column 7 in fixed format), the command line, `cobol.dir` or a user directives file (everything up to ENDP on one line), or `cobsql.dir`, which COBSQL looks for in the current directory and then along COBDIR (Setting the COBSQL Preprocessor and Compiler Directive Options, vpw1742952351254).
- COBSQL options (vso1742952352784), with the short names it gives: COBSQLTYPE (CSQLT), CSTART (CST), CSTOP (CSP), DEBUGFILE (DEB), DISPLAY (DIS), END-COBSQL, HSFTRACE, KEEPCBL, KEEPCOMP, MAKESYN, SQLDEBUG, STOPCHK, TRACE, VERBOSE, XAID. The editions for Eclipse also have SQLBGP, for the background parsing of remote projects (Enterprise Developer 12.0 for Eclipse, oxs1742952535268). The compiler also passes BELL, BRIEF, CONFIRM, LIST and WARNING to COBSQL, wherever they stand (COBOL Directives, ysj1742952534248).
- Binary items: without MAKESYN or NOMAKESYN, all COMP and COMP-4 items of Working-Storage become COMP-5. MAKESYN converts only those in a Declare Section, and NOMAKESYN none. KEEPCOMP keeps COMP and wins over the other two (MAKESYN, fcx1742952535182; KEEPCOMP, vue1742952535100). NOMAKESYN is not to be used on x86 (Migration and Development, wsr1742952511382). The pages leave these points unclear:
  - With DECLARE_SECTION=NO, the default, Oracle converts all COMP, BINARY and COMP-4 items to COMP-5. DECLARE_SECTION=YES or MODE=ANSI limits the conversion to the Declare Section, and so do COMP5=NO with MAKESYN (wsr1742952511382).
  - With `comp5=yes`, BINARY items are converted too (Oracle Considerations, znh1742952511316).
  - Oracle's guide says that with COBSQL the directive MAKESYN "is provided automatically" (Pro\*COBOL 26ai, F.1), while the page of MAKESYN (fcx1742952535182) says that by default neither MAKESYN nor NOMAKESYN is set.
- Programs it does not take: object-oriented and nested programs (COBSQL (Known Issues), qzy1742952329320; Database Access Preprocessors, pda1742952467598), although Migration and Development (wsr1742952511382) tells how to move nested programs to Pro\*COBOL 8; a SOURCEFORMAT other than FIXED, but with Pro\*COBOL also TERMINAL and VARIABLE (CSQL-F-047, zak1742952538582); .NET and JVM code (CSQL-F-048, npw1742952538665).
- Pro\*COBOL 8 and later reject pointers, level-88 items, constants in VALUE clauses, external-form items, and the Local-Storage and Thread-Local-Storage Sections, unless they are in copybooks that Pro\*COBOL does not open (Oracle 8 and Rocket COBOL, usv1742952511467). In the Data Division, SQL statements end with a period, and comments that start with `*>` are not supported (Migration and Development, wsr1742952511382). COBSQL does not expand copybooks itself; the preprocessor CP does, if it is named (cpe1742952510998).
- Run time: modules compiled with CSTART or CSTOP are linked with `csqlsupp.lib`, and `csqlsupp.dll` ships with the application (Building COBSQL Applications, zir1742952510930). CSTART and CSTOP are not available on UNIX (ozg1742952534466, kzt1742952534548).
- Micro Focus recommends COBSQL only for programs that already use it, and OpenESQL for anything else (COBSQL, mwm1742952510851).

### Compilers which are not compared

Some vendors do not permit that their compilers are executed to compare the results with those
of other products. We take this to be so for the compilers of IBM, Micro Focus (with ACUCOBOL-GT and
RM/COBOL), Fujitsu and Hitachi. So Cobaltite was not compared with them, and it will not be. This is
no gap which is still to be closed. What we know of these dialects is from manuals and other
published documents.

GnuCOBOL is free software and can be compared with, also with its options `-std=ibm` and `-std=mf`.
These tell what GnuCOBOL does to be like the other compilers, and not what those do. So a
rule which was measured with them is one of `GC+IBM` or `GC+MF`, and no evidence for `IBM` or `MF`.

### More on record layouts

| | IBM | Micro Focus | Fujitsu | Hitachi | GnuCOBOL |
| --- | --- | --- | --- | --- | --- |
| 32-bit | ✔ (31-bit) | ✔ | ✔ | ✔ | ✘ |
| 64-bit | ✘ | ✔ ²⁰ | ✔ | ✔ | ✔ |
| `SYNCHRONIZED` | ✔ | ✔ ²¹ | ✔ | ✘ ²² | ✔ |
| `USAGE BIT` | – | ✘ | ✔ | ✔ | ✔ |

²⁰ With `$SET P64` or `--directives P64`: `POINTER`, `PROCEDURE-POINTER` and `PROGRAM-POINTER`
take 8 bytes (HRCDRHCDIR92; HRLHLHCLANU945 of 8.0 to 11.0), `OBJECT REFERENCE` and `INDEX` stay 4 (HRLHLHPDF40Q).
`P64` sets `RTNCODE-SIZE"8"`, a `RETURN-CODE` of 8 bytes: from level 20 on on UNIX alone (HRCDRHCDIR5S), so
programs run with `platform = "unix"` in the rules and get layouts only on Windows or without `platform`; at levels
16 to 19 on any platform; up to level 15 they get layouts only. Tests: `micro_focus_64_bits` in
`crates/cobaltite-semantics/tests/model.rs` and `micro_focus_run_time_directives` in
`crates/cobaltite-rules/src/options.rs`.

²¹ By default (`NOIBMCOMP`) the clause is documentary only (HRLHLHPDF40N); with `IBMCOMP`, `COMP` and
`COMP-5` are aligned on their size. Where no page gives the padding (`IBMCOMP` with pointers, `INDEX`,
`COMP-1`, `COMP-2`; `MFSYNC`; `ACUSYNC`), items are uncertain, with no offset. Details:
[compatibility-notes.md](compatibility-notes.md#note-21).

²² Such items are reported as uncertain, and have no offset.

### What does not depend on the dialect

- Names, flow of control and use of data are found for all dialects.
- Projects and the desktop application offer the dialects with record layouts, and all
  dialects and versions for strict mode.

Programs are executed by the rules of IBM, Micro Focus, GnuCOBOL or the COBOL 85 standard only, see
[below](#executing-programs). For Micro Focus 60 of the 63 rules are known. Programs which depend on
the others are refused, and a rule file can [add them](semantic-rules.md#run-time-rules).

### Numeric literals as arguments of CALL

They are compared with the parameter only where it is known how they are passed:

| Dialect | `CALL 'SUB' USING 5` |
| --- | --- |
| IBM | a remark: its Language Reference allows this only `BY VALUE` |
| GnuCOBOL | `COMP-5` of 4 bytes if it fits, else of 8; always 8 with a decimal point, which is dropped. Measured with cobc 3.2 |
| Micro Focus | an integer of 32 bits without its decimal point, in `COMP-X` if it is not negative and in `COMP` if it is. Also with addresses of 8 bytes: the sentence of HRLHLHPDF804 has no condition, while the one on `BY VALUE` beside it tells 32 and 64 bits apart |
| NetCOBOL | refused: its Language Reference has no numeric literal among the arguments of `CALL` |
| COBOL2002 | `BY VALUE` and `BY CONTENT`, as 4 bytes in binary, compared with the parameter `BY CONTENT`; refused with a decimal point or more than 9 digits, and `BY REFERENCE`, which takes no constant ([below](#constants-as-arguments-of-call-in-cobol2002)) |
| the others | not known: ACUCOBOL-GT, RM/COBOL, HP NonStop COBOL and the ISO standard (1985, 2002, 2014 and 2023) |

### NULL as an argument of CALL

`CALL 'SUB' USING NULL` passes a null address where GnuCOBOL takes it, and is refused elsewhere, as the manuals allow no `NULL` there or do not tell what it passes. Pro\*COBOL passes it for the default runtime context of `SQLROWIDGET`, and gives `BY VALUE` an item of `S9(9) COMP VALUE 0` for compilers which do not allow it (G 10.2, 4-27; [input.md](input.md#sqlrowidget)). Tests: `null_as_an_argument_of_call` in crates/cobaltite-interp/tests/pointers.rs (every row but Hitachi, which `constants_of_hitachi_call_25_4_5` covers), `sqlrowidget_in_the_default_context_of_pro_cobol`. The rule is `calls.null-arguments`.

| Dialect | `NULL` without `BY VALUE` | `BY VALUE NULL` |
| --- | --- | --- |
| GnuCOBOL | a null address, as `OMITTED`, with or without `BY REFERENCE` or `BY CONTENT`. Measured with cobc 3.2, `-std=default`, `mf`, `mf-strict`, `ibm`, `mvs`, `gcos`, `cobol2002`, `cobol2014`, `bs2000`, `acu`, `realia` and `rm` | refused: cobc 3.2 makes C of it which does not compile, except with `-std=rm` |
| GnuCOBOL with `-std=cobol85`, ISO 1985 | refused: "'NULL' is not defined, but is a reserved word in another dialect" (cobc 3.2, also `-std=xopen`), and COBOL 85 has no figurative constant `NULL` (ANSI X3.23-1985, 4.2.2.2.3, IV-10) | refused, the same |
| Micro Focus | refused: "literal-3, literal-4 and literal-5 cannot be figurative constants" (HRLHLHPDF804, Visual COBOL and Enterprise Developer 4.0 to 11.0), and `NULL` is one (HRLHLHCLANU014F004). `OMITTED` passes a null address | refused, the same |
| IBM | refused: the literal `BY CONTENT` is "a figurative constant (except ALL literal or NULL/NULLS)", and `BY REFERENCE` takes none (Enterprise COBOL 6.4 Language Reference, `CALL`; COBOL for Linux on x86 1.2 the same) | refused: the literal `BY VALUE` is numeric, `ZERO` or one character |
| NetCOBOL | refused: `BY CONTENT` takes only alphanumeric, hexadecimal and national literals (NetCOBOL 12.2 Language Reference, 6.4.6) | refused: `BY VALUE` takes identifiers only |
| Hitachi COBOL2002 | refused: `BY REFERENCE` takes no constant, and the constant `BY CONTENT` is alphanumeric, an integer, floating-point or `ZERO`, not `NULL` (言語 拡張仕様編 of 04-70, 25.4.5, syntax rule 1; 25.1.4, general rule 1 (e)) | a null pointer of the length of addresses: 4 bytes with `HITACHI`, 8 with `HITACHI64`; refused where that length is not known. Not executed yet, as Hitachi has no rule for `run.by-value` ([below](#constants-as-arguments-of-call-in-cobol2002)) |
| RM/COBOL | not supported: `NULL` is allowed "in the USING phrase of the CALL statement" (Language Reference Manual, second edition, p. 26) and passed `BY CONTENT` as literals are (p. 282), as a pointer, "a 24-byte structure" whose fields are implementation-dependent (p. 145), so what the program which is called finds is not told | not in the format of `CALL` (p. 281) |
| the others | not supported: their rules (`--rules`) have no `calls.null-arguments`. ISO 2002 to 2023 allow `NULL` only in the program-prototype format of `CALL` (CD 1.2 of 2009, 8.4.2.10.2) | not supported, the same |

### Constants as arguments of CALL in COBOL2002

Hitachi COBOL2002 takes constants `BY CONTENT` and `BY VALUE`, and none `BY REFERENCE`. Cobaltite checks them by the manual and passes them as the table below says. Hitachi programs are not executed yet, because it is not known how Hitachi executes programs (`HITACHI-run.toml`).

- Refused, with 25.4.5 syntax rule 1 as the reason: any constant `BY REFERENCE` or without a phrase; a numeric constant with a decimal point or more than 9 digits; figurative constants other than `ZERO` and `NULL`; other constants, such as national ones; and `NULL` other than `BY VALUE`.
- `BY CONTENT`, the parameter is compared with what is passed: 4 bytes in binary, `COMP-2`, or as many bytes as the alphanumeric constant has.
- `NULL BY VALUE` is a null pointer of the length of addresses: 4 bytes with `HITACHI`, 8 with `HITACHI64`. It is refused where that length is not known or is another one, and is not executed yet, as Hitachi has no rule for `run.by-value`. 17.1.3 names no size for Windows.
- The receiving items of table 17-1 are not checked yet, as `BY VALUE` is not executed for Hitachi.
- Tests: `constants_of_hitachi_call_25_4_5` in crates/cobaltite-semantics/tests/calls.rs (the check) and in crates/cobaltite-interp/tests/pointers.rs (what is passed, run with the run rules of Micro Focus and of IBM, together with Hitachi's rules on `CALL` and its addresses).

| Phrase | Constants allowed | What the program which is called gets |
| --- | --- | --- |
| `BY REFERENCE` | none (the format has `identifier-2` and `ADDRESS OF` only) | |
| `BY CONTENT` | alphanumeric, an integer of up to 9 digits without a decimal point, floating-point, `ZERO` | a parameter `BY REFERENCE`: an alphanumeric constant as an item of its length, a numeric one and `ZERO` as 4 bytes in binary, a floating-point one as `COMP-2` |
| `BY VALUE` | the same, and `NULL` | numbers and `ZERO` as 4 bytes in binary, floating-point as double precision, `NULL` as a pointer of 4 bytes (AIX(32), Linux(x86)) or 8 (AIX(64), Linux(x64)) |

- 言語 拡張仕様編 of 04-70 (3021-3-605-60), 25.4.5 "CALL 文の引数指定の拡張", p. 502: the format has `定数3` under `BY CONTENT` and `定数4` under `BY VALUE`; syntax rule 1, "定数 3，定数 4 は，英数字定数，小数点のない 9 けた以内の数字定数，浮動小数点数字定数，および表意定数 ZERO でなければならない。ただし，定数 4 には表意定数 NULL も指定できる"; general rule 3 gives the parameter of `定数3`. Transcribed as `lr502a` (test `diagrams_of_hitachi`).
- The same section in every edition here: 25.4.5 of 3021-3-605-40 and -50, 26.4.5 of 3020-3-D45-Q0 (2017, HTML page GD450550), 24.4.5 of 3020-3-D45-J0 (2013, HTML page GD450532).
- 25.1.4 (表意定数（POINTER 項目）), general rule 1 (e): `NULL` can be written as "CALL 文，INVOKE 文の BY VALUE に指定する定数".
- 16.3.2 (C 言語インタフェース機能), syntax rule 3, has no `NULL` and no constant `BY CONTENT`, but 25.4.5 adds them; 16.3.2 general rule 4 sends the receiving side to the user's guides.
- 使用の手引 手引編 (3021-3-602-50, also -30 and -40), 17.1.3 (2), p. 345: the sizes `BY VALUE`, and table 17-1 of which receiving item each constant may have (`NULL`: index, address and pointer items). The page speaks of `BY VALUE` only.
- Table 17-1 (pp. 345-346), read from the rendered pages of 3021-3-602-50, as the text layer of the PDF has no Japanese:
  - ○ "指定できる": a numeric constant and `ZERO` to binary items; an alphanumeric constant to alphabetic, alphanumeric and external decimal items; a floating-point constant to double-precision internal floating-point items; `NULL` to index data, address data and pointer items.
  - blank: "受け渡しできるかどうかはプラットフォームに依存するため，動作保証についてはユーザ責任とする".
  - × "指定してはならない（指定したときの結果は保証しない）": among others, every constant to single-precision floating-point items, every constant but floating-point to double-precision ones, and floating-point constants to every other item.
  - Note ※: a numeric constant and `ZERO` to index data, object reference, address data and pointer items are × but blank on AIX(32) and Linux(x86).
- The CALL statement of the 標準仕様編 (10.8.4) is still not to be had; 25.4.5 says which constants there are, so it is not needed for them. Search record: [evidence.md](evidence.md#hitachi-call-constants).

### Null-terminated literals of Micro Focus

`Z"…"` is an alphanumeric literal with a null byte `X"00"` after its characters, which `LENGTH OF` counts:
"a nonnumeric literal can be null-terminated (i.e. have a null byte x"00" at the end of the lietral) by
expressing it as: Z"string"" (lhclan of Server Express 5.1, Net Express 5.0 WS3 and 6.0; HRLHLHCLANU014F001).
The older Language References do not have that sentence, but the books of Server Express 2.0 and 4.0 SP2
use such literals (prenvi, where `strlen` of C measures `z"Hello world"` without the null, and opfwcm), so
they are taken from level 11 on; Object COBOL 4.1, level 10, has none, and below 11 strict mode reports
them (tests `null_terminated_literals` of the parser and the interpreter, and `oo-components-mf` compiled
and in Java). For the other dialects they are refused.

### Hexadecimal numeric literals of Micro Focus

`H"nn"` is a number, the binary value of its hexadecimal digits: "hexadecimal binary values can be
attributed to numeric literals by expressing literals as: H"nn" ... nn can be repeated up to 8 times, but the
number of hexadecimal digits must be even" (HRLHLHCLANU014F002 of Visual COBOL and Enterprise Developer 3.0 to
11.0; lrclan of Object COBOL 4.1 to Net Express 6.0). So `VALUE H"8AE9"` of a `COMP-5` item is 35561, and 2 to 16
digits, an even number, are taken; others are refused with the page. The manuals before level 10 do not have it
(COBOL for UNIX on MPE/iX 5.0, cobol-4.0.5 of DG/UX, Level II COBOL), so below 10 strict mode reports it. What
`DISPLAY` shows of one the page does not tell, so that is refused. With `ACU`, `H"…"` is a character literal, as
`X"…"` (BKRFRFSTRCRF2.1.2.2), and stays so (tests `hexadecimal_numeric_literals` of the parser and the
interpreter, and `acu_extensions`).

A `VALUE` on `COMP-5` and `COMP-X` may go beyond the 9s of the picture, up to what the bytes hold: `PIC 9(4) COMP-5 VALUE H"8AE9"` runs, with 35561.

- "The value that can be stored is limited to the largest binary number for which the allocated storage has space", and TRUNC does not apply (HRLHLHCLANU943); a VALUE is in "the range of values indicated by the PICTURE clause or the USAGE clause" (HRLHLHPDF40R).
- Refused: a value beyond the bytes (`PIC S9(4) COMP-5 VALUE H"8AE9"`), a negative value without S, dropped decimal digits that are not zeros.
- `COMP`, `BINARY`, `COMP-3` and `DISPLAY` keep the limit of the picture.
- Details and tests: [semantic-rules.md](semantic-rules.md) (`comp-5 = "wraps"`); search record in [evidence.md](evidence.md#mf-comp5-value-storage).

### Parameterized sections of Micro Focus

Visual COBOL and Enterprise Developer 9.0 have sections with parameters and a `RETURNING` item (GUID-5F718DAC,
HRLHLHPDF601), which `PERFORM` gives arguments (format 4 in GUID-FF194F09) and which can be used as functions
(GUID-7241BE36). 10.0 and 11.0 have neither these pages nor format 4 of `PERFORM`. The pages are marked MF, so `FLAG` of another dialect reports the parameters, the arguments and `RETURNING`. `check` tells:

- The types of parameters, of the `RETURNING` item and of locals of `DECLARE`: `BINARY-CHAR` and the others of
  `binary-*`, `FLOAT-SHORT`, `FLOAT-LONG`, `POINTER` or a `TYPEDEF` (HRLHLHPDF601, GUID-E7356F19). A local cannot
  have a `TYPEDEF` which is a group (GUID-A509BE56, 9.0 to 11.0).
- Parameters with a default value come last and are `BY VALUE`, and the value has to fit (HRLHLHPDF601).
- A `PERFORM` or a function needs an argument for each parameter without a default, and no more than there are
  parameters. Each argument has to be one which `MOVE` could move to the parameter, `BY CONTENT` needs a parameter
  `BY REFERENCE`, and what is passed `BY REFERENCE` has the `TYPEDEF` of the parameter or the same description,
  except that a `TYPEDEF` of one `PIC X` takes any `PIC X`. The `RETURNING` item has to be one which `MOVE` could move
  to the item after `RETURNING` of the `PERFORM` (GUID-7241BE36, GUID-FF194F09).
- A paragraph in a parameterized section cannot be performed (GUID-4987D1E4).
- What `DECLARE` declares is known from there to the end of its paragraph or section, and so are the parameters in
  their section (GUID-E7356F19, GUID-A3B817EE). The pages call that the innermost block and name paragraphs,
  sections and methods as blocks, but do not tell whether a statement such as `IF` is one as well, in 9.0 to
  11.0; it is taken not to be.

`run` and `compile` execute them:

- `PERFORM` and a function give each parameter `BY VALUE` a copy, which is first moved as `MOVE` would, and
  make a parameter `BY REFERENCE` the argument itself; `BY CONTENT` passes a copy of it. The section's way
  wins over that of the statement, as example 6 of GUID-B798A606 says.
- A parameter without an argument gets its default.
- The `RETURNING` item is moved to the item after `RETURNING` of the `PERFORM`, or is the value of the
  function; functions are performed before their statement, those in arguments first.
- `DECLARE` gives its items their values each time it is executed.
- A section can perform itself, as the Fibonacci example of GUID-5F718DAC does: each `PERFORM` keeps the
  parameters, the `RETURNING` item and the locals of the section, and what its statements use, and gives
  them back after it.
- In a recursive program each call has its own items of `DECLARE` and of parameterized sections, as at
  first, as `DECLARE"2"`, the default, allocates them each time their block is entered, and `DECLARE"1"`
  puts them in `LOCAL-STORAGE` (GUID-E7356F19).
- Control which goes on into a parameterized section ends the program, as HRLHLHPDF601 does not allow it.

The examples of GUID-B798A606 give the output shown there, with these differences:

- That of example 2 has `i0 =` for `i1 =`.
- That of example 6 has one digit less than `BINARY-LONG` has.
- Example 4 writes `b(a(8,9 + c(5)))` with an output for two arguments, while a comma is only a separator
  with a space after it (HRLHLHCLANU904), so `8,9` is a decimal here.

Enterprise Developer 9.0 has the same page; 10.0 and 11.0 have none.

Refused, as GUID-5F718DAC, HRLHLHPDF601, GUID-FF194F09, GUID-7241BE36, GUID-E7356F19, GUID-4987D1E4 and the
examples of GUID-B798A606 of 9.0 do not tell it, and 10.0 and 11.0 do not have the pages:

- A parameter, `RETURNING` item or `DECLARE` without `AS` (the examples leave it out, and no page gives the type),
  and `DECLARE` with `OCCURS`, which GUID-E7356F19 only shows for managed COBOL.
- A section as a function in a statement which can take its value more than once or not at all, such as
  `PERFORM UNTIL`, `PERFORM VARYING` or `EVALUATE`: GUID-7241BE36 does not tell when it is performed there.
- A function with a parameter `BY REFERENCE`.
- An item of the section itself passed to it `BY REFERENCE` or `BY CONTENT`, and `BY CONTENT` from the section
  itself: performing it again would change what the parameter is.
- `PERFORM` of a parameterized section with `THRU`, `TIMES`, `UNTIL` or `VARYING`: GUID-4987D1E4 allows only the
  simple `PERFORM`.
- Java, which does not keep the items of a section for a `PERFORM` within it.

Not told, and not checked: which constants can be passed `BY REFERENCE`, and pointers `BY VALUE`.

### Products which programs use

| Product | Version | What comes from it |
| --- | --- | --- |
| CICS Transaction Server | 5.2; 5.3 for `DOCUMENT` and `WEB`, the values of EIBFN and the EIBRCODE of `SYSIDERR` (figure 5), with pages of 5.4 and 5.5 for media types and CVDAs; the Intercommunication Guide 5.3 (SC34-7415-00) for function shipping; the Application Programming Guide 5.3 (SC34-7401-00) for the translator options | the commands, and those shipped to remote systems |
| CICS/MVS | 2.1.2 (1991), where the pages of CICS TS are silent: CICS-Supplied Transactions (SC33-0511-1) and Messages and Codes (SC33-0514-2) | the chaining of CSPG and its levels |
| Language Environment | z/OS 1.13 | the symbolic feedback codes |
| Micro Focus Unit Testing Framework | Visual COBOL 11.0, whose pages those of 5.0 to 10.0 and of Enterprise Developer 5.0 to 11.0 repeat; the tutorials CBVCEL00_1100_NAUT and CBVCEL00_1100_01_JVUT | the runner `cobaltite test`, interpreted, compiled (`--compiled`) and in Java (`--java`), `mfunit.cpy`, the unit test routines, the reports, coverage of each test case (`--coverage`, [coverage.md](coverage.md#unit-tests)); see [mfunit.md](mfunit.md) |
| Hitachi HiRDB | 10 | SQLCA, SQLDA, SQLCSNA |
| Oracle Database, for the interpreter of PL/SQL | 19, 21, 23, 26 (`kind = "oracle:V"` with `plsql = "interpreter"`) | the interpreter of PL/SQL: the texts of 19 and 21 from the 19c and 21c tabs of the error help pages and Database Error Messages 19 and 21, those of 23 and 26 measured on Oracle AI Database 26ai Free 23.26.4; the extended iterators of `FOR` and `OTHERS` of a qualified expression (21c) are refused for 19 ([input.md](input.md#the-interpreter-of-plsql), [evidence.md](evidence.md#plsql-versions)) |
| Micro Focus Dialog System | 2; for character mode that of Net Express 3.0 | the control blocks `DS-CNTRL.MF`, and `DS-CNTRL.ANS` for character mode. The two with the same name have other items. Which one is meant is told by the names in the program itself, such as `DS-SYSTEM-ERROR-NO` or `DS-PANEL-NAME` for character mode. Without any it is the one for graphical screens. `--dialog-system graphical` or `character`, and `dialog-system` in a `cobaltite.toml`, say it. |
| Hitachi OpenTP1 | Version 7: プログラム作成リファレンス COBOL言語編 3000-3-D55-A0 (2024) and プロトコル TP1/NET/TCP/IP編 3000-3-D70-50 (2024) | the `CALL` interface (CBLDC… programs, request and status codes, XATMI and TX), researched; not executed yet, see [input.md](input.md#opentp1); the copybooks of XATMI and TX, whose version we did not note |
| IBM MQ | the IBM MQ 9.4.x reference: the pages of the calls and of MQMD, MQOD, MQPMO, MQGMO, MQCNO ([evidence.md](evidence.md#ibm-mq-calls)); the C client 9.4.5.1 | the calls of the MQI in the mode "ibm-mq" of `cobaltite run` and of compiled programs, which do the same: 12 made, each tested against a real queue manager both ways, 13 refused with their pages; Java refuses `[mq]` ([communication.md](communication.md#ibm-mq-the-mode-ibm-mq)) |
| Db2 for z/OS, Oracle Pro\*COBOL, IBM MQ | we did not note it | copybooks, and what the precompilers make of items |

## Features

| Feature | Command line | Desktop application |
| --- | --- | --- |
| Syntax tree, XML | `parse` | ✔ |
| XPath 1.0 | `query` | ✔ |
| Statistics per file | `batch` | ✔ overview, export to CSV |
| Text which is not known to the grammar | `unknown` | ✔ |
| Syntax which not all dialects have | `dialects` | ✘ |
| For which compiler the sources were written | `detect`, [how](dialect-versions.md#how-detect-decides) | ✘ |
| Strict mode | `--strict` | ✔ |
| `COPY`, `REPLACE`, `EXEC SQL INCLUDE` | `--preprocess` | ✔ |
| Variables for conditional compilation | `-D` | ✘ |
| Built-in copybooks | `--preprocess`, `--sql` | ✔ |
| Record layouts | `layout` | ✔ |
| The rules of a dialect, and where each is from | `rules` | ✘ |
| Undefined and ambiguous names, wrong data descriptions | `check` | ✔ |
| Code which is never executed | `check` | ✔ |
| Values never used, items without a value | `check` | ✔ |
| Calls between programs, also by `EXEC CICS LINK` and `XCTL`, and by `RETURN TRANSID` and `START` if `[cics.transactions]` in `cobaltite.toml` (or `--transaction`) says which program a transaction starts; with containers and the data of `START`; a container is also compared with the programs to which it is passed on, by a channel named with a literal, an item of known value, or an item which only `ASSIGN CHANNEL` set, the current channel ([cics.md](cics.md#storage-and-channels), dfhp3_ch_curif, dfhp4_assign). A call with an item goes to the programs which its `VALUE`, `MOVE` of a literal and `MOVE` from another item of which these are known give, also for a group, whose items give values one after the other (at most 64), and an entry of a table of names, a table in an item which `REDEFINES` one with the names as `VALUE`s (that of a literal subscript, or any of them as candidates); for the others `check` tells why they are not known, such as `ACCEPT` or a parameter, and names the literals the item gets all the same, as candidates: at least these programs | `check` with several files | ✔ in projects |
| Items and constants of the wrong type or length | `check` | ✔ |
| Flow of control | `flow`, as text | ✔ as a diagram |
| Where items are set and used | `uses` | ◐ references, without telling which |
| Flow of data to files, tables, screens and programs | ✘ | ✔ as a diagram |
| Definitions, references, search in a project | ◐ `find`, see [below](#exporting-a-project-and-finding-in-it) | ✔ |
| Executing programs | `run`, `ir` | ✔ in a terminal, with a description (`--input`) or arguments; without `--switches`, `--mcs` and `--debugging` |
| SQL which programs put together, found by executing them | `sql` | ✔ in the diagram of data |
| Messages between programs which run at the same time, see [communication.md](communication.md) | `mcs`, and `--mcs` for `run` | ✘ |
| Unit tests of the Micro Focus Unit Testing Framework, see [mfunit.md](mfunit.md) | `test` | ✘ |
| Translating to Java | ◐ `java` | ◐ the same |
| Editing sources | – | ✘ |
| Export of calls, external programs and copybooks to CSV, see [below](#exporting-a-project-and-finding-in-it) | `export` | ◐ the overview, export to CSV |

### Exporting a project, and finding in it

`cobaltite export --project DIR -o OUT` indexes the project as the desktop application and the
language server do, with the same index, and writes five CSV files (RFC 4180) to the folder `OUT`.
Paths are relative to the project.

`export` and `find` keep the index in `.cobaltite/index.json` in the project (`--index FILE` puts it elsewhere,
`--no-cache` keeps nothing), so that the next run indexes only the files for which something changed: the file,
its settings, this program, or what indexing it read besides it. That is what it is told while it reads the file:

- The folders it listed to find copybooks, so that a copybook which now comes before the one found, in an earlier
  folder or by an earlier extension, or one which was missing, makes it indexed again, also when only a file which
  is not the copybook came into such a folder.
- The files it read or looked for, such as copybooks, `cobol.dir`, files of directives and rule files.
- The environment variables it used, and `COBDIR` and `COBOPT`.

A file is written
next to the index and then put in its place, so that it is never half written; one which cannot be read, or which
this program did not write, gives a warning, and all files are indexed again. Add `.cobaltite/` to the ignored
files of a repository.

| File | Columns |
| --- | --- |
| `calls.csv` | `file`, `line`, `caller`, `callee`, `kind`, `name`, `found`, `unknown`, `known`: one row for each program a call can go to; `found` is the file of that program in the project, empty for an external program; for a call of which the programs are not known, one row with an empty `callee` and why they are not known in `unknown`; `known` is `yes` if all the programs of the call are known, `partly` if only some are, whose rows have the reason in `unknown` (at least these programs), and `no` if none are |
| `call-graph.csv` | `caller`, `callee`, `calls`, `known`: one row for each program which calls another one, with how many calls lead there; `known` is `yes` if one of them is known in full, `partly` if the callee is only a candidate of all of them |
| `external.csv` | `program`, `caller`, `file`, `line`: the calls to programs which are not in the project |
| `missing-copybooks.csv` | `copybook`, `library`, `file`, `programs`, `copied in`, `line`: the copybooks which were not found; `file` is the program's file, `copied in` the file with the `COPY` |
| `copybooks.csv` | `copybook`, `path`, `file`, `programs`, `copied in`, `line`: where each copybook which was found is copied, and by which programs |

`kind` is `static` for a call with a literal and `dynamic` for one with an item. Options of the
compiler which make a call with a literal dynamic, such as `DYNAM` of IBM, are not looked at. The
programs of a call with an item are those which `check` finds: its `VALUE`, `MOVE` of a literal and
`MOVE` from another item of which these are known. Where the item also gets something else, such as by
`ACCEPT`, the literals it gets are kept as candidates, with `partly` in `known`. A group has the values of its
items one after the other, from their `VALUE` and `MOVE` and those of the group, at most 64 of them; with more none
is told. An entry of a table of names, a table in an item which `REDEFINES` one whose items have the names as
`VALUE`s, has that entry's part of them: one entry for a literal subscript, all as candidates for another one.

`cobaltite find --project DIR …` answers with the same index, as CSV on the standard output:

| Form | Answer |
| --- | --- |
| `find callers PROG` | the calls to `PROG`, with the columns of `calls.csv` |
| `find callees PROG` | the calls from `PROG` |
| `find unresolved` | the calls of which not all programs are known, with the columns of `calls.csv`: `no` in `known` for those of which none is known, `partly` for those with candidates |
| `find path FROM TO` | the shortest chain of known calls (not those which are known only in part) from `FROM` to `TO`: `step`, `program`, `file`, `line` of the call; exit code 1 if there is none |
| `find table NAME [OPERATION]` | `program`, `table`, `operation`, `file`, `line`: the programs which use the table, by its whole name or its last part (`CUSTOMER` finds `SHOP.CUSTOMER`); `OPERATION` is `SELECT`, `INSERT`, `UPDATE`, `DELETE` or `MERGE` |
| `find copies COPYBOOK` | where the copybook is copied, with the columns of `copybooks.csv` |
| `find copybooks PROG` | the other way round: the copybooks which the file of `PROG` copies, also those which were not found (empty `path`), with the same columns |

The tables come from the `EXEC SQL` in the source only, not from dynamic SQL, which only
[`cobaltite sql`](input.md#finding-dynamic-sql) finds. The table a statement changes has the
statement's operation, the tables it reads have `SELECT`; `DECLARE CURSOR` counts as `SELECT`.

## Source formats and embedded languages

| | State |
| --- | --- |
| Fixed, free, variable, TANDEM format | ✔ |
| Columns of fixed and variable format in an encoding of more than one byte a character | ◐ bytes of `--encoding`, UTF-8 included, for MF, IBM, GC and Pro\*COBOL, also in copybooks; the columns of Koopa elsewhere. UTF-8: IBM ◐, as Enterprise COBOL for z/OS reads only EBCDIC sources (SC27-8714-03, p. 353) and the direct evidence, a column as a byte position (SC28-3117-01, p. 648), is from COBOL for Linux on x86 1.2, which is not a version of the dialect; GC ✔ (cobc 3.2, measured), MF ◐, as its pages say it only of free format (256 bytes of UTF8, `qEqyn_rdUHZxTI1S~ofKyA`) and of a column in general (glossary); Pro\*COBOL from 11.1 refuses UTF-8 which is not ASCII. Tab stops count these bytes too (MF ◐: no page says it of tabs outright). Not executed: a character across the end of an area, one whose bytes are not known, and UTF-16 where the columns are bytes ([input.md](input.md#the-encoding-of-the-source)) |
| End of the program text of variable format | ◐ column 250, in bytes. GC ✔: text after it ignored (cobc 3.2, measured); MF ◐: text after it refused, as its pages give only the limit, "250 single-byte or 125 double-byte characters" (HRLHLHINTR01U999, `OBGYGeKWSP4ZyaeXvNcpBQ`); IBM: refused, as its extended source format (area B to column 252, SC28-3117-01, p. 45) is not supported, and so is `SRCFORMAT` in a `PROCESS` or `CBL` statement (SC28-3118-01, p. 284); other dialects refused. A character across column 250 is not executed ([input.md](input.md#the-encoding-of-the-source)) |
| Continuation of a literal with multibyte characters | IBM ✔ refused, also a DBCS literal (SC28-3117-01, p. 48; of DBCS characters, SC27-8713-03, p. 58); MF ✔ continues a mixed literal (HRLHLHDBCS01S015, "This restriction has been removed") and refuses an N or G literal (HRLHLHDBCS01S012, HRLHLHDBCS01S013); GC continues all ([input.md](input.md#the-encoding-of-the-source)) |
| Names which literals give, in an encoding of more than one byte a character | ◐ lowered as the characters of the literal in `--encoding`, as the program names: ENTRY (HRLHLHPDF902), EXTERNAL, METHOD-ID (HRLHLHOOXT07), the file of a class, MAP, a national CALL name, MAPNAME (HRCDRHCDIR8X; refused for a name beyond ASCII of more than 8 bytes, as no page tells whether it counts characters or bytes); the 127 bytes of an entry point name counted in that encoding (HRPGRHPROG03); bytes which are no character refused. `cobaltite run` reads the names of CALL, CANCEL, INVOKE, ASSIGN and environment variables at run time in it and refuses bytes of no character (BKFHFHNAMEU002); on UNIX file names and the names and values of environment variables go to the system as the bytes of the program, on Windows as characters. So are the names of EXEC CICS commands, such as `LINK PROGRAM`, `FILE`, `QUEUE` and `MAPSET` ([cics.md](cics.md#values-and-characters)), and what CICS puts into the data: the texts of `cics` of the description and the names which `ASSIGN PROGRAM`, `RETRIEVE` and the EIB give, in the bytes of that encoding, a character without one code in it refused. So are these texts of the description ([input.md](input.md#texts-of-the-description)): the values for `ACCEPT` (HRLHLHPDF801), `parm`, `parameters`, what `calls` set by CALL (HRLHLHPDF902) and `LINK`, `environment` (HRLHLHPDF80D), `arguments`, the messages of `communication`, the request of `cics.web` which `WEB EXTRACT` gives (HRRHCAPISE0I), the texts of `ims` (segments and messages) and the `keys` typed for `ACCEPT` on the screen; Java puts `parm` and `parameters` in that encoding too, refusing the same characters with the same messages; the names of DL/I are compared as bytes of ASCII, and others name nothing ([dli.md](dli.md#how-it-works)). Compiled programs do the same, and so do both with the names in the area of a CD (atcomm), refusing one which does not fit in 12 bytes of the encoding. So does Java, with the names which the class library takes in data and the variables which the program sets, but refuses on UNIX a part of a file name beyond ASCII which goes to the file system after the filename mapping where the JVM would give other bytes, and a name with a character of more than one code where it would need the bytes (see [Translating to Java](#translating-to-java)). Java refuses every program with a CD, naming the CD, so it reads no name of one in any encoding (atcomm; `tests/communication.rs` of cobaltite-java). `--started-by` and `COBALTITE_STARTED_BY` count 12 characters, and the bytes of the encoding when the area is filled ([communication.md](communication.md#running-a-program)). ◐, as Java only refuses the names in a CD and does not do them ([input.md](input.md#the-encoding-of-the-source)) |
| Characters with two codes of the encoding in literals (Shift_JIS ≒ X'8790'/X'81E0', 纊 X'ED40'/X'FA5C') | ✔ the interpreter, compiled programs and Java keep the code of the source in alphanumeric literals (VALUE, 88, MOVE, comparisons, DISPLAY, WRITE, `ALL`, 78 constants), through continuation, COPY and REPLACING; the two codes are two characters (GUID-8D8BB85B, HRLHLHDBCS0ZU902). The graph of `analyze` has `bytes` for such a statement ([graph-export.md](graph-export.md#characters-with-two-codes)). Refused: text not read from a file, a code which is not known, national literals with such a character (HRLHLHCLANU014F003). ◐ only for the text of EXEC SQL: the interpreter and compiled programs send the code of the source to Oracle (T0279), while Java sends the character, which a database of another character set converts the code to as well, and refuses such a statement at a database of the set of NLS_LANG, tested at one in JA16SJIS by tests/oracle-sjis (static-8790, dynamic-8790; [input.md](input.md#the-same-character-set-as-the-database)); `CALL "SQLGLS"` gives the code of the source in the interpreter, compiled programs and Java (T0300, Pro\*COBOL Programmer's Guide 10.2, 8-16), and so does ORASTXTC of the ORACA (T0315, 19, 8.4.5.8); ORASFNMC has the name of the file in the bytes of the encoding of the source, and is not known when the name has such a character (T0319, 19, 8.4.5.9) |
| Other formats, such as COBOLX of GnuCOBOL | ✘ |
| Conditional compilation: `>>IF`, `>>EVALUATE`, `$IF` | ✔ |
| The `$` of a line of `$SET`, `$IF`, `$ELSE`, `$END`, `$DISPLAY` | MF ✔ column 7 in fixed and variable format, column 1 in free format; elsewhere refused, also after a tab or in a copybook (HHBUCHCOMP08 of Visual COBOL 11.0; HRLHLHCOMP0J of Enterprise Developer 2.1; qEqyn_rdUHZxTI1S~ofKyA of Visual COBOL 12.0). GC ◐: ✔ also further right in fixed and variable format (cobc 3.2, measured); an indented line of free format is refused, outside blocks of `EXEC SQL`, though cobc 3.2 runs it as a directive: reading it needs directive parsing which knows those blocks (todo.md). For MF and without a dialect such a line is refused too. See [input.md](input.md#directives-of-micro-focus) |
| `COPY` with `PREFIXING`, `SUFFIXING` and `JOINING` | ◐ by the manual of Micro Focus (HRLHLHCOMP02 of Visual COBOL 11.0), not compared with the compiler ²³ |
| Conditional precompilation of Pro\*COBOL: `EXEC ORACLE DEFINE`, `IFDEF`, `IFNDEF`, `ELSE`, `ENDIF` | ◐ each on a line of its own, as a directive ²⁴ |
| Lines with `$` in column 1 inside `EXEC SQL` ... `END-EXEC`, as `$IF` of PL/SQL, with Pro\*COBOL | ✔ part of the block, not directives of Micro Focus, as Pro\*COBOL takes the block before the compiler reads the program (Pro\*COBOL Programmer's Guide 10.2, p. 1-1). Outside the blocks, and with OpenESQL or no precompiler, they are directives as before; the pages of OpenESQL are silent on them inside a block (test `dollar_lines_in_blocks_of_pro_cobol`) |
| `EXEC SQL` | ◐ common statements; the rest is skipped ²⁵ |
| `EXEC CICS` | ✔ commands and their options; EIB fields |
| `EXEC DLI` | ✔ |
| `CALL 'CBLTDLI'` | ◐ for the flow of data a call like any other; executed with `--input`, see [dli.md](dli.md) |
| `EXEC HTML` and others | ◐ the text is kept, and not looked into |

²³ `COPY` with `PREFIXING`, `SUFFIXING` and `JOINING`, by HRLHLHCOMP02 of Visual COBOL 11.0:

- `PREFIXING` and `SUFFIXING` put their words before and after the names after a level number but `FILLER`,
  after `REDEFINES` but in an entry of level 01, the names and qualifiers after `RENAMES`, and in `OCCURS` the
  index names and the names and qualifiers after `KEY IS`; other references to these names are not changed.
- A copybook with `ADDRESS` in it is left out, as the page also names address names, which it does not
  explain (the English page of Visual COBOL 7.0, kept by the Wayback Machine on 2024-11-11, says "address
  name" too).
- The formats have no dialect icon there either, so they are taken where `PREFIXING`, `SUFFIXING`, `JOINING`
  and `DISJOINING` are reserved: from `MF"13"` with the products whose table has them (3.0 to 11.0,
  HRLHLHARES01U005), not with 2.3 or earlier, `NOMF` or `DIALECT"OSVS"`; elsewhere the copybook is left out,
  with a problem (tests `copy_prefixing`, `copy_joining_names` and `copy_formats_need_their_words` in
  `crates/cobaltite-parser/tests/micro_focus.rs`).
- `JOINING w AS PREFIX` without `DISJOINING` puts `w-` before the names after a level number and after
  `REDEFINES` but in an entry of level 01, and `AS SUFFIX` `-w` after them; for Fujitsu only for its
  descriptors of `XMDLIB` and `XFDLIB`, also in level 01 (NetCOBOL V11.1 Language Reference).
- With `DISJOINING` it replaces the parts of words up to or from a hyphen.
- Elsewhere the copybook is left out, with a problem.

²⁴ Conditional precompilation of Pro\*COBOL:

- Each directive is on a line of its own; one over more lines refuses the program, as does any of them where
  the precompiler is not that of Oracle (`--sql oracle`).
- A symbol is defined by `EXEC ORACLE DEFINE` or by `-D`, as by `DEFINE=` of the precompiler.
- Pro\*COBOL defines some symbols itself where it is installed, of which its manual names CMS, MVS, UNIX and
  VMS: unless defined, these refuse the program.
- Any other symbol counts as not defined, and a remark names those which did (G 2-18).

²⁵ `EXEC SQL`:

- Comments `/* ... */`, also the hints of Oracle, are comments, as in its SQL Language Reference: not in the
  text of a statement; so is `--` up to the end of the line, also a hint `--+`, as 2.2.6 "Comments" of the
  Pro\*COBOL guide (12.2, 23) has it, but after `END-EXEC`, where it is COBOL.
- `DELETE` takes a name for its table (`DELETE FROM T A WHERE A.C = :X`), the alias of E.18 "DELETE
  (Executable Embedded SQL)" of that guide.
- With `sql = "oracle"` (`--sql oracle`), a name without a colon in the `INTO` of `SELECT` and `FETCH` is a
  host variable if it is an item, also an item qualified by its group as `GROUP.ITEM` (4.3.2.1 "Group Items
  as Host Variables" of the guide), as Pro\*COBOL takes it: its FIPS flagger lists this as an extension of
  Oracle, in all its manuals from Precompilers 1.8 to 26ai (FIPS option). From 11.1 on, its unified parser
  (`COMMON_PARSER=YES`) does not take it, and with that option (`--precompiler-option COMMON_PARSER=YES`,
  see input.md) it is refused; the default is `NO`. Not for other precompilers.
- The Oracle SQL of the Pro\*COBOL samples is understood as well: `ROLLBACK [WORK] FORCE 'text'` (G 12.2, E.52
  "ROLLBACK", E-60 and E-61, 3.13, 3-19); `ALTER SESSION SET` with the parameters of the session (SQL
  Language Reference 23ai, page 106 of chapter 11); the literals of dates, timestamps and intervals
  (pages 66 to 71 of chapter 2), `TRUE` and `FALSE` and a BOOLEAN value alone as a condition (pages 34
  to 37 of chapter 2); the `MODEL` clause (pages 41, 51 and 52 of chapter 19), without the FOR loops of
  a cell assignment and the ORDER BY of a rule; `WITH READ ONLY` and `WITH CHECK OPTION` of a subquery
  (page 205 of chapter 15); `CREATE SEQUENCE` with its options (page 3 of chapter 15); and
  `ORGANIZATION HEAP` or `INDEX` of a table (page 53 of chapter 15). Tests
  `rollback_force_of_pro_cobol`, `alter_session_set_of_oracle`, `datetime_and_boolean_literals_of_oracle`,
  `sequences_and_organization_of_oracle` and `subquery_restriction_and_model_of_oracle` in
  crates/cobaltite-parser/tests/issues.rs.
- The copybook of `EXEC SQL INCLUDE` is looked for in the order of the INCLUDE option in the manual of
  Pro\*COBOL: in the current folder of the precompiler, then in the folders of INCLUDE= in their order
  (19c, 14.7.24, GUID-FEDE115B; 2.3.3.2, GUID-29FE45D4), then in the folders of copybooks in their order (a rule
  of Cobaltite, not of Pro\*COBOL),
  and last in the built-in copybooks, for its folder of standard files; in them `.cob` first, its default extension of source files, "usually COB" (2.3.3.1 "Filename
  Extensions" of its guide, 12.2 and 23), then any extension.

How long parsing takes, in µs a line, as `parse_speed time` and `parse_speed time sql`
measure it on the machine of the tests: made-up COBOL of 1,000 to 30,000 lines takes 37
to 44, as before. Embedded SQL takes longer, and longer the deeper subqueries are nested,
as each level of parentheses in `SQL.kg` has a `%upto` and a `%balancing` of its own:

| Subqueries nested | 1 | 2 | 3 | 4 | 5 | 6 | 2,000 lines of SQL |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Before | 176 | 318 | 481 | 663 | 873 | 1,106 | 581 |
| Now | 117 | 197 | 285 | 389 | 514 | 658 | 345 |

Why it was slow: every limiter is tried at every token, and every balancer at every token looks for what
opens or closes a pair; each try reads on, and so has the others try theirs.

What changed: now a try first looks at the token which comes next, once for each place, and a parser which can
not start with it is not tried. This is done only where trying would not tell the
balancers about the tokens it reads:

- In the tries of the balancers themselves.
- Where there is no balancer.

Elsewhere the balancers remember what they found while a limiter
was tried, and not trying changes the trees (`embedded_select_with_a_subquery`):

- A balancer notes a pair at the token before its parenthesis, and tries what closes it with
  the limits which apply.
- In `WHERE X NOT IN ( SELECT Y FROM T2 ) ORDER BY A` the
  `%notnested ')'` of the subquery stops the stream at its `)`, so the balancers of the
  `WHERE` around it do not find that `)` closes their pair when the parser reads `T2`.
- They find it only while the `whereBoundary` of the `WHERE` is tried at `T2`, as limits
  do not apply then, and keep it for when the parser reads `T2` again.
- Koopa does the same: keeping such matches is its fix for this program (37fc33c, which brought the test), but
  nothing there tells why the balancers can not find the `)` again by themselves.

The trees did not change: the tests, the golden files in full, and `parse_speed digest` of
the made-up SQL (`parse_speed write-sql`) and of the programs of the tests give the same
as before.

Remembering what came of rules where balancers listen, by all that the balancers
remember and the limiters in their order, and putting back what they were left with,
gave the same trees, but took longer: only 22% of the matches at six levels were found
again, as in the others what the balancers remember or the order of the limiters is not
the same (939 µs a line at six levels, 495 for 2,000 lines of SQL). So it is not done.

A statement of `EXEC SQL`, `EXEC CICS`, `EXEC DLI` or another `EXEC` without its
`END-EXEC` is now parsed in linear time.

- Before: such a statement, as when the `END-EXEC` is past column 72 in fixed format, was read up to the
  end of the source at each such statement, so the time grew with the square of their
  number: 500, 1,000 and 2,000 paragraphs each with an `UPDATE` without `END-EXEC` took
  10.6, 35.9 and 138.9 s (`parse_speed time unterminated`).
- Now: an `EXEC` statement first looks ahead for its `END-EXEC`, which it needs anyway, and the parser
  remembers where a look for a keyword or a literal, with no limits and without asking the balancers, did
  not find it before the end of the source, as long as nothing in the source was changed
  since: they take 0.21, 0.45 and 0.88 s.
- The test `statements_without_end_exec_take_linear_time` in
  `crates/cobaltite-parser/tests/speed.rs` counts what the parser reads, so it does not
  depend on how busy the machine is; it fails without this (it took 4.7 s for 100
  paragraphs, 79.4 s for 400).

The trees, tokens and messages did not change
(the tests, the golden files in full, and `parse_speed dump` of such programs before
and after), with two exceptions, both from the SQL rules no longer being tried on a
statement which cannot end:

- Where the program is understood, the rules of the furthest
  match (`final_rule_stack`) are those around the statement, not the SQL rules of the
  first `EXEC` without `END-EXEC`, which read up to the end of the source, and the place
  (`final_position`) is the last token which the program matched, not what those rules
  read after it, such as the end of the last line.
- Where such a statement leaves a program
  not understood, the error "Incomplete parse" is for the same reason at the last word the
  rules around the statement took, as `RUN` of a last `STOP RUN.`, with these rules, not
  at the period after it with the SQL rules (test `place_of_a_statement_without_end_exec`).

A scan of a whole repository with `check` (also `layout`, `flow` and `uses`) looks at the files on as many
threads as there are CPUs, or as `--jobs` says. What it shows is the same with any number, in the order of the
files.

Measured on the machine of the tests (128 CPUs) on 2026-12-20, with a made-up repository of 1,000 Pro\*COBOL
programs for Micro Focus of 3,000 lines each (`parse_speed write-corpus DIR 1000 3000`):

- 104 shared copybooks (100 of records, 4 of paragraphs), copied with `REPLACING`;
- 3,004,090 lines and 103 MB in all;
- `check --dialect MF --sql oracle --preprocess -I copy`.

| | Time | CPU | Peak memory |
| --- | --- | --- | --- |
| Before, one file after the other | 9 min 21 s | 99% | 225 MB |
| `--jobs 8` | 58 s | 785% | 513 MB |
| `--jobs 32` | 16 s | 2,939% | 1.3 GB |
| `--jobs 128` (the default there) | 7.6 s | 9,475% | 4.1 GB |

The memory was measured again on 2026-12-21 with the same corpus, after the memory steps in
[performance.md](performance.md#memory-of-a-scan-of-a-whole-repository-2026-12-21): `--jobs 32` 924 MB, `--jobs 128` 2.9 GB (14.4 s and 8.1 s, the
machine busy with other tests); the output was the same. One file of 3,000 lines: 30.4 MB peak with
`scan_mem`, was 39.0 MB.

- A file takes 0.48 s on one thread, about 160 µs a line. Of that, 0.39 s is parsing with preprocessing
  and COPY (reading the file takes less than 1 ms), 0.074 s the semantic model, and the checks with the units
  of the calls 0.0004 s (100 files, `check --jobs 1`). Of the 0.39 s of parsing, 0.054 s is reading the
  tokens from the source (preprocessing, COPY and REPLACING, the tokens), and 0.33 s matching the grammar
  and building the trees.
- The semantic model is one pass of 0.074 s for Micro Focus: the rules which are only assumed or open are
  those of what programs do at run time, and none of them changes the analysis (`run.pointers` matters to
  the analysis only where it is that of GnuCOBOL). The second pass of the same analysis without those rules,
  which marks what depends on them, is done only where some of them can change it, as with the rules which
  the COBOL 85 standard leaves open, and takes another 0.074 s. In a pass: the model 0.020 s, resolving
  references 0.017 s, the uses of data items 0.015 s, the flow 0.008 s, the types 0.004 s, and each of the
  other steps under 0.003 s.
- The grammars are built once (0.4 s, about 80 MB) and shared by all threads. Each parse makes its own
  `Rc` of the names and marks it copies into its trees, so that the threads do not share their counts:
  with `Arc` there, 32 threads took 52 s instead of 16 s.
- With 128 threads the CPU time is 615 s against 460 s with 32: the 128 CPUs are 64 cores with two threads each.
- Each thread holds the trees of the file it parses, about 20 MB for 3,000 lines (30 MB before the memory
  steps of 2026-12-21, [performance.md](performance.md#memory-of-a-scan-of-a-whole-repository-2026-12-21)), so the peak memory grows with the number of threads.
- `analyze` (the graph export, docs/graph-export.md) on 100 of these programs, 3,000 lines each:

  | | Time | CPU | Peak memory | Written |
  | --- | --- | --- | --- | --- |
  | Full, `--jobs 32` | 29 s | 490% | 12.7 GB | 4.9 GB |
  | Full, `--jobs 128` | 27 s | 1,532% | 16.8 GB | 4.9 GB |
  | `--base`, one program changed, `--jobs 32` | 24 s | 577% | 7.3 GB | 68 MB |
  | `--base`, one program changed, `--jobs 128` | 24 s | 1,685% | 11.5 GB | 68 MB |

  The output is mostly `graph.ndjson` (2.5 GB) and the units (2.5 GB, 25 MB a program). Little CPU is used:
  most of the time is writing the files (system time 299 s with 128 threads) and the memory. The incremental
  run reads all units again, not only the changed one.

- The test `check_of_a_repository_is_the_same_with_any_number_of_threads` (apps/cobaltite-cli/tests/scan.rs)
  checks a small such repository with 1, 4 and 32 threads against `tests/scan/check.txt`.

In fixed format, columns 73 to 80 are the identification area, not program text. Where
an `END-EXEC` goes on past column 72, or is all past it, its statement has no end; the
source may be meant for a compiler which reads longer lines. It is only a remark: the source is read as before.

- The remark comes once
  for the source, with the first such line, how many there are and how many lines have
  text past column 72.
- It names the ways to tell Cobaltite: `--format VARIABLE`,
  `format = "variable"` in `[source]` of a `cobaltite.toml`, or `SOURCEFORMAT"VARIABLE"`
  as a directive of Micro Focus, in `$SET` at the start of the source or from outside it
  (`--directives`, `directives` in `[source]` of a `cobaltite.toml`, `cobol.dir`), see
  "Options in the source" below (tests `remark_on_end_exec_cut_at_column_72` and
  `end_exec_past_column_72_and_the_format_of_a_project`).
- Other words are not looked at, as in many
  programs a word ends in column 72 and the sequence number begins at once
  (`TIME-RECEIVEDCM1034.2` in CM103M of the COBOL 85 test suite).

### Where copybooks are looked for

A copybook whose name has no folder is looked for in one folder first, then in the copybook
paths (`-I`, or `paths` of the project), then among the built-in copybooks. Which folder comes
first depends on the dialect:

| | First folder |
| --- | --- |
| IBM, the default | The current folder of the compiler, not that of the program: in a project (`cobaltite.toml`) the folder of the project, as for `cobol.dir`, otherwise the folder Cobaltite runs in ("Copy member search order" of Enterprise COBOL 6.1 and 6.2, rlcdscopc; Programming Guide of 4.2, SC23-8529-01, pp. 283, 288 and 364: "1. In the current directory 2. In the paths you specify with the -I cob2 option 3. In the paths you specify in the SYSLIB environment variable") |
| Micro Focus | The folder of the main source program, also for a copybook which a copybook copies (HHBUCHCOMP0D; 6.6.1 "Search order" of the Compiler chapter of Server Express 4.0 SP2). With `COPYSEARCH"RM-EXPANDED"` the current folder, then the copybook paths. With `COPYSEARCH"RM"`, which `DIALECT"RM"` sets, only the current folder; a copybook which only a copybook path has is refused there, as the page does not tell whether `"RM"` looks in them (GUID-FBE3DF53) |
| GnuCOBOL | The current folder of the compiler, then `-I`, not the folder of the program, as cobc 3.2 does (see "GnuCOBOL: the first folder" below) |
| The others | The folder of the program, as before |
| `EXEC SQL INCLUDE` of Pro\*COBOL | The current folder: Pro\*COBOL "searches first in the current directory, then in the directory specified by INCLUDE" (the INCLUDE option of its guide, 8.0.5 to 26), then in the folders of INCLUDE= in their order, before the folders of copybooks ([INCLUDE](input.md#procobol-include-option)). `COPY` is that of the compiler. `EXEC SQL INCLUDE` of OpenESQL looks as `COPY` does |

**With IBM, the default dialect, and with GnuCOBOL, a copybook next to the program is found only
when Cobaltite runs from that folder, or when the folder is one of the copybook paths.**

- This changed: the folder of the program used to come first for every dialect.
- Where a copybook is missing, or a built-in one is taken, but a file of its name is next to the
  program, the message names the folders which were looked in and tells why that file is not
  taken.
- It also tells how to get it: run Cobaltite from that folder, add the folder to the copybook
  paths (`-I`), or choose a dialect which looks in the folder of the program (`--dialect`).

**GnuCOBOL: the first folder.** Cobaltite follows what cobc 3.2 does, which differs from its
guides; for GnuCOBOL that is the baseline, as for executing programs.

- cobc 3.2.0, 2026-12-19, on Linux and on Windows: run as `cobc -E -I lib main/T.cbl` from the
  folder above `main`, it did not find a copybook next to `T.cbl`, but found one in the current
  folder.
- The guides say "the folder in which the program being compiled resides": 7.1.8 of the
  OpenCOBOL 1.1 Programmers Guide; 10.1.4 "Locating Copybooks" of the GnuCOBOL Programmer's
  Guide, 3.1.

**Extensions.** For a name without one, each dialect tries these, in this order:

- GnuCOBOL: the name as it is, then the extensions which `[copybooks] extensions` of the project
  sets (those of `-ext`), then `.CPY`, `.CBL`, `.COB`, `.cpy`, `.cbl`, `.cob`; all of them in one
  folder before the next, and no other extension.
- IBM: for a word, `.cpy`, `.CPY`, `.cbl`, `.CBL`, `.cob`, `.COB`, then the name as it is, all of
  them in one folder before the next, and no other extension; a literal is the name of the file,
  with no extension tried (see "IBM: the names of copybooks" below).
- Micro Focus: those of `COPYEXT` (HRCDRHCDIR27), by default `cbl,CPY` on Windows and `,cbl,cpy`
  on UNIX.
- The others: the name as written, then any extension of copybooks.

A project which does not set `extensions` has `cpy` and `copy` as those of copybooks, but not as
`-ext`: GnuCOBOL does not take `X.copy`.

The GnuCOBOL order is that of cobc 3.2, where it differs from the guides:

- cobc 3.2.0, 2026-12-19, on Linux and on Windows: run as `cobc -E [-ext inc] -I ../lib T.cbl`
  in the folder of `T.cbl`, with copybooks there and in `../lib`.
- The guides give the same extensions in the same order, but the name as it is last: 7.1.8
  "Locating Copybooks at Compilation Time" of the OpenCOBOL 1.1 Programmers Guide; 10.1.4
  "Locating Copybooks" of the GnuCOBOL Programmer's Guide, 3.1.
- Of `-ext` they say only "Add default file extension" (2.1.8 of the GnuCOBOL 3.2 manual).
- On Linux, cobc 3.2.0 also tries `.CPY` before `.cpy`, as the guides do.

**Case of names.** GnuCOBOL, Micro Focus and IBM compare the name of a copybook with those of files by
the platform of the rules (`platform`, see [semantic-rules.md](semantic-rules.md)), not by the
computer Cobaltite runs on.

- `platform = "unix"`: the whole name in its case, the extension too. By default `COPY x` does
  not find `X.cpy`, and with Micro Focus `COPY X` does not find `X.CPY` unless `COPYEXT` lists it.
- `platform = "windows"`: without case, as the file system matches there.
- No platform: both have to give the same file, else the `COPY` is an error which names both.
- The other dialects compare names without case.

IBM in the z/OS UNIX shell says so itself: "Because UNIX is case sensitive, if your file-name is
lowercase or mixed case, you must specify it as a literal" (p. 440 of the Programming Guide of
Enterprise COBOL 6.4).

Evidence for GnuCOBOL:

- cobc 3.2.0 on Linux, 2026-12-19, `cobc -E T.cbl` with `X.cpy`, `y.cpy`, `Z.CPY` and `z.cpy` in
  its folder: `COPY x` and `COPY Y` were not found, `COPY z` took `z.cpy`.

Evidence for Micro Focus:

- COPYEXT tells to set "both upper and lower case extensions" for programs from the mainframe,
  "(UNIX only)" (HRCDRHCDIR27 of Visual COBOL 11.0), so names on UNIX match in their case.
- Its default on UNIX is `,cbl,cpy`, the lower case extensions (HRCDRHCDIR27; cyadir of Server
  Express 4.0 SP2).

**FOLD-COPY-NAME.** With Micro Focus, `FOLD-COPY-NAME"UPPER"` or `"LOWER"` converts the names of
copybooks, and of their libraries, to that case before it looks for them, whether they are written
as words or as literals; the default is `NOFOLD-COPY-NAME` (HRCDRHCDIR3G of Visual COBOL 11.0;
cyadir of Server Express 4.0 SP2).

- `FOLDCOPYNAME` without the hyphens is accepted too.
- The `DIALECT` sets of the mainframe dialects set `FOLDCOPYNAME"UPPER"`; `DIALECT"MF"` sets
  `NOFOLDCOPYNAME` (HRCDRHCDIRB0 and on; HRCDRHCDIRB7).

**IBM: the names of copybooks.** IBM looks for a copybook as in the z/OS UNIX shell: a word in upper
case, a literal as written.

- "User-defined words are folded to uppercase. Literals are not folded."
- A literal "is used directly: as a file-name, a relative path name, or an absolute path name",
  so `COPY "MyInc"` finds only the file `MyInc`.
- A word for which "an environment variable of that name is defined" names the file by its
  value, with no extension; with a library the two are put together, as `MYLIB/value`.
- Otherwise a word is "searched for under the following names, in this order": `.cpy`, `.CPY`,
  `.cbl`, `.CBL`, `.cob`, `.COB`, then the name itself. The extensions of copybooks of the project
  do not count: `COPY X` does not take `X.copy` or `X.inc`.
- Sources: the COPY statement under "Compiling in the z/OS UNIX shell", p. 440, and "text-name",
  p. 283, of the Programming Guide of Enterprise COBOL 6.4; "Copy member search order" of its
  Language Reference, which tries these names "in a z/OS UNIX directory", so in one folder before
  the next.

**Libraries.** With IBM, the library of `COPY X OF LIB` (or `IN LIB`) names folders as in the
z/OS UNIX shell, and only these are looked in. If it names none, the `COPY` is an error.

- A word is an environment variable, its name in upper case. Its value is the folder of the
  library, or several, separated as in `PATH` (`:`; `;` on Windows).
- A literal, `COPY X OF "lib"`, is the folder itself, relative to the current folder.
- The copybook paths are not looked in: they are for "COPY statements in which you have not
  coded an explicit library-name".
- An unset variable is an error: "If the environment variable is not set, an error occurs".
- Source: the COPY statement under "Compiling in the z/OS UNIX shell", p. 440, and
  "library-name", p. 283, of the Programming Guide of Enterprise COBOL 6.4.

For the other dialects the library is a folder of its name under each folder which is looked in.

## Executing programs

`cobaltite run` refuses a program with anything which is not supported. It follows the
rules of `--dialect IBM`, the default, `--dialect MF`, `--dialect GC` or `--dialect ISO:1985`, and refuses the
other dialects.

- Those of IBM and Micro Focus are from their manuals; those of GnuCOBOL are what cobc 3.2
  does with its default configuration. For the standard see ¹¹ [above](#dialects-and-versions).
- `--dialect RM` has the rules for storage of RM/COBOL, and 36 of the 63 rules for executing
  programs, from its manuals ([RM-run.toml](../crates/cobaltite-rules/rules/RM-run.toml)); the others, such as how
  many digits intermediate results keep, are not told there, so its programs are still refused, with the names of
  these rules.
- `--dialect HITACHI` and `--dialect FUJITSU` have one rule for executing programs each, `run.communication`, from
  their manuals ([HITACHI-run.toml](../crates/cobaltite-rules/rules/HITACHI-run.toml),
  [FUJITSU-run.toml](../crates/cobaltite-rules/rules/FUJITSU-run.toml)): neither has the communication module of the
  standard. Hitachi's `CD`, `SEND` and `RECEIVE` belong to OpenTP1, which is not executed. The other rules are not
  known yet, so their programs are still refused, with the names of these rules.

Where IBM and GnuCOBOL differ is listed in
[run.rs](../crates/cobaltite-rules/src/run.rs). Invalid numbers and subscripts out
of range end the program with an error for both, and so does a file of `USING` or
`GIVING` which cannot be read or written. Only if it cannot be opened, GnuCOBOL
leaves it out, and puts 16 in `SORT-RETURN`.

With `--input` the input comes from a file which describes it, see [input.md](input.md). What
that does not tell is an error. Without it, a `CALL` of a program which is not among
the given sources is one as well, unless there is `ON EXCEPTION`.

### BY VALUE and RETURNING

This is the rule `by-value`. Nothing is guessed where the manual of IBM or cobc leaves something undefined: the
program is refused, or ends with an error at the `CALL`.

| | IBM, from its Language Reference | GnuCOBOL, as cobc 3.2 does it |
| --- | --- | --- |
| `BY VALUE` | binary items, `COMP-1`, `COMP-2`, one character, also a national one, `LENGTH OF`, integers with up to 9 digits as 4 bytes, floating-point literals as `COMP-2` | any number, as an integer of 8 bytes without its decimal point: -1.25 is passed as -125. Of `COMP-3` and `DISPLAY` items only the last 4 bytes of that are used. `COMP-1` and `COMP-2` as they are. Any other item is passed `BY CONTENT` |
| The parameter | `BY VALUE` as well, with the same size and kind | `BY VALUE` as well, and `COMP-5`, which can be shorter, or the same `COMP-1` or `COMP-2` |
| Numeric literals `BY REFERENCE` or `BY CONTENT` | refused | `COMP-5` items of 4 bytes, or of 8 if they have decimals or are larger |
| `CALL ... RETURNING` | the item after `RETURNING` in the header of the other program, which needs the same description | the `RETURN-CODE` of the other program |
| `RETURNING` in the header | in programs which are called and not nested | refused: cobc gives the item no storage, and using it crashes |

For RM/COBOL (`by-value = "giving-by-reference"`, Language Reference Manual of RM/COBOL 12, pp. 189-191
and 283): there is no `BY VALUE`. `GIVING` or `RETURNING` of the `CALL` and of the header is one more argument
`BY REFERENCE`, after those of `USING`; in the header it can also be before `USING`, and its item has level 01 or 77
in the `LINKAGE SECTION`, without `REDEFINES`. If the `CALL` has fewer arguments of `USING`, the item still goes
to that of `GIVING`. If the header has no `GIVING`, the item of the `CALL` is not changed; if the `CALL` has none,
that of the header can only be the operand of `ADDRESS OF`, which is `NULL`. Tested in the interpreter and in
compiled programs (`giving-rm` in `apps/cobaltite-cli/tests/compile`); Java refuses RM/COBOL.

For Micro Focus, from its Language Reference:

- The system area has the size of an address: 4 bytes, or 8 with rules which have addresses of 8 bytes. Both
  sizes are tested in the interpreter and in compiled programs (`giving-address-mf` and `giving-address-8-mf` in
  `apps/cobaltite-cli/tests/compile`, the latter with rules which have addresses of 8 bytes).
- `BY VALUE` passes numeric literals, `ZERO` and `LENGTH OF` as `COMP-5` with a sign, of the bytes of the
  system area, without the decimal point. The parameter is a binary item of that size, of any usage and picture.
  With `SIZE` after it a numeric literal has that many bytes, from 1 to the size of the area.
- It passes binary items as `COMP-5`. The parameter has the same description but for its usage, which can be
  `BINARY`, `COMP`, `COMP-4`, `COMP-5` or `COMP-X`, and the bytes are put in its order.
- Other items and literals of up to the size of the system area are passed as they are, to a parameter with the same description.
  Alphanumeric and national literals also need fewer than 8 characters.
- Items in floating point, larger ones and parts of items are refused.
- A numeric literal which is passed `BY REFERENCE` or `BY CONTENT` is an integer of 32 bits without its
  decimal point: in `COMP-X` if it is not negative, in `COMP` if it is. The parameter has to have the same
  description. So it is with addresses of 8 bytes as well: Visual COBOL and Enterprise Developer 4.0 to 11.0 have the sentence in HRLHLHPDF804 without a condition, while the one on `BY VALUE` beside it tells 32 and 64 bits apart. Visual COBOL and Enterprise Developer 3.0, Net Express 3.0 to 4.0, Server Express 2.0 and Object COBOL 4.1 have no numeric literals there at all.
- NetCOBOL has no numeric literal among the arguments of `CALL` (6.4.6 of its Language Reference, syntax
  rule 8, in V11.0 to V12.2; the same rule in the COBOL文法書 of V10.2, p. 262, and V10.5, p. 264), so it is refused there. COBOL2002 passes a numeric constant
  as 4 bytes in binary `BY VALUE` and `BY CONTENT` and takes none `BY REFERENCE` (25.4.5 of the 拡張仕様編, 17.1.3 of
  the 使用の手引 手引編); `BY CONTENT` it is compared with the parameter ([below](#constants-as-arguments-of-call-in-cobol2002)).
- `GOBACK` and `EXIT PROGRAM` can have `GIVING` or `RETURNING` with an integer, an item with the size of the
  system area, or `ADDRESS OF` an item. Its value goes to the system area, and the program's own `RETURN-CODE` stays
  as it was. Without the phrase the system area gets `RETURN-CODE`, as a `MOVE` to `COMP-5` of its size would put it
  there. A smaller item is refused: EXIT and STOP (HRLHLHPDF907, HRLHLHPDFC06) want an item with the character positions which the area needs, in Visual COBOL and Enterprise Developer 3.0 to 11.0 and in Net Express 3.0 to 4.0 and Server Express 2.0; that the value can be smaller than the area (HRLHLHPDF804) does not tell what the rest of the area then has.
- `CALL ... GIVING` (or `RETURNING`, with or without `INTO`) needs an item with the size of the system area if the
  other program has no `RETURNING` in its header, and gets the bytes of the area. Without `GIVING`, `RETURN-CODE`
  gets the area as a `MOVE` of `COMP-5` of its size. When the program comes back, the item
  needs the type and usage of what it gave back: `COMP-5` for an integer or `RETURN-CODE`, `USAGE POINTER`
  for `ADDRESS OF`, else those of the item after `GIVING`. Of numbers only the usage counts. Otherwise the run
  stops with an error. `COMP-5` and `COMP-X` are told apart by the order of their bytes, so not on a machine with the highest byte first. An item which is not a number is refused: HRLHLHPDF804 has it take the type of what is given back, but the page on programs of RM/COBOL without `DIALECT"RM"` (GUID-DE0AF376 of Visual COBOL 8.0) says that it has to be a number, and no other page here tells more. With a program which has `RETURNING` it is as for IBM.
- `CALL ... GIVING ADDRESS OF` sets the address of a record of the `LINKAGE SECTION` to what is in the
  system area, which has to be an address.
- The Java translation gives back and gets all of this through the system area, except that `RETURN-CODE` from
  what is not an integer, such as an alphanumeric item after `GIVING`, is refused.

With `RETURNING`, `RETURN-CODE` is not changed by the `CALL`. What the other program returns is `LOW-VALUES` until
that sets it, as the manual of IBM leaves it undefined. Using a parameter which is `OMITTED` is an error; asking
for it with `IF X OMITTED` is not supported, and neither are `SIZE` and `UNSIGNED` in a `CALL`.

`SORT` always keeps the order of records and of occurrences which have the same
keys. cobc 3.2 does not do so for tables, even with `DUPLICATES`. If two `SORT`s of a program use
the same work file, and only the second one has a `COLLATING SEQUENCE`, cobc uses that for both.

A literal which goes on on the next line has all spaces up to column 72, also if the file does not
have them because an editor has removed them. In the format VARIABLE it is column 250, as with cobc 3.2; text after it is no program text, which GC ignores and the other dialects refuse ([input.md](input.md#the-encoding-of-the-source)).
`REPLACING` and `REPLACE` find the words of debugging lines as if the `D` were not there, by the manual of
IBM, and for all other dialects but GnuCOBOL: for cobc 3.2 these lines are comments. `cobaltite run`
and `java` execute them if the program is `WITH DEBUGGING MODE`. With cobc that clause is also for all
programs which come after it in the file.
In the text which `REPLACING` and `REPLACE` compare, a hyphen is no separator, by the standard (4.2.1, Separators) and the
Language Reference of Micro Focus: `==AB1234==` does not match in `AB1234-NAME`. Parentheses and colons are separators,
so pseudo-text such as `==(TAG)==` matches in `(TAG)-WEEK`, as in the example of Micro Focus for partial words.
IBM says the same: "parenthesis can also be used as delimiters, as in (TAG)" (Enterprise COBOL 6.4 Language Reference,
SC27-8713-03, pp. 693-694), so `(TAG)-ERR-NO` with `REPLACING ==(TAG)== BY ==X==` is `X-ERR-NO` under the IBM dialect
(test `ibm_replaces_parts_of_words_in_parentheses_lr_6_4_p_694`).
Library text can have a placeholder in colons, as `:TAG:` in `:TAG:-NAME`, for partial word replacement
(HRLHLHCOMP02 of Visual COBOL 11.0, "The COPY Statement"): it is part of the word, also in the name of a
paragraph (`:TAG:-SQL-ERROR-00.`), and where it stands alone (`:CLAUSES:`) it is taken as text which
REPLACING puts there (tests `placeholder_paragraph_names` and `issue_66_and_54_replacing` in
crates/cobaltite-parser/tests/issues.rs).

`REPLACING` and `REPLACE` match text character for character, and two codes of one character are two characters (T0281).
- Example: ≒ at X'8790' (NEC row 13) and at X'81E0' (JIS X 0208) of Shift_JIS, or 纊 at X'ED40' and X'FA5C'. Decoding gives one character of Unicode for each pair, so the reader keeps the code of each such character, and pseudo-text, words and literals with it in one code do not match library text with the other, also with `LEADING` and `TRAILING`.
- Micro Focus: COPY (HRLHLHCOMP02) and REPLACE (HRLHLHCOMP03) match "if, and only if, ... equal, character for character"; two representations of a character are not taken as equivalent (HRLHLHDBCS01S007). IBM Enterprise COBOL 6.4 Language Reference p.702 says the same. The search is in [evidence.md](evidence.md#two-code-characters).
- Text which is not read from a file (an editor) has only the character of Unicode, and files read in different encodings have codes which cannot be compared: there the text decides.
- Tests: crates/cobaltite-parser/tests/two_codes.rs.

User-defined names and comparisons of literals tell the two codes apart too (T0281).
- Names: data-names, condition-names, file names, paragraph and section names which differ only in the code of such a character are two names; a reference finds the definition written in its codes, and a qualifier (`OF`, `IN`) the group, file or section written in its codes. One whose codes no definition has is not defined, and the message says that a name of the same characters is, in other codes (HRLHLHDBCS01S007).
- Literals keep the code of the source (T0276), so relation conditions, `88 VALUE ... THRU`, and `EVALUATE` compare the bytes: DBCS literals `G"..."` by the binary value of their codes (HRLHLHDBCS0ZU902), alphanumeric ones by the native collating sequence (HRLHLHPDF60C). A DBCS literal with such a character is a DBCS literal in either code.
- National literals with such a character are refused: the table which converts them is not named (HRLHLHCLANU014F003; test `national_literals_with_two_code_characters_refused_hrlhlhclanu014f003`).
- Tests: crates/cobaltite-interp/tests/two_code_comparisons.rs.

Sections with `USE FOR DEBUGGING` are only performed with `--debugging`, as with `COB_SET_DEBUG=1` for
GnuCOBOL and the run-time option `DEBUG` for IBM. `cobaltite java` leaves them out, as there is no such switch for Java. What `DEBUG-ITEM` has is the rule `debug-item`. The
manual of IBM does not say how `DEBUG-LINE` has the line, nor how long `DEBUG-CONTENTS` is. We put the
line there with zeros in front, and 30 characters are in `DEBUG-CONTENTS`. In these cases we do not do what
cobc 3.2 does, as it must be a mistake:

- `LENGTH OF DEBUG-ITEM` is always 86 with cobc, also if `DEBUG-CONTENTS` is longer for an item.
- `DEBUG-SUB-1` to `DEBUG-SUB-3` and the qualifiers in `DEBUG-NAME` are there for the items in `PERFORM` as
  well. cobc leaves them out, or has subscripts of an earlier statement. Where there are none, they
  are spaces, which `DISPLAY` shows as such.
- If a section performs a paragraph outside of the sections for debugging, `DEBUG-LINE` is still the line
  of the statement itself the next time. With cobc it is one in that paragraph.
- `ON SIZE ERROR` and other phrases go by the statement itself. With cobc an error in the section for debugging
  counts for them.
- The statements in an `INVALID KEY` phrase of `WRITE` and `DELETE` count as everywhere else.

`DEBUG-SUB-1` and `DEBUG-CONTENTS` are taken after the statement. If it changes its own subscript so that this is
not in the table any more, as `MOVE T (I) TO I` can, this ends the program with an error.

Characters are in ASCII, also for IBM. So the order without a `COLLATING SEQUENCE` is that of ASCII,
and numbers in an `ALPHABET` clause are those of ASCII characters.

National items (`USAGE NATIONAL`, `N"…"`, `NX"…"`, `GROUP-USAGE NATIONAL`) are executed only by the rules
of IBM, in UTF-16 with the first byte first, as its manuals say. Other characters are taken for UTF-8 when they are
converted to national ones, and become UTF-8 again: ASCII and literals of a source in UTF-8 are that already.
So one character can take several bytes of an alphanumeric item, where an EBCDIC code page has one.

- Text which is not valid UTF-8, and half of a surrogate pair, ends the program with an error, or is refused if it is
  a literal. On the mainframe there are substitution characters, which depend on the code page.
- `NATIONAL-OF` and `DISPLAY-OF` have as second argument only 1208, which is UTF-8.
- `DISPLAY` writes national characters as they are, in UTF-16. Only `UPON CONSOLE` converts them, as in the
  manuals. `ACCEPT` does so `FROM CONSOLE`, and is refused from other devices.
- Without `NSYMBOL` in the source, `PIC N` without a `USAGE` is national for IBM, which has `NSYMBOL(NATIONAL)` as
  its default. For Micro Focus it is DBCS, as `NSYMBOL"DBCS"` is the default there (Visual COBOL 8.0, HRCDRHCDIR8A),
  and so are `N"…"` literals.
- `HIGH-VALUE` is `NX"FFFF"`. It and `LOW-VALUE` are refused with national characters in a program with a
  `PROGRAM COLLATING SEQUENCE`. That has no effect on comparing national characters.

Refused are `ORD`, `SUBSTITUTE`, `CONCATENATE`, `STORED-CHAR-LENGTH`, `HEX-TO-CHAR` and `BIT-TO-CHAR` with national characters, national items in `LINE SEQUENTIAL` files and in reports,
and `STRING`, `UNSTRING` and `INSPECT` with national numbers which have a sign. Of items with
`USAGE DISPLAY-1` the code page is not known. So they can only be moved to others which are not longer, compared if
they have the same length, and used in groups, files and `CALL`; `VALUE`, `DISPLAY`, spaces and literals such as
`G"…"` are refused. Items with `PIC U` are refused too.

For GnuCOBOL all of these are refused: cobc 3.2 warns that its national items are not finished, and puts
characters of one byte into them in a `MOVE` from other items, but of two bytes from `N"…"`.

#### National and DBCS items of other dialects

The manuals of NetCOBOL and COBOL2002 tell which encoding national items take: a compiler option chooses Shift_JIS or UTF-16 (UTF-32 for NetCOBOL), so a program does not tell it by itself. Cobaltite executes none of them: `cobaltite run` refuses the programs of NetCOBOL and COBOL2002 as a whole (`FUJITSU-run.toml`, `HITACHI-run.toml`), and ACUCOBOL-GT, RM/COBOL and the standard of 1985 have no national items. The search is in [evidence.md](evidence.md#national-items-of-other-dialects).

Where a program of these dialects gets as far as its national or DBCS items, because a rule file fills in the rules for executing programs, the refusal says which rule of the dialect is missing (`crates/cobaltite-ir/src/national.rs`, tests in `crates/cobaltite-interp/tests/national.rs`):

- NetCOBOL: the clause `ENCODING` or the option `ENCODE`, and the platform of its default; the rules of Cobaltite have neither.
- COBOL2002: the option `-UniObjGen` (and `-UniEndian`); without it only an example tells the national space.
- ILE COBOL (syntax `ILE`): the options `NTLCCSID`, `NATIONAL` and `NTLPADCHAR`; Cobaltite has no rules of ILE COBOL.
- ACUCOBOL-GT (syntax `ACU`), RM/COBOL 12 and the standard of 1985: they have no national or DBCS items, with the pages below. The standards of 2002 on leave the encoding to the implementor.

NetCOBOL (Fujitsu):

- `PIC N` is a national item of `USAGE DISPLAY` only; there is no `USAGE NATIONAL` (Language Reference 12.2, 5.4.9, p. 167). Literals are `N"…"`, `NC"…"` and `NX"…"` (1.2.3.4, pp. 13–14).
- The clause `ENCODING` gives an item SJIS (2 bytes a character), UTF16 (2) or UTF32 (4), little- or big-endian (5.4.4, pp. 159–160; ALPHABET, 4.2.3.4, p. 96).
- Without it the compiler option `ENCODE` decides. Its default is ENCODE(SJIS,SJIS) on Windows, so national items are Shift_JIS (User's Guide V13.0 Windows, 6.2.3, p. 67), and ENCODE(UTF8,UTF16,LE) on Linux(64), so they are UTF-16LE (User's Guide V12.2 Linux(64), 6.2.3, p. 60). The byte order follows the system unless the option names it (A.3.14, p. 690); before V11 the option RCS chose (A.3.42, p. 704).
- The national space is NX"8140" in Shift_JIS, NX"3000" or NX"00003000" in Unicode, NX"A1A1" in EUC and NX"4040" in EBCDIC-JEF (User's Guide V13.0, M.4.1, p. 958). With NSPCOMP(ASP) it compares equal to two single-byte spaces, four for UTF-32 (A.3.36, p. 701).
- Items of two encodings are neither compared nor moved; `MOVE CONV` converts (User's Guide V13.0, 6.3.1 and 6.3.2, pp. 71–72; Language Reference 12.2, 6.3.4, p. 259).

COBOL2002 (Hitachi):

- `PIC N` is a Japanese item (日本語項目) of implicit `USAGE NATIONAL`, 2 bytes a character (言語 拡張仕様編 04-70, 1.6.4 and 1.6.5, pp. 42–44).
- Shift_JIS by default. With the compiler option `-UniObjGen` it is UTF-16, big-endian on AIX and little-endian on Linux unless `-UniEndian` says otherwise (1.2, p. 30; 使用の手引 手引編 3021-3-602-50, 27.1.1 and table 27-2, pp. 621–627). Linux needs `-UniObjGen`; at run time `CBLLANG=UNICODE` and `CBLUNIENDIAN` must agree with it (table 27-3, p. 629).
- With `-UniObjGen` the national `SPACE` is U+3000 and `ZERO` U+FF10 (1.2.1 and table 1-1, pp. 30–33).
- ◐ Without it, only an example tells the space: in 24.3.5 (pp. 467–468) `PIC N(2) VALUE SPACE` holds four X'20', and moves and comparisons pad with X'20'; with `-JPN,V3JPNSpace` all three take X'8140'. No page gives the encoding of `PIC N` in the EUC environment of AIX (25.5.1 names only functions).

The others:

- ILE COBOL (IBM i 7.3), which has no rules of its own in Cobaltite: `USAGE NATIONAL` is UCS-2, CCSID 13488 unless `NTLCCSID` names another such as 1200 (Language Reference, pp. 7–8 and 10–11). `PIC N` is DBCS (`DISPLAY-1`) unless the PROCESS option `NATIONAL` is given, and `N"…"` is national only with `NATIONALPICNLIT` (pp. 11 and 34). `SPACE` is NX"0020", but comparisons pad with NX"3000" by default, which `NTLPADCHAR` changes (pp. 34 and 240).
- ACUCOBOL-GT 8.1.3: no national items. A PICTURE gives one of five categories, none national (Reference Manual, p. 5-52); `NATIONAL` and `NATIONAL-EDITED` are only reserved words (Appendices, pp. B-10–B-11). Double-byte characters are in alphanumeric items; CODE_SYSTEM tells `ACCEPT` and `DISPLAY` their code system (SJC, EUC, BIG5, KSC, GB, DBC; p. H-44), and `LC_ALL` the locale on Windows (p. H-107). extend 10.1 adds COBOL_CHARACTER_SET (OEM, ANSI, UTF-8 or a code page) for all data of a program (release notes, ECN-4363).
- RM/COBOL 12: no national items: five categories (Language Reference, p. 124) and no `USAGE NATIONAL` (p. 140). DBCS characters exist only on the terminal under UNIX, by `TERM-ATTR DBCS-CHARACTERS`, with no lead bytes by default (User's Guide, p. 374).
- ISO 2002 and 2014: the national coded character set and its encoding are the implementor's; every character has the same number of bytes, not fewer than an alphanumeric one (FCD 1989:2001 and CD 1.2 of 2009, 8.1.1). A program of the standard alone has no encoding for national items.

`PIC U` and the code page of DBCS items of IBM:

- `PIC U` is in Enterprise COBOL 6.4 and in Micro Focus from Visual COBOL and Enterprise Developer 6.0 on (see [Micro Focus](#utf-8-items-of-micro-focus)) among the manuals in `reference/`. For IBM it is always UTF-8, CCSID 1208, whatever CODEPAGE says (Language Reference 6.4, pp. 7–8; Programming Guide 6.4, p. 353). None of the dialects above has it.
- `PIC U` items and `U"…"` literals of IBM are refused with these pages: the runtime has none of the three forms, `PIC U(n)` with 4 bytes a character padded with UTF-8 blanks (p. 176), `BYTE-LENGTH` (p. 207) and `DYNAMIC LENGTH` (p. 195), nor their moves, comparisons and functions. Dialects other than IBM and Micro Focus refuse them as items which only those two have.
- DBCS items (`USAGE DISPLAY-1`) of IBM are in the DBCS part of the CODEPAGE CCSID, which has to be one of the mixed EBCDIC code pages of table 47: 930, 939, 1390, 1399, 5026, 5035, 933, 1364, 935, 1388 or 937. The default, 1140, has no DBCS part (Programming Guide 6.4, pp. 353–354). As Cobaltite runs IBM programs in ASCII, the refusals of DBCS items above stay.

#### National and DBCS items of Micro Focus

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

UTF-8 items of Micro Focus (`PIC U`, `U"…"`, `UX"…"`) are refused at every level: below level 21 as not in that version, from it because the runtime does not have their rules yet. They are not items of IBM alone ([evidence.md](evidence.md#mf-pic-u)).

| Level | What the manuals say | What Cobaltite does |
| --- | --- | --- |
| up to 20 (5.0 and older; COBOL Server 2.3J is 18) | no `PIC U`, `BYTE-LENGTH` or UTF-8 literals in the Language References of 3.0 to 5.0 | refused as not in that version: Micro Focus has them from 6.0, level `MF"21"` (HRLHLHPDF40G, HRCDRHCDIR4E) |
| 21 (6.0, 7.0) and later, `MF` alone | `PIC U`, `BYTE-LENGTH`, `U"…"`, `UX"…"`, `GROUP-USAGE UTF-8` (What's New of 6.0, GUID-60E2DD1E; PICTURE, HRLHLHPDF40G; levels, HRCDRHCDIR4E) | refused, with the rules below and "not executed yet" |
| 22 (8.0) and later | the directive `DISPLAY-PICU` (GUID-44E3F22D, GUID-D7ABC936) | taken without effect, see [the directives](#which-options-change-what-programs-do) |

- The rules which the runtime would need, each named in the refusal: 4 bytes a character, padded with x'20' and cut on a character boundary (UTF-8 data, GUID-ED574236); `BYTE-LENGTH n` exactly n bytes (HRLHLHPDF40G); `VALUE` converts alphanumeric literals (HRLHLHPDF40R); `U` and `UX` literals checked as UTF-8 (GUID-03D75585); `MOVE` converts other senders to UTF-8 (HRLHLHPDFA02); a comparison pads with UTF-8 blanks and ignores the collating sequence (HRLHLHPDF60C); `GROUP-USAGE UTF-8` holds only `BYTE-LENGTH` items (HRLHLHPDF40V); `LENGTH` counts characters (HRLHLHPDF70O); `DISPLAY-PICU` converts them for display (GUID-D7ABC936).
- Tests: `micro_focus_utf8_items_from_level_21_are_refused_with_their_pages` and `micro_focus_utf8_items_below_level_21_are_refused_as_not_in_the_version` (`crates/cobaltite-interp/tests/national.rs`).

With the directive `DBCS`, the chapter "DBCS Support" of the Language Reference applies (HRLHLHDBCS01), and
its items are supported: `PIC N` without `USAGE`, which is DBCS with `NSYMBOL"DBCS"`, the default
(HRCDRHCDIR8A), or with `USAGE DISPLAY-1`, `PIC G`, and `N"…"` and `G"…"` literals (HRLHLHDBCS0T, HRLHLHDBCS0W).

Which level of `DBCS` applies:

- `DBCS"3"` allows all of them, `DBCS"2"` only `PIC G` and G literals (HRCDRHCDIR2I).
- The program gives the level,
  or the default does, which is `DBCS"3"` on Windows and `NODBCS` on UNIX (HRCDRHCDIR2I). So the rules must tell
  the `platform` (see semantic-rules.md); without it these items are refused.
- On UNIX they are refused unless the
  program gives `DBCS` or `NODBCS`, as the default dialect, `DIALECT"MF"`, sets `DBCS"3"` (HRCDRHCDIR2P,
  HRCDRHCDIRB7), against that page.
- `SAA`, `VSC2"2"`, `VSC2"3"` and `MF"7"` set `DBCS"2"`; `COBOL370`, `MF"8"` and
  higher, and `XOPEN` set `DBCS"3"` (HRCDRHCDIR2I).

Characters and spaces:

- The characters are in the code page of the source, which
  `--encoding` gives, Shift_JIS or EUC-JP; without it these items are refused.
- The columns of fixed and variable format count bytes of that code page, so an EUC katakana of half width takes
  two (FLAGEUC, message 1092, HRCDRHCDIRCH; HRLHLHINTR01U999); IBM and GC too ([input.md](input.md#the-encoding-of-the-source)).
- With `DBSPACE`, the default above
  `MF"7"`, the DBCS space is X'8140' in Shift JIS and X'A1A1' in EUC (HRLHLHEDBC0N); with `NODBSPACE` it is x"2020"
  (HRCDRHCDIR2J).
- `DBSPACE"MIXED"` is accepted (since T0228). It is a form of `DBSPACE`, so the DBCS space and the padding are those of `DBSPACE`; its own rules are for comparisons with `SPACE` (HRCDRHCDIR2J).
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
  ([evidence](evidence.md#mf-dbcs-strictness)):
  - With `NODBSPACE` a DBCS space is two single-byte spaces, x"2020" (HRCDRHCDIR2J), so the DBCS spaces of
    HRLHLHDBCS16 and the single-byte spaces of Mixed Data Items are the same bytes.
  - With `DBSPACE`, the default above `MF"7"`, it is refused: the pages conflict (DBCS spaces in HRLHLHDBCS16,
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
- `LENGTH` and `BYTE-LENGTH` take DBCS literals (HRLHLHDBCS01S014) and items, in bytes, as for items of
  any class but national (HRLHLHPDF70O); IBM excludes DBCS items from `LENGTH` (p. 583 of its Language Reference of 6.4).
- Other functions do not take DBCS literals, as their pages do not tell whether they take the characters by one byte or
  by two, as `REVERSE` and `UPPER-CASE` would have to (tests in `micro_focus_dbcs.rs`).

The directive `NCHAR"2"` (also `NCHAR` and `JAPANESE` without a value) is accepted since 2026-12-22. A `MOVE` from an alphanumeric item to an NCHAR item runs too: it stops the program only at a character of one byte other than a space, as no manual of any edition has the table of "equivalent double-byte characters" ([evidence.md](evidence.md)).

- A picture of `N`, also with `B`, `/` or `0` (NCHAR-EDITED) and without a `USAGE`, and `USAGE NCHAR` or `JAPANESE` with such a picture, make items of class NCHAR, two bytes a character, in the code page of the source (Shift JIS or EUC); `SYNCHRONIZED` is ignored and `BLANK WHEN ZERO` refused (HRCDRHCDIR4J, HRCDRHCDIR8V, HRLHLHEDBC0O). Without the directive, `USAGE NCHAR` is refused, as the directive turns these extensions on (HRLHLHEDBC01).
- "NCHAR and DBCS are mutually exclusive directives" (HRCDRHCDIR4J): `DBCS` given with `NCHAR` is refused in either order (`NODBCS` is not), and so are `PIC G` and G literals. The `DBCS"3"` which the default `LANGLEVEL"24"` sets at once (HRCDRHCDIR4E) is no `DBCS` of the program, so `NCHAR"2"` alone runs on Windows too.
- `NCHAR"2"` sets `DBSPACE`, so the DBCS space is X"8140" in Shift JIS and X"A1A1" in EUC (HRCDRHCDIR2J, HRLHLHEDBC0N); `NODBSPACE` after it sets x"2020" again, by the order of the directives.
- The code set is that of the locale. With a UTF-8 locale a DBCS space comes out as a space of one byte (Rocket white paper MFWPV3-2402-00MFB, p. 4), and no page tells what class NCHAR then is: an encoding other than Shift JIS or EUC is refused.
- Executed: SBCS spaces in items without `VALUE` (lhedbc01.htm "Spaces"); N literals and `SPACE` in `VALUE` (HRLHLHEDBC0P); `SPACE` and `INITIALIZE` without `REPLACING`, which give DBCS spaces (lhedbc01.htm of Net Express 5.1 WP1).
- `INITIALIZE ... REPLACING NCHAR` or `JAPANESE` initializes the items of the category NCHAR, and only them, as `MOVE` does: an N literal or `SPACE` padded with DBCS spaces, an alphanumeric literal or item converted by the table below. The two together, or with `DBCS` or `NATIONAL`, are an error by the syntax rule of the page (HRLHLHEDBC0W; additional-topics-49.htm of COBOL 3.2); `NATIONAL-EDITED` may be there too and names no NCHAR item. `ZERO`, `QUOTE`, `HIGH-VALUE` and numbers after `BY` are refused as `MOVE` refuses them, and both categories without the directive `NCHAR`, which turns the extension on (HRLHLHEDBC01). Test `nchar2_initialize_replacing_nchar_hrlhlhedbc0w`.
- The class test `JAPANESE` and the categories `NCHAR` and `JAPANESE` of `INITIALIZE` are syntax from level 10 (`MF:10`): the NCHAR chapter of the Additional Topics of COBOL 3.2 has them (additional-topics-49.htm, as HP printed it for MPE/iX 5.0), and so have Net Express 5.0 (lhedbc0u.htm, lhedbc0w.htm) and Enterprise Developer 2.1 (HRLHLHEDBC0U, HRLHLHEDBC0W). `DBCS` and `KANJI` stay from level 19. Test `nchar_extension_of_cobol_3_2_additional_topics_49`.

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
- Comparisons take the bytes, the shorter of two NCHAR operands padded with DBCS spaces; a group of another length is refused, as the page pads only DBCS operands (HRLHLHEDBC0T). `STRING`, `UNSTRING` and `INSPECT` refuse mixed operands (HRLHLHEDBC0X, HRLHLHEDBC10, HRLHLHEDBC11).

What stays refused, each with the pages that leave it open:

- A quoted literal of DBCS characters only in `VALUE`, and `ZERO`, `HIGH-VALUE`, `LOW-VALUE` or `QUOTE` in `VALUE` or `MOVE`. Net Express 5.1 WP1 makes them NCHAR literals (lhedbc01.htm "NCHAR Literals", "Figurative Constants", with values), but Visual COBOL takes the literals of the NCHAR chapter from the DBCS chapter (HRLHLHEDBC01S010), where a quoted literal is alphanumeric (HRLHLHDBCS01S015) and only `SPACE` is a DBCS literal (HRLHLHDBCS01U777). An alphanumeric literal in `VALUE` is an error (HRLHLHEDBC0P).
- `IS JAPANESE`: no page tells which pairs of bytes are valid double-byte characters, and Net Express 5.1 WP1 counts an item of spaces only while Visual COBOL does not (lhedbc0u.htm, HRLHLHEDBC0U).
- `ACCEPT` format 1, which does not convert, but whose padding no page tells (HRLHLHEDBC0V); `ACCEPT` on the screen, which converts characters of one byte by the same missing table (HRLHLHEDBC0V formats 4 and 5), also into a group holding NCHAR items typed as one field (block mode, `MS`).
- `INITIALIZE ... REPLACING DBCS`, `NATIONAL` or `NATIONAL-EDITED`, as NCHAR items are of the category NCHAR (HRLHLHEDBC0W).
- `NCHAR"1"`, whose rules no page describes beyond the expansion of spaces (HRCDRHCDIR4J).

Records which hold items of `USAGE NCHAR` or `JAPANESE` are laid out without the directive too, two bytes for each `N`, `B`, `/` and `0` of the picture (HRLHLHEDBC0N, HRLHLHEDBC0O of Visual COBOL and Enterprise Developer 3.0 to 11.0), and can be moved and written as a whole.

The table of "equivalent double-byte characters" was looked for in the Japanese manuals of Visual COBOL and Enterprise Developer 3.0 to 11.0, Net Express
3.0 to 4.0, Server Express 1.0 to 5.0 and Object COBOL 4.1, and again in 2026-12 ([evidence.md](evidence.md)).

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
are zero, and `EXTERNAL` and file records are `LOW-VALUES`. Whether Micro Focus itself does the same
is not known. An item of level 01 or 77 which redefines another one, and has `SIGN SEPARATE`, is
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

For Micro Focus the same goes by the level of `MFLEVEL` in `syntax` (`syntax = "MF:21"`), with the
functions of its Language References (`OF_MF` in `crates/cobaltite-ir/src/functions.rs`). The level, as the version of IBM, is that of `--dialect` when it has one, as `--dialect MF:12`, also with `--rules`, and otherwise that of `syntax`; the options in the source take it too (`FLAGCD`).
A level has the functions of all its products. Names which no level has, such as `CONCATENATE`, are refused as for IBM.

What each level has:

- Net Express 3.0,
  3.1 and 4.0, Server Express 2.0 and Visual COBOL and Enterprise Developer 3.0 and 4.0 (levels 11 to 19)
  have the same 56 functions (`lrpdf7.htm`, `HRLHLHPDF795`).
- 2.2 Update 2 and 2.3 (level 18) add `ULENGTH`, `UPOS`, `USUBSTR`, `USUPPLEMENTARY`, `UVALID` and `UWIDTH` for alphabetic and alphanumeric arguments of UTF-8 text (ULENGTH, GUID-B1074B5A, of ED22U2; it answers 404 for ED21, ED22 and ED22U1). Their table HRLHLHPDF795 does not list them, but the pages are there, so 3.0 to 5.0 (19, 20) have them too; 6.0 adds national and UTF-8 arguments (GUID-60E2DD1E). They are refused as not executed yet, with this page ([evidence.md](evidence.md#mf-pic-u)); below level 18 as functions which the level does not have.
- 6.0 (21) adds `BIT-OF`, `BIT-TO-CHAR`, `BYTE-LENGTH`, `HEX-OF`,
  `HEX-TO-CHAR`, `NUMVAL-F`, `TEST-NUMVAL`, `TEST-NUMVAL-C`, `TEST-NUMVAL-F`, `TRIM`, and `BOOLEAN-OF-INTEGER` and
  `INTEGER-OF-BOOLEAN`, which have pages but no line in the table.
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
- Levels 13 to 15 (Net Express 5.1 WS2 to 6.0 SP1, Visual COBOL R1, HRCDRHCDIR4E) are taken to have the 56 of the
  levels before and after them, as no list of their functions was found. A function which came after level 12, as
  `TRIM`, is refused at these levels as one whose presence is not known, not as one which they do not have.
  - The help of Studio Enterprise Edition 6.0 SP1 for UNIX, cut by the archive, fits this: its directory names 56
    function pages with the codes of Enterprise Developer 2.1, and the 23 pages still whole (ABS to INTEGER-PART) have
    their names. Its function table (`HRLHLHPDF795`) is lost, and its page of MFLEVEL lists levels up to 12 only.
  - Search record: [evidence.md](evidence.md#mf-functions-13-15).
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

Search record before this book was found: [evidence.md](evidence.md#mf-functions-level-9).

The other dialects take the functions of their manuals in the same way (`functions_of` in `crates/cobaltite-ir/src/functions.rs`), by the name in `syntax` and, for ISO, its version; another name is refused, as a function of the user where the dialect has those (ISO from 2002, GnuCOBOL), else as a function which the dialect does not have.

The 42 functions of the amendment of 1989 to COBOL 85 (ISO 1989:1985/Amd 1) are the 76 of the Final Committee Draft of COBOL 2002 (15.6 to 15.81 of `iso/iso-iec-fcd-1989-2001.pdf`) but the 34 which its Annex D, item 77, names as new; COBOL 85 itself has none (FIPS PUB 21-2). By dialect (searched on 2026-12-17):

| Dialect | Functions | Source |
| --- | --- | --- |
| `ISO:1985` | the 42 | the amendment, which the grammar takes as part of COBOL 85; its 42 are taken from Annex D of the Final Committee Draft of 2001, a draft, as the amendment itself is not here: its sample (`iso/iso-1989-1985-amd-1-1992-sample.pdf`) ends before the functions, and FIPS PUB 21-4 names the module but not its functions (2026-12-18) |
| `ISO:2002` | 76: the 42 and the 34 of Annex D, item 77 | Final Committee Draft of 2001, clause 15 |
| `ISO:2014` | 87: those and 11 more, `TRIM` among them | Committee Draft 1.2 of 2009, clause 15 and Annex D.2, item 4 (p. 855) |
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

Search record for 標準仕様編 and the names of functions: [evidence.md](evidence.md#hitachi-functions).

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

Refused as well: a currency string with characters not in ASCII, in which numbers are edited here, and the Java backend, whose editing has the symbol for itself (the test `currency_signs` in cobaltite-interp).

Where the sign of the argument of `NUMVAL-F` and `TEST-NUMVAL-F` can be, the rule `run.numval-f-sign` decides. For IBM and Micro Focus it is `"before"`: their pages draw the sign only before the number (p. 609 of SC27-8713-03; GUID-5166B535 and GUID-65449310), so `1.5-` and `12CR` are not numbers there, and `TEST-NUMVAL-F` gives the position of the sign. For GnuCOBOL it is `"before-or-after"`, measured with cobc 3.2 (`PROBE63`, with `-std=default`, `ibm` and `mf`): without an exponent the sign can come after the number, also as `CR` or `DB`, as for `NUMVAL`. The COBOL 85 standard has no `NUMVAL-F`; `ISO1985` has `"before"`, as IBM.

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
at once, as with cobc 3.2, and so it does with a [description of the input](input.md) which does not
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
It is refused for relative files, as cobc 3.2 reads wrong records there.

What locks do is only seen by another program which has the same file open. `cobaltite run` does not keep others
out, and does not notice their locks: `LOCK MODE`, `SHARING`, `RETRY`, the phrases for locks and `UNLOCK` are
accepted for GnuCOBOL, and do nothing. Within one program cobc 3.2 does not show an effect either. `ALLOWING`,
`MASS-UPDATE` and `FOR LOCK` are refused, as are locks for the other dialects. Micro Focus
has `UNLOCK`, and under `MS` `LOCKING`, which do nothing either (see the directives of Micro Focus).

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
  of 1983 to Enterprise COBOL 6.4. The search is in [evidence.md](evidence.md#ibm-rest-of-area), and
  the error message names it.
- Programs which use these bytes stay refused: the user decided so on 2026-12-22 (ANSI X3.23-1985 READ
  general rule 13; ISO/IEC FCD 1989:2001 B.2 item 39; CD 2009 A.2 item 42). None of the 14 NIST programs
  concerned lets the bytes decide a PASS or FAIL; 12 stay refused, and RL207A and RL209A run by the
  `MOVE` rule below ([evidence.md](evidence.md#ibm-rest-of-area) has the table).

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
  - `RELEASE ... FROM` is a `MOVE` and then the `RELEASE` ("RELEASE statement", p. 430). As a program
    with `SORT` carries no marks, that `MOVE` uses its sending item. `RELEASE` changes nothing else in
    storage, so the marks stay after it.
  - Java follows this in these statements only; in others the sending item is checked as used.
- That can only be told while all which changes the memory is seen. `ACCEPT` puts its value into the
  whole of its item, so it forgets only the marks of that item.
  - `STRING` changes only the part of its item which it fills ("STRING statement", p. 461), `INSPECT`
    only some characters, and what `UNSTRING` changes is not followed either. So all that these use is
    checked, their receiving items too, and then all marks are forgotten, as at `INVOKE`, `EXEC CICS`
    and the like.
  - A program with such a statement does not carry marks with `MOVE`: there a `MOVE` of undefined bytes
    is the error, as the use of undefined bytes stays refused.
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
- A statement which is not followed and does not tell what it changes forgets only the marks of its
  program's own storage, which only that program marks. So `STRING` in a program called leaves the
  undefined bytes of its caller's record undefined.
- A `CALL` uses its arguments, and passing undefined bytes is the error, at the `CALL`.
  - Evidence: `BY REFERENCE` the item "occupies the same storage area as the data item in the called
    program", and `BY CONTENT` the program called gets its value ("CALL statement", pp. 320 and 321).
    No program called checks what its `LINKAGE` items have, so it cannot carry the marks.
  - The program called can reach more, and the whole record is used then: `BY REFERENCE` the rest of
    the record of an argument, also through its address, as `ADDRESS OF` is never of a record area
    ("ADDRESS OF", p. 19); and the records of `GLOBAL` files, which a contained program uses as its own.
    So passing part of such a record `BY REFERENCE`, or calling with undefined bytes in a `GLOBAL`
    record, is the error too.
  - A run in which a program takes or sets the address of a `LINKAGE` item and a `CALL` passes an item
    of such a record `BY REFERENCE` is refused before it starts: the program called could keep the
    address and read the record in a later call, which is not followed.
  - Only the record areas of the program's own files are followed. A `READ` which gives a shorter
    record of an outer program's `GLOBAL` file in a contained program, or of an `EXTERNAL` file, ends
    the run as not supported; a record as long as the area is read as usual.
  - `INVOKE` and `EXEC CICS LINK` or `XCTL` with `COMMAREA` are calls too. `INVOKE` passes its
    arguments `BY VALUE` (p. 363), so they are used and none of their marks is forgotten; the
    `COMMAREA` is passed as `BY REFERENCE` (LINK, p. 391 of the CICS TS 5.3 Application Programming
    Reference), so it is used, its marks are forgotten after `LINK`, and it counts for the refusal
    of kept addresses above.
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
  - After the `CALL` only the marks of its `BY REFERENCE` arguments and its `RETURNING` item are
    forgotten: the rest of a record which was passed in part stays undefined.
  - The marks of a record which is `GLOBAL`, `EXTERNAL` or of a `GLOBAL` file, or whose address a
    statement takes, stay too, though another program can change it: a later use of its undefined
    bytes is refused rather than let through.
  - A program with a `CALL` still carries no marks with `MOVE`.
  - What the program called puts after the end of its argument, into the rest of the record, keeps the
    marks: a later use of those bytes is refused.
- What `ACCEPT ... FROM ENVIRONMENT` of Micro Focus leaves undefined is not carried either:
  HRLHLHPDF801 says only that the item is undefined, so a `MOVE` of it is the error.
- Only the program's own items in the record area, and the items to which a `MOVE` carries its bytes, are
  checked, not those which point there, and only for files whose records can be shorter than the area by
  their descriptions.
- The bytes themselves are spaces,
  which is what a program sees where it is not told. `READ ... INTO` moves only the record which was read,
  so the rest of the item which gets it has spaces, as `MOVE` pads it.
- Java checks the places of a statement
  at its start, so a `PERFORM VARYING` whose `FROM` or `BY` uses such an item is not translated.

By the rules of GnuCOBOL control characters are not written to a `LINE SEQUENTIAL` file, with
the `FILE STATUS` 71, and reading a line which has one gives 09. Tabs and a few others are no
error when they are read. For IBM they are written and read like others.

`RECORD DELIMITER`, `PADDING CHARACTER` and `VALUE OF` do nothing, as there are no blocks and
no tapes. Only for GnuCOBOL `RECORD DELIMITER IS LINE-SEQUENTIAL` makes a file `LINE SEQUENTIAL`.

The same goes for a number which is too long for a picture with floating signs. cobc 3.2
moves -10156.00 to `PIC +(4)9.99` as `-0156.00`: the digit which is lost still ends the
suppression of zeros. `cobaltite run` makes ` -156.00` of it.

### Numbers whose characters are not digits

Where a numeric item of `USAGE DISPLAY` has characters which are not digits and a statement reads it as a number
(arithmetic, comparisons, a `MOVE` to a number of another usage, subscripts, keys of `SORT`), the rule
`run.invalid-zoned` decides what happens. It covers the digits, the character which has the sign in it, and a sign of
its own:

- GnuCOBOL, `"low-four-bits"`, measured with cobc 3.2 for all values of `-std` (`PROBE62`): each digit is the last four
  bits of its character, also 10 to 15, and there is no error. `'AB1'` is 121, `' 1 '` is 10, `'1:2'` is 202, and `'-12'`
  in `PIC 999` is 1312. The character with the sign in it is negative if its zone is that of the negative ones, X'7_':
  `'12}'` in `PIC S999` is -133. A sign of its own is negative only if it is `-`, so `'*012'` is 12.
- IBM and the COBOL 85 standard, `"error"`, with `open` as evidence: such data gives undefined results. See
  VI-70 and XVII-96 of the standard, and "Checking for incompatible data" in the Programming Guide of Enterprise
  COBOL 6.4, page 53, where with the default `NOINVDATA` the result even depends on `OPTIMIZE` (page 377). The program
  ends with an error which names the item and its bytes. A digit has to be `0` to `9`, the character with the sign
  one of those of the item, and a sign of its own `+` or `-`. `INVDATA` and `NUMCHECK` are not followed.
- Micro Focus, `"error-163"`, from its manuals: intermediate code ends with run-time error 163 by default, as the
  run-time switch `F`, which is on by default, checks it (HRRTRHRTSW0E of Visual COBOL 8.0 and 11.0; COBRT163, "Illegal
  character in numeric field"). Native code without `CHECKNUM`, the default, takes the data to be valid, and its
  results are undefined ("Incompatible Data", HRLHLHDPF60RU033; old knowledge-base articles 3791 and 2343), so
  `cobaltite run` does what intermediate code does. The same characters are wrong as for IBM, and the error names the
  item and its bytes, followed by `(error 163, COBRT163: the characters of a numeric item do not agree with its
  picture)`. Spaces are not zeros either, as `SPZERO` is not a default (HRCDRHCDIR64). `CHECKNUM` and the switch `-F`
  are not followed. `SPZERO` in the source is followed, see "SPZERO" below.

What is online leaves IBM open too, and for Micro Focus it gave the pages above (searched on 2026-12-17; the pages are
in `reference/`, see its README):

- IBM: the page of `ZONEDATA` for Enterprise COBOL 6.4 on ibm.com/docs: with the default `PFD` all data is taken to
  be valid, and only `MIG` and `INVDATA(FORCENUMCMP)` leave out the zone, in comparisons. On IBM Support the technote
  531373 (results with invalid data are not guaranteed, also from one `OPT` level to another) and APAR PH37328
  (`NOINVDATA`: the program does not process invalid data). `PACK` in the z/Architecture Principles of Operation,
  SA22-7832-13, leaves out zones, but the compiler need not use it.
- Micro Focus: the run-time switch `F` (HRRTRHRTSW0E of Visual COBOL 8.0 and 11.0 on amc.rocketsoftware.co.jp)
  checks only intermediate code and code generated with `CHECKNUM`, and otherwise the results are not valid. The old
  knowledge-base articles 3791 and 2343, now on community.rocketsoftware.com: native code without `CHECKNUM` takes the
  data to be valid, and the results are undefined. Only intermediate code gives error 163 by default (COBRT163, in the
  help of Reuze Developer 6.0 on microfocus.com).
- Not found: the pages of Visual COBOL on microfocus.com/documentation answer 403 or 444; the Wayback Machine has no
  copy of HRRTRHRTSW0E or HHPFCHPERF0E, and HHPFCHPERF0E is not on amc.rocketsoftware.co.jp (404).
- The search terms used: search record in [evidence.md](evidence.md#invalid-zoned-search-terms).

The class condition `NUMERIC` does not depend on this rule. Java reads such numbers in the same way (`Cobol.fromZoned`),
also with error 163 for Micro Focus, and so do compiled programs, also where the code reads the number itself.
A `MOVE` from such an item to another numeric item of `USAGE DISPLAY` has a rule of its own, see the next section.

### MOVE of DISPLAY numbers which are not digits

For GnuCOBOL a `MOVE` from a numeric item of `USAGE DISPLAY` to another one moves the characters, aligned by the
point, also where they are not digits (`run.zoned-moves = "by-characters"`). Micro Focus, IBM and the standard have
`"by-value"`: the number is moved, so such characters end the program by `run.invalid-zoned`.

Measured with cobc 3.2 on 2026-12-23, the same with every value of `-std` (`acu` and `acu-strict` with
`-fno-console-is-crt`):

| Source | Target | Result |
| --- | --- | --- |
| `'12A'` in `PIC 999` | `PIC 9999`, `PIC 99`, `PIC 99V99` | `012A`, `2A`, `2A00` |
| `' 1 '` in `PIC 999` | `PIC 9999`; `PIC 999` | `0010`; ` 1 `, the bytes as they are |
| `'-12'` in `PIC 999` | `PIC S9999 SIGN LEADING SEPARATE` | `+0-12` |
| `'12y'` in `PIC S999` (-129) | `PIC S9999`, with `SIGN LEADING`, with `TRAILING SEPARATE` | `012y`, `p129`, `0129-` |
| `'12:'` in `PIC S999` | `PIC 9999` | `0120`, and the source becomes `120` |
| `'-1A2'` in `PIC S999 SIGN LEADING SEPARATE` | `PIC S9999` | `01Ar` |
| `'-12A'`, `'-12 '`, `'-000'` in the same | `PIC S999` | `12A`, `12p`, `00p` |
| `'1?2'` in `PIC 999`; `'12:'` in `PIC S999` | `PIC 9(4) BINARY` | 252; 130 |
| `'12:'`, `'12 '`, `'1A2'`, `'12y'` in `PIC S999` | `PIC XBXXX` | `1 20 ` (the source becomes `120`), `1 2  `, `1 A2 `, `1 29 ` |
| `'12:'`, `'1A}'` in `PIC S999` | `PIC X(5)`; `X5(2:3)` | `120  `, `1A0  `, and the source changes the same; ` 120 ` |
| `'*1:'` in `PIC S999 SIGN LEADING SEPARATE` | `PIC XBXXX` | `1 :  `, and the source becomes `+1:` |
| `'12:'` in `PIC S999` | a group | `12:  `, the bytes, and the source stays |
| `'45:'` in `ZS(I)`, `PIC S999` | `PIC 9999` | `0450`, and `ZS(I)` becomes `450` |

The rules found from these:

- Of the same description (digits, decimals, sign and its place) the bytes are moved as they are.
- Otherwise each digit of the target gets the character of the source at the same place from the point, and `0`
  where the source has none. A space or X'00' becomes `0`.
- The character of the source with the sign in it is the digit, `p` to `y` the digit and negative, and any other
  `0`. A sign of its own is negative only if it is `-`.
- A sign of its own in the target is `+` or `-`. A negative sign in a digit sets the bit X'40' of its character,
  whatever that is (`A` stays `A`, `?` becomes X'7F'); a positive one leaves it as it is.
- A sign of the source which is not valid is made valid there: `0` in a digit, unless it is a space, and `+` for a
  sign of its own. The targets after it in the same `MOVE` get the changed source.
- Alphanumeric and alphanumeric edited targets get the digits as read above, with a space where the sign is kept, and
  the source is made valid as for a zoned target. A group target gets the bytes as they are.
- Binary and floating-point targets get the number which `run.invalid-zoned` reads.

Refused with the reason, as cobc 3.2 moves the characters by rules which are not followed yet:

- To numeric edited items: spaces stay, and a floating symbol goes after them (`' 1 '` to `$$$9` gives `  1$`).
- To packed items: the last digit depends on `-std` (`'12:'` gives 0120 with `default` and 012: with `ibm`).
- To national and DBCS items: cobc 3.2 says that its `USAGE NATIONAL` is unfinished and moves the characters of one
  byte.
- To an item which shares bytes with the source (by `REDEFINES`), except of the same description: cobc gives zeros
  or bytes of the source, also with digits (`123` in `PIC S999` to a `PIC 9999` over it gives `0000`, `-123` to a
  `PIC 999` gives `00p`).
- A sign which is not valid in a source with subscripts, reference modification or `OCCURS DEPENDING ON`, moved to
  more than one item: an earlier target can change where the source is, and cobc then does not make the sign valid
  where it was (`MOVE ZS(I) TO I A4`).
- From or to an item with `P` in its picture, which was not measured.

`cobaltite run` and compiled programs do this (tests `zoned_moves`, `zoned_moves_to_characters` and
`zoned_moves_refused` of cobaltite-interp, `tests/compile/zoned-moves-gc.cbl`). Java does less (`zoned_moves` of
cobaltite-java):

- It moves the number where the characters are digits, also to items of characters.
- It refuses with a text of its own characters which are not digits moved to a zoned item or an item of characters,
  which `run` moves as cobc does (`'1A2'` in `PIC S999` to `PIC XBXXX` gives `1 A2 `).
- It refuses with a text of its own a negative zero moved to a signed zoned item, which stays negative with cobc and
  `run` (`-000` gives `00p`).
- It refuses the moves above with the same text.

### Pointers

The rule `run.pointers` says whose pointers a program has: `ibm`, from the Language Reference of Enterprise COBOL 6.4,
`gnucobol`, as cobc 3.2 does it, or `micro-focus`, from the Language Reference of Visual COBOL 8.0. The order of
their bytes is that of `COMP-5` (see above).

| | IBM | GnuCOBOL | Micro Focus |
| --- | --- | --- | --- |
| `USAGE POINTER`, `POINTER-32` | 4 bytes | 8 bytes | 4 bytes |
| `PROCEDURE-POINTER`, `FUNCTION-POINTER`, `PROGRAM-POINTER` | 8, 4, ✘ | 8 each | 4, ✘ not in the manual, 4 |
| `ADDRESS OF` as a sender | items of `WORKING-STORAGE`, `LOCAL-STORAGE` and `LINKAGE` | also of `BASED` items | also of the `FILE SECTION` |
| `SET ADDRESS OF` | records of level 01 or 77 in `LINKAGE` | and `BASED` items; not of a record which another redefines, nor of an outer program's `GLOBAL` item, which cobc does not compile | as IBM |
| `SET ... UP BY`, `DOWN BY` | ✘ not in the manual | ✔ | ✔ within the record; outside it is an error |
| Comparisons | `=` and `NOT =`, not `NULL = NULL` | also `<`, `>` and so on | as IBM |
| `MOVE`, `MOVE CORRESPONDING`, `INITIALIZE` | not permitted; left out | moved; set to `NULL` | not permitted; set to `NULL` without `REPLACING` |
| `DISPLAY` | 10 digits; not of procedure and function pointers | `0x` and 16 hexadecimal digits | not permitted |
| `BY REFERENCE`, `BY CONTENT`, `BY VALUE` | ✔ also `ADDRESS OF` | ✔ but not `BY VALUE ADDRESS OF`, which cobc 3.2 gets wrong | as IBM |
| `ALLOCATE`, `FREE` | ✔ `CHARACTERS` or a record of level 01 or 77 in `LINKAGE`, `INITIALIZED`, `LOC 24` and `31`, `RETURNING` | ✔ of `BASED` items, not a length with decimals | as IBM |
| `SET ... TO ENTRY`, `CALL` by a pointer | ✔ not an `ENTRY` of a nested program | ✔ an unknown name gives `NULL` | as IBM |
| Java | ◐ see [Translating to Java](#translating-to-java) | ◐ the same | ◐ the same |

`USAGE EVENT-POINTER`, `MONITOR-POINTER`, `MUTEX-POINTER` and `SEMAPHORE-POINTER` of Micro Focus are refused;
`THREAD-POINTER` is as long as an address (note ⁶). No manual tells the size of the others: neither the `USAGE` clause of Visual COBOL and Enterprise
Developer 3.0 to 11.0, nor that of Net Express 3.1 and 4.0 or Server Express 2.0. The pages on the routines
`CBL_EVENT_OPEN` and the like are not among those we have. Their `OPEN`, `CLOSE`, `SET` and `WAIT` also need
the threads of the run-time system, and so do `START` and `WAIT` with a `THREAD-POINTER`.

Addresses are those of the interpreter, not of a computer: a number in the bytes of the item, so that it is kept by
`MOVE` of a group or a file.

- They are never given out twice, so a pointer to storage which is gone, such as the
  `LOCAL-STORAGE` of a program which has ended, one which was cancelled, or what `FREE` gave back, is an error where it is
  used, as is an item of `LINKAGE` without an address, `CALL` of `NULL`, and `FREE` of an address which `ALLOCATE` did not
  give. The manual of IBM says that what happens then is not defined; cobc 3.2 reads other storage, crashes or does nothing.
  For GnuCOBOL that is the only difference we know of, except that the numbers of the addresses are others.
- `ALLOCATE` without `INITIALIZED` gives zeros.
- A parameter which the caller did not give has no address for IBM, as its
  manual says, and for GnuCOBOL its `ADDRESS OF` is `NULL`, as cobc 3.2 does it.

For Micro Focus, `INITIALIZE` with pointers:

- It sets pointers to `NULL` with the directive `INITPTR`, which is on by default. With
  `NOINITPTR` it leaves them as they are.
- `INITIALIZE ... REPLACING DATA-POINTER BY` or `PROGRAM-POINTER BY` an item sets
  each pointer of that kind to it, as `SET` would.
- With the directive `FASTINIT`, which is on by default, in each table
  of groups the first element gives its `FILLER` items and pointers to the other elements before the items are set;
  not after a table with `OCCURS DEPENDING ON`, nor in an item of variable length. `NOFASTINIT` leaves them.
- Of `FASTINIT` the manuals here have only that sentence of HRLHLHPDF90B: its own page (GUID-4ADDAE29) is in the tables of contents of Visual COBOL and Enterprise Developer 5.0 to 11.0, but not among the pages, so the cases above stay refused.
- `REPLACING OBJECT-REFERENCE` is refused, as object references are only executed for IBM, and `REPLACING
  FUNCTION-POINTER` is refused for all, as are the categories of pointers for IBM and GnuCOBOL.

No page tells the size of `FUNCTION-POINTER`, so such items are refused:

- Visual COBOL and Enterprise Developer 3.0 to 11.0 have it only in the table of reserved words (MF12), in what `JSON GENERATE`, `JSON PARSE` and `XML GENERATE` leave out, and in an example of `JSON GENERATE` which redefines a `PIC S9(9) COMP-5` with one (GUID-7D25F3CC).
- Net Express 3.0 to 4.0, Server Express 2.0 and Object COBOL 4.1 only have function pointers of C.

With [CICS](cics.md), `ADDRESS OF DFHCOMMAREA` is the address of the COMMAREA, and so is what `EXEC CICS ADDRESS COMMAREA`
gives. The storage of a program which `LINK`
executed is gone after it, but not what `GETMAIN` gave.

### The screen of Micro Focus

`ACCEPT` and `DISPLAY` for the screen, the `SCREEN SECTION`, `CONSOLE IS CRT`, `CURSOR` and `CRT STATUS` are
executed with `--dialect MF`, by the manual of Visual COBOL 8.0. Without a terminal they need the
[keys](input.md#keys) in a description of the input. Nothing of this was compared with a compiler. Compiled programs
(`cobaltite compile`) execute it as well.

Supported are positions by `AT` and `(line, column)`, groups as several fields, the figurative constants which clear
something, colours, and the options after `WITH` but those below. Of the routines which are called by a number only
`X"AF"` with the function 1 is there, which switches function keys on. At first they are off, so
`ACCEPT` refuses them.

`BACK` and `FORE`, as in `DISPLAY (1, 1) SPACES WITH BACK 1 FORE 7`, which one program has, are parsed, but strict mode reports
them for all dialects and `run` refuses them: no manual has them. The pages of `ACCEPT` and `DISPLAY` of the directive `MS`
(HRLHLHDMSO01U908 to U911, the same in Visual COBOL and Enterprise Developer 3.0 to 11.0) have only `BACKGROUND-COLOR` and
`FOREGROUND-COLOR`; the tables of reserved words have only `GO-BACK` of ACUCOBOL-GT; Net Express 3.0 to 4.0, Server Express
2.0 and Object COBOL 4.1 have neither word, and leave the syntax of `MS` to a book which is not here ("Language Reference –
Additional Topics", lrasyn of Net Express 3.0). `BCOLOR` and `FCOLOR` are no syntax either: they are words in the value of the
item of a `CONTROL` clause, read when the program runs (HRLHLHPDF509).

The manual does not tell these, and we do what is written here:

| Question | What is done |
| --- | --- |
| The character of `PROMPT` if none is given | a space |
| Where a `DISPLAY` that only clears something ends | where it started |
| `DISPLAY` of a screen item which has only `TO` | it is not shown |
| `DISPLAY` and `ACCEPT` for the console while the screen is used | they go on at the cursor, on the same screen |

These are refused, as it is not known what they do:

- A position without a line, or without a column.
- `SPACE` with `SIZE` in `DISPLAY`: whether it still clears the rest of the screen.
- Text in the item of `CONTROL` which is none of its words (HRLHLHPDF509 only says it has to be some), and `NO`
  before a colour.
- Where in no field the place of `CURSOR` puts the cursor: the next field after it, or else the first one, by the
  Language Reference (HRLHLHPDF205 of Visual COBOL 11.0, lrpdf2 of Server Express 2.0), and the start of the first
  field by the book "Adis" (BKCICIADISS018 of Visual COBOL 11.0, uiadis of Object COBOL 4.1).
- `CRT STATUS` after an `ACCEPT` which ended by going on from its last field, as with `AUTO`: the Language Reference
  gives the character 1 ("PIC 9 DISPLAY"), the book "Adis" the number 1 (BKCICIADISS031, 032).
- A `DISPLAY` of a character below 32, but those which clear something: the book "Adis" shows the character of the code,
  such as a diamond for 7, "or in some environments a space" (BKCICIADISS011).

Each of these refusals, and those of the window syntax and of the buffers of Adis below, is a point of the registry of behaviour no manual settles, `USC003` to `USC046` ([unspecified-behaviour.md](unspecified-behaviour.md)). The message keeps its text and adds the code and what was searched. No level of `[unspecified]` or `--unspecified` accepts them, as none has a source or a recorded choice (tests in `crates/cobaltite-interp/tests/unspecified_screens.rs` and `crates/cobaltite-rules/tests/unspecified_screens.rs`).

Both disagreements are inside one version, not between versions. Object COBOL 4.1 and Server Express 4.0 SP2 each have them in their own
Language Reference (lrpdf2; in Japanese for 4.0 SP2) and book of Adis (uiadis), and so do Visual COBOL 8.0 and 11.0 (HRLHLHPDF205 and
BKCICIADISS018, 032). The Language Reference of Visual COBOL and Enterprise Developer 3.0 to 11.0, Net Express 3.0 to
4.0 and Server Express 2.0 and 2.2 SP1 says the same. The
English pages of microfocus.com for Visual COBOL 2.3 to 5.0 agree with these. The search was done on 2026-12-17 with
"Micro Focus "CRT STATUS" "auto-skip" last field key-code-1 value 1" and "Micro Focus "CURSOR IS" ACCEPT
position "does not correspond" input field "next such field" Adis "first field"". It found no page that settles
either point.

The book "Adis" (Visual COBOL 11.0, BKCICIADISS001 to 067) adds: a place of `CURSOR` on a character of a numeric
edited field which cannot be typed goes on to the next one which can, or else to the first field (BKCICIADISS018).
Its examples of numbers typed in fixed format are tests of the runtime.

The book "Adis" agrees with what `run` does in four more points, and tests pin them (`crates/cobaltite-interp/tests/screens.rs`):

- An item of the `SCREEN SECTION` has a work area. Only `DISPLAY` fills it from the data and only `ACCEPT` moves it back to the data, and it keeps what it has, so a second `ACCEPT` without a `DISPLAY` between them starts from what the first one left (BKCICIADISS017).
- In a group each elementary item is a field of its own, and a `FILLER` only takes up its positions: what is on the screen there stays (BKCICIADISS013, 015).
- A place of `AT` off the screen moves the screen up by one line, and lines of a group which go past the screen are lost (BKCICIADISS021).
- An item takes as many columns as it has bytes, except in DBCS encodings such as EUC, where a character can take another size on the screen than in memory. A binary item shows its bytes as they are stored, two for `9(4) COMP`. Only the `DISPLAY` of ANSI makes numbers `USAGE DISPLAY` first (BKCICIADISS008, 009).

Backspace and Delete use the restore buffer and the overflow buffer of Adis, the last in first out, as the pages describe them (Backspace Character, Delete Character, Insert Single Character and the clears in Standard Adis Key Functions, `uikeyc` of Server Express 4.0 SP2; function 14 in BKCICIADISS043 of Visual COBOL 11.0). Tests pin each rule (`crates/cobaltite-runtime/src/screen.rs`, `crates/cobaltite-interp/tests/screens.rs`).

- Restore buffer: typing over, Delete (not in a number), Clear to End of Field and Clear Field put characters into it. Backspace in replace mode puts back the last one; an empty buffer gives a space, or a zero in a number.
- Typing over fills it because the default of the ADISCTRL option "Auto-restore during backspace in replacement editing mode" restores "previously overtyped characters" (BKCICIADCFS023). Option 2, which gives spaces, is not available: `run` reads no ADISCTRL file.
- Overflow buffer: what Insert Single Character pushes beyond the end of a field goes into it. Delete in both modes, and Backspace in insert mode, move the rest of the field left and fill the end from it.
- Numbers without zero suppression are edited as texts, as "Data entry of simple numeric and numeric-edited fields with no zero suppression is similar to that for alphanumeric fields" (`uiadis` of Server Express 4.0 SP2): Backspace puts back the last digit of the restore buffer also to the left of the decimal point, and a clear which takes only digits puts them there.
- Readings taken where the pages are silent: the buffers have no size limit; typing in insert mode puts what it pushes out into the overflow buffer, as the key Insert Single Character does; one character typed over several (a character of two bytes over two of one) puts them in as one entry, which Backspace puts back together; what has more bytes than the place it goes to takes the spaces after it (at the end of the field, before it), and where there are none it does not fit and spaces are put there, as for a character "not valid for the field"; Undo leaves the buffers as they are; the retype buffer is not kept, as no key has Retype Character.
- Not supported, as the pages do not tell whether moving to another field or the end of an `ACCEPT` empties the buffers (only Clear Screen is said to): Backspace or Delete taking a character which went into a buffer before the cursor came into the field, or meeting an empty buffer after an earlier `ACCEPT` left characters in it. Where both readings give a space, the key is executed.
- Not supported in numbers with zero suppression: Backspace to the left of the decimal point other than right after a digit was typed there (the pages only say it acts "slightly different"); taking back elsewhere a digit which made the number one digit longer. In all numbers: taking back what a clear took when it took more than digits, or took it from a number with zero suppression.
- Search record: [evidence.md](evidence.md#mf-backspace-replace-mode).

And these are not done yet: `SIZE` in `ACCEPT`; `TIME-OUT`; `PROTECT`, `GRID`, `LEFTLINE`, `OVERLINE`, `TAB` and
`ECHO` in the item of `CONTROL`; `OCCURS` and `GLOBAL` in the `SCREEN SECTION`;
`SECURE` with `USING` or `FROM`; a number with a sign, unless it is `SEPARATE`; options after a screen item in a
statement; screens of the program around a nested one.

The window syntax of ACUCOBOL-GT, which Micro Focus has with the directive `PREPROCESS"window1"` (the book
"ACUCOBOL-GT window syntax" of Visual COBOL 11.0, BKUIUIWNSY, and uiwnsy of Server Express 4.0 SP2), is parsed:
`DISPLAY WINDOW`, `DISPLAY LINE` and `DISPLAY BOX` with their phrases in any order, `CLOSE WINDOW` and `BEFORE TIME`
in `ACCEPT` (BKUIUIWNSY01IMG to 03IMG, BKUIUIWNSYS003F001 to F003). The directive reserves BOX, BOXED, CENTERED,
POP-UP, SCROLL, SHADOW, WINDOW and WRAP, and COLOR with COLOR given to the preprocessor before `ENDP`
(BKUIUIWNSYS002, 004); of the directives for the preprocessor COLOR and NOERRQ are taken, and AUTOCLOSE is refused.
Only Micro Focus has the syntax, so `FLAG` of another dialect reports `DISPLAY WINDOW`, `LINE` and `BOX`: the pages have no icons.

These are executed (BKUIUIWNSYS003F001 to F003, uiwnsy):

- `DISPLAY WINDOW` with `LINE`, `COLUMN`, `SIZE`, `LINES`, `ERASE`, `REVERSED` and `POP-UP AREA`. A place which is
  not given, zero or off the screen is the top line or the first column; a size which is not given or zero goes to the
  edge of the screen. `REVERSED` exchanges the colours of the window and implies `ERASE`. The item of `POP-UP AREA`
  gets "system information": here the number of the window in 10 digits. `TITLE` does nothing without `BOXED`, and
  `NO SCROLL` and `NO WRAP` are documentary.
- The colours of `DISPLAY WINDOW` are those of the window: `ERASE` clears it with them, and its `ACCEPT` and
  `DISPLAY` take them where they give none, and so the intensity of `HIGHLIGHT` or `LOWLIGHT`. A window takes what
  it does not give from the current window. The pages of Micro Focus have the phrases but are silent on what they do,
  so this follows the Reference Manual of ACUCOBOL-GT 8.1.3 (pp. 6-148, 6-149; test
  `window_colours_are_the_defaults_in_the_window_acu_6_148_6_149`).
  - `FOREGROUND-COLOR` and `BACKGROUND-COLOR` are 0 to 7 (BKUIUIWNSYS003F003).
  - A window which gives no colours, in none which does, leaves the colours which are there, as the screen does.
- `REVERSED` exchanges the colours of every `ACCEPT` and `DISPLAY` in the window, those which the statement gives
  too, as it "affects every ACCEPT and DISPLAY statement in the new window" (BKUIUIWNSYS003F003, uiwnsy; p. 6-148;
  test `reversed_window_exchanges_the_colours_of_every_statement_bkuiuiwnsys003f003`).
- `WITH COLOR`, with COLOR given to the preprocessor, by the table of BKUIUIWNSYS003F003 (test
  `window_with_color_bkuiuiwnsys003f003`):
  - the foreground black 1 to white 8, the background black 32 to brown 224, low intensity 2048, high intensity 4096;
  - 0 for "the default system attribute": white for the foreground, black for the background, as "The default
    run-time system attribute is white foreground on black background, unless defined otherwise in the terminfo
    database" (uidatt of Server Express 4.0 SP2; there is no terminfo database here). This page of Micro Focus wins
    over the ACUCOBOL-GT manual, where a colour not given is that of the current window (p. 6-26, rule 3);
  - with `FOREGROUND-COLOR` or `BACKGROUND-COLOR` its colours are ignored and its intensity is taken, as the page
    says.
- `CLOSE WINDOW`: what was under the window is shown again, and the window which was current when it was made is
  current again. An item which no open window put there is an error, as the page gives "undefined results" then.
- `ACCEPT` and `DISPLAY` with a position in the current window count from its corner and keep to it, as it is "a
  virtual terminal screen": text goes on at the next line of the window, and what has no room in it is left out.
  `DISPLAY SPACES UPON CRT` sets the window to spaces and leaves how it looks. `ACCEPT` and `DISPLAY` without a
  position for the console are not in the window.
- `BEFORE TIME`, in hundredths of a second: the `ACCEPT` ends if nothing is typed in time, and the first character
  stops the time. Only with a terminal.

These are refused, as the pages do not tell what happens:

- `DISPLAY LINE`, `DISPLAY BOX`, `BOXED` and `SHADOW`: which characters draw them ("the line-drawing set of the
  terminal", or "equivalent ASCII characters"). The manuals of ACUCOBOL-GT 8.1.3 leave them to the terminal and to
  settings of their own run-time system, DOS_BOX_CHARS and SHADOW-STYLE; search record:
  [evidence.md](evidence.md#acu-window-characters).
- In a window with `REVERSED`: `REVERSE-VIDEO`, as no page tells whether it exchanges the colours back; `HIGHLIGHT`,
  `LOWLIGHT` or a colour from 8 on, of the statement or of the window, as no page tells whether the intensity goes
  with the foreground when the colours are exchanged (BKUIUIWNSYS003F003; ACUCOBOL-GT 8.1.3, p. 6-148).
- In `WITH COLOR` (BKUIUIWNSYS003F003, uiwnsy): reverse video 1024 (whether it is `REVERSED`, which also erases the
  window), underline 8192 and blink 16384 (what they do to a window), and a white background, which the page gives
  as 25 where the other backgrounds go up by 32, and the manual of ACUCOBOL-GT 8.1.3 as 256 (p. 6-25). Values which
  are no sum of the table are errors.
- A window which goes past the edge of the screen: the page tells only that it "extends off the screen".
- In a window: `ACCEPT` or `DISPLAY` without a position (its items "do not appear in the windows"), `CURSOR` (whether
  it counts from the corner of the window), and a place below its last line (whether the window goes up, or the
  screen).
- After a window was made, clearing other than `DISPLAY SPACES UPON CRT`: `BLANK`, `ERASE`, `ALL X"01"`, `ALL X"02"`
  and `SPACE` at a place.
- `CLOSE WINDOW` of a window which is not the last open one: the page tells which window is then current, but not what
  is then shown of the windows made after it.
- `BEFORE TIME` with `ON EXCEPTION` or `CRT STATUS` (whether the end by the time is an exception, and which status it
  gives), with keys in a description of the input, and a key which is no character before the time is over.
- What is shown again when the window syntax starts and ends, which `AUTOCLOSE` is for.

Strict mode checks the limits of the window syntax when the source is read, if `PREPROCESS"window1"` holds at any
point of the directives (BKUIUIWNSYS004, uiwnsy; tests `micro_focus_window1_*_bkuiuiwnsys004` in
`crates/cobaltite-parser/tests/dialects.rs`):

- `DISPLAY WINDOW`, `DISPLAY BOX`, `DISPLAY LINE`, `CLOSE WINDOW` and `EXIT PROGRAM` each on a line by itself: no other
  statement, paragraph name or other text on any of its lines. It may go on over more lines, as the page speaks of
  literals continued in "any line which includes a windowing statement"; the period after it is no other text.
- No alphanumeric literal continued over the end of a line of these statements.
- Fixed format only: free and variable format are reported once, on their first word.
- Column 73 "must not be used", taken as written: any character but a space from column 73 on is reported, sequence
  numbers in the identification area too.
- No `COPY REPLACING` and no `REPLACE`, with preprocessing or without it.
- ANS85 "is implied" and must not be unset: `NOANS85`, or a directive which sets it such as `DIALECT"OSVS"`, is
  reported on the directive after which both it and the window syntax hold, or on the first word when the directives
  from outside the source set both.

### The screen of GnuCOBOL

With `--dialect GC`, `ACCEPT` and `DISPLAY` for the screen and the `SCREEN SECTION` are executed as cobc 3.2 does it with
curses and its default configuration. Nothing of this is from a manual: 413 small programs were compiled with cobc and executed
in a terminal of 25 lines and 80 columns, with keys typed into it. [tools/screens](../tools/screens/README.md) has them, the
driver and what was seen: what is on the screen and in which colours, the cursor and the bells after each group of keys,
and then the items, the `CRT STATUS` and the `CURSOR`. A test without a terminal executes the same programs and compares,
and each one either does the same or is refused: 287 do the same, 117 are refused, and 9 depend on settings of the environment
such as `COB_SCREEN_ESC`, which are not read. With `GC+IBM` and `GC+MF` it is refused, as cobc shows other things with
`-std=ibm` and `-std=mf`. Compiled programs execute it as well.

Supported:

- `DISPLAY` at `AT`, `LINE` and `COLUMN`, with `HIGHLIGHT`, `LOWLIGHT`, `REVERSE-VIDEO`, `UNDERLINE`, `BLINK`, `BELL`, `ERASE EOL`
  and `EOS`, `BLANK LINE` and `SCREEN`, and colours. Several operands go one behind the other.
- `ACCEPT` of an item at a place, alphanumeric, alphanumeric edited, or zoned and numeric edited, with `UPDATE`, `PROMPT`,
  `SECURE`, `NO ECHO`, `AUTO`, `REQUIRED`, `FULL`, `TAB`, `SIZE` with a literal, `TIMEOUT`, `ON EXCEPTION`.
- `SCREEN SECTION` with `USING`, `FROM`, `TO` and `VALUE`, `LINE` and `COLUMN` with `PLUS`, the same options, groups,
  and the keys which go from field to field: Tab, BackTab, Up, Down, Home and End.
- `CRT STATUS` with 4 digits, as a number or with 3 bytes, `CURSOR`, `ACCEPT FROM ESCAPE KEY`, the function keys F1 to F24,
  `CONSOLE IS CRT`, and `DISPLAY` and `ACCEPT` without a place while the screen is used.

What cobc does there, and we do too:

| Question | What it does |
| --- | --- |
| A line or column which is not on the screen | the place where the last one ended |
| `LINE` without `COLUMN`, or `COLUMN` without `LINE` | column 1, or line 1 |
| Line or column 0 | counted from where the last `DISPLAY`, or the last `ACCEPT`, ended: each has its own |
| `DISPLAY` without a place while the screen is used | at line 1, column 1; without `NO ADVANCING` the cursor goes to the next line |
| Colours 8 to 15, and larger ones | 8 to 15 are 0 to 7 with `HIGHLIGHT` for the foreground and `BLINK` for the background; larger ones are none |
| The colours of `ERASE` and `BLANK` | those of the statement; one `DISPLAY` does not take them from the one before |
| Spaces in a field of a screen which is accepted | shown as `_`, but those which were typed |
| Enter while a field is `REQUIRED` and empty, `FULL` and not full, or a number which is not valid | it rings, and the cursor stays |
| `CRT STATUS` | 0000; 1001 to 1012 for F1 to F12, and 1013 on with shift; 2007 and 2008 for Tab and BackTab where they end; 8000 if a screen has no field; 8001 after `TIMEOUT` |
| Numbers in a field of a screen | the digits, with the spaces left out, as an integer; when the cursor leaves the field it is shown again as stored |
| `BEFORE TIME` | the same as `TIMEOUT`, in seconds |
| `UPDATE` with `SIZE` for an unsigned integer | the field has `SIZE` places: the number as shown, cut or with spaces after it |
| `SECURE`, `NO ECHO`, `UPPER` and `LOWER` for an unsigned integer | `*` in every place, nothing shown, and no change |
| `BELL` | once for each entry which has it; in an accepted screen with one field, twice for that field |
| `BLANK` and `ERASE` in a screen which is accepted | `BLANK SCREEN` clears the screen; `BLANK LINE`, `ERASE EOL` and `ERASE EOS` do nothing |
| Backspace and Delete in a number | the rest moves to the left, and a 0 comes in at the end |
| Left at the start of the first field, Right at the end of the last | to the end of the last field, or to the start of the first |

The last seven rows were measured on 2026-12-24 for the rows of GnuCOBOL in the inventory of [behaviour no manual settles](unspecified-behaviour.md) (cases `u01a` to `u28e`).

These are refused, each with the reason in the message:

- Things cobc does not take or crashes with: `ERASE` and `BLANK` as phrases of the `ACCEPT` statement (in the `SCREEN SECTION` they are in the table above), `PROMPT`, `UPPER` and `LOWER` in the `SCREEN
  SECTION`, options for an item of the `SCREEN SECTION` in `DISPLAY`, `ACCEPT` with options but without a place.
- Where cobc puts things elsewhere: an `ACCEPT` at a place which is not on the screen, a field which does not end on its line,
  `CURSOR` inside a field, `ACCEPT` or `DISPLAY` after `ON EXCEPTION` of an `ACCEPT`.
- Esc, as curses waits whether more comes after it and takes it together with the next key.
- What depends on more than was measured: pictures other than alphanumeric ones or with digits only in screens which are
  accepted, Backspace and Delete in numbers with spaces in them, inserting into numbers, a sign which is not typed first, Backspace,
  Delete and inserting after a space was typed into a field of a screen, `ZERO-FILL`, `RIGHT-JUSTIFY`, `GRID`, `SCROLL`,
  `CONTROL`, `OCCURS` and `SIZE` in the `SCREEN SECTION`, `NO UPDATE` and `NO ECHO` there, `BELL` in a
  screen which is accepted with no field or more than one, `BLANK WHEN ZERO` with `UPDATE`, `ACCEPT OMITTED`, `ACCEPT FROM CRT`, characters which are not printable ASCII, and the bytes of
  binary and packed numbers.

Without a terminal it needs the [keys](input.md#keys) in a description of the input, and then `TIMEOUT` is refused.

### XML and JSON

These statements are executed by the rules of IBM, from its Language Reference and
Programming Guide, and `GENERATE` also as cobc 3.2 does it. They are executed
for Micro Focus too, as below for [JSON](#json-of-micro-focus) and [XML](#xml-of-micro-focus). With other dialects they are
refused, as nothing was found out about them. All text is UTF-8, and for IBM UTF-16 if it is in a national
item or group. `XML PARSE` has `XML-NTEXT`, `XML-NNAMESPACE` and `XML-NNAMESPACE-PREFIX` then, and also with
`RETURNING NATIONAL`.

The two compilers differ, among others, in this:

| | IBM | cobc 3.2 |
| --- | --- | --- |
| What is after the text in the receiver | stays | becomes spaces |
| The receiver is too small | `COUNT` is the size of the receiver | `COUNT` is the size of the whole text, for XML with one more |
| An empty element | `<A></A>` | `<A/>` |
| `WITH ATTRIBUTES` | for all groups | only for items directly in the record |
| Characters which XML cannot have | refused | hexadecimal digits in an element `hex.NAME`, with `XML-CODE` 417, which is no exception |
| `XML-DECLARATION` | with the encoding | without, and with a new line |
| Tables | ✔ | refused: cobc only takes the first occurrence |

If the receiver is too small, `COUNT` is for IBM "the count of character positions that were
actually generated". This is taken to be the size of the receiver.

These are refused, as it is not known what the compiler does:

- For IBM:
  - Every `ENCODING` but 1208, and 1200 for national text.
  - Items with DBCS characters.
  - `NAMESPACE` with attributes of the first element.
  - Characters other than ASCII which `JSON PARSE` has for items which are not national.
  - `WITH DETAIL`.
  - `VALIDATING`, whose schema is an Optimized Schema Representation (OSR) of z/OS XML System Services (pp. 634-636 of SC27-8714-03), a format which is not published: SA38-0681-40 maps only the control area which holds its address (p. 210).
  - `XML PARSE` as with the compiler option `XMLPARSE(COMPAT)`.
- A document for `XML PARSE` which is not well formed ends the program with an error, as the manual has the
  codes of only a few exceptions: of an end tag which does not match, and of prefixes which are
  not declared. These are given to the processing procedure.
- The XML syntax of Micro Focus: `ORGANIZATION IS XML`, `XD`, `IDENTIFIED BY`, `IS ATTRIBUTE`, `COUNT IN`,
  `NAMESPACE`, `PROCESSING-INSTRUCTION`, and `OPEN`, `READ`, `WRITE`, `REWRITE`, `DELETE`, `START` and `CLOSE`
  of such files. It is parsed, but its programs are refused.
  - Its pages (HRLHLHXMLS01 to HRLHLHXMLS17, the
    guide of the XML syntax extensions with BKDIDIXMLOS002 and BKDIDIXMLES002 to 009, in Visual COBOL and
    Enterprise Developer 3.0 to 11.0) give the syntax, the status codes and examples. Net Express, Server
    Express and Object COBOL 4.1 do not have the syntax.
  - It needs the preprocessor:
    `$SET PREPROCESS(PREXML) ENDP` (BKDIDIXMLOS002, BKDIDIXMLEIDBC, HRLHLHXMLS16), and an `XD` has no `TYPEDEF`,
    `EXTERNAL`, `THREAD-LOCAL`, `VALUE` or `ANY LENGTH` (BKDIDIXMLES004). Both are checked: strict mode reports the syntax without `PREPROCESS(PREXML)`,
    and such a clause in an `XD` is an error.
  - The other limits of HRLHLHXMLS16 ("XML Preprocessor Restrictions", Enterprise Developer 2.1 to 11.0, Visual
    COBOL 3.0 to 11.0) are checked too, for "applications using the XML Preprocessor": with `PREPROCESS(PREXML)`,
    or in a source with an `XD` or `ORGANIZATION IS XML`:
    - A level 78 used in an `XD` has to be described in that `XD`, and one of an `XD` is used only there and in
      the procedure division (`check.data.xd-constant`), in clauses and in the values of other level 78 items.
      The page does not forbid level 78 in an `XD`.
    - `AT END` and `INVALID KEY` of `READ` and `WRITE` for an XML file are errors (`check.files.xml-phrase`).
      `NOT AT END` and `NOT INVALID KEY`, which the page does not name, are refused. That files of other
      organizations in the same program keep these phrases is our reading of "Use the XML FILE status variable
      instead", not words of the page.
    - Names of the data division beginning `PREXML--` are errors (`check.names.prexml`).
    - Tests: `level_78_of_an_xd_stays_in_it`, `xml_files_have_no_at_end_or_invalid_key` and
      `prexml_names_are_kept_for_the_preprocessor` in `crates/cobaltite-interp/tests/micro_focus.rs`.
  - Why its programs are refused: the examples show
    `"Alpha value"` of a PIC X(80) item written without its trailing spaces, 1235 of PIC 9(18) without its leading
    zeros (BKDIDIXMLOS002) and `<my_tag>data<?somepi?>data</my_tag>` (BKDIDIXMLES006). They do not tell signs,
    decimal points, characters such as `<` and `&`, what `READ` leaves in items without an element, what is cut
    off, which declaration and new lines are written (`LINE ADVANCING`), or the encoding. The status of a `WRITE`
    is the size of what is written, so all of that would have to be exact.
  - `CHECK VALIDITY` needs schemas, and the streams can be URLs, pipes and CGI.
- XML Extensions (the book "XML Extensions" of Visual COBOL 11.0, GUID-94C902E2, the same as in RM/COBOL and
  ACUCOBOL-GT): a program with them stops at the copybook, which is not found.
  - `XML INITIALIZE`, `XML EXPORT FILE`, `XML IMPORT TEXT`, `XML TRANSFORM FILE` and the other
    statements are no syntax of the compiler. The copybook `lixmlall.cpy`, copied into the WORKING-STORAGE, turns
    them by `REPLACE` into calls of the library xmlif (GUID-A1EA9089, GUID-5C5BE432; "source text replacement" in
    the RM/COBOL XML Extensions User's Guide 12.20, `reference/rm-cobol/rm-cobol-12.20-xml-extensions.pdf`).
  - Neither book gives the text of `lixmlall.cpy` and `lixmlrpl.cpy`, of `lixmldef.cpy` more than its item
    `XML-data-group` (GUID-889B3758), or the entry points of xmlif,
    and the documents they read and write follow model files which the directive XMLGEN makes in a form which is
    not told (GUID-8813ACAB, GUID-F39B1215).
  - Search record: [evidence.md](evidence.md#mf-xml-extensions).
- For GnuCOBOL: items in `COMP` and `COMP-3` as attributes, of which cobc writes the bytes as they are,
  `COMP-1` and `COMP-2`, and numbers which are not valid. Also `SUPPRESS` with
  `WHEN` together with `TYPE` `ATTRIBUTE` or `CONTENT`: with that cobc 3.2 can go on
  writing until the disk is full.

Refusals that rest on pages which say nothing are points of the registry of behaviour no manual settles: `UXJ001` to `UXJ028` ([unspecified-behaviour.md](unspecified-behaviour.md#registered-points)).

- The message names the code, the point and what was searched, after what the program does there.
- No level of `[unspecified]` or `--unspecified` accepts them, as none has a value the statements could take.
- Those met while the program runs are decided before it runs, so a compiled program refuses them with the same text.
- Tests: `markup_points_are_refused_at_every_level` in `crates/cobaltite-interp/tests/unspecified_markup.rs`, and `markup-unspecified-mf` in `apps/cobaltite-cli/tests/compile`.

#### JSON of Micro Focus

The pages of Visual COBOL and Enterprise Developer on `JSON GENERATE` (GUID-EA039140, from 3.0 on) and
`JSON PARSE` (GUID-B0078DBA, from 5.0 on), with their appendices, the codes (GUID-199F7690, GUID-77942915)
and the special registers (HRLHLHCLANU020, `JSON-CODE` and `JSON-STATUS` are `S9(9) BINARY`), are those of
IBM, translated: how numbers and text are converted and trimmed, the names, the escapes, `NAME`, `SUPPRESS`,
`CONVERTING … BOOLEAN`, `OMITTED`, `COUNT` and `JSON-CODE` 1. So the implementation of IBM is used, with
these differences:

- The text is UTF-8, or UTF-16 for a national receiver; there is no `ENCODING`, `INDICATING`, `IGNORING` or
  `CONVERTING … NULL`, which are errors. National items are [refused](#national-and-dbcs-items-of-micro-focus).
- `JSON PARSE` gives `JSON-CODE` 105 for `true` or `false` without `CONVERTING` (IBM: 107), and `JSON-STATUS`
  2 for a name of an item which `SUPPRESS` leaves out (its Appendix E), as if there was no such item.
- `JSON-CODE` has neither 102, 103, 107 and 108 nor `JSON-STATUS` 4. So these are refused when the program
  runs: text after the JSON value, a name twice in one object, and JSON text which is an array. So is a
  JSON number for an item which is not numeric, which IBM moves as an integer, and a `SUPPRESS` of an item
  whose name is not in the text, as the only example has it.
- `JSON GENERATE` refuses when the program runs: a table without occurrences, for which the statement
  writes `[]` and its Appendix B leaves the table out, or `null`; a `SUPPRESS` which leaves nothing, which
  3.0 and 4.0 write as `null` and 5.0 on as `{}`; and characters other than ASCII in alphanumeric items, as
  no page says from which code page they become UTF-8. Before the program runs it refuses `COMP-1` and `COMP-2`, as
  Appendix C gives `COMP-2` a picture which it calls invalid, and does not tell how `COMP-1` is rounded.
  Names other than ASCII in `NAME` are refused for the same reason as the
  characters.
- `WITH DETAIL` is refused, as for IBM: it writes messages of the runtime.

#### XML of Micro Focus

The directive `XMLPARSE` (GUID-958A71F1) has the default `XMLSS` in Visual COBOL 3.0 to 11.0, which gives
"IBM Enterprise COBOL Version 4 information and events" (GUID-DC36414C); its table of events
(HRLHLHCLANU020) is that of IBM, `XML-CODE` is `S9(9) COMP` and `XML-INFORMATION` `S9(9) BINARY`. The
pages of `XML GENERATE` (HRLHLHPDFC0G) tell how numbers and text are converted and trimmed, and the
escapes, as IBM does; `PRESERVECASE`, the default (HRCDRHCDIRC9), keeps the case of the names. So the
implementation of IBM is used, with these differences; `XMLPARSE"COMPAT"` is refused, and `NOPRESERVECASE` makes the data names of `XML GENERATE` upper case (see "Undefined cases refused when they happen"):

- `XML PARSE` refuses when the program runs a document with `&`: for references the page of `XMLPARSE`
  tells only that `COMPAT` in native code gives them as events of their own and that `XMLSS` in the JVM
  joins them with the text, not what `XMLSS` in native code does. A prefix which is not declared is refused
  too: IBM gives a warning for it, but the codes of XMLSS (HRLHLHAXME01) have only the return codes 0, `C`,
  10 and 18. Ends which do not match give `000C3035`, as for IBM.
- `XML GENERATE` writes characters which XML cannot have as an element `hex.` followed by the name, with
  the bytes in hexadecimal, as IBM does, but `XML-CODE` stays 0, as 400 is its only code. Only bytes whose
  hexadecimal digits are 0 to 9 are written so, as the page does not tell whether the letters are upper or
  lower case, nor what is done for attributes and content; the others are refused when the program runs.
- `ENCODING` is only documentary, and the text is UTF-8. National items, `RETURNING NATIONAL` and
  `XML-NTEXT`, `XML-NNAMESPACE` and `XML-NNAMESPACE-PREFIX` are
  [refused](#national-and-dbcs-items-of-micro-focus).
- Refused, as the pages do not tell them: `WITH XML-DECLARATION`, of which only the encoding for a national
  receiver is told; an element with nothing in it (`XML GENERATE` refuses it when the program runs); names
  which start with `xml`, as only names which start with a digit are told to get a `_`; characters other
  than ASCII; `COMP-1`, `COMP-2` and tables without occurrences, as for JSON.

The pages of Enterprise Developer and Visual COBOL 3.0 to 11.0 were read (`XML GENERATE`, HRLHLHPDFC0G; `XML PARSE`,
HRLHLHPDFC0F; `XMLPARSE`, GUID-958A71F1; the special registers, HRLHLHCLANU020), and agree on all this. The four
open points are in none:

1. References with `XMLSS` in native code.
2. The case of the letters of `hex.` elements.
3. An empty element.
4. The declaration for a receiver which is not national, and names which start with `xml`.

Enterprise Developer 3.0 and 4.0 do not have the sentence on references at all. The older products:

- Net Express 4.0 (`lrpdfc`) and 5.0 (`lhclan`) and
  Server Express 4.0 (`lrclan`) have `XML PARSE` with the events of IBM Enterprise COBOL 3, which is `COMPAT`.
- Net Express 3.0 and 3.1, Server Express 1.0 to 5.0 and Object COBOL 4.1 have no XML statements.
- Net Express 5.0 has `XML GENERATE` (`lhpdfc0g.htm`, fetched later) in the words of IBM Enterprise COBOL 3, without `WITH
  XML-DECLARATION`, and tells none of the four points: its only example of `hex.` is pairs of zero digits, which show no
  letters. Its conversion of floating-point items is that of the pages of Visual COBOL.
- The default `COMPAT` of Net Express (GUID-DC36414C) is not that of Visual COBOL.

The four points were searched for on the web too (2026-12-17), and again in the pages of Enterprise Developer and
Visual COBOL 2.1 to 2.3 (which have the words of 3.0 to 11.0, with no page `GUID-958A71F1`), Net Express 5.1 WS1
and 6.0 and Server Express 5.1 and 6.0; nothing settles them. Among what was found, "XML considerations" of Visual
COBOL 4.0 (GUID-FC9A4AF5) is about the XML Extensions and not this syntax. Search record in
[evidence.md](evidence.md#mf-xml-four-points). So the refusals stay, each pinned by the test
`xml_of_micro_focus`.

### Object-oriented COBOL of IBM

For IBM, classes and methods written in COBOL are executed as the Language Reference and the
Programming Guide of Enterprise COBOL 6.4 describe them. On z/OS such classes are Java classes, and
`java.lang.Object` is the root of all of them. Here no Java is executed: the classes of a run are
those given with it, in any of its files, and `java.lang.Object` is only the root, with the method
`equals`, which the Programming Guide names, and `NEW`.

- `CLASS-ID` with `INHERITS` and one parent, the `REPOSITORY` paragraph with or without the external
  name (without it, it is derived as in the manual), `FACTORY` and `OBJECT` with their
  `WORKING-STORAGE`: one copy of the factory data for each class, one of the instance data for
  each object, also of what it inherits.
- `METHOD-ID` with `USING BY VALUE` and `RETURNING`, `LOCAL-STORAGE`, `EXIT METHOD` and `GOBACK`.
  Methods are recursive. Overloaded methods are told apart by their signature: the Java types of the
  parameters, by the table of the Programming Guide, and of literals by its rules, such as `int`
  for an integer of at most 9 digits and `double` for a floating-point literal.
- `INVOKE` of an object, a class, `SELF` and `SUPER`, with the name of the method as a literal or, for a
  universal object reference, in an item; `NEW` with `RETURNING`; `ON EXCEPTION` and
  `NOT ON EXCEPTION`. Without `ON EXCEPTION`, a method which is not there ends the program.
- `USAGE OBJECT REFERENCE`, universal or of a class, with `VALUE NULL`; `SET` of them, also to `NULL`
  and `SELF`, and comparisons of them, with `NULL` too. A typed one can only be set to an object
  of its class or one inheriting from it.
- `RECURSIVE` programs, which the client of a class has to be. Their `WORKING-STORAGE` is the same in
  all calls, and their `LOCAL-STORAGE`, their parameters and the copies `BY CONTENT` and `BY VALUE`
  for the programs which they call are their own in each, also in one which comes before the
  call before it came back.

These are refused:

- Classes of Java, such as `java.lang.String`: `INVOKE` of them, and classes which inherit from one,
  even when the program only names them. `jobjectArray` in the `REPOSITORY` paragraph, and
  `JNIENVPTR`, as the services of JNI are those of Java.
- `NEW` with `USING`, which is only for Java classes, and arguments `BY REFERENCE` or `BY CONTENT`.
- Object references in `MOVE`, `DISPLAY` and `INITIALIZE`, as the manual only has them in `SET`, `INVOKE`,
  `CALL` and conditions. `INITIALIZE` of a group leaves them as they are.
- A recursive call of a program or method which uses pointers.

Objects are never freed, which a program cannot tell.

GnuCOBOL has no object orientation, so these are refused for it. Micro Focus has its own, see
[below](#object-oriented-cobol-of-micro-focus).

### Object-oriented COBOL of Micro Focus

For Micro Focus, native OO COBOL is executed as "OO Programming with Object COBOL" of Server
Express 2.0 (1999) and the reference of its class library describe it; the syntax is that of
HRLHLHOOXT01 to 08. The class library of Visual COBOL 3.0 to 11.0 could not be checked, as its
reference (nxrclr.chm) is not here. The tests are the `micro_focus_*` ones in
`crates/cobaltite-interp/tests/objects.rs`.

#### Classes and objects

- `CLASS-CONTROL` in the `OBJECT SECTION`, which names the file of each class; a class is found by that name among the files of the run.
- `CLASS-ID` with `INHERITS FROM` and `DATA IS PROTECTED`, `PRIVATE` or `RESTRICTED`.
- A class without `INHERITS` is the root of a hierarchy of its own: its class object still has `new` of the metaclass Behavior, but its objects have no method of Base (11.3).
- The names of the classes of `CLASS-CONTROL` as values, after `USING` of `INVOKE` and in `SET`: "It creates a data item for each class named. At run-time, these data items hold an object handle to the class object" (5.1.2); not into an object reference of a class.

The data of classes and objects:

- The `WORKING-STORAGE` of a class, which all its objects share (11.5.2).
- `CLASS-OBJECT` with its `OBJECT-STORAGE`, of which the class object has one copy for each class of its hierarchy (11.4.1).
- `OBJECT` with its `OBJECT-STORAGE`, one copy for each object, also of what it inherits (11.3.2).

#### Initialization of a class

The `PROCEDURE DIVISION` of a class, which holds "class initialization code", in sentences before the methods (11.4.1): "it is only ever executed once during an application run", and "a class is guaranteed to be loaded and initialized by the time it receives its first message" (11.4.2).

- It is executed just before the first message to the class, to an object of it or of a class which inherits from it; those of the classes it inherits from first, as each has a copy of their data.
- When exactly a class is loaded the manual says "you can't predict", so a program whose output depends on it is not one which the manual tells the outcome of.
- Refused for a class extension, as the manual does not tell when it is executed: a class "is guaranteed to be loaded and initialized by the time it receives its first message" (opclap of Server Express 4.0 SP2), and an extension gets none.

#### WITH DATA

`WITH DATA` after `INHERITS` and after `EXTEND`, by which a class uses the data of the class it inherits from or extends by name.

- "the WITH DATA clause causes the Checker to look for two files: a.cls and a.ins", copyfiles of the definitions of the class object data and the instance data, which it "inserts ... at the start of the Object-Storage Sections".
- A class with `DATA IS PROTECTED` (or `RESTRICTED`) makes them, starting "with all the definitions for inherited data" (11.3.2.1 of "OO Programming with Object COBOL" of Server Express 2.0), "generated by the Compiler from the Object-Storage Sections", the class being compiled first (15.2.1).
- Its data is then that of the class it inherits from: "the data item that gets updated is instanceItemA held in instance object B1's storage" (11.3.2.2).
- The definitions are copied as they are written, `VALUE` and `REDEFINES` too, from the source of that class, which comes before in the run. What text the files hold, no manual tells (lrooxt of Object COBOL 4.1, Net Express 3.0, 3.1 and 4.0, and HRLHLHOOXT02 of Visual COBOL 11.0 have only the rules; OOCTRL L of HRCDRHCDIR4U adds comments on folders to them), and the layout and the values are all of them that a run can see.
- Level-78 constants come along with them. A constant of the Object-Storage Section of the class object is used, after it, also by the class methods, the instance data and the instance methods, as "a constant-name may be used wherever a literal appears in a format" (GUID-286A88B5 of Visual COBOL 11.0) and "your COBOL system replaces each reference to a constant-name by its value" (8.1.1 of lrpdf4 of Object COBOL 4.1): it is no data, which "may only be accessed in class methods" (17.9.1 of lrooxt of Object COBOL 4.1). So does the class library of Personal COBOL 1.1 (1996) does: `maxNumberBytes` and `objectReferenceSize` of `base.cbl`, used in the classes which inherit from it WITH DATA. One whose value is a hexadecimal numeric literal, as `H"0FFFFFFF"`, counts as that number in a `PICTURE` and in `OCCURS` (HRLHLHCLANU014F002). A constant-name is also the `VALUE` of an item, as `VALUE objectReferenceSize` of `bag.cbl`.
- Base of the class library needs no source in the run, which has Base of its own: a class which inherits `WITH DATA` from it, directly or through classes which do, gets its two constants, `maxNumberBytes` (`H"0FFFFFFF"`) and `objectReferenceSize` (4). They are all the data of Base: `base.cbl` of Personal COBOL 1.1 has nothing else in either Object-Storage Section, and the class library reference of Server Express 4.0 SP2 names no data of Base. `dependnt.cbl`, `callback.cbl` and `exptnmgr.cbl` of that library inherit so (test `micro_focus_with_data_of_base_pcw`).

Refused as the manuals say:

- a class whose data is private, by `DATA IS PRIVATE` or by having no `DATA` phrase (HRLHLHOOXT02);
- a class which comes after the one which inherits from it;
- data in the Object-Storage Section of a class extension (17.3);
- the WORKING-STORAGE of an object with OOCTRL(+W), as only the Object-Storage Section is written to the files.

ISO2002, under which "OBJECT-STORAGE is not written to .cls/.ins" (HRCDRHCDIR3V), is itself refused.

#### Class extensions

Class extensions, `CLASS-ID. extension-name-1 EXTEND class-name-1` (17.3 of lrooxt of Object COBOL 4.1 and Server Express 2.0, HRLHLHOOXT03), are executed:

- "a COBOL call statement to extension-name-1", by the name of its file in `CLASS-CONTROL`, registers its methods, which then belong to class-name-1 and so to all classes which inherit from it, "existing and new"; `SUPER` in them is that of class-name-1.
- A method of an extension which no `CALL` registered ends the run when it is invoked, as the manual says the `CALL` "must be executed before".
- Its own WORKING-STORAGE, as "the only other sections that may be specified in the Data Division of a Class Extension are the Working-Storage Section and the Linkage Section" beside an empty Object-Storage Section (17.3).
- With OOCTRL(-W) that of its CLASS-OBJECT and OBJECT paragraphs, as it "cannot declare new class or instance data of its own, although it can declare its own working storage" (opmfdi of Server Express 4.0 SP2): one copy of each, which its methods reach (test `micro_focus_class_extensions`, and `oo-extension-data-mf` compiled and in Java).
- With +W that of a paragraph would be its Object-Storage Section, which is empty, so it is an error.

Refused:

- `CALL` of it with `USING` or `RETURNING`;
- messages to the extension itself;
- a method which a class has more than once with its extensions, as the manual does not tell which one is executed (checked: 17.3 of lrooxt of Object COBOL 4.1, opmfdi of Server Express 4.0 SP2, HRLHLHOOXT03 of Visual COBOL 11.0, and the web: an extension "adds methods", with the effect "as if you had changed and recompiled class A", and no page tells what a class with two methods of one name does).

#### OOCTRL

The options of OOCTRL (HRCDRHCDIR4U of Visual COBOL 8.0 and 11.0):

- +F, by which the names of methods have no case, -G, the defaults which all pages give; A, L and Q change nothing here.
- +P makes the types of parameters known to the run-time system for COM, which changes nothing here, but "the number of parameters in any method called or declared is limited to 31, plus an optional return value" (optrbl of Server Express 4.0 SP2), so a method declared or invoked with more is refused (test `micro_focus_parameter_types`).
- W is kept:
  - with +W the WORKING-STORAGE of an object or class object is its object storage, one copy for each ("the Working-Storage Section is treated as the Object-Storage Section", lrooxt of Server Express 2.0, HRLHLHOOXT01), and with -W that of a method keeps its values between calls (HRLHLHOOXT07);
  - with -W that of an object or class object is read "as a Working-Storage Section", whose "scope ... is restricted to the factory (class object) or instance object in which the section appears", beside its Object-Storage Section (opmfdi of Server Express 4.0 SP2): one copy, which all its objects share (tests `micro_focus_working_storage_of_objects`, and `oo-shared-data-mf` compiled and in Java).

Which one is the default, the manuals do not agree:

- +W on the page of the directive of Visual COBOL and in the OO book of Server Express 4.0 SP2 ("The default is OOCTRL(+F-G-P+Q+W)", optrbl);
- -W in the reference of native OO COBOL of Visual COBOL (HRLHLHOOXT01), in lrooxt of Object COBOL 4.1, Net Express 3.0, 3.1 and 4.0 and Server Express 2.0, and in the directives of Server Express 1.0, 2.0 and 2.2 (cyadir).

So:

- Up to level 11 (Object COBOL 4.1, Net Express 3.0 and 3.1, Server Express 1.0 to 2.2) every page gives -W, so it is the default there (MF:11 and MF:SX2.0 in `micro_focus_working_storage_of_objects`).
- From level 12 on the pages of one version disagree (optrbl and cyadir of Server Express 4.0 SP2, HRCDRHCDIR4U and HRLHLHOOXT01 of Visual COBOL 8.0 and 11.0), so there the WORKING-STORAGE of an object or class object needs OOCTRL(+W) or (-W).
- That of a method keeps its values with -W (HRLHLHOOXT07), and with +W it is "Working-Storage to mean Local-Storage in methods" (cyadir of Server Express 1.0, 2.0, 2.2 SP1 and 4.0 SP2; those of Visual COBOL do not tell of it), so each call starts from its VALUEs (`oo-local-data-mf` compiled and in Java); from level 12 on, without OOCTRL W it is refused.
- With +W "a Local-Storage Section or Object-Storage Section, respectively, must not be specified" (cyadir of Server Express 2.0; HRCDRHCDIR4U the same), so an OBJECT-STORAGE SECTION beside it is an error.

Refused:

- OOCTRL(-F), which leaves the names of the methods which a program invokes in their case, "for Java", whose method names "are case-sensitive", while no page tells of the case of those of COBOL (an INVOKE "must contain the method-name contained in the METHOD-ID paragraph", lrooxt of Object COBOL 4.1).
- OOCTRL(+G), class data global to instances, which every page from Object COBOL 4.1 on calls "not recommended" and tells no more of, not how names are found nor which copy an object of a subclass reaches (checked: lrooxt of Object COBOL 4.1, cyadir of Server Express 2.0, optrbl of 4.0 SP2, lhooxt01 of Net Express 5.0, HRCDRHCDIR4U and HRLHLHOOXT01 of Visual COBOL 11.0).
- The WORKING-STORAGE of an object or class object without OOCTRL(+W) or (-W) from level 12 on, as the pages of one version disagree, and so that of a method too.

#### Methods and INVOKE

- `METHOD-ID` with the name as a literal or a word; `USING`, also `BY VALUE`, and `RETURNING`, which are as for a program which is called (11.6.1, 13.1.13 of lrpdf9); `LOCAL-STORAGE`, `EXIT METHOD`.
- `INVOKE` of a class, an object reference, `SELF`, `SELFCLASS`, `SUPER` and `NIL`, with the name of the method as a literal or in an item.
- `USING` `BY REFERENCE`, `BY CONTENT` and `BY VALUE`, with `SELF`, `SELFCLASS`, `NIL` and the names of classes as arguments too; `RETURNING` and `GIVING`.
- For Micro Focus, unlike ISO2002, `BY CONTENT`, `BY VALUE` and the name in an item are for any object reference (13.1.13 of lrpdf9, HRLHLHPDF90D).
- The arguments are the items as the `INVOKE` is executed (HRLHLHPDF90D): an item of the `OBJECT-STORAGE` of SELF passed to a method of another object, also one of the same class, is that of SELF, which `BY REFERENCE` changes (test `micro_focus_object_storage_passed_to_another_object`, and `oo-object-storage-arguments-mf` compiled and in Java).
- A method is found by its name, in any case, as OOCTRL(+F) folds names, in the class and those it inherits from, then for a class object in Behavior, then in Base.

If none has it, Base sends "doesNotUnderstand" back to the object (11.3.1):

- A method of that name which a class has of its own is executed if it has no parameters and no `RETURNING`, and the program goes on after the `INVOKE`; without one the run ends.
- It gets the message from "whatdidntIUnderstand" of Base, "Return the message this object did not understand. This should only be called for a user defined exception handler for the doesnotunderstand message otherwise, you may get unpredictable results" (clbase25 of Server Express 2.0 and 4.0 SP2): a CharacterArray with the message, for the innermost such method which still runs, if the object is the same; otherwise the run ends.
- +F folds the name in a literal to lower case; whether it folds that in an item, no page tells, so a message with upper case letters is refused (test `micro_focus_what_was_not_understood`, and `oo-not-understood-mf` compiled and in Java).

Refused:

- `SELFCLASS` in a class method, which is the metaclass Behavior.
- A "doesNotUnderstand" of a class's own with parameters or `RETURNING`, or for an `INVOKE` with `RETURNING`, as the manual does not tell what it gets (the message it gets from "whatdidntIUnderstand", clbase25); and a message which an object of a class without Base has no method for.
- `ON EXCEPTION` of `INVOKE`: it is in none of the formats of Micro Focus which were checked, the images of Server Express 2.0 (lrooxt14) and of Enterprise Developer and Visual COBOL 3.0 to 11.0 (lrpdf922, HRLHLHPDF922), and the text of INVOKE in all of these, in Object COBOL 4.1 (lrooxt) and in Net Express 3.0, 3.1 and 4.0 (lrpdf9, lrooxt) tells of no exception or overflow; search record in [evidence.md](evidence.md#mf-oo-invoke-on-exception).

#### NIL and null object references

- `NIL`, "an object reference referencing a nil object", which the Checker inserts into each program (11.7): it is null, as "An object handle with value x"0000" always refers to the NilObject" (14.2.1).
- It is no reserved word in Visual COBOL (HRLHLHARES01U005), so an item of that name is used instead.
- Object references are `NULL` at first, also where the other data is spaces: "A data item of class object is initialized to null" (lrpdf4, HRLHLHPDF40R).
- `INITIALIZE` sets them as pointers (HRLHLHPDF90B): to `NULL` with INITPTR, to identifier-2 of `REPLACING OBJECT-REFERENCE`, and FASTINIT copies them.

Messages to a null object reference, and so to `NIL`, go to the NilObject, "the object invoked whenever you try to invoke an object with a null object reference" (clnill00, 10.6.1):

- its `equal`, "Return true if anObject is equal to NULL", as 1 or 0 (clnill06);
- `shallowCopy`, `copy`, `deepCopy` and `finalize` ("Cannot finalize this class. Return Null"), which give back `NULL` (clnill0a, clnill03, clnill04, clnill07);
- `asParameter`, "Return NULL" in PIC 9(9) COMP-5, which is 0 (clnill01);
- `getAddress`, `NULL` in a POINTER (clnill08);
- `display`, which displays "nil" without ending the line, as `display` of Base (clnill05);
- `new`, which raises an exception "as there can be no instances of NULL" (clnill09).

The pages of all but `equal` and `shallowCopy` are in the copy of the class library reference of Server Express 4.0 SP2 of Rocket Software (amc.rocketsoftware.co.jp/manuals/SE40SP2), not in those of Server Express 2.0 on the Wayback Machine. For a name which it does not have, the run ends with "doesNotUnderstand" (10.6.1).

Refused, of the NilObject (clnill02):

- `storingObjects`, whose page (clnill0b) does not tell what it gives back for the NilObject: it has the words of those of intrinsic and Association, "whether this static structure contains objects or not" (clintr0p, classn0t), and the NilObject is no such structure. Server Express 2.0 has the same page; search record in [evidence.md](evidence.md#mf-oo-nilobject-storingobjects).
- The methods of Base and Behavior, of which the reference does not tell what the NilObject does with them.

#### Methods of Base and Behavior

Of the class library:

- `new` of Behavior; `initializeClass` of Behavior, an "Empty initialization method for classes" (clbeha0c);
- `isClass`;
- `finalize`, which destroys the object and gives back `NULL`, so a method invoked on it later ends the run;
- `class`, the class object;
- `copy` and `basicCopy`, a shallow copy;
- `equal`, whether it is the same object, as 1 or 0 (17.2.1);
- `hash`, "the object reference to the object" (17.3), here a number of Cobaltite's own.

Of Base for an object, with the name of its class in lower case, as "checkaccount" for CheckAccount (17.4.1):

- `className`, that name in a CharacterArray (clbase06);
- `description`, "an instance of the class checkaccount" in a CharacterArray (clbase0j, 17.4.1);
- `display`, which displays that description (clbase0m).

In a source read in Shift_JIS, EUC-JP or another encoding, the class library gives these names in that encoding, as the program has all its names, not as their UTF-8: `口座α` for the file "口座Α" is X'8CFB8DC083BF' in Shift_JIS and X'B8FDBAC2A6C1' in EUC-JP.

- The same holds for `Name` of Behavior (clbeha0i), `displayRecursion`, the description of a class object, what the system exception handler displays, and the message which `whatdidntIUnderstand` gives (clbase25).
- A name in lower case with a character which the encoding does not have, or has more than one code for, is refused, as which bytes the program gets is not known: `å`, the file "Å" (the angstrom sign U+212B) in lower case, in Shift_JIS and EUC-JP.
- A user-defined character (gaiji) of Shift_JIS, X'F040' to X'F9FC', which is read as U+E000 to U+E757, goes back to its one code (the mapping of CP932), here as in every place where characters of the source are made bytes again (`encode_with` of cobaltite-core).
- `whatdidntIUnderstand` checks the message for upper case letters on its characters, so `飛ぶα` is given back (clbase25).
- Tests: `run_time_names_class_names_in_the_encoding_of_the_source_clbase06`, `class-names-shift-jis-mf` and `class-names-euc-jp-mf` compiled, and `class_names_in_the_encoding_of_the_source_clbase06` in Java.

`respondsTo` of Behavior (clbeha0m): whether the class object has a method of the name in a CharacterArray, of its class, one it inherits from, Behavior or Base, in any case and without spaces at its end, as for `INVOKE`; 1 or 0. The page says "Return true if this class responds to the message lnkMessage" (clbeha0m of Server Express 2.0 and 4.0 SP2), while the source of Behavior in Personal COBOL for Windows 1.1 sends `implements` to the class and each class it inherits from, which asks about the methods of their instances. As the two disagree, the page is followed, so a method only of the instances gives 0 (test `micro_focus_character_array`).

Other methods of Base and Behavior, as their pages tell:

- `basicnew`, "Return an instance of the receiver", as `new` (clbeha05), and `Name`, "Return the name of this class", in a CharacterArray as `className` (clbeha0i), whose pages are in the copy of Server Express 4.0 SP2.
- The predicates `isBitmap`, `isColor`, `isDesktop`, `isIcon`, `isMenu`, `isMenubar`, `isMenuParent`, `isPopUp`, `isPrinter`, `isProcessItem`, `isSequenced`, `isSubMenu`, `isWindow` and `isDBCSCharacterArray` ("Answer true if the receiver is a bitmap, else answer false", clbase0z, and the like) give 0 for an object of a class written in COBOL and for its class object.
- `isComp5` and `isCompX` "Return 0" (clbase12, clbase13).
- `isMetaClass` gives 0 of Base and 1 of Behavior (clbase1b, clbeha0e).
- `doIdleProcessing` does nothing and gives 1 (clbase0p).
- `prepareToBeSaved`, `readyForApplicationStart` and `initializeClassExtension` do nothing (clbase1o, clbase1p, clbeha0l).
- `species` is `class` (clbase22).
- `baseClass` is the class itself, which is no clone (clbeha04).
- `superclass` is the class object of the class it inherits from, and is refused for one which inherits from Base (clbeha0o).
- `isTypeOf`, `isSubclass` and `isimmediatesubclass` take the class object of a class written in COBOL (clbase1j, clbeha0f, clbeha0n).

Tests: `micro_focus_other_methods_of_base_and_behavior`, and `oo-base-methods-mf` compiled and in Java.

Where those pages fall short, the class library source of Personal COBOL for Windows 1.1 ("Copyright (c) Micro Focus Ltd 1991, 1996") settles these:

- `size` and `sizeInBytes` give 4, its `objectReferenceSize`, in PIC 9(9) COMP-5 (clbase20, clbase21);
- `containsCharacters` and `containsDBCSCharacters` give 0 (clbase0c, clbase08);
- `description` and `display` of a class object are "the class " and the name, from `Description` of Behavior;
- `displayRecursion` displays "...recursive reference to ", the description and "...", without ending the line (clbase0n);
- `implements` gives 1 if the class itself has an instance method of the name, in any case, not one it inherits (clbeha0b);
- `malloc` gives the address of new memory of the size, of one byte for 0 (clbase1m), whose contents CBL_ALLOC_MEM does not initialize (prcblr) and a program cannot count on, and raises the exception 89 if there is none; `dealloc` frees it (clbase0f);
- `CompatibilityError` raises the exception 10 and gives back what the exception handler gives back (clbase09).

Tests: `micro_focus_methods_of_base_from_its_source`, and `oo-base-source-mf` compiled and in Java.

The other methods of Base and Behavior are refused:

- `className` for a class object, as Base gives the name of the class of the receiver (the source of Base in Personal COBOL for Windows 1.1), which for a class object no page tells;
- `className`, `description`, `display` and `displayRecursion` for an object of a class whose CLASS-ID in lower case is not the file which CLASS-CONTROL gives it, as the manual does not tell which of the two names the class at run time (11.2);
- `implements` of a class which a registered class extension extends, as the source of Behavior looks in the method dictionary of the class and no page tells whether that has the methods of its class extensions;
- `dealloc` of an address which `malloc` did not give, as "This memory must have been allocated using malloc method" (clbase0f);
- those of events (`dispatchEvent`, `doEvent`, `setEvent`, `translateEvent`, `translateEventToSignal`), of the classes of the GUI class library;
- each of the others with the page which does not tell enough, which its error names:
  - the spies (`addSpy`, `addSpyCallback`, `removeSpy`, `removeSpyCallback`: clbase01, clbase02, clbase1s, clbase1t);
  - `getSignalHandlers` (clbase0v), `disconnectSignal` (clbase0k), `removeSignalDependant` (clbase1v), `duplicatesNotOK` (clbase0r);
  - `copyContents` (clbase0e), `deepCopy`, `deepfinalize`, `deepfinalizeWithDepth` and `reallydeepfinalize` (clbase0g, clbase0h, clbase0q, clbase1q);
  - `getTraceLevel` and `setTraceLevel` (clbase0w, clbase1z);
  - `isDBCSEnvironment` without the rule `run.dbcs-environment` (clbase14; the source of Base asks CBL_GET_OS_INFO, see DBCSCharacterArray below);
  - `registerBaseMessageFile` (clbase1u);
  - `allClasses`, `allInstances`, `allmethods` and `immediatesubclasses` (clbeha01, clbeha02, clbeha03, clbeha0g);
  - `getFileName` (clbeha08), `GetNumberOfObjects` (clbeha09), `handlefromfilename` and `handlefromfilenameAndClassName` (clbeha0a, clbeha0h), and `newIndexedInstance` (clbeha0k).

#### The component framework

The component framework, "an alternative mechanism for objects to communicate" (chapter 21 of "OO Programming with Object COBOL", opfwcm), is executed:

- `makeComponent` makes an object a component (clbase1l);
- `defineOutSignal` defines a signal which it sends, `defineInSocket` (clbase0i; `declareSocket` in the chapter) an input socket, and `defineInSignal` maps a signal of a socket to a method;
- `connect` with the input component and the socket (21.2.3), or with the output component too (clbase0a), and `connectTo` (clbase0b) connect them;
- `signal` with the name and, if it has one, an object invokes the methods of the sockets which recognize the signal "in the order that the components were connected together", passing the object, and a socket which does not recognize it ignores it (21.2.4);
- `isOutputSignal` and `isInputSignal` give 1 or 0 (clbase1d, clbase17), and after `duplicatesOK` a signal defined again is ignored (clbase0s);
- the names are null-terminated, "up to 32 characters long" (21.2.1, 21.2.2), read in the encoding of the source, strictly, as the names of methods; a name is the same bytes.

`defineOutSignal`, `defineInSignal`, `declareSocket` and `signal` are not on the page of Base (clbase00), but the chapter and the pages of `connect` send them to components. The class library source of Personal COBOL for Windows 1.1 (1996), which was checked too, has no component framework yet.

Refused, as no page tells what happens then:

- a name defined again (a signal without `duplicatesOK`, a socket, the method of a signal on a socket);
- a signal which the component did not define;
- a component connected twice to one socket;
- a method without a parameter for a signal with an object or the other way round, or with RETURNING;
- a component which `finalize` destroyed;
- a name in other bytes of the same characters as one before, such as X'FA5C' after X'ED40' (both U+7E8A in Shift_JIS), as the pages tell only that the names are null-terminated (21.2), not whether such two are one; and bytes which are no character of the encoding.

Tests: `micro_focus_components`, `run_time_names_component_signals_in_japanese_clbase0a` (Shift_JIS and EUC-JP, also in Java), and `oo-components-mf` compiled and in Java.

#### Delegates

`setDelegate` of Base, "Specify an object (aDelegate) that acts as the delegate for this object if the message is not understood" (clbase1x), and `removeDelegate`, "Remove any delegate for this object" (clbase1r), are executed:

- a message which neither the classes of the object nor Behavior and Base have goes to the delegate with the parameters and `RETURNING` of the `INVOKE`, as DelegateManager, "used internally by the class library", determines "whether a message should be forwarded on (delegated to) another object, when the original receiver has not understood the message" (cldelg00);
- the delegate is an object written in COBOL, whose own "doesNotUnderstand" may then get the message, or of the class library.

Refused, as no page tells:

- `setDelegate` with null;
- a delegate of an object whose class has a "doesNotUnderstand" of its own;
- a message to `SUPER`;
- delegates which lead back to the object;
- `copy` of an object which has a delegate.

#### becomes

`becomes` of Base, "Change references to this object to point to lnkObject and vice versa" (clbase04): the two objects swap places, so that each reference to one refers to the other, with its data and its class. The page is the same in Server Express 2.0 and 4.0 SP2.

Refused, as the page tells no more than that and "It is not advised to send this message to a class or to send a class as a parameter":

- a class object;
- a null parameter;
- an object which has a delegate, dependents or is one, or for which the ExceptionManager registered a handler;
- `becomes` while a method of one of the objects is executing, whose SELF and data would change under it.

#### Dependents

Classes written in COBOL which inherit from Dependent, `Dependent is class "dependnt"`, "an abstract class" whose superclass is Base: "To use the dependency mechanism, subclass Dependent" (cldepn00). They have the methods of Base, and those of Dependent, which the pages describe without the parameters the dependents get, as the source of Dependent of Personal COBOL for Windows 1.1 (dependnt.cbl, 1996) has them:

- `addDependent` adds the dependent once and sends it "addAssociate", a method of Dependent, so that an object which does not inherit from it stops the run (cldepn01);
- `changed` and `deleted` "Send the changed message to all the Dependents of this object" (cldepn02, cldepn04) with their own parameter, so that a dependent without a method of its own of that name sends it on to its dependents;
- `removeDependent` removes one if it is there and `removeDependencies` all (cldepn07, cldepn06);
- `finalize` "Cleans up the dependency links before finalizing this object".

A class object, as "The notification scheme only works for instances and not classes" (cldepn00), does not understand them.

When the source of Dependent is in the run, as `dependnt.cbl` itself, that is the class of the file `dependnt`, and its methods are executed instead; the same holds for Base and `base.cbl`. The interpreter, compiled programs and the Java translation do so (tests `micro_focus_dependent_of_the_run_pcw`, `oo-dependent-source-mf`, `dependent_of_the_run_pcw` of cobaltite-java). For Base and `base.cbl` this rests on the same code, but it is tested only in the interpreter, with the class library itself (`class_library_classes_run_pcw`).

Five classes of the Personal COBOL 1.1 class library run as they are, each with a driver that names the pages it rests on: delegate, recurset, text, event and dependnt (test `class_library_classes_run_pcw` of cobaltite-interp).

- It reads the sources from `reference/` or from the folder that COBALTITE_PCW names, and says "Skipped" without them, as they are not in the repository.
- What the rest of the library still meets is in [todo.md](todo.md), "Executing whole programs of the references".

Refused:

- `changed` and `deleted` to more than one dependent, which get it in the order of an IdentitySet, which no page tells;
- `changed` and `deleted` without their parameter, which the dependents then get as null;
- a message which comes back to an object which sent it on;
- `getDependents`, "a list of dependents" (cldepn05) of a class which no page names, which dependnt.cbl does not have;
- `copy` of an object which has dependents or is one.

Objects of the class library which inherit from Dependent have the same methods: the collections, CharacterArray and ByteArray among them (clcoll00, clarry00), and Callback and entryCallback (clentr00). A Filename, whose superclass is Base (clflnm00), is no dependent. Refused for them:

- a message whose method in the class-library source of Personal COBOL 1.1 copies the object while it has dependents or is one:
  - `copy` and `basicCopy`, base.cbl;
  - `do`, `select`, `collect`, `detect`, `reject` and the other methods which iterate over a copy, sequence.cbl, bag.cbl, valueset.cbl and dictinry.cbl;
  - the conversions such as `asArray` (clcoll03), which send `withAll`, collectn.cbl;
  - `copyWith` and `display` of an OrderedCollection or SortedCollection, dynarray.cbl;
- one which copies an argument which has them (`addAll` (clcoll02), `removeAll`, `withAll`, `addAllFirst` and `removeAllAssociations`, which send it `do` or the like, and `resetValue`, which sends it `copy`);
- `deepCopy` (clcoll0g) of a collection with such an element.

A shallow copy (clbase03) has the same lists of dependents and associates as the object, which the `finalize` of the copy empties and destroys (dependnt.cbl), which no page tells of. The pages are the same in Server Express 2.0 and 4.0 SP2, and no other manual here tells of dependents.

Tests: `micro_focus_dependent`, and `oo-dependent-library-mf` compiled and in Java.

#### CharacterArray and ByteArray

CharacterArray, `CharacterArray is class "chararry"` (clchar00), and ByteArray, `ByteArray is class "bytearry"` (clbyar00), which "stores strings as objects", are executed. Both are subclasses of Array, and their pages say the same of these methods.

To make one:

- `withLengthValue` and `withByteLengthValue`, from as many bytes of an item (clchar1f, clchar1h, clbyar1e, clbyar1g);
- `withAll`, a copy of another of the class (clchar1d; clbyar1c of Server Express 1.0);
- `withValue`, from a string which ends with a null (clchar1g, clbyar1f);
- `withSpaceOrNullTerminator` (clchar1i, clbyar1h) and `fromBuffer`, to the last character which is not a space or a null (clchar0n, clbyar0m), whose pages of ByteArray are in the copy of Server Express 4.0 SP2 (amc.rocketsoftware.co.jp/manuals/SE40SP2), not in those of 2.0 and 1.0;
- `ofReferences` raises an exception (clchar15, clbyar14);
- `new` and `withLength` make one of a size whose "contents are undefined" (clchar14, clchar1e, clbyar13, clbyar1d): of it, until `setValue`, `moveValue` or `resetValue` gives it characters, only these and its size, `containsCharacters`, `finalize` and `isClass` are executed.

Of an instance:

- `display`, its characters (clchar0k);
- `getValue`, into an item at least as long (clchar0p);
- `getValueZ` and `asParameter`, with a null after them (clchar0r, clchar07);
- `getValueWithSize`, of at most its size (clchar0q);
- `setValue`, "the same number of bytes ... as the current size" (clchar19);
- `moveValue`, cut or filled with spaces to its size (clchar12);
- `resetValue`, which "also resets the size" (clchar18);
- `atPut` of a character in `PIC X` and `at` into one, which raise an exception outside 1 to the size (clchar0b, clarry01);
- `sizeInBytes` and `size` (clchar1a, clseqn11);
- `equal`, 1 or 0 (clchar0l), and `equalsIgnoreCase` (clchar0m), of ASCII letters;
- `containsCharacters` (clchar0h);
- `asCOMP5` of digits only (clchar02);
- `indexOfSubCollection` from a position in it (clchar13);
- new ones by `concat` with another of the class or an instance of cobolpicx (clchar0f), `concatZ` (clchar0g), `copyFromTo` within it (clchar0i), `asLowercase` and `asUppercase` of ASCII (clchar06, clchar0a), `asInternalFilename`, without quotes or apostrophes at both ends (clchar05), `trimBlanks` (clchar1c), `reverse` (clseqn0x), `asCharacterArray` and `asByteArray` (clchar01, clbyar01);
- an Array by `asArrayOfSubStrings`, split at characters up to x"20" (clchar1b), and an OrderedCollection by `asSeparateLines`, split at x"0A" (clchar09);
- `asPicX`, an instance of a clone of cobolpicx for its length (clchar08), and `asCOMP5Object`, what `asCOMP5` gives in an instance of COBOLComp5 (clchar03);
- `asHEX` of one to eight hexadecimal digits, in PIC 9(9) COMP-5 (clchar04, clbyar04);
- `copy` of a CharacterArray, a new one with its characters, as chararry.cbl invokes `basicCopy` of Base (clbase0d, clbase03), and that `basicCopy`;
- `finalize` and `isClass` of Base.

Where the pages are silent, chararry.cbl of Personal COBOL for Windows 1.1 (1996), the source of CharacterArray, tells it:

- `compareTo` (-1, 0 or 1), `lessThan`, `greaterThan`, `lessThanOrEqual`, `greaterThanOrEqual`, `GreaterThanbyLengthValue` and `lessThanbyLengthValue` (clchar0e, clchar0z, clchar0s, clchar10, clchar0t, clchar0v, clchar11), whose pages tell no order, compare as alphanumeric items, the shorter one with spaces after it, with a CharacterArray, a ByteArray or an instance of cobolpicx; so does `equal`, and `equalsIgnoreCase` and `equalsIgnoreCasebyLengthValue` (clchar17, whose page breaks off) in upper case;
- `hash` (clchar0x), from the last character which is not a space back to the first, 47 times what it has so far and the character, refused where that has more than nine digits on the way;
- `description` (clchar0j), its characters between quotation marks;
- `isCompatible` (clchar0y), 1 whatever the collection;
- `withSpaceTerminator` (clchar1j), up to the first space, though its page tells of a null;
- `ofValues` (clchar16), what `new` makes;
- `growTo` (clchar0u), which chararry.cbl inherits from SequencedCollection (class "sequence"), with low-values after the characters and the receiver given back;
- `asSeparateLines` makes no line of no length.

ByteArray, whose source Personal COBOL does not have, does what chararry.cbl tells where picx.cbl does the same, as "The CobolPicx class provides the same functionality as ByteArray" (clbyar00): the comparisons, `equal`, `hash`, `asSeparateLines` and `growTo`; `isCompatible` only with a ByteArray.

"display" of the class library does not end the line: "display" of a collection displays all its elements "between parentheses" by sending each one "display" (17.4.1), and the tutorial of collections has `display " "` after "display" of a CharacterArray (7.1).

##### In a double-byte environment

By the rule `run.dbcs-environment` (see DBCSCharacterArray below), where chararry.cbl does otherwise "if not isSBCSEnv":

- `withValue`, `withSpaceTerminator` and `withSpaceOrNullTerminator` give the whole work to DBCSCharacterArray (lines 130, 157, 185);
- `withByteLengthValue` asks it "isDBCSStringByteLengthValue" (line 85), `atPut` "charLengthInBytes" of the character (line 773), and `setValue` "isDBCSStringLengthValue" (line 487), which `withLengthValue` sends (line 64), and so `concat`, `asLowercase`, `asUppercase`, `asSeparateLines`, `trimBlanks`, `description` and `equalsIgnoreCasebyLengthValue` by it (lines 574, 658, 746, 694 and 714, 849, 1077, 438).

What is executed by the value of the rule:

- With `false`, the single-byte way is executed.
- With `true`, these are refused, as DBCSCharacterArray is.
- With `"system"`, those which give the whole work to DBCSCharacterArray are refused, as no page tells what it gives, and the others are executed only where the bytes which that reads have none of x"80" or more, else refused with the name of the rule.

`moveValue` and `concat` also ask the argument "containsDBCSCharacters" (lines 1014, 548), which of a CharacterArray or of cobolpicx is that of Base, false (base.cbl), as in a single-byte environment: `moveValue` is executed with each value, as are `fromBuffer`, `withAll` and `copy`, which do not branch. ByteArray, of which there is no source, does not branch. Interpreter, compiled programs and Java alike.

##### Methods of CharacterArray and ByteArray which are refused

The other methods of CharacterArray and ByteArray are refused, among them:

- those which read the contents of one which `new`, `withLength` or `ofValues` made, before `setValue`, `moveValue` or `resetValue` gives it characters, as they are undefined (clchar14, clchar1e, clbyar13, clbyar1d), and chararry.cbl makes it by "oopsnewindexedinstance" and "initialize", which set none;
- `getValueWithSizeAtPosition`, as the page does not tell whether its offset counts from 0 or 1 (clchar0w, clbyar0v, the same in Server Express 2.0), and chararry.cbl has no such method;
- `getAddress` (clchar0o, clbyar0n), as the characters of objects of the class library are not in storage of the run which a pointer addresses;
- `charLengthInBytes`, as which characters are double-byte depends on a code page (clchar0c);
- `asHEX` of other contents (the same in Server Express 2.0 and 4.0 SP2, and cldbar06 of DBCSCharacterArray; chararry.cbl has no `asHEX`);
- a `hash` which has more than nine digits on the way, which the COMPUTE of chararry.cbl does not hold;
- one of the two classes with the other where the class of the receiver is taken, as an argument of `equal` or in a collection;
- reading or writing past the end of an item;
- a class which inherits from CharacterArray.

Of ByteArray, where chararry.cbl and picx.cbl differ or picx.cbl has no such method:

- `description` (clbyar0i), of the class of the receiver by chararry.cbl but a CharacterArray by picx.cbl;
- `equalsIgnoreCase` and `equalsIgnoreCasebyLengthValue` of strings of other lengths which differ only by spaces at their end, true by chararry.cbl but false by picx.cbl;
- `withSpaceTerminator`, whose name and page (clbyar1i) disagree;
- `ofValues` (clbyar15);
- `isCompatible` with another class;
- `copy` and `basicCopy`, as no source of ByteArray tells whether it has a `copy` of its own.

Of the methods which only the copy of Server Express 4.0 SP2 has, which chararry.cbl does not have:

- `getDBCSClass` and `getSBCSClass`, "the class used for dbcs environments" (clchar1k to clchar1n), and `asDBKatakana`, `asDoubleByte`, `asHiragana`, `asSBKatakana` and `asSingleByte` (clchar1o to clchar1s), as no page tells what makes a run a double-byte environment, as for dbcspicx and DBCSCharacterArray;
- `AsUnicode`, as the page does not tell the encoding nor the class (clchar1t);
- `fromResource`, `ToOEM` and `ToOEMInLine`, of resources and the OEM character set of the system (clchar1u, clchar1w, clchar1x);
- `initializeClassExtension`, whose page holds the texts of other methods (clchar1v).

The pages of these methods in Server Express 2.0 and 4.0 SP2 were read again on 2026-12-17 and tell no more; no other book here uses them. Personal COBOL for Windows 1.1 has the source of CharacterArray, but none of ByteArray, Filename or DBCSCharacterArray (of which it has only the compiled DBCSARRY.GNT).

#### DBCSCharacterArray

DBCSCharacterArray is refused, by the rule `run.dbcs-environment`, which tells whether the run is in a double-byte environment. Neither the class library reference (`isDBCSEnvironment`, clbase14) nor the chapters of DBCS of the Language Reference (lhdbcs01, lhedbc01, of the directives of the compiler) tell what makes a run one:

- The source of Base in Personal COBOL for Windows 1.1 takes it as bit 0 of the DBCS support which CBL_GET_OS_INFO gives (base.cbl), and on UNIX the locale is LANG with its codepage (cyaenv).
- chararry.cbl and picx.cbl of 1996 read an EXTERNAL item, dbcsEnvironmentStatus, which none of those sources sets.

The values of the rule:

- The dialects have `"system"`: then `isDBCSEnvironment` and DBCSCharacterArray are refused, with the name of the rule.
- With `false`, `isDBCSEnvironment` answers 0, and DBCSCharacterArray is refused: "It is illegal to create instances of DBCSCharacterArray in a single-byte environment" (cldbar00), and no page tells what follows.
- With `true`, it answers 1, and DBCSCharacterArray is refused as well, as the pages leave open what it does:
  - which bytes make a character of one byte or two (`charLengthInBytes`, cldbar0l; `atAndByteLength`, cldbar0i) depends on the code set of the locale, such as Shift-JIS or EUC in Japanese (cyswit, lhedbc01) or the code sets of Chinese and Korean (gsfeat), which no page of the class library names;
  - `at` and `atAndByteLength` give a character in a GROUP (cldbar0g, cldbar0i), and no page tells its size nor where a character of one byte is in it;
  - EUC has characters of three bytes, which "one byte or two" (cldbar0l) leaves out;
  - `asUppercase` and `asLowercase` (cldbar0e, cldbar09) do not tell whether letters of two bytes change.

Personal COBOL 1.1 has no source of DBCSCharacterArray (its class library has base.cbl and guibase.cbl about the environment, and chararry.cbl and picx.cbl which call DBCSCharacterArray), and the pages are the same in Server Express 2.2, 5.0 and 5.1 (SE22, SE50, SE51 on the site of amc); the books of Net Express here have no pages of the class library, and those of amc start at Server Express. Interpreter, compiled programs and Java alike.

#### Filename

Filename, `Filename is class "filename"` (clflnm00 of the copy of Server Express 4.0 SP2), "an operating system filename", is executed.

To make one:

- `withValue`, from a string which ends with a null (clflnm13);
- `withName`, from a CharacterArray (clflnm12);
- `withLengthValue`, from as many bytes of an item (clflnm11);
- `withBufferLengthValue`, without the spaces at their end (clflnm14).

Of an instance:

- `getValue`, the name into an item at least as long (clflnm0l);
- `getValueZ` and `asParameter`, with a null after it (clflnm0m, clflnm04);
- `size` and `sizeInBytes`, of the name, in PIC 9(9) COMP-5 (clflnm0y, clflnm0z);
- `copy` (clflnm09);
- `equal` and `equalsIgnoreCase` with another Filename, as of CharacterArray (clflnm0a, clflnm0b);
- `asExternalFilename`, a CharacterArray of the name in quotation marks (clflnm02);
- `containsCharacters`, 1 (clflnm08);
- `exists`, `IsDirectory` and `sizeOfFile`, of the file of that name, which is taken as it is, with 0 for one which is not there (clflnm0c, clflnm0n, clflnm10);
- `setPathZ`, `setBasenameZ` and `setExtensionZ`, of names such as those of their examples, c:\dos\fred.txt with a path which ends with "\" and one point after it (clflnm0x, clflnm0t, clflnm0v), and `setPath`, `setBasename` and `setExtension` the same with a CharacterArray, the class whose objects `withName` takes as a name (clflnm0w, clflnm0s, clflnm0u, clflnm12);
- `finalize` (clflnm0g) and `isClass` of Base.

Refused (clflnmzz):

- `basename`, `extension`, `path` and `filenameWithOutDir`, as their pages do not tell the class of the object which they give back, a CharacterArray or a Filename, of which a path is one too (clflnm05, clflnm0e, clflnm0r, clflnm0f);
- `setBasename`, `setExtension` and `setPath` with an object of another class than CharacterArray;
- the methods which set a part of other names;
- `fullfilename`, whose page tells what `basename` gives back (clflnm0j);
- `AppendDir`, whose example puts c:\windows\tmp where c:\dos was (clflnm01);
- `expandWildcards`, `findFirst` and `findNext`, as the pages do not tell which wildcards there are nor the order of the files (clflnm0d, clflnm0h, clflnm0i);
- `containsDBCSCharacters`, whose page tells what `containsCharacters` does (clflnm07);
- `IsHidden`, `IsReadOnly` and `IsSystemFile`, as the pages do not tell which files of the system these are (clflnm0o, clflnm0p, clflnm0q);
- `asInternalFilename`, "Return the internal filename" (clflnm03);
- `getAddress`, which gives back an address in an OBJECT (clflnm0k);
- `sizeOfFile` of a directory or of more than 999999999 bytes;
- a Filename in a collection.

Server Express 2.0 has the same pages but those of `withLengthValue` and `withName`, and Server Express 2.2, 5.0 and 5.1 have the same pages word for word (search record in [evidence.md](evidence.md#mf-oo-filename)): the summary of the class of 2.2 and 5.0 (clflnm00) names what `basename`, `extension`, `path`, `filenameWithOutDir` and `fullfilename` give back "lnkPath", but not its class. Personal COBOL for Windows 1.1 has no source of Filename; its Base gives false for `containsDBCSCharacters` (base.cbl), which does not tell what that of Filename, which has a page of its own, gives. The class library is not in the books of Visual COBOL and Enterprise Developer here, and no book here uses Filename.

#### The class event

event, `event is class "event"` (clevnt00 of the copy of Server Express 4.0 SP2), which "contains information about an event raised by an object":

- `withObjectEventId`, which will "Create a new event object for lnkObject and lnkEventId" (clevnt05), an object reference, which can be null, and a PIC 9(9) COMP-5 item;
- of an instance, `getId` (clevnt02) and `setId` (clevnt04), in PIC 9(9) COMP-5;
- `getObject`, "the object that received the event" (clevnt03), the one it was made for;
- `finalize` and `isClass` of Base.

Refused:

- `new` of Base, as no page tells which object and id such an event has;
- `dispatchEvent` and `setEventTo` of Base, which send events, are not executed.

#### Dictionaries

A Dictionary (`dictionary is class "dictinry"`, cldict00) "ofValues" with the class Association itself (`Association is class "associtn"`, classn00) as its template, for keys and data which are objects (7.3):

- `atPut`, `at`, `atOrNil`, `includesKey`, `removeKey`, `includes`, `occurrencesOf` of the data, `size` (clbagg0d), `isEmpty` (clcoll0s) and `finalize`;
- keys and data are compared as a collection does, by "equal" (7.1): of Base, which compares the object references, of the NilObject and of CharacterArray;
- `at` and `removeKey` of a key which it does not have raise an exception, which ends the run as no handler is registered (20.2.6).

An IdentityDictionary (`identitydictionary is class "idictnry"`, clidic00) "ofValues" with Association as its template, as a Dictionary above, but which finds a key "only if the dictionary contained the same object reference". Keys which are intrinsic data it compares by their bytes, and its data by "equal" for `includes` and `occurrencesOf`, as the class-library source of Personal COBOL for Windows 1.1 (idictnry.cbl, dictinry.cbl, 1996) has them where the pages are silent.

##### Dictionaries "ofAssociations"

A Dictionary or IdentityDictionary "ofAssociations", which "will actually store instances of assocTemplate" (cldict0r): "the actual dictionary only stores the object handles to the associations" (opfwcl), so what `setData` of one stores is what `at` gives back.

- `add` of an instance of its template, which "If the dictionary already contains this association then it is not added" (cldict01);
- `atPut`, which stores the data in the association of the key or makes a new association (cldict07);
- `associationAt` (cldict02), `includesAssociation` and `removeAssociation` of one which it holds (cldict0p, cldict0y);
- `at`, `atOrNil`, `includesKey`, `removeKey`, `size` and `isEmpty` as of a Dictionary "ofValues";
- `finalize`, which destroys the associations first (cldict0h), but not their keys and data (clcoll0n).

dictinry.cbl of Personal COBOL 1.1 looks for an association by "equal", which an association has of Intrinsic and which compares the keys (intrnsic.cbl, associtn.cbl):

- so another association with the key of one which it holds is not added, is included, and `removeAssociation` of it removes that one;
- `removeAssociation` of an association of a key which it does not hold raises exception 12, "The element searched for does not exist" (oocobol.err);
- `includes` and `occurrencesOf` look for the data.

Refused, as no page tells: an instance of another template.

##### Methods of both kinds of dictionary

Of both kinds of Dictionary and IdentityDictionary, as the pages and, where they are silent, dictinry.cbl tell:

- `keyAtData` of data which it holds once and `keyAtDataByIdentity` of an object (cldict0k, cldict0o), which raise an exception for data which it does not hold;
- `atOrNil` of a key which it does not hold gives low-values for intrinsic data (cldict06);
- `keys`, a ValueSet of the keys of the size of the dictionary (cldict0l);
- `data` and `associations` of a dictionary of one entry or none, and `data` of entries whose data are all the same, an OrderedCollection (cldict0c, cldict03; of one "ofValues" `associations` is refused, as dictinry.cbl makes values of the template of the associations);
- `display` and `displayKeysAndData` (clcoll0i, clcoll0j) of a dictionary of one entry or none, or of entries which all show the same: "(", then for each entry the data, or the key, "->" and the data, each shown by its `display` (a CharacterArray, a ByteArray or cobolpicx data as its characters, null as "nil", clnill05), and a space, then ")", without ending the line, as collectn.cbl and dictinry.cbl do;
- `copy` and `basicCopy`, a shallow copy (cldict0a, cldict08);
- `deepCopy`, a shallow copy of key, data pairs and of one "ofAssociations" a copy of each association (cldict0d, collectn.cbl);
- `copyEmptyWithSize` (cldict0b);
- `grow` (cldict14);
- `deepFinalizeWithDepth` of a depth of 1 or more, which finalizes the associations, or the keys and data which are objects, and then the dictionary (cldict0g, clcoll0m);
- `removeAllAssociations` of the associations of another Dictionary "ofAssociations" (cldict10), which raises exception 10, "Collections are incompatible", for one of the other kind;
- `ofValuesAuto` and `ofAssociationsAuto`, which make the association template of the key and data templates (cldict0v, cldict0s).

`remove`, `ofReferences` and `withAll` raise exception 16, "Class should not implement this method" (cldict0x, cldict0t, cldict13, base.cbl).

##### Iterators of dictionaries

The iterator methods of Dictionary and IdentityDictionary, of a dictionary of one entry or none, as dictinry.cbl of Personal COBOL 1.1 has them:

- `do` and `doWithOutCopy` pass the data (cldict0e, cldict0f), `keysdo` the key (cldict0n) and `keysAndDatado` the key and then the data (cldict0m), each an object reference or the data of its template;
- `select` and `reject` give back a new dictionary of the same kind with the entries kept (cldict11, cldict0w), the same associations of one "ofAssociations";
- `associationsDo` and `associationsDoWithOutCopy` pass the associations of a dictionary "ofAssociations" (cldict04, cldict12).

Of more than one entry whose data are all the same, `do` and `doWithOutCopy` too, and `select` and `reject` when the method gives back the same for all, as no order can be seen in what they pass and give back. Interpreter, compiled programs and Java alike.

Refused:

- the others of more than one entry, as a Dictionary is a ValueSet, which "stores non-ordered elements" (cldict00, clvalu00), and no page tells in which order the entries are passed (dictinry.cbl passes them in the order of a table of the hashes of the keys, see below);
- `select` and `reject` whose method gives back 1 for some of the entries but not for all, after it has been sent to each, as which entries the new dictionary holds depends on that order;
- `associationsDo` and `associationsDoWithOutCopy` of a dictionary "ofValues" with an entry, which holds no instances of Association, as dictinry.cbl passes the key and the data as it stores them;
- `reverseDo`, `collect`, `detect` and the other iterators which it inherits from ValueSet, which dictinry.cbl does not have and which would pass an entry as it is stored.

Tests: `micro_focus_iterators_of_dictionaries` and `micro_focus_order_of_dictionaries`, and `oo-dictiter-mf` and `oo-dictionary-order-mf` compiled and in Java.

##### The places of the keys

The places of the keys of a Dictionary, and keys with an "equal" and a "hash" written in COBOL, are as dictinry.cbl and valueset.cbl of Personal COBOL 1.1 have them where the pages are silent:

- A Dictionary has as many places as the size it was made with (cldict0u, cldict0r).
- `findKey` sends "hash" to the key (clbase0x), starts at its remainder by the capacity, and sends "equal" (clbase0t) to the key in each place, with the key which it looks for, until one gives back 1 or a place is empty.
- `atPut` and `add` first grow it when seven tenths of the capacity is not more than its size, to (capacity + 5) × 2 places, and add the entries again in the order of their places, sending "hash" again, and "equal" to the key which they add ("ofValues", by "equalbyLengthValue" of Association) or to the key in the place ("ofAssociations", by "equal" of Intrinsic).
- `removeKey` and `removeAssociation` put the entries after it into their places again (fixCollisionsFrom), sending "hash" and "equal".
- `grow` (cldict14) adds them again too, and `deepCopy` of one "ofAssociations" adds the copies to a dictionary of the capacity of its size.
- Keys of intrinsic data have the hash of their class. An IdentityDictionary sends neither (idictnry.cbl).
- The interpreter, compiled programs and Java call the methods, "equal" giving back 1 or 0 in PIC X COMP-5 and "hash" a PIC S9(9) COMP-5.
- `setkey` and `setValue` of an association which a Dictionary "ofAssociations" holds (classn0r, classn0s) move the new key into it, which stays in its place, where `findKey` finds it by the new key only if it starts there or before it (associtn.cbl).

Refused, as no page tells:

- a key with an "equal" of its own but the "hash" of Base, which is the object handle;
- a key with a "hash" written in COBOL in a dictionary of keys without one, or the other way round, as their places depend on hashes of the class library which are not kept;
- a negative hash;
- "equal" which says that two keys which it holds are equal while it puts them into their places again;
- `setkey` and `setValue` where the place of the association or the hash of the new key is not known, and of an IdentityDictionary, whose hashes of object handles are not kept;
- `select`, `reject` and `collect` of a dictionary whose keys have such methods.

##### The order of the entries

Of Dictionary, what depends on the order of the entries where that order could be seen is refused, as no page tells it. dictinry.cbl of Personal COBOL 1.1 has the order of a table of the hashes of the keys, but a Dictionary is a ValueSet, which "stores non-ordered elements" (cldict00, clvalu00), and "In non-indexed collections, elements are not stored in a defined order" (opfwcl), so there is none to rely on. The pages of the class and the Object-Oriented Programming guide were checked for an order or for a use which does not depend on one; search record in [evidence.md](evidence.md#mf-oo-dictionary-order).

Refused so:

- `display` and `displayKeysAndData` of entries which do not all show the same;
- the iterators which pass keys or associations, of more than one entry, and those which pass data which are not all the same (see above);
- `data` of more than one entry whose data are not all the same, and `associations` of more than one entry;
- `keyAtData` of data which it holds more than once, as "the first occurrence" (cldict0k) is the first in that order and the keys are never the same;
- `removeAllAssociations` of a dictionary with itself.

Also refused of Dictionary:

- `display` and `displayKeysAndData` of a key or data which is not a CharacterArray, a ByteArray, cobolpicx data or null;
- `removeAllAssociations` of two dictionaries "ofValues" of the same templates, as whether they are compatible depends on the class of Association they were made with;
- `deepFinalizeWithDepth` of a depth of 0, or of 2 or more with an element which is a collection;
- data of a class which has an "equal" or "hash" of its own: only the places of the keys send such methods (above), and the comparisons of data refuse them; the other collections send "equal" ([Methods of Collection](#methods-of-collection));
- a CharacterArray compared with an object of another class.

#### SystemDictionary, SymbolTable and CobolComp5Association

The SystemDictionary (`systemDictionary is class "systemd"`, clsyst00), which "Enables you to store objects associated with 32 character keys":

- `at`, `atPut`, `removeKey` of a key of 32 characters, and `atz`, `atzPut`, `removeKeyz` of a null-terminated one, which systemd.cbl of Personal COBOL 1.1 fills with spaces (clsyst01 to clsyst08);
- `new` raises exception 16 (clsyst06).

Refused:

- keys which begin with "MFCL", which "all class library keys" begin with, as the class library keeps none of its own here;
- a key without a null in 33 characters, longer than "a maximum of 32 bytes";
- an empty null-terminated key, of which systemd.cbl moves a reference modification of length zero.

A SymbolTable (`SymbolTable is class "symbtab"`, clsymb00): `new` (clsymb04), `atPut` and `atOrNil` of a key which is "a null-terminated string which can be up to 32 characters long" (clsymb02, clsymb01), `size`, `isEmpty` and `finalize`. Refused:

- a key which ends with a space, as the pages do not tell whether it is the key without the spaces;
- the other methods, of which the pages do not tell what they do with such keys, in Server Express 2.0, 4.0 SP2 and 5.1 alike, and of whose file symbtab.cbl Personal COBOL 1.1 has no source.

CobolComp5Association (`CobolComp5Association is class "compasoc"`, clcmpa00), which "maps pic x(4) comp-5 items to object references": as a clone of Association of COBOLComp5 keys and object data, as compasoc.cbl of Personal COBOL 1.1 makes it.

#### Bags and sets

A Bag (`Bag is class "bag"`, clbagg00) "ofReferences", "a collection which stores non-ordered elements", compared by "equal" as above: `add`, `addwithOccurrences`, `includes`, `occurrencesOf`, `remove` of one there, `size`, `isEmpty`, `isIndexed` (0) and `finalize`.

Of Bag, refused: `remove` of an element which it does not have, which the page does not tell; and null elements. Its `copy` (clbagg04) and its iterators (clbagg05) are executed, see [Methods of Collection](#methods-of-collection) and [Iterators of collections](#iterators-of-collections).

A ValueSet (`ValueSet is class "valueset"`, clvalu00) "ofReferences", in which "Duplicates are not allowed", compared by "equal" as above, and an IdentitySet (`IdentitySet is class "iset"`, cliset00), which "compares object references instead of values":

- `add`, `includes`, `occurrencesOf` (one or zero, clvalu0b), `remove` without `RETURNING` (an exception when it is not there, clvalu0f), `size`, `hash` (the size, clcoll0o), `isEmpty`, `capacity`, `grow`, `copy` (shallow, clvalu05), `concat` and `minus` with a Bag, Array, OrderedCollection or set (clvalu04, clvalu0a) and `finalize`;
- "equal" is sent only to elements in the places which "findElement" probes from the place of the hash (below);
- an element equal to one there is not added, also by `concat`: "If you attempt to add a duplicate element, it is ignored" (clvalu01 of Server Express 1.0, as the copy of 2.0 lacks the pages `add`, `do` and `includes` of ValueSet); the class page settles the tutorial, which tells both that it "will cause an exception" and that it "will not be added a second time" (opcolu).

Refused:

- `remove` lists no returning parameter but says it returns the element, so `RETURNING` with it is refused;
- `minus` with a collection which compares otherwise is refused too, as no page tells which comparison is used.

A ValueSet and a Bag find their elements by places, as valueset.cbl and bag.cbl do, so an element with an "equal" and a "hash" written in COBOL is executed (test `micro_focus_collections_send_equal`):

- a ValueSet sends "hash" to the element it looks for, starts at the remainder by its capacity, and sends "equal" to the element in each place until one says true or a place is empty ("findElement" of valueset.cbl);
- `add` grows it first when seven tenths of the capacity is not more than its size, to (capacity + 5) × 2 places, adding the elements again in the order of their places; `grow` does the same, and `capacity` then gives the new size;
- `remove` empties the place, and the elements after it are put in their places again ("fixCollisionsFrom");
- a Bag keeps a Dictionary of its elements and their counts (bag.cbl), so `add`, `occurrencesOf` and `remove` look for the element in it, twice where bag.cbl asks "includesKey" and then "associationAt" or "at".

An element with an "equal" of its own but the "hash" of Base, the object handle, is refused, as no page tells its places. An IdentitySet compares object references and sends neither.

#### Arrays and OrderedCollections

An Array (`Array is class "array"`, clarry00) "ofReferences", "an indexed collection of objects" whose indices "range in value between 1 and the size of the array":

- `atPut` and `at`, which raise an exception outside of them (clarry01, clarry02);
- `first` and `last` (clseqn0g, clseqn0o), `size`, `includes`, `occurrencesOf` (clseqn0r);
- `growTo` without `RETURNING` (clseqn0k);
- `add`, which raises an exception (clarrd01);
- `finalize`.

An element which `atPut` did not store holds what no page tells, so using it is refused.

An OrderedCollection (`OrderedCollection is class "ordrdcll"`, clordc00) "ofReferences", in the order of `add`, `addFirst`, `addLast`, `addAfter`, `addBefore`, `addAfterIndex` and `addBeforeIndex`:

- `at`, `atPut` of an element added before (7.1), `after`, `before`, `first`, `last`;
- `remove`, `removeAtIndex`, `removeFirst`, `removeLast`;
- `size`, `capacity` and `clear` while it has not grown, as no page tells by how much it grows;
- `includes`, `occurrencesOf`, `isEmpty` and `finalize` (cldyar, clseqn).

What the pages call an exception ends the run, as no handler is registered (20.2.6). A collection as an element of another one is refused, as its "equal" compares its elements (clseqn0d).

Of an Array and an OrderedCollection, and of a SortedCollection those which keep its order:

- `firstIndexOf`, `lastIndexOf` and `firstIndexOfIdentity` between two indices, which give back 0 if the element is not there (clseqn0h, clseqn0p, clseqn0i);
- `isatIdentity` (clseqn0m);
- `indexOfSubCollection` from an index, which gives back 0 if the Array, OrderedCollection or SortedCollection is not there (clseqn0q);
- of an OrderedCollection `isat` (cldyar0i);
- of an Array and an OrderedCollection `atAllPut` (clseqn01) and `replaceAll` between two indices (clseqn0w);
- of an OrderedCollection `addAllFirst` and `addAllLast` of the elements of an Array, OrderedCollection or SortedCollection (clordc03, clordc04), and `addSubCollectionFirst` and `addSubCollectionLast` of a part of one, which raise an exception with another object (clordc0a, clordc0b).

Refused, as the pages do not tell:

- indices out of the bounds or in the other order;
- an empty subcollection;
- the elements of a collection which has no order;
- the comparison by identity of elements "ofValues".

`removeFirstandFinalize` and `removeLastandFinalize` of an OrderedCollection and a SortedCollection, "Remove and destroy the first aNumber of elements. Raise an exception if there are fewer than aNumber of elements" (cldyar0r), "the last" (cldyar0s; the same in Server Express 2.0 and 4.0 SP2). How they destroy them the pages do not tell; as dynarray.cbl of Personal COBOL for Windows 1.1 (1996) does:

- each element of a collection "ofReferences" gets "finalize", from the first or from the last: its own method written in COBOL, which gets no arguments, or that of Base, which destroys it, as it does an object of the class library;
- the elements of a collection "ofValues" get none.

Refused:

- "finalize" to a class object, as no page tells what it does then;
- a message to the collection while its elements get "finalize", as here they are all removed at first, while dynarray.cbl removes each after its "finalize".

##### New collections of their species

The methods of an Array, an OrderedCollection and a SortedCollection which make a new collection of their species, an Array or an OrderedCollection, as "Return OrderedCollection as the species of SortedCollections" (clsrtd0d):

- `copyFromTo` (clseqn05, cldyar0c), `copyReplace` (clseqn06, cldyar0d), `copyReplaceAll` (clseqn07, cldyar0e), `copyWith` (clseqn08, cldyar0f), `copyWithOut` (clseqn09, cldyar0g), `reverse` (clseqn0x, cldyar0q);
- `insertAllAfter` of an Array and an OrderedCollection (clseqn0l, clordc0c), `concat` (clseqn04), `copyEmpty` and `copyEmptyWithSize` (clcoll0e, clcoll0f);
- `replaceSubCollection` (clseqn0z), which changes the collection.

Where the pages are silent they do what the class library of Personal COBOL for Windows 1.1 (1996) does:

- `concat` makes a collection of the species of its argument, to which it sends `insertAllAfter` (sequence.cbl), so with a SortedCollection it raises the exception of clsrtd08;
- `copyReplaceAll` of an Array looks for the next occurrence after the last one (sequence.cbl);
- a new OrderedCollection has the capacity which dynarray.cbl gives it, twice the size of the collection for `copyReplaceAll`;
- with fewer elements from fromSource than between the indices `replaceSubCollection` raises exception 4, "Size of the replacement collection does not match size indicated by indices" (sequence.cbl, oocobol.err), and of a SortedCollection the exception of `atPut` (clsrtd05);
- `copyWith` of a SortedCollection sends `copy`, which keeps the sort method, and `add` to the copy (dynarray.cbl), so the copy is a SortedCollection with the element where `add` puts it (srtdclln.cbl), which may ask the sort method written in COBOL.

Refused:

- overlapping occurrences for `copyReplaceAll` of an OrderedCollection, which dynarray.cbl looks for from the position after the last one;
- an empty collection to replace;
- indices out of the bounds or in the other order;
- a collection which has no order as the argument.

Tests: `micro_focus_copies_of_sequenced_collections`, `micro_focus_sorted_collection`, and `oo-sorted-mf` compiled and in Java.

#### SortedCollection

A SortedCollection (`sortedcollection is class "srtdclln"`, clsrtd00 of Server Express 4.0 SP2) "ofReferences" and "ofValues": `add`, `addAll`, `addNoSort` and `reSort` put the elements in the order of the sort method (clsrtd01 to clsrtd03, clsrtd0a).

- By default it sends "lessThanOrEqual" to its elements of objects: a method written in COBOL, as "There is no default method for this in Base" (opfwcl), or that of a CharacterArray or ByteArray (clchar10, clbyar0z).
- `setSortMethod` names a method of an object written in COBOL which gets two elements and gives back 1 if the first comes first, 0 if not, in PIC X COMP-5 (clsrtd0c, opfwcl, rhclex05).
- Each such method is entered from the INVOKE, which goes on when it comes back, as after the initialization of a class.
- Elements "ofValues" are compared by "lessThanOrEqualByLengthValue" of the template: of COBOLComp5 and cobolcompx as binary numbers without a sign (clintr0g), of SignedCobolComp5 with one (clscm506), of cobolpicx as COBOL compares characters (picx.cbl).

Which elements are compared, in which order, and where equal elements go, the pages do not tell (searched for on 2026-12-17 in the local manuals and on the web: opfwcl of Object COBOL 4.1, Server Express 2.0 and REUZE 6.0d says only "duplicates allowed"). srtdclln.cbl of Personal COBOL for Windows 1.1 (1996) settles it:

- `add` looks for the place by halves and puts the element after those which the sort method puts before it ("indexForInserting"), so after equal ones by "lessThanOrEqual";
- `addAll` adds the elements at the end, and `reSort` and `setSortMethod` leave them as they are, then each sorts them all by its quicksort ("sort"), so `setSortMethod` also sorts the elements which are there;
- `withAllandSortMethod` (clsrtd0e) makes one with the template and the size of aCollection, then sends `setSortMethod` and `addAll`;
- `withAll` of SortedCollection, OrderedCollection, Array, Bag, ValueSet and IdentitySet, "Creates a new instance of a collection with the same members as aCollection" (clcoll14, clarrd03), makes one with the template and the size of aCollection and adds its elements as `addAll` does (collectn.cbl), to an Array one after the other (arrayed.cbl).

Tests: `micro_focus_sorted_collection_by_its_source`, and `oo-sorted-mf` compiled and in Java.

`atPut` and `insertAllAfter` raise an exception (clsrtd05, clsrtd08); the methods of OrderedCollection which keep the order are as above. Of a SortedCollection also `atAllPut` (clsrtd04), after which its elements are all equal, so in order, and `finalize` (clsrtd07), which destroys it as that of the other collections does.

Refused:

- `setSortMethod` and `withAllandSortMethod` of a collection "ofValues" (the method gets object references);
- `withAll` of an Array or OrderedCollection with a Bag, ValueSet or IdentitySet, whose order no page tells;
- `setSortEntry`, whose page tells of a parameter which it does not have;
- other methods after `addNoSort` before `reSort`, which "has undefined behavior" (clsrtd03);
- a message to a collection while it sorts;
- `replaceAll` of a SortedCollection (clsrtd09), as the page does not tell whether it puts the new element where the sort method puts it.

#### Methods of Collection

The methods of Collection which a Bag, a ValueSet, an IdentitySet, an Array, an OrderedCollection and a SortedCollection inherit:

- `asBag`, `asValueSet` and `asIdentitySet` (clcoll04, clcoll08, clcoll05), `asArray` and `asOrderedCollection` (clcoll03, clcoll12), of a Bag, a ValueSet or an IdentitySet only with one element or none, as no page tells their order (dependnt.cbl of Personal COBOL 1.1 asks it of its dependents; tests `micro_focus_unordered_with_one_element_or_none_pcw`, `oo-unordered-one-mf`);
- `isCompatible`, by the template (clcoll0r);
- `addAll` and `removeAll`, which send `add` and `remove` with each element (clcoll02, clcoll0y, cldyar02), so an Array raises the exceptions of clarrd01 and clseqn0v;
- `indexOf`, 0 if the element is not there (clcoll0q);
- `isIndexed`, true for all but a Bag (clcoll0t, clbagg08);
- `containsCharacters` of a collection of cobolpicx (clcoll0c);
- `display`, "(", each element and a space, ")" (clcoll0i);
- `AsSeparatedString` and `As0ASeparatedString` (clcoll06, clcoll0z);
- `capacity` of an Array and a Bag, their size (clcoll09);
- also `copy` of a Bag (clbagg04), `atNoGC` of an OrderedCollection, which does what `at` does (cldyar05), and of an Array `grow`, to twice ten more than its size (clseqn0j), and `remove`, which raises an exception (clseqn0v).

Where the pages are silent, as collectn.cbl, sequence.cbl and bag.cbl of Personal COBOL for Windows 1.1 have them.

A number which a method gives back in PIC S9(9) COMP-5, as `size`, also goes into a binary item of four bytes without a sign, as `pic x(4) comp-5` of dependnt.cbl, when it is not below zero: the item after RETURNING is where the method puts it, as for a program which is called (HRLHLHOOXT07), and the bytes are the same. In the interpreter, compiled programs and Java (tests `micro_focus_unordered_with_one_element_or_none_pcw`, `oo-unordered-one-mf`). Below zero it is refused: there the bytes would be another number, which no page says the method gives.

A collection sends "equal" to the element which it holds, with the one which it is given, and an "equal" written in COBOL is executed ("invoke anelement2 as object "equal" using anelement", isat of collectn.cbl and dynarray.cbl; OO Programming with Object COBOL 7.1; clbase0t). An Array, an OrderedCollection and a SortedCollection send it as many times, and in the order, of their source (test `micro_focus_collections_send_equal`):

- `includes`, `firstIndexOf`, `indexOf`, `remove`, `after`, `before`, `addAfter` and `addBefore`: from the first element until one says true;
- `lastIndexOf`: from the last backwards until one says true;
- `occurrencesOf`, `copyWithOut` and `replaceAll`: to each element once;
- `indexOfSubCollection` and `copyReplaceAll`: at each position, to each element of the subcollection until one says false.

So do the interpreter, native code and the Java translation. They do not hash, so "hash" is not sent. A Bag and a ValueSet hash ([Bags and sets](#bags-and-sets)); the data of a Dictionary still refuse elements with an "equal" or "hash" of their own, as which of them get "equal", and in which order, depends on the order of its entries.

Refused:

- what depends on the order of the elements of a Bag, a ValueSet or an IdentitySet (`asArray`, `addAll` of an OrderedCollection with one, `display`);
- `indexOf` of them, which have no index positions;
- `asIdentitySet` of intrinsic data;
- `containsCharacters` of the other collections, as collectn.cbl asks the template, of which no page tells it;
- `display` of elements other than CharacterArrays, ByteArrays and cobolpicx data;
- `AsSeparatedString` of elements other than CharacterArrays or of an empty collection;
- RecursiveSet, "a private class which is used by the class library to prevent recursive display of collections" (clrcrs00, clrcrs02 to clrcrs09), as here `display` of a collection displays no collection, and `getSet` gives back a set of a class which no page tells.

The own `add`, `remove` and `doWithOutCopy` of Collection, which "Raise an exception as this should be implemented by a subclass" (clcoll01, clcoll0x) or "in a subclass of Collection" (clcoll0l), no collection gets, as each has its own.

#### Iterators of collections

The iterator methods of Array, OrderedCollection, SortedCollection, Bag, ValueSet and IdentitySet pass each element to the method of a Callback, written in COBOL: "To use any of the iterator methods you need to provide a Callback object. The Callback is passed each element of the collection as a parameter in turn" (opfwcl). The method gets, after the parameters which `new` of the Callback stored (clcalb05), the element, an object reference or for a collection "ofValues" its data:

- `do`, `doWithOutCopy` and `reverseDo` (clcoll0k, clseqn0b, clseqn0c, clseqn0y, clbagg05, clvalu06, clvalu07, clvalu0g);
- `keysAndDatado` with the index in PIC S9(9) COMP-5 before it (clseqn0n);
- `withDo` with the element of the other collection after it (clseqn12), which raises an exception for collections of different sizes;
- `select` and `reject`, whose method gives back 1 or 0 in PIC X COMP-5 (clcoll11, clcoll0w, clseqn10, clseqn0u, cldyar0t, cldyar0k);
- `collect`, whose method gives back the new element (clcoll0b, clseqn03, cldyar0b);
- `detect` (clcoll0h), which raises an exception if no element is found;
- `findFirst` and `findLast` (clseqn0e, clseqn0f), `removeAllSuchThat` (cldyar0m) and `quitIteration` (clcoll0v).

The new collection of `select`, `reject` and `collect` is one of the species of this one, an OrderedCollection of a SortedCollection (clsrtd0d). Where the pages are silent, they do what collectn.cbl, sequence.cbl, dynarray.cbl, bag.cbl and valueset.cbl of Personal COBOL for Windows 1.1 do:

- `do`, `reverseDo`, `keysAndDatado`, `withDo`, `collect` and `detect` pass the elements of a copy, so the method can change the collection;
- `removeAllSuchThat` removes each element as soon as the method gives back 1;
- `quitIteration` without an iteration does nothing, and `findFirst`, `findLast` and `removeAllSuchThat` do not look at it;
- the exceptions are 6 and 12 of oocobol.err.

Interpreter, compiled programs and Java alike.

Refused:

- a change to the collection by the method while `doWithOutCopy`, `findFirst`, `findLast`, `removeAllSuchThat` or `select` and `reject` of an Array read the collection itself, as no page tells which elements they pass then;
- a Bag or set with two elements which are not equal, as it "stores non-ordered elements" (clbagg00, clvalu00);
- a method of `do` with RETURNING, which its interface does not have (opfwcl);
- `withDo` of collections "ofValues";
- an entryCallback;
- `quitIteration` while the lowest iteration is over another collection, as the page tells of "this collection" but collectn.cbl quits any;
- in Java `collect` of cobolpicx data.

#### Sorted copies, deep copies and deep finalization

Of the same collections:

- `asSortedCollection` and `asDefaultSortedCollection` (clcoll07, clcoll10), which make a SortedCollection with the elements, sorted by the default sort method, and `asSortedCollectionWithSort` (clcoll13), sorted by the method which lnkReceiver and lnkMessage name, as `setSortMethod` does; the new collection has the template and the size of this one, as collectn.cbl of Personal COBOL for Windows 1.1 sends `withAll` to SortedCollection.
- `deepCopy` (clcoll0g, clseqn0a, cldyar0h) makes a collection of the species and the size of this one, an OrderedCollection of a SortedCollection (clsrtd0d), and sends `copy` to each element, as collectn.cbl, sequence.cbl and dynarray.cbl do:
  - a CharacterArray is copied with its characters (`basicCopy` of Base in chararry.cbl, clbase03);
  - a Bag, ValueSet, IdentitySet or Filename as by its `copy` (clbagg04, clvalu05, clflnm09);
  - an object written in COBOL by its own `copy` method, which is asked before the copy is made, and one without such a method by `copy` of Base (clbase0d), a new instance with the same data;
  - a ValueSet adds the copies by its equality;
  - of a collection "ofValues" it gives back a `copy`.
- `deepFinalizeWithDepth` (clcoll0m, clbagg0e) sends `finalize` to each element, a method written in COBOL or that of Base, then to the collection, as `deepfinalize` of collectn.cbl does; with lnkDepth 2 or more an element which is a collection gets `deepFinalizeWithDepth` with one level less.

The test `micro_focus_deep_copy_of_objects_written_in_cobol`, the Java test `deep_copy_of_objects_written_in_cobol` and the compiled `oo-deep-copy-mf` pin this. Interpreter, compiled programs and Java alike.

Refused:

- `deepCopy` of an element of another class of the class library, whose `copy` the class library here does not have;
- `deepCopy` of an element whose own `copy` gives back null, as a collection holds no null element;
- `deepCopy` of a class object, as no page tells what `copy` of a class object makes;
- `deepCopy` of an object without its own `copy` which has a delegate, as no page tells whether the copy has it too;
- `deepCopy` of a SortedCollection "ofValues", whose page tells of a new OrderedCollection while dynarray.cbl gives back a SortedCollection;
- `asSortedCollectionWithSort` of a collection "ofValues", as for `setSortMethod`;
- `deepFinalizeWithDepth` with lnkDepth 0, which its page does not tell, of a collection which holds an object more than once, as the page does not tell whether it destroys it again, and within lnkDepth levels of a Dictionary;
- `displayKeysAndData` (clcoll0j), as collectn.cbl displays each index with `display` of COBOLComp5, which comp5.cbl does not have, so that of Base would display data, which no page tells.

#### Collections of values and the intrinsic classes

Collections "ofValues", which store "intrinsic data instead of object handles" (7.2), are executed:

- a Bag, an Array, an OrderedCollection and a ValueSet "ofValues" of a template (clbagg0b, clseqn0t, clvalu0d);
- a Dictionary or IdentityDictionary of a clone of Association (7.3).

`privatenew` of ValueSet, "PRIVATE. Method to create a ValueSet of any type" (clvalu0e), makes what `ofValues` and `ofReferences` make, which send it with the length of the data of the template or of an object reference (valueset.cbl); with another length it is refused (test `micro_focus_collection_pages`).

The templates:

- A template is an intrinsic class of the library, COBOLComp5 (`COBOLComp5 is class "comp5"`, clcmp500), cobolcompx (`cobolcompx is class "compx"`, clcmpx00) or cobolpicx (`cobolpicx is class "picx"`, clpicx00), which "can store data" four, four and one byte long, or a clone which `newClass` made for another length: "only data of the same length can be stored in collections" (18.2.1, clintr0j).
- A COMP-X item is at most eight bytes long (18.3.1), and so is a COMP-5 one, as `maximumSize` of COBOLComp5 gives 8 in the class-library source of Personal COBOL for Windows 1.1 (comp5.cbl, 1996), where no page tells it.
- `newClass` of Association takes the templates of the key and of the data, or null for a part which is an object (7.3).

##### Association

Instances of Association and of its clones "store key/data pairs" (classn00):

- `keyData` and `key` make one, whose data `key` sets "to low values or NULL" (classn0l, classn0k);
- `getkey`, `getData`, `setkey` and `setData` (classn0e, classn0b, classn0r, classn0q);
- of a part which has a template `keySize`, `dataSize`, `getkeySize` and `getDataSize`, its length in PIC 9(9) COMP-5, and `keyType`, `dataType`, `getkeyTemplate` and `getDataTemplate`, the intrinsic class or clone (classn0m, classn04, classn0f, classn0c, classn0n, classn05, classn0g, classn0d);
- `baseClass` (classn02);
- `storingObjects`, which tells whether a part is an object (classn0t);
- `hash`, that of an intrinsic key (classn0j, associtn.cbl);
- `equalbyLengthValue`, `lessThanbyLengthValue` and `GreaterThanbyLengthValue` of the key, of the length of the key (classn0a, classn0o, classn0i), and of a key which is an object `equalbyLengthValue` by "equal";
- `getValue` and `setValue`, the bytes of the key and then of the data, of intrinsic parts (classn0h, classn0s, intrnsic.cbl);
- `displayKey` and `displayData`, "display" of the part (classn08, classn07);
- `asCharacterArray`, "(", the digits of the key, "->", those of the data and ")", of numbers of one template (classn01, associtn.cbl, which describes the data by the template of the key);
- `deepFinalizeWithDepth` (classn09).

Refused:

- the size and type of a part which is an object, which the pages do not tell;
- `hash` of a key which is an object;
- `getValue` and `setValue` of object parts, whose bytes are object handles;
- `asCharacterArray` of other parts;
- `deepCopy`, whose page has the text of another method in Server Express 2.0, 4.0 SP2, 5.0 and 5.1 alike, and which Personal COBOL 1.1 does not have (associtn.cbl, intrnsic.cbl, base.cbl).

##### The methods of collections of values

The methods of the collections are those above, with data of the length of the template where they take or give back an element: "Because a data item is returned, we can show it using the display verb" (7.2). Data of one template are equal when their bytes are.

Refused:

- other messages to intrinsic classes but those below;
- an IdentitySet "ofValues", which has no object references to compare;
- objects and data in one collection, as "You can't mix objects and intrinsics inside a single collection" (7.2).

##### INVOKE ... AS

`INVOKE item AS class`: "You can send a message to COBOL intrinsic data by using INVOKE...AS", which "uses the data item as an instance of the cloned class" (opfwin, 18.2.2). The class is COBOLComp5, SignedCobolComp5 (below), cobolcompx, cobolpicx, CobolPicX32 (`CobolPicX32 is class "picx32"`), which is "equivalent to sending the "newClass" message to CobolPicX and specifying a 32 character length" (clpi3200), or a clone of one in an object reference. Where the pages of Server Express 4.0 SP2 are silent, the class-library source of Personal COBOL for Windows 1.1 (1996: intrnsic.cbl, comp5.cbl, compx.cbl, picx.cbl) tells what a method does; a page rules where they differ.

Executed:

- `size` and `sizeInBytes` (clintr0l, clintr0n);
- `isComp5` and `isCompX`, true of their own class (clcmp50a, clcmpx09) and false of the others, as of Base (clbase12, clbase13);
- `isIndexed`, true, and `isComponent`, false (clintr0b, clintr0a);
- `setValue`, which sets the item from its parameter, reading "the current size of the Intrinsic" (clintr0k);
- `getValue` (clintr06) of four bytes, as the page gives back PIC 9(9) COMP-5;
- the comparisons `equalbyLengthValue`, `lessThanbyLengthValue`, `GreaterThanbyLengthValue`, `lessThanOrEqualByLengthValue` and `greaterThanOrEqualByLengthValue` (clintr04, clintr0e, clintr09, clintr0g, clintr0f, clcmp50b, clcmp508, clcmpx0a, clcmpx07, clpicx0k, clpicx0h, clpicx0l), of the item and the length and the data of the parameters, numbers without a sign, in the order of COMP-5 or of COMP-X, of 1 to 8 bytes, and characters as COBOL compares them, with spaces after the shorter (comp5.cbl, compx.cbl, picx.cbl), giving a truth value in one byte;
- `hash` (clcmp509, clcmpx08, clpicx0i), for a number the number, for characters 47 times the hash so far plus each character, from the last which is not a space back to the first (picx.cbl);
- `asCharacterArray`, and `description` of a number, a CharacterArray of its digits "with no leading zeroes" (clcmp501, clcmpx01, clintr02), or of the characters (clpicx01);
- `description` of cobolpicx, that of a CharacterArray of its characters (clpicx0e, picx.cbl), which are between quotation marks (chararry.cbl).

Of cobolpicx also:

- `display` (clpicx0f);
- `at` and `atPut` (clpicx06, clpicx07), an index outside the data raising an exception;
- `containsCharacters`, true (clpicx0c, clpicx0d);
- `equalsIgnoreCasebyLengthValue` (clpicx0m), false of other lengths, else after upper case (picx.cbl);
- `asUppercase`, `asLowercase`, `asPicX` and `trimBlanks` (clpicx05, clpicx02, clpicx03, clpicx0o), of which "a static will be returned" with `INVOKE ... AS`, data of the length of the item, the trimmed characters followed by spaces.

To the classes:

- `size` and `sizeInBytes`;
- `maximumSize` of the numbers, 8 (clintr01, clcmp50c, clcmpx0b, comp5.cbl, compx.cbl), and of cobolpicx that of intrinsic, h"0FFFFFFF" (clintr0h; maxnumberbytes of intrnsic.cbl, "Limit is 256Meg" in base.cbl);
- `storingObjects`, false;
- `isComp5` of COBOLComp5 (clcmp507);
- `containsCharacters` of cobolpicx (clpicx09);
- `baseClass`.

PicXToObject (`PicXToObject is class "picxtoob"`) is the class which "newClass" of Association gives "with CobolPicX32 as key and a null object reference as data" (clpixt00).

##### Instances of the intrinsic classes

Instances are made by:

- `new`, of which the page tells only "an undefined value" (clintr0i): low-values, by picx.cbl of Personal COBOL for Windows 1.1 (1996), where `withLength`, whose page tells "low-values" (clpicx0p), is "newClass" and then `new`;
- `withValue` (clintr0q);
- `withLength` and `withLengthValue` of cobolpicx (clpicx0p, clpicx0q).

They answer the methods above, `setValue` and `atPut` changing the instance, and those which give back characters giving back a new instance. Also executed, for an instance and with `INVOKE ... AS`:

- the comparisons with another instance `equal`, `lessThan`, `greaterThan`, `lessThanOrEqual` and `greaterThanOrEqual` (clintr03, clintr0c, clintr07, clintr0d, clintr08), by its size and value, in PIC 99 COMP-5;
- `asCOMP5` and `asCompX`, an instance of its own class itself, else a new instance of the same value and size (clcmp502, clcmp503, clcmpx02, clcmpx03);
- `asPicX` of numbers, an instance of the digits (clcmp505, clcmpx04);
- of cobolpicx `compareTo`, -1, 0 or 1 (clpicx0a), `equalsIgnoreCase` (clpicx0g), `indexOfString`, an index outside the data raising an exception (clpicx0j), `concat` (clpicx0b) and `asSeparateLines`, an OrderedCollection of an instance for each part between line feeds which is not empty (clpicx04);
- `finalize` and `isClass` of Base (clbase0u, clbase10).

Refused, as no page tells:

- an item whose length is not that of the class, as the manual does not tell which bytes the instance has then;
- a parameter of `setValue` shorter than that size, past whose end it would read;
- `getValue` of other lengths, as the page gives four bytes and the source the bytes of the data;
- a hash which has more than nine digits on the way, which the source does not tell;
- `trimBlanks` of spaces only, of which the source would take a part of no length;
- `asHEX` (clcmp504), whose form neither the pages nor the source tell;
- `getAddress` (clintr05);
- an argument which is not an instance of an intrinsic class where one is taken;
- the other methods of the intrinsic classes;
- the object views of identifiers other than `AS OBJECT`, of which the manual of Object COBOL tells nothing.

`INVOKE item AS OBJECT` (HRLHLHPDF922IMG) invokes the method on the object to which the object reference in the item refers, as `INVOKE` of an object reference does. The class library of Personal COBOL 1.1 uses it for the elements of collections "ofReferences", which have no template (associtn.cbl, dictinry.cbl, collectn.cbl). Test: `micro_focus_invoke_as_object`.

##### Intrinsic data in a double-byte environment

By the rule `run.dbcs-environment` (see DBCSCharacterArray above), picx.cbl does otherwise "if not isSBCSEnv", where it asks DBCSCharacterArray:

- "StringLengthInBytes" of the value of the "...byLengthValue" comparisons (clpicx0h, clpicx0k, clpicx0l; lines 123, 192, 268, 304), which `equal`, `lessThan` and the others of intrnsic.cbl send;
- "charLengthInBytes" of the character of `atPut` (clpicx07; line 451);
- "isDBCSStringLengthValue" of the value of `setValue` (line 859), which `withValue` and `withLengthValue` send (intrnsic.cbl; picx.cbl, line 67), as do the methods which make new cobolpicx data of an instance (`concat`, `asUppercase`, `asLowercase`, `trimBlanks`, `asSeparateLines`, `equalsIgnoreCasebyLengthValue`; lines 165, 353, 544, 712, 755, 811, 829), `asPicX` of numbers and of a CharacterArray (comp5.cbl, line 326; compx.cbl, line 279; chararry.cbl, line 816);
- `asCharacterArray` and `description` make a CharacterArray by "withLengthValue", whose "setValue" asks the same (chararry.cbl, lines 64 and 487).

A Dictionary compares keys and data of a template by "equalbyLengthValue" of the template (dictinry.cbl, line 954), and a collection "ofValues" other data as they are (collectn.cbl, line 269; valueset.cbl, dynarray.cbl).

- With `false`, the single-byte way is executed.
- With `true`, these are refused, as DBCSCharacterArray is.
- With `"system"`, they are executed only where the bytes which that reads have none of x"80" or more, as those are single-byte characters in every code set (cyswit, lhedbc01, gsfeat), else refused with the name of the rule.

Interpreter, compiled programs and Java alike; Java takes no data of x"80" or more in any case.

##### SignedCobolComp5 and dbcspicx

SignedCobolComp5 (`SignedCobolComp5 is class "scomp5"`), which "stores a signed COBOL pic x(n) comp-5" (clscm500), a subclass of COBOLComp5, of data four bytes long, as a template, with `INVOKE ... AS` and in instances:

- the methods of COBOLComp5 above, but `lessThanbyLengthValue` and `GreaterThanbyLengthValue` of its own, with a sign (clscm506, clscm505), and so `lessThan`, `greaterThan`, the "or equal" comparisons and the order of a SortedCollection of values;
- `asCOMP5` gives an instance of SignedCobolComp5 (comp5.cbl);
- `maximumSize`, 8, and `isComp5` (clscm504).

Refused:

- an "equal" of data of other lengths where one is negative, as its `equalbyLengthValue` is that of COBOLComp5 (clscm5zz), which compares without a sign (comp5.cbl);
- `asCharacterArray`, `description` and `asPicX` of a negative number, as the pages tell "no leading zeroes" but not how the sign shows (clscm501, clscm502);
- `asCompX` of a negative number (clcmp503).

dbcspicx (`dbcspicx is class "dbcspicx"`, cldbpi00) is refused: its `size` is "the length in characters" (cldbpi0c), which depends on a double-byte environment, and no page tells what makes a run one (clbase14, lhdbcs01, lhedbc01).

#### Callback and entryCallback

Callback (`Callback is class "callback"`, clcalb00) and entryCallback (`entryCallback is class "entrycll"`, clentr00) are executed:

- `new` of Callback takes the receiver, the name of the message and up to six object references, whose "addresses ... are stored" (clcalb06); that of entryCallback the name of an entry-point and the object references (clentr09);
- the name ends at a space, as `getMessage` gives it back with "the space terminator" in 81 characters (clentr06): the bytes which the program gave, not the UTF-8 of their characters, which the method is found by (test `run_time_names_get_message_gives_the_bytes_of_the_program_clentr06`, also in Java);
- `invoke` passes the stored parameters, as they are then, followed by its own, to the method of the receiver or to the program, and gives back what it gives back (clcalb05, clentr08); more than six parameters for `new` or nine for `invoke` raise an exception.

Also executed:

- `getReceiver` (clcalb04), `getParameter` (clentr07);
- `equal`, by the receiver and the message, which have no case, or by the entry-point (clcalb02, clentr04);
- `active`, whether the method for the receiver or the program is executing (clentr01);
- `finalize` (clcalb03, clentr05).

The methods for dependents are those of Dependent, as for the collections.

Refused:

- a receiver which is null or an object of the class library, and messages which only Base or Behavior answers, as only methods written in COBOL are invoked;
- a name longer than 30 characters, as "The maximum message length is 30 characters" and the pages do not tell what happens to a longer one, or with x"00" in it;
- parameters BY VALUE, or BY CONTENT for `new`;
- `invoke` of an entryCallback with four to nine parameters, as its page says that "The maximum number of parameters that can be passed with the invoke call is three" but lists nine;
- `getParameter` outside the stored parameters;
- `equal` of an entryCallback with a Callback or with a name which differs only by case;
- `finalize` of an entryCallback whose program is executing, as the page tells only that it destroys one "if it is not on the stack";
- `description` of entryCallback, which gives back "a description for this instance" in PIC X(81) (clentr03) and no page tells what it is;
- `prepareToBeSaved` of Callback, "Reset the cache. Not valid on a second run" (clcalb07), as no page tells which cache, nor what a second run is.

Personal COBOL for Windows 1.1 has no entryCallback, and its callback.cbl no `prepareToBeSaved`. These pages are the same in Server Express 2.0 and 4.0 SP2 (clentr03 and clcalb07 also in 5.0 and 5.1), and no other manual here has the class library reference.

ThreadedCallback (`ThreadedCallback is class "mcallbck"`, clmclb00) is refused when a message is sent to it, as "The ThreadedCallback instance starts a new thread for each "invoke" message you send it" (clmclb02) and threads are not executed.

#### The ExceptionManager

The ExceptionManager (`Exceptionmanager is class "exptnmgr"`, clexpt00):

- `register` stores a Callback as the exception handler of an object or a class object of a class written in COBOL (clexpt06, 20.2.3);
- `cancel` removes it, giving back 1, or 0 if none was registered (20.2.4), as a PIC 99 COMP-5 item (clexpt01).

`raiseException` (20.2.2), which the page of Base does not list, and `raiseExceptionWithTextCollection` of Base (clbase1n) call the handler registered for the object, or else for its class (20.2.2), with the object, the PIC X(4) COMP-5 exception number and, for the second, null or an OrderedCollection of CharacterArrays, which "is optional" (clexpt06). The INVOKE then gets what the handler gives back and the program goes on after it (20.2.2, 8.3).

- The handler gets these parameters in the order of the class page.
- The tutorial gives the number first (8.3), and the framework chapter and the class page give the object first (20.2.5, clexpt06).

Without a registered handler the system handler gets the exception:

- `getSystemHandler` gives it back (clexpt04), and `setSystemHandler` sets another and gives back the one before (clexpt09).
- Until then it is a Callback for "DefaultHandler" of the ExceptionManager, which is also called when the system handler is null, or when the handler which would be called is "active", as exptnmgr.cbl of Personal COBOL for Windows 1.1 has it.
- That handler "displays the error number and message, then terminates the application" (20.2.2), as "defaultHandler" of base.cbl of that version does: a line with a space, "Exception: 18 not trapped by an instance of the class guard." with the "description" of the object, `Description: "Cannot create instances of NIL" ` with the message of `errorMessage` if there is one, and "Hit enter to terminate program."; it then reads a line and ends the run as STOP RUN does.
- For exception 23 it displays "23 not trapped instance not created".

Refused:

- from it, exception 24, for which it displays items which base.cbl does not describe, numbers which `errorMessage` refuses, and exceptions of class objects and of objects whose class has a "description" of its own;
- a system handler which is no Callback, or is an entryCallback;
- once a program set a system handler of its own, an exception of the class library, whose number no page gives;
- a handler registered only for a class which the class of the object inherits from;
- a second `register` for one object;
- an entryCallback as the handler;
- handlers for objects of the class library, whose exceptions are still not handled.

The messages of exceptions:

- `errorMessage` gives back the message of an exception of the class library in a CharacterArray, as for a number below 10,000 "it looks in the file OOCOBOL.LNG" (clexpt03): the messages are word for word those of set 1 of oocobol.err of Personal COBOL for Windows 1.1 (1996), whose class library is older than that of Server Express 4.0 SP2, numbers 1 to 92, the "approximately ninety exception conditions" (8.1), such as 18, "Cannot create instances of NIL"; for another number below 10,000 no characters, as exptnmgr.cbl of that version gives back.
- `querymessagefile` gives back 0, as "If the file has not been registered, zero is returned" (clexpt05), and none is.

Refused:

- `errorMessage` of numbers from 10,000 on, which are in USERDF.LBR\USER.LNG or in files which were registered, and of numbers below zero, which the pages do not tell of;
- `registermessagefile` and `registermessagestring`, as no page tells how a message file is read, nor which offset or number they give back (clexpt07, clexpt08), and the class library of Personal COBOL for Windows 1.1 does not have them;
- MessageFileHandler (`MessageFileHandler is class "msgfh"`, clmsgf00), all ten methods: `getMessage` reads National Language files (clmsgf04), files .lng which mfmsg makes of a file .err (opfwex), whose format no page describes; without it a MessageFileHandler only holds names, which `getLanguageLibrary` and `getLanguageFilename` give back in objects of a class which no page tells (clmsgf03, clmsgf05). The class library of Personal COBOL for Windows 1.1 does not have it.

#### Other classes of the library

The other classes of the library are refused: a message to one which a program names in `CLASS-CONTROL` as `"<file>"` ends the run, as there is no class of that name.

### The command line and the environment

With `--dialect GC` and `MF` a program gets what comes after `--`, as in `cobaltite run PROG.cbl -- one "two 2"`, and the
environment variables of the computer. With `--input` both are [in the description](input.md).

| | GnuCOBOL | Micro Focus |
| --- | --- | --- |
| `ACCEPT ... FROM ARGUMENT-NUMBER`, `ARGUMENT-VALUE`, `COMMAND-LINE`, `ENVIRONMENT-VALUE` | ✔ | ✔ |
| `DISPLAY ... UPON ARGUMENT-NUMBER`, `COMMAND-LINE`, `ENVIRONMENT-NAME`, `ENVIRONMENT-VALUE` | ✔ | ✔ |
| `ACCEPT ... FROM ENVIRONMENT "X"` | ✔ | ✔ format 6 of `ACCEPT` (HRLHLHPDF801 of Enterprise Developer 4.0 to 11.0), with the name in an alphanumeric data item, not a literal, and an alphanumeric receiver; a value which `DISPLAY ... UPON ENVIRONMENT-NAME` and `ENVIRONMENT-VALUE` set comes first. For a variable which does not exist `ON EXCEPTION` runs, and the receiver is undefined (Visual COBOL and Enterprise Developer 4.0 to 11.0; 3.0, Net Express, Server Express and Object COBOL do not have the format): here it is not changed, statements of `ON EXCEPTION` which read it are refused, and a use of it later, until something is put there, ends the program, by the rules for the bytes which `READ` leaves undefined (in `cobaltite run` and compiled programs; Java does not run the statement) |
| `SET ENVIRONMENT` | ✔ | ✘ not in its manual |
| Spaces at the end of what a variable is set to | are cut off | are part of it |
| `DISPLAY` of a number `UPON ARGUMENT-NUMBER` for which there is no argument | an exception | undefined by the manual, so the program ends with an error |

For GnuCOBOL this is what cobc 3.2 does. For Micro Focus it is from its manual, which does not tell three things that
we do as GnuCOBOL: `COMMAND-LINE` has the arguments without the name of the program, with one space between them; if
there are no more arguments, the item stays as it is; and it gets spaces if there is no such variable. The name of the program, argument 0, is
not supported. What a program sets is only for itself, and for finding its files.

### Options in the source

Options of the compiler which are in the source count for the programs they are for, also in `check`, `layout`
and `java`: `CBL` and `PROCESS` for IBM, `$SET` for Micro Focus, and what cobc 3.2 does with these and `>>SET`
for GnuCOBOL. They come after `--dialect`, `--rules` and the options of a project, so what the source says wins.
A `CBL` or `PROCESS` card is taken only where IBM puts it: "before the IDENTIFICATION DIVISION header of an
outermost program", "before any comment lines or other compiler-directing statements", one card after the other
(PROCESS(CBL) statement, chapter 113 of the Enterprise COBOL 6.4 Language Reference, p. 686), so at the start of the
source or after `END PROGRAM`, with blank lines between them at most. Elsewhere the words are names, as
`PROCESS SECTION.` of a program, also of Micro Focus, which has no such card (test `where_cards_are`).

The options of the CICS translator are in [cics.md](cics.md#translator-options): `CBL XOPTS(...)` and `CBL CICS('...')` of IBM, and `CICSECM(...)` of Enterprise Developer, which is taken only from outside the source (HRCDRHCDIR9K).

- `LINKAGE` and `NOLINKAGE`, and `LINKAGE=YES` and `LINKAGE=NO` (HRCORHCPRE04), are executed.
- `DLI` and `EXECDLI` (GUID-32A6B455) are taken.
- `OPT` and `NOOPT` are taken without effect (CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1, 1991, p. 15).
- With `NOLINKAGE`, a program with parameters is refused when CICS enters it; `CALL` passes the arguments as they are. What a program reads of the EIB through records of its own is told by position in the EIB (CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 38-39).
- `NOLENGTH` is executed: a command that leaves out `LENGTH` but has a data area is refused (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 91; Application Programming Reference SC34-7402-00, p. 10).
- `FUNCTION=NOOP` makes a command that Enterprise Developer does not support do nothing, and `FUNCTION=ABEND` makes it abend with `FUNC` (HRCORHCPRE02, HCOMCMDEVES009). `OPTION` is taken without effect (HRCORHCPRE05): no page names an option of a supported command that it governs. For Micro Focus, the options of the API reference that the pages of Enterprise Developer do not list (`UOW` of `DEQ`, `BYTEOFFSET`, `EXECUTABLE`, `NOSUSPEND` of `READNEXT`, `READPREV`, `REWRITE`) are refused, as no page says whether they are not valid (COBEC1210E) or not supported (COBEC1213E).
- `SYSEIB`, `EXCI` and `CPSM` are refused, each with its page (HRCORHCPRE07 for `EXCI=YES`).
- Tests: `crates/cobaltite-rules/tests/cics_translator.rs`, `crates/cobaltite-interp/tests/cics_options.rs`, `crates/cobaltite-semantics/tests/calls.rs`.

For Micro Focus, directives also come from outside the source, in the order of its manual (GUID-BC811861 of Visual COBOL 8.0). These are only for the dialect of Micro Focus; with another one they are refused. How they set the format is told below. In a project, the current folder is that of the project.

1. `cobol.dir`, in the current folder or else in `etc` of `COBDIR` (not with `NOCOBOLDIR`).
2. On UNIX alone, by `platform` of the rules, the options `-C` of `$COBDIR/etc/cobopt` and of `COBOPT`, which come between `cobol.dir` and the
   next ones. Without `platform`, either of them is an error.
3. What `--directives` gives, as in `--directives 'IBMCOMP USE"proj"'`, or `directives` in `[source]` of a
   `cobaltite.toml`, as in `directives = ["IBMCOMP", 'USE"proj"']`.
4. `$SET`.

`SOURCEFORMAT` and `DIALECT` set the format the source is read in, from outside the source and in `$SET`.

- Order: `--format` or `format` of a `cobaltite.toml` first, then the directives in the order above, `$SET` last.
- `SOURCEFORMAT` can be given anywhere (HRCDRHCDIR63).
- `DIALECT` sets FIXED for all dialects but ACU, RM, SAA1 and SAA2 (HRCDRHCDIR2P; RM: GUID-FFB75D4D; HRCDRHCDIR63 names ENTCOBOL). On one line it counts in its order with `SOURCEFORMAT`.
- `$SET DIALECT` is allowed only before the first line of COBOL code, and refused later, even where it would change no setting:
  - its page has "$SET: Initial" (HRCDRHCDIR2P);
  - "Initial" means "only allowed on a $SET statement before the first line of COBOL code" (cyadir of Object COBOL 4.1 and Server Express 2.0).
- On the command line, `--format` may not name another format than these directives.
- TERMINAL is not read here. It is refused, also in `$SET`, rather than reading the source in another format.

Tests: `source_format_from_outside_the_source`, `source_formats_which_are_not_read`, `micro_focus_dialects`.

Files of directives and the options of `cob`:

- `DIRECTIVES`, `DIR` and `USE` read a file
  of directives where they are: one or more on a line, `&` at the start of a line for a comment, found in the current
  folder or else in `COBDIR`, with `.dir` tried first if the name has no extension (HHBUCHCOMP09, 0A).
- The `DIALECT` of a project of the IDE is not read.
- Of the options of `cob` only `-C` is taken, as these files have it, with its text as after `$SET` (HRCDRHCDIR13 of Visual COBOL 11.0): in single quotes, in double quotes or without (HRCDRHCDIR13, 4C, 50 and BT of Visual COBOL 11.0, GUID-5A026D58 of 8.0, cyadir and prprep of Server Express 2.0).
- `-C` joined to its text, as `-CNOMF`, is in no manual and not taken; what other options of `cob` there set is not told (also not in BKCYCYAENV of Visual COBOL and Enterprise Developer 3.0, nor in fhname of Net Express 3.0).
- These files are read in the encoding of the sources (`--encoding`, such as Shift_JIS or EUC-JP); bytes which are no characters of it are an error. A file name in single quotes (`USE'name'`) is refused, as the pages searched take double quotes or parentheses (HRCDRHCDIR0X). So is any parameter in apostrophes, as `OOCTRL'-W'`, also inside the text of `-C` of `cob`; `-C name=value` of `cob` is read as `name(value)` (cycomp 6.5.1; [evidence.md](evidence.md#mf-directive-quotes)). A directive of `cobol.dir` which the books of the chosen level do not have is passed over with the remark `PRT002` at Enterprise Developer 2.1 to 2.3 and Server Express 4.0 SP2, whose compilers go on without it, and refused at the other levels (HHBUCHCOMP09; [evidence.md](evidence.md#mf-directive-files)).

How a directive of Micro Focus is written (HRCDRHCDIR0X and HHBUCHCOMP08 of Visual COBOL 11.0):

- A parameter is in quotes or in parentheses, which are the same, and in parentheses it cannot have spaces.
- A `/` may come before the name of a directive, as in `/NOTRUNC`, which for other dialects is not understood.
- The `$` of `$SET` is in column 7 in fixed and variable format, and in column 1 in free format (elsewhere refused, see [input.md](input.md#directives-of-micro-focus)); and a line of `$SET` cannot end with a period.
- `CONSTANT name` takes 0 or a positive integer in parentheses, or characters in quotes.
- `DEFINE name` takes an integer with an optional sign, `TRUE` or `FALSE` in parentheses, or characters in quotes (GUID-57C303C9), and gives `>>DEFINE name AS PARAMETER` its value, from `$SET` or from the directives outside the source; `TRUE` and `FALSE` are then `B'1'` and `B'0'`.
- A name in the parentheses of `CONSTANT` or `DEFINE` itself, no name, or a value without parentheses or quotes is refused.
- Values which their pages list but which no rule here does are refused with the reason: `SEQUENTIAL"ADVANCING"` and `"ANSI"` (HRCDRHCDIR5X tells no more of such files than their names).

Each of the 369 directives which have a syntax diagram in Visual COBOL 11.0, 376 names with their synonyms (371 of its 430 pages, HRCDRHCDIR01) was compared with the options here, by its name, its `NO` form and the values of its parameter. 103 of them had no rule then (2026-12-17) and were refused as unknown, unless their default form was accepted without effect: 62 for .NET and JVM code (`IL…`, `JVM…`, `JAVA-…`, `DOTNET`, `MANAGED-FNC-PARAM-BY`), which Cobaltite does not produce, and 41 others; those which still have none are listed in todo.md.

**Every directive, tested one by one (2026-12-19).** Of the 277 directives with a page in the Japanese manual of Visual COBOL 11.0, 180 are accepted, 32 are refused in part and 65 are refused whole (`ARITHMETIC"OSVS"` is accepted since 2026-12-22, `LIBRARIAN` and `PANVALET` too, so are `HOSTARITHMETIC`, `NATIVE-FLOATING-POINT` and `SSRANGE"3"` (see the audit below), and `NCHAR` and `JAPANESE` but at level 1; `PARAMCOUNTCHECK` and `PRESERVECASE` are accepted whole since then, see "Undefined cases refused when they happen", and `KEYCHECK` and `STICKY-LINKAGE` too, see "Run-time directives, second batch", and `RWHARDPAGE`, see "Report pages and Initial directives", and `DIRECTIVES-IN-COMMENTS`, see "Directives in comment lines", and `DBSPACE"MIXED"`, see "National and DBCS items of Micro Focus"). Every refused form gives a reason; only forms which the pages do not allow are refused without one (see below).

How it was tested:

- Each directive was given to `cobaltite check --dialect MF --directives "…"`, and also in `$SET`, on a small program. Both ways gave the same result.
- The forms tested were the bare form, the `NO` form, a typical value, and every value listed among the parameters on its page: 800 forms in all.
- `crates/cobaltite-rules/tests/mf_directives.rs` has one line per directive. Each line gives the page ID, the verdict, the refused forms and the accepted forms.

Refused whole (all forms but `NO`):

- 33 for .NET and JVM code, which Cobaltite does not produce: `DOTNET`, `ILSTATIC` and 31 other `IL…` directives.
- 32 others, each with the reason given in this section or in the tests of `options.rs`:

| Directive | Page | Directive | Page |
|---|---|---|---|
| `ACTUAL-PARAMS` | HRCDRHCDIR11 | `ISO2002` | HRCDRHCDIR3V |
| `AMODE` | HRCDRHCDIR9E | `IXNLSKEY` | HRCDRHCDIR3W |
| `ASSIGN-PRINTER` | HRCDRHCDIR1E | `IXNUMKEY` | HRCDRHCDIR3X |
| `BS2000` | HRCDRHCDIR1K | `LNKALIGN` | HRCDRHCDIR48 |
| `CALL-RECOVERY` | HRCDRHCDIR1M | `NLS` | HRCDRHCDIR4L |
| `CMPR2` | HRCDRHCDIR8K | `ODOOSVS` | HRCDRHCDIR8Z |
| `COBFSTATCONV` | HRCDRHCDIR1W | `OLDCOPY` | HRCDRHCDIR90 |
| `DATA-CONTEXT` | HRCDRHCDIR2D | `OLDREADINTO` | HRCDRHCDIR4R |
| `DB2` | HRCDRHCDIR7Z | `OUTDD` | HRCDRHCDIR4Z |
| `DEFAULTCALLS` | HRCDRHCDIR2M | `PCOMP` | HRCDRHCDIRC1 |
| `DG` | HRCDRHCDIR2O | `PROTECT-LINKAGE` | HRCDRHCDIR5A |
| `FASTCALL` | HRCDRHCDIR30 | `SIGN-FIXUP` | HRCDRHCDIR98 |
| `FCDREG` | HRCDRHCDIR34 | `USE` | HRCDRHCDIR74 |
| `HOSTFD` | HRCDRHCDIR8S | `WB` | HRCDRHCDIR78 |
| `INDD` | HRCDRHCDIR3O | `WB2` | HRCDRHCDIR79 |
| `INITCALL` | HRCDRHCDIR3Q | `WB3` | HRCDRHCDIR7A |

Refused in part (some values, or the `NO` form of a directive which is on by default):

| Directive | Page | Refused |
|---|---|---|
| `ALPHASTART` | HRCDRHCDIR15 | without a value |
| `ANS85` | HRCDRHCDIR18 | `NOANS85`, `ANS85"SYNTAX"` |
| `CALLFH` | HRCDRHCDIR1N | `"ACUFH"`, `"FHREDIR"`, a handler of the user |
| `CALLSORT` | HRCDRHCDIR1P | without a value |
| `CHECKDIV` | HRCDRHCDIR1U | `"ILZERO"` |
| `COMP` | HRCDRHCDIR1Z | `"UNPACKED"` |
| `CURRENT-DATE` | HRCDRHCDIR2C | without a value, `"DDMMYY"` |
| `DATACOMPRESS` | HRCDRHCDIR2E | `"1"`, `"3"` |
| `DBCS` | HRCDRHCDIR2I | without a value |
| `DE-EDIT` | HRCDRHCDIR2K | without a value, `"1"`, `"3"` |
| `FDCLEAR` | HRCDRHCDIR35 | `"2"`, `"3"` |
| `FILETYPE` | HRCDRHCDIR37 | `"1"`, `"3"` to `"6"`, `"8"` to `"21"` |
| `IDXFORMAT` | HRCDRHCDIR3N | without a value, `"1"`, `"3"` to `"6"`, `"8"` to `"21"` |
| `JAPANESE` | HRCDRHCDIR8V | `"1"` |
| `KEYCOMPRESS` | HRCDRHCDIR40 | `"1"`, `"2"`, `"4"` |
| `LINKALIAS` | HRCDRHCDIR0Z | without a value, `"PARAMDISJOINT"`, `"NONE"` |
| `LITVAL-SIZE` | HRCDRHCDIR47 | values above `"4"`; any with addresses of 8 bytes |
| `LOCKTYPE` | HRCDRHCDIR4A | without a value, `"1"` |
| `NCHAR` | HRCDRHCDIR4J | `"1"` |
| `OOCTRL` | HRCDRHCDIR4U | `-F` |
| `PERFORM-TYPE` | HRCDRHCDIR53 | `"MVS"` |
| `PROTOTYPE` | HRCDRHCDIR7K | `"STRICT"`, `"NORMAL"`, `"REQUIRED"` |
| `RM` | HRCDRHCDIR5R | `"BEEP"` |
| `SEQUENTIAL` | HRCDRHCDIR5X | `"ANSI"` |
| `SWITCH-TYPE` | HRCDRHCDIR6V | `"3"` |
| `SYMBSTART` | HRCDRHCDIR6W | without a value, numbers other than `"0"` and `"1"` |
| `SOURCEFORMAT` | HRCDRHCDIR63 | without a value, `"TERMINAL"` |
| `XOPEN` | HRCDRHCDIR7E | `"1"`, which is no level of its page |
| 4 more | | their `NO` form only, see the next list |

The `NO` forms of directives on by default, and `COMP` without a value, each decided by its page (2026-12-19):

- Accepted and done:
  - `NOALTER` (HRCDRHCDIR16): `ALTER` is refused, as the page tells only that the program has none.
  - `NOBWZSTAR` (1L): `BLANK WHEN ZERO` does not count for a picture with `*`.
  - `NOIOCONV` (3U): `READ INTO` and `WRITE FROM` move as a group is moved.
  - `NOQUAL` and `NOQUALPROC` (5B, 5C): a qualified name, or a qualified procedure name, is refused, as the pages tell only that the source has none.
  - `NOTERMPAGE` (6Y): the last page of a report is not filled (see TERMPAGE below).
  - `NOREWRITE-LS` (5Q): `OPEN I-O` of a line sequential file is refused. It is taken only from outside the source, as its page does not let it be in `$SET`.
  - `NOCOBOLDIR` (1Y): `cobol.dir` is not read. It is taken only from outside the source, for the same reason.
  - `NOCHECKDIV` (1U), `NOPARAMCOUNTCHECK` (51) and `NOPRESERVECASE` (C9), since 2026-12-22: see "Undefined cases refused when they happen" below.
  - `NOKEYCHECK` (3Z) and `COMP` without a value (1Z), since 2026-12-22: see "Run-time directives, second batch" below.
- Accepted with no effect, as what they ask for is what is done here:
  - `NOCANCELLBR` (1Q): it counts only with `COPYLBR`, and `.lbr` libraries are not read.
  - `NODETECT-LOCK` (2N): the record locks of other programs are not seen here.
- Done as the pages tell, when the source is read:
  - `CONVSPACE` (26), the default, with `NODBSPACE`: each double-byte space of the source becomes two single-byte spaces, in literals as elsewhere; in a source in UTF-8 it is refused where the number of spaces matters.
    - Two, as with `NODBSPACE` the double-byte space "was two ASCII space characters (x"2020")" (2J). This keeps the bytes and the columns of the line.
    - Refused in UTF-8 (since 2026-12-22, T0218): U+3000 has three bytes there, and so three columns, and no page tells how many single-byte spaces it becomes ([evidence.md](evidence.md#convspace-utf8)). It is kept as it is, and a program is not executed where the number matters: in the sequence number or indicator area, in a literal, or before other text of the line (also text in columns 73 and 74, which would move into the program text). A comment line, the text after `*>`, the identification area, or only blanks after it are not refused. `NOCONVSPACE` or `DBSPACE` keep it in any case.
    - With `DBSPACE`, the default above `MF"7"`, it does nothing, as its page says ("only has an effect when the DBSPACE Compiler directive is off").
    - `$SET DBSPACE` and `NODBSPACE` count from their line on; `DBCS"2"`, `SAA`, `VSC2"2"` and `"3"`, `COBOL370` and `MF` above 7 set `DBSPACE` (2I, 2J).
    - The same page in all versions: HRCDRHCDIR26 of Visual COBOL 8.0 and 11.0, cyadir of Object COBOL 4.1, Server Express 2.0 and 4.0 SP2 (test `double_byte_spaces_of_the_source`).
  - `NOCONVSPACE` (26): double-byte spaces stay as they are.
- Refused, with the reason from the page:
  - `NOCANCEL` (CF): the page tells what it does, but also that it is reserved for the internal use of Micro Focus, in source code which Micro Focus provides.
  - `NOCSI`, `NOFASTSORT` and `NOFCD3` (2A, 32, 8P): reserved for the COBOL system.

**Last page of a report (TERMPAGE, HRCDRHCDIR6Y).** `TERMINATE` now fills the last page with empty lines up to `PAGE LIMIT`, as `TERMPAGE`, the default, has it.

- Before, the last page was not filled, which was wrong for the default.
- `NOTERMPAGE` leaves it as it is.
- `crates/cobaltite-interp/tests/reports.rs` (`last_page_of_micro_focus`) has both.

Also refused without a reason, correctly, are 50 forms which the pages do not allow. Examples: a directive without the value it needs, as `ARITHMETIC` or `DIALECT`; and values which are not on the page, as `MFSYNC"1"` or `FDCLEAR"0"`. `ADDRSV`, `ADDSYN`, `MAKESYN`, `OVERRIDE` and `REMOVE` without their words stop the command with an error.

Changed by this test:

- `CALLFH"EXTFH"`, the default, was refused; it is now accepted, as `CALLFH` without a value is.
- `NOILSTATIC` and `NODOTNET`, the defaults, were refused; they are now accepted, and `ILSTATIC` and `DOTNET` are refused for .NET and JVM code, as the other `IL…` directives are.
- These now give a reason: other values of `CALLFH`, `AMODE"24"`, `"31"` and `"64"`, and `COMP"UNPACKED"` (`COMP"PACKED"` is accepted since 2026-12-22, see below).

**Refusals audited again (2026-12-22).** The refusals of the directives of Micro Focus were checked against their pages once more; those which were stale or too broad are now accepted, and the reasons name their pages.

- Accepted:
  - `INITIAL"1"` (GUID-757FB533), the default: an `IS INITIAL` program gets `DEFAULTBYTE` and then its `VALUE`s at each entry, which is done here. With `INIT-BY-TYPE` it is refused, in either order, as the page makes the pair an error. `INITIAL"2"` stays refused.
  - `SSRANGE"3"` (HRCDRHCDIR6Q): a reference modification can have the length 0 when the program runs, as with `SSRANGE(ZLEN)` of IBM; a literal length of 0 is still an error. Java executes them as for IBM, see `SSRANGE(ZLEN)` below.
  - `COMP"DISPLAY"` (HRCDRHCDIR1Z): a `COMP` item is `DISPLAY`; `COMP"BINARY"` gives the binary item back.
  - `LITVAL-SIZE"1"` to `"4"` (HRCDRHCDIR47): a numeric literal `BY VALUE` without `SIZE` is passed in so many bytes. With addresses of 8 bytes it is refused, as the literal then fills the system area of 8 bytes (HRLHLHPDF804) and neither page tells which counts.
  - `ANALYZE`, `EANIM`, `EDITOR`, `GANIM`, `LOGICOPT`, `RNIM`, `STRUCT` and `XNIM`, up to level 12 (cyadir of Object COBOL 4.1): from the command line and files of directives, as `COBOLDIR`, as they are for tools and their entries forbid only `$SET`. `CICS-CPY`, `CICSOPT` and `CICSOPTIMIZE` stay refused, as they change how the BLL cells of CICS are handled.
- Refused, with a narrower reason:
  - `CURRENCY-SIGN` (HRCDRHCDIR2B) of a symbol of `PICTURE`, which its page does not allow: the digits, `A B C D E G L N P R S V X Z` in either case, and `+ - , . * / ; ( ) " =`, by the rule of the `CURRENCY SIGN` clause (UzGKIpm87v9hkZzljl_NVA of Visual COBOL 11.0; `C`, `L` and `R`, which some dialects allow there, are refused too). Lower-case letters which are no symbol (`"97"` to `"122"`) are refused too, as the same page has a dialect with "no lower-case alphabetic characters" and takes a lower-case symbol as upper case. Codes from 128 on are refused, as the ANSI code page is not known; `"92"`, the backslash (the yen sign of Shift-JIS), is accepted.
  - `DBCHECK` and `NODBCHECK` after the first line of COBOL code (HRCDRHCDIR2H, "Initial").
- Reasons which now name their pages: `BS2000` (lhdsni01 of Server Express 4.0 SP2 and Net Express 5.0 lists the syntax which behaves differently with it, and leaves the rest to the manual of Siemens), `SWITCH-TYPE"3"` (6V), `CHECKDIV"ILZERO"` (Z6vC1BSsRIsd7rmAXRBZ4A of Visual COBOL 12.0: for JVM COBOL only), `DEFAULTBYTE"255"` (2L), `FDCLEAR"2"` and `"3"` (35), `NOCANCEL` (CF), and values out of range of `TRUNCCALLNAME` (99), `TRUNCCOPY` (9A) and `COPYEXT` (27).
- The division by zero of `CHECKDIV"ANSI"`, which was still left as it was, is refused when it happens since 2026-12-22: see the next paragraph.
- Tests: `micro_focus_directives_of_the_audits_t0204` in options.rs, the rows of mf_directives.rs, `micro_focus_parts_of_length_0_hrcdrhcdir6q` (interp options.rs), `literal_value_size_hrcdrhcdir47` and `comp_display_hrcdrhcdir1z` (interp micro_focus.rs). What was searched: [evidence.md](evidence.md#mf-directive-audit-2026-12-22).

**Undefined cases refused when they happen (2026-12-22).** These directives are now accepted; where their pages leave a case undefined, that case is refused when the program reaches it, or before the run, not the directive up front.

- `CHECKDIV`, `CHECKDIV"ANSI"` (the default), `"ISO2002"` and `NOCHECKDIV` (Z6vC1BSsRIsd7rmAXRBZ4A of Visual COBOL 12.0, HRCDRHCDIR1U):
  - a division by zero without `ON SIZE ERROR` "continues with an undefined result", with `NOCHECKDIV` "the behavior is undefined";
  - so it is refused when it happens, after what came before, by `run`, by compiled programs and by Java, with the same text (the rule `run.division-by-zero = "undefined"`, now the default of `MF-run.toml`);
  - other size errors without `ON SIZE ERROR` still leave the targets as they are; with `ON SIZE ERROR` nothing changes, as the directive "has no effect" there;
  - `CHECKDIV"COBOL370"`, `"ENTCOBOL"`, `"MVS"`, `"OS390"`, `"OSVS"` and `"VSC2"` end the run with the error, `"ACOS"` gives the dividend, as before.
- `COMP"PACKED"` (HRCDRHCDIR1Z): a signed `COMP` item is packed decimal with its sign nibble, as `COMP-3`; `COMP"BINARY"` gives the binary item back. An unsigned `COMP` item, or `USAGE COMP` of a group, is refused, as an unsigned packed item has no sign nibble, the form of `COMP-6`, which is refused for Micro Focus.
- `SYMBSTART"0"` (HRCDRHCDIR6W): the numbers of `SYMBOLIC CHARACTERS` count from 0, as the example of the page has it (`bee is 67` is `C`); `"1"`, the default, from 1. Other numbers stay refused, as the page tells only these two.
- `NOPARAMCOUNTCHECK` (HRCDRHCDIR51): a program then has to get all the parameters of its `USING`. `PARAMCOUNTCHECK` is the default; no `DIALECT` sets `NOPARAMCOUNTCHECK` (`DIALECT"RM"` sets `PARAMCOUNTCHECK`).
  - `run` refuses a `CALL` with fewer arguments when it happens, as the page asks for `PARAMCOUNTCHECK` then.
  - A main program with a `LINKAGE SECTION` needs `PARAMCOUNTCHECK` too; `run` refuses it before it starts only where parameters of its `USING` get no storage. Parameters which `COMMAND-LINE-LINKAGE` or `parm` and `parameters` of the description give, a `LINKAGE SECTION` without `USING`, and a program for CICS, whose EIB and COMMAREA the run gives, are run.
  - Java and compiled programs do not check the number of arguments, so a program with `NOPARAMCOUNTCHECK` and parameters is refused when it is translated (for compiled programs also one for CICS).
- `NOPRESERVECASE` (HRCDRHCDIRC9; ED 2.1 HRLHLHPDFC0G): the data names in what `XML GENERATE` writes are upper case, "as COBOL normally does"; a name which `NAME OF` gives stays as written. `$SET` can have it anywhere, but here between programs only.
  - `JSON GENERATE` is refused with it, as the page names only `XML GENERATE`.
  - `PROPERTY` is refused with it, as the external name of a property, which the page then makes upper case, is not made so here.
- `LITVAL-SIZE` in a program ("$SET: 任意", HRCDRHCDIR47) is refused with that page, as the settings of a program are those before it here; between programs it is taken.
- `DBSPACE"MIXED"` (2J) is accepted since T0228, see "National and DBCS items of Micro Focus". `RWHARDPAGE` is accepted since T0217, see "Report pages and Initial directives", `DIRECTIVES-IN-COMMENTS` since T0226, see "Directives in comment lines", and `SPZERO` (64) since T0232, see "SPZERO".
- Tests: `micro_focus_run_time_refusals_t0205` in options.rs and the rows of mf_directives.rs; in interp micro_focus.rs `division_by_zero_is_undefined_z6vc1bssrisd7rmaxrbz4a`, `comp_packed_hrcdrhcdir1z`, `symbolic_characters_from_zero_hrcdrhcdir6w`, `parameter_count_check_hrcdrhcdir51` and `names_upper_case_without_preservecase_hrcdrhcdirc9`, and PROBE14 of micro_focus_probes.rs; in cobaltite-java micro_focus.rs `division_by_zero_is_undefined_z6vc1bssrisd7rmaxrbz4a` and `parameter_count_check_off_hrcdrhcdir51`; in cobaltite-cli compile.rs `parameter_count_check_off_is_not_supported` and the program `division-undefined-mf.cbl`.

**Run-time directives, second batch (T0216, 2026-12-22).** Four more directives of the audits are accepted; what their pages leave open is refused when the program reaches it.

- `COMP` without a value (HRCDRHCDIR1Z): the code for binary `COMP` items works "in a way which is not that of ANSI in the case of numeric overflow", and the page does not tell how.
  - A number which does not fit a binary item (`COMP`, `COMP-4`, `BINARY`) is refused when `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE`, `COMPUTE` (with `ON SIZE ERROR` or without) or `MOVE` stores it, and also by `ACCEPT` (`FROM DATE` and the like, the environment) and `INITIALIZE ... REPLACING`; what fits is stored as without it. `UNSTRING` into a binary item, and `ACCEPT` of a line into one, are refused for Micro Focus anyway (the item "has to have USAGE DISPLAY").
  - Why stores other than arithmetic, and `COMP-4` and `BINARY`, are covered, and why "treating COMP items as COMP-X" does not define the result: [evidence.md](evidence.md), T0216.
  - With `COMP"DISPLAY"` or `"PACKED"` it does not count ("COMP は無効"); `NOCOMP` is the default; `$SET` only before the first program ("Initial").
  - Java and compiled programs do not check it, so they refuse a program with it.
- `NOKEYCHECK` (HRCDRHCDIR3Z): the file handler does not check the keys of an indexed file at `OPEN`, and only I/O which names a key that does not match gets 3/9.
  - Here the keys of a file are those of the program. Keys which do not match show only as records which do not fit them when `OPEN` reads the file (a value twice in a key without `DUPLICATES`); `KEYCHECK`, the default, gives 39 there.
  - With `NOKEYCHECK` that `OPEN` is refused, and so is the open which `SORT` or `MERGE` does for a file of `USING`, by `run` and by compiled programs, as the page does not tell what I/O which names no key does with such a file. Files whose keys match, and other 39s, are as with `KEYCHECK`.
  - `NOKEYCHECK` lets a program name only some of the alternate keys of a file (mgfile of Server Express 4.0 SP2). Where the file keeps an order of its records for the others, which is not read without them, its `OPEN` is refused too; otherwise it is opened.
  - Java refuses an indexed file with it. `$SET` can have it anywhere, here between programs.
- `SWITCH-TYPE"2"` (HRCDRHCDIR6V): the switches of ISO 2002, which all programs of the run unit share.
  - What A sets, B sees when A calls it; what B sets, A sees when B comes back; programs which were active when A ended see what A set.
  - "If A ends before B is called, what A changed is lost", and the page does not tell what is left: `run` refuses a program called after A ended when it reads a switch which A set last.
  - Java and compiled programs refuse `SET` of a switch with it where the run has more than one program. `"3"` stays refused; `DIALECT"BS2000-OFFLOAD"`, which sets `"2"`, stays refused for its other directives.
- `STICKY-LINKAGE"2"` (HRCDRHCDIR6S): a call keeps the links of all records of the `LINKAGE SECTION`, also of parameters which it does not pass, unless the program is in its initial state (its first call, or after `CANCEL`), when they have none.
  - The example of the page "runs to its end": `run` and compiled programs do so. Java keeps the links in the fields of its classes, tested with a call without the parameter.
  - A link kept from a call which passed the parameter `BY CONTENT` is to the copy made for that call, which the page does not describe after it: `run` refuses the call which would keep it, and Java and compiled programs refuse such a program in a run which passes copies.
  - `$SET` only before the first program ("Initial").
- Tests:
  - `micro_focus_run_time_directives_t0216` in options.rs and the rows of mf_directives.rs;
  - `unchecked_keys_hrcdrhcdir3z` in cobaltite-runtime keyed.rs;
  - interp mf_run_time_directives.rs: `comp_without_value_overflow_hrcdrhcdir1z`, `iso_switches_hrcdrhcdir6v`, `sticky_linkage_2_hrcdrhcdir6s`, `key_check_hrcdrhcdir3z`;
  - `run_time_directives_t0216` in cobaltite-java micro_focus.rs;
  - cobaltite-cli compile.rs: `comp_and_iso_switches_are_not_supported` and the programs `sticky-linkage-2-mf.cbl` and `nokeycheck-mf.cbl`.

**Report pages and Initial directives (T0217, 2026-12-22).** `RWHARDPAGE` is accepted, and a directive whose page allows it only before the first line of COBOL code is refused after it, also where it changes nothing.

- `RWHARDPAGE` (HRCDRHCDIR5T): after the last line of a page the report writer writes a form feed in place of the empty lines up to the end of the page, so the next page goes on as for COBOL 85. `NORWHARDPAGE` is the default.
  - After a full page too: the page sets no condition on its first sentence.
  - `TERMPAGE`, the default, still fills the last page with empty lines up to its end (HRCDRHCDIR6Y). The form feed of `RWHARDPAGE` readies the paper for the next page, and the last page of a report has none; `TERMPAGE` is the page about the last page.
  - The note on `CODE IS` does not apply: the `CODE` clause is refused here.
- Initial directives: 135 pages of Visual COBOL 11.0 give "$SET: 最初の行" (125) or "初期" (10). Both stand for Initial, which means only in a `$SET` before the first line of COBOL code (HRCDRHCDIR0X, the key to the directives).
  - Such a directive between programs or in a program is refused with its page and the words of that page, also its default, its `NO` form and a hyphenated name (`$SET TERMPAGE`, `NOALTER`, `NO-SOURCETABSTOP`). Before, it passed where it changed no setting.
  - Directives with "$SET: 任意" stay allowed anywhere (`KEYCHECK`, HRCDRHCDIR3Z).
- Tests: `micro_focus_late_initial_directives_t0217` in options.rs and the row of `RWHARDPAGE` in mf_directives.rs; `hard_pages_of_micro_focus` in interp reports.rs; the same pages in Java (`hard_pages_of_micro_focus_hrcdrhcdir5t` in cobaltite-java reports.rs) and compiled (`rwhardpage-hardpg1-mf.cbl`, `rwhardpage-hardpg2-mf.cbl`, since T0228).
- `DBSPACE"MIXED"` (HRCDRHCDIR2J) is accepted since T0228, see "National and DBCS items of Micro Focus". `DIRECTIVES-IN-COMMENTS` is accepted since T0226, see "Directives in comment lines", and `SPZERO` since T0232, see "SPZERO".

**Directives in comment lines (T0226, 2026-12-22).** `DIRECTIVES-IN-COMMENTS` is accepted: while it holds, a comment line with an asterisk in column 7 whose first thing after the asterisk is `$SET` is read as that `$SET`.

- The page: "$SET can appear anywhere on a line, provided it is the first thing on the line. However, if this directive is set, the $SET statement is processed even if the line is a comment line (asterisk in column 7)" (cyadir of Object COBOL 4.1; the same in HRCDRHCDIR2S of Visual COBOL 8.0 and 11.0 and in Server Express 4.0 SP2).
- `NODIRECTIVES-IN-COMMENTS` is the default, and no `DIALECT` sets it. "$SET: 任意": it counts from outside the source, from a `$SET` before the line (one after the line does not count for it), also from a `$SET` in a comment line, and in copybooks.
- Taken: spaces between the asterisk and `$SET`, a sequence number in columns 1 to 6, lower case, an inline comment after it, fixed and variable format. Between a continued line and its continuation the line is what a `$SET` line there is.
- Left as comment lines: `*>` and any other text before `$SET`, which then is not the first thing on the line; `$IF`, `$DISPLAY` and other directives, which are no `$SET`.
- Refused while it holds, as the page names no other comment line: a `$SET` first in a comment line with `/` in column 7, or with `*` or `/` in column 1 of free format. A program with one is not executed; an analysis warns of it.
- Tests: `directives_in_comments_hrcdrhcdir2s` in cobaltite-parser micro_focus.rs and in options.rs, `set_in_a_comment_line_hrcdrhcdir2s` in cobaltite-grammars directives.rs, the row of mf_directives.rs.

**SPZERO (HRCDRHCDIR64, T0232, 2026-12-22).** `cobaltite run` takes a space in a numeric item of `USAGE DISPLAY` as the digit 0 where a statement compiled with `SPZERO` uses the item's value; the bytes stay spaces. What no manual tells ends the program when it meets spaces. The search is in [evidence.md](evidence.md#micro-focus-spzero-t0227-2026-12-22).

- Taken as zeros: arithmetic operands (User Guide chapter 15 of Micro Focus COBOL for UNIX; old KB 3871 "calculations"), numeric comparisons, also with `ZERO` (DG/UX `changes.html`; KB 3871 "IF statements"), and a `MOVE` to a numeric or numeric-edited item (KB 3871 "MOVEs").
- Each space is a 0, also among digits (`"1 2"` is 102), as Visual COBOL 3.0 to 11.0 and Server Express 5.0 have it; Server Express 2.0.11 SP1 to 5.1 speak only of an item of all spaces, and the later pages win.
- Unchanged: `DISPLAY` and `STRING` show the spaces (KB 3871), `ACCEPT` stores what it gets, a group `MOVE` copies the bytes.
- Other usages, such as `COMP-3`, still end with error 163: their results are "unpredictable" (User Guide chapter 15).
- Refused when an item with spaces meets them, as no page tells: a `MOVE` to an item which is not numeric, a comparison with characters or a figurative constant other than `ZERO` (`IF N = SPACES`), the class `NUMERIC`, a space where the sign is a character of its own, and `XML GENERATE` or `JSON GENERATE`.
- Per statement: the page has "$SET: Any" and Phase Both, so each statement has the setting of the `$SET` lines before it in the source, up to `NOSPZERO`, not that of the statement which performed it. A statement compiled without it keeps run.invalid-zoned, also for data passed from a program with it. No page speaks of such mixed run units; this follows from Phase and $SET.
- `RM` does not set it (cgrmsc of Server Express 4.0 SP2); every `DIALECT` sets `NOSPZERO` (HRCDRHCDIRB0 to BC). `NORM` keeps it as the Visual COBOL 11.0 list of `NORM` has it (HRCDRHCDIR5R); cgrmsc of Server Express 4.0 SP2 also resets `NOSPZERO`, which matters only after `SPZERO` and `RM`.
- Java and compiled programs refuse a program with `SPZERO`. JVM COBOL of Micro Focus rejects `SPZERO` with `HOST-NUMMOVE` or `HOST-NUMCOMPARE`, native COBOL allows it (HRCDRHCDIR64); `run` does as native COBOL, and refuses a `MOVE` or comparison of an item with spaces under both.
- Tests: `spzero_*` and `directive_pages` in interp micro_focus.rs; the SPZERO lines of `micro_focus_directive_pages` in options.rs; `spzero_refused_hrcdrhcdir64` in cobaltite-java micro_focus.rs; `spzero_is_not_supported` in cobaltite-cli compile.rs.

**Switches of each program (SWITCH-TYPE, HRCDRHCDIR6V).** With Micro Focus each program has switches of its own, as SWITCH-TYPE"1", the default, has it:

- A program starts with the switches as the run started, at its first call and after a `CANCEL`.
- What it sets it keeps for its next call; other programs do not see it.
- `SWITCH-TYPE"2"` (ISO 2002) shares them, see "Run-time directives, second batch" above. `"3"` (BS2000) is refused.
- `run` does this. `java` and `compile` keep one set for the run, so they refuse `SET` of a switch where a run has more than one program.
- Other dialects keep one set of switches for the run, as before.

#### FLAG of Micro Focus and the icons of the boxes

In strict mode, `FLAG"OSVS"`, `FLAG"DOSVS"` or `FLAG"VSC2"` with `FLAGAS"S"` or `"E"`, which `DIALECT"OSVS"`, `"DOSVS"` and `"VSC21"` to `"VSC24"` set too, report syntax which the manual boxes for other dialects, as `EVALUATE` or `BY VALUE` of `CALL` for OS/VS COBOL (HRLHLHNOTN), in all four divisions, the report writer, intrinsic functions, and `LEADING` and `TRAILING` of `COPY` and `REPLACE`, also what is left out, as the environment division.

- What is left out is reported at the word before it, as a missing period, or at the first word of the source.
- What is checked is the source with its copybooks in it, so a header left out before a `COPY` is reported unless the copybook has it; only when the copybook is not found is that not known, and then the missing copybook is reported instead.

`FLAG"ANS85"`, `"COBOL370"`, `"OS390"`, `"ENTCOBOL"`, `"ISO2002"` and `"MF"` with `FLAGAS"S"` or `"E"` report by the icons on the boxes (HRLHLHNOTN):

- ANS85 has what has the icon `ANS85`.
- COBOL370 has that, `VSC2` and `COB370`, OS390 also `OS390`, ENTCOBOL also `ENT`.
- ISO2002 has `ANS85` and `ISO2002`.
- MF has all, as "developing solely for your COBOL environment you can use any feature" (lrfrnt of Net Express 4.0), so it reports nothing of the boxes.
- `FLAG"ANS74"` reports all that is boxed, as what has no box is of the standard of 1974.
- `FLAG"BS2000"`, `"MVS"` and `"SAA"`, which the page of FLAG names too (HRCDRHCDIR39 of Visual COBOL 8.0 and 11.0, the same in both), report nothing: no icon stands for them, and the manual does not say what they flag.

So `UNEQUAL` is reported for all but MF, `BY VALUE` of `CALL` for ANS85 and ISO2002, and `SET ... TO FALSE` for ANS85, COBOL370 and OS390.

Each mark of the grammar has the icons of its box, or of the line of icons over its page; some were found in other versions (inline `PERFORM` boxed in Object COBOL 4.1, `END-UNSTRING` in the diagram of HRLHLHPDFC0B). Four marks have none, so what they mark is not reported for these: `VOLATILE` of a data description entry and `INITIALIZE ONLY`, which no version boxes, and `END-DELETE` (two marks), of which only a rule has the icon `ANS85`; Enterprise Developer and Visual COBOL 3.0 to 11.0, Net Express 3.0 to 4.0, Server Express 1.0 to 5.0 and Object COBOL 4.1 were searched.

Boxes which had no part of the grammar of their own have one now, with their icons:

- The literal which names a copybook or a library in `COPY` (`OSVS`, `VSC2`, `XOPEN`, `MF`) and `SUPPRESS` (`OSVS`, `VSC2`, `MF`).
- `ZEROS` and `ZEROES` of `BLANK WHEN` (GUID-BAE7479C, HRLHLHPDF404).
- `OCCURS` with `DEPENDING` and without a lower bound, and `INDEXED BY` more than once.
- `COMP-5` and `COMPUTATIONAL-5` (GUID-2A637728).
- `GOBACK` (HRLHLHPDF912IMG, the same image in 14 versions; `GIVING` has `MF` alone).
- Sentences before the first paragraph of the procedure division or of a section (`ISO2002` too).
- The header `ID` of every unit (HRLHLHPDFX01).
- A function name in place of a mnemonic name after `ACCEPT ... FROM` or `DISPLAY ... UPON`, that is a name which `SPECIAL-NAMES` does not define, told from the rest of the program as the grammar takes both as one name (`OSVS`, `VSC2`, `MF`).

All of these have `OSVS`, `VSC2` and `MF`, so they are reported for ANS85 and ISO2002, and the sentences before the first paragraph for ANS85 alone.

Boxes whose icons are not followed, or which only `FLAG"ANS74"` reports:

- `COMP` and `COMPUTATIONAL` have the same box as `COMP-5`, but the standards of 1974 and 1985 have them, so the box is taken as a mistake and they have no mark.
- `RETURNING` in the header of the procedure division has no mark either: the icons of its box (GUID-429DB6B2, the same image in all 18 versions with it) read `RM`, `ENTCOBOL`, `VSC2`, `OSVS`, `OS390` and `MVS`, which are not the icons of the legend.
- Leaving out the configuration section, `SOURCE-COMPUTER` or `OBJECT-COMPUTER`, or the entry of either, is boxed `ANS85` and `OSVS` (GUID-D063F048, HRLHLHPDF203IMG, HRLHLHDEBU01IMG), and `THEN` after the condition of `IF` `OSVS` and `ANS85` (GUID-49AC93D0); all of these dialects have `ANS85`, so only `FLAG"ANS74"` reports them.
- It reports `GO TO` without a procedure name, which waits for an `ALTER`, too: its box has `ANS85`, `OSVS`, `VSC2`, `COB370` and `ENT` (HRLHLHPDF913IMG). The standard of 1974 has that form too, but FLAG follows the boxes, and the notation puts in a box all that is not of that standard.

Of the 953 rows of `reference/micro-focus/boxes/boxes.all.tsv`, the 586 of `marked.tsv` are all the boxes; the other 367 are 13 images which are not syntax and 354 rows of 353 images without a box, all looked at again on 2026-12-17. Of the 48 boxes there without a mark, these three have one now; the rest got theirs before or are those named in this section as needing none.

Declaratives:

- After `DECLARATIVES`, sentences and paragraphs outside a section have `ISO2002`, `OSVS`, `VSC2` and `MF` (HRLHLHPDF601), so they are reported for ANS85, at the period of `END DECLARATIVES`.
- A declarative section without its header has `OSVS` and `VSC2` (HRLHLHRWRI23); Micro Focus takes it, as it can use any feature, and it is reported for ANS85 and ISO2002 at the period before `USE`.

What the rest of the program tells, below, is reported for these too, by the icons of each box. What syntax reported already holds is not reported again.

- An arithmetic expression as a subscript (`ISO2002`, `MF`; without the `REPOSITORY` paragraph, which has `ISO2002` alone, a name with parentheses is a table).
- A data name after an index name (`MF`).
- A split key in `READ` (`ISO2002`, `MF`) and in `START` (`MF`).
- A procedure pointer in `CALL` (`MF`, `COB370`).
- `NOT INVALID KEY` and `END-WRITE` of a sequential file (`MF`).
- A line sequential file (`MF`, `XOPEN`).
- `RECORDING MODE` of a relative or indexed file (`MF`).
- `EXTERNAL`, `DYNAMIC` and `FILE STATUS` of a sort file (`MF`).
- `RECORDING MODE`, `DATA RECORDS` and data names in `LABEL` of a report file (`OSVS`; `OSVS` and `MF`; `OSVS`).

Other single cases:

- A relative subscript of a data name has `ANS85` (GUID-651DDF89), which all of them have.
- `ID` for `IDENTIFICATION`, in a program or in another unit, is reported for ANS85 and ISO2002 alone: its box has `OSVS`, `VSC2` and `MF` (HRLHLHPDZ113IMG, GUID-B2F1DD02, HRLHLHPDFX01).
- `COMMAND-LINE`, `ARGUMENT-NUMBER` and `ARGUMENT-VALUE` after `ACCEPT ... FROM` are reported for OSVS, DOSVS and VSC2 and have `MF` and `XOPEN`: the box of a function name there has `OSVS`, `VSC2` and `MF`, but these names are not in the table of the function names of OS/VS COBOL and VS COBOL II (HRLHLHPDF205), and their rules have `MF` and `XOPEN` (HRLHLHPDF801).
- So are `ARGUMENT-NUMBER`, `COMMAND-LINE`, `ENVIRONMENT-NAME` and `ENVIRONMENT-VALUE` after `DISPLAY ... UPON`, whose rules have `MF`, or `MF` and `XOPEN` (HRLHLHPDF80D).
- `THREAD-LOCAL` of a file description has `MF`, as its own page (HRLHLHPDF40O), format 3 and its rules have, though the diagram of format 1 shows `ANS85` (the same image in all versions).
- `PASSWORD` is taken by Micro Focus with `OSVS`, `DOSVS` or `VSC2` also where its box, after a record key, does not put it, as it is a comment there (HRLHLHPDF209).

As `FLAG"SAA"`, `"MVS"` and `"BS2000"` have no icon and no manual has `FLAG"XOPEN"`, these with `FLAGAS"S"` or `"E"` are refused.

#### FLAGSTD, FLAGMIG and FLAGCD of Micro Focus

`FLAGSTD`, which flags what is not of the given levels and optional modules of the standard of 1985 and, with `O`, its obsolete elements (HRCDRHCDIR3E), changes nothing as long as its flags are not errors, as with `DIALECT"ANS85"`, which sets it with `NOFLAGAS`.

With `FLAGAS"S"` or `"E"` and the high subset, `FLAGSTD"H"`, it reports by marks taken from the standard itself (ANSI X3.23-1985: the tables of the elements of each module and the list of obsolete elements in Appendix C):

- The Report Writer without `R`.
- The Debug module without `D1`, and `USE FOR DEBUGGING ON ALL REFERENCES OF`, its level 2, without `D2`.
- Segment numbers without `S1`, and `SEGMENT-LIMIT` without `S2`.
- With `O` the obsolete elements (the paragraphs `AUTHOR` to `SECURITY`, `MEMORY SIZE`, `RERUN`, `MULTIPLE FILE TAPE`, `LABEL RECORDS`, `VALUE OF`, `DATA RECORDS`, `ALTER`, `ENTER`, `GO TO` without a procedure name, `REVERSED`, `STOP` with a literal, and the Segmentation and Debug modules).
- What is no part of the standard, which the manual boxes without the icon of ANS85, as statements before the first paragraph or a second program in the source.
- Micro Focus has the Communication module up to level 12 (see [communication.md](communication.md)); its elements are reported without `C1`, and those of level 2, as `ENABLE`, `DISABLE`, `PURGE` and `RECEIVE SEGMENT`, without `C2`, and the `KEY` phrase of `ENABLE` and `DISABLE` with `O`.
- Obsolete elements which are no syntax of the grammars are not reported: the substitution of double characters, `ALL` literals with numeric items, debugging lines and `DEBUG-ITEM`.

With the intermediate subset, `FLAGSTD"I"`, it reports the level 2 elements of the required modules too:

- Arithmetic expressions, `AND`, `OR` and `NOT` between conditions, sign conditions, qualification, reference modification, `ALL` before figurative constants and literals, entries of level 66 and 88, `OCCURS` with `DEPENDING` or `KEY`, `ACCEPT FROM`, `COMPUTE`, `CORRESPONDING`, `DISPLAY UPON` and `WITH NO ADVANCING`, `DIVIDE REMAINDER`, `EVALUATE`, `INITIALIZE`, `INSPECT CONVERTING`, `PERFORM VARYING` and `WITH TEST`, `SEARCH`, `SET` to `TRUE`, `STRING`, `UNSTRING`.
- Nested programs, `END PROGRAM`, `COMMON`, `INITIAL`, `EXTERNAL`, `GLOBAL`, `CALL` of an identifier, `BY REFERENCE`, `BY CONTENT`, `ON OVERFLOW`, `ON EXCEPTION`, `CANCEL`.
- `OPTIONAL`, `RESERVE`, `PADDING`, `RECORD DELIMITER`, dynamic access, alternate keys, `SAME RECORD AREA`, `LINAGE` and `LINAGE-COUNTER`, `BLOCK` and `RECORD VARYING` with a range, `CLOSE` and `OPEN` with `NO REWIND`, `LOCK` or `REMOVAL`, `OPEN EXTEND`, `READ NEXT`, `READ KEY`, `START`, `USE` on more than one file or on `EXTEND`, `WRITE` with a mnemonic name or `END-OF-PAGE`.
- `COPY` with a library or `REPLACING`, and `REPLACE`.
- An element of more than one module, as `RECORD VARYING`, which is of level 2 in Sequential, Relative and Indexed I-O and of level 1 in Sort-Merge, is reported only if the string has none of them, as the grammars do not know the organization of the file.
- Rules of level 1 which only limit counts or meanings are not reported: three levels of subscripts, one operand in the phrases of `INSPECT`, one transfer of `ACCEPT` and `DISPLAY`, the de-editing of `MOVE`, nested `REDEFINES`, only imperative statements in `IF`, and the continuation of words.

With the minimum subset, `FLAGSTD"M"`, it reports what is only in the modules which that subset lacks, besides the level 2 elements:

- `ORGANIZATION RELATIVE` and `INDEXED`, `RELATIVE KEY`, `RECORD KEY`, random access, `DELETE` and `INVALID KEY` of Relative and Indexed I-O.
- Sort-merge file descriptions, `SAME SORT AREA`, `SORT`, `MERGE`, `RELEASE` and `RETURN` of Sort-Merge.
- `COPY` of Source Text Manipulation.

A string which is not one of `M`, `I` and `H`, with at most one level of each optional module and `O`, is refused.

The other directives of flagging:

- `FLAGMIG` gives warnings only (HRCDRHCDIR8Q).
- `FLAGCD`, which flags settings of directives that conflict with the dialect of `FLAG`, is in the books of directives of Object COBOL 4.1 and Server Express 1.0 to 4.0 SP2, of levels up to 12, but not in those of Reuze 6.0d or in the contents of Enterprise Developer and Visual COBOL 5.0 to 11.0; how it is taken at each level is told below.

Formats 2 to 4 of `COPY`, the syntax of Hitachi and of Fujitsu, which Enterprise Developer and Visual COBOL have from 5.0 on (HRLHLHCOMP02), have no box and no icon in any version, so no dialect of `FLAG` reports them; 3.0 and 4.0, Net Express 3.0 to 4.0, Server Express 2.0 to 4.0 and Object COBOL 4.1 have format 1 alone. Search record in [evidence.md](evidence.md#mf-copy-formats-icons).

#### Directives of each level of Micro Focus

Which directives a level of Micro Focus has is taken from its books. A level has what one of its products has. With `--dialect MF:n` below 24, a directive which is given, in `$SET` or from outside the source, and which the books of that level do not have is refused, and the reason names the books. 212 directives are not in all of them (`MF_LEVELS` in `crates/cobaltite-rules/src/options.rs`), as `DPC-IN-DATA`, from 6.0 (level 21) on, or `INITPTR`, `ACU` and `RTNCODE-TYPE`, which are in no book up to level 12. `MF` and `MFLEVEL` are older names of `LANGLEVEL`, which it still allows.

`LANGLEVEL` (HRCDRHCDIR4E of Visual COBOL 11.0) names the products of each level:

| Level | Products |
| --- | --- |
| 12 | Net Express 4.0 to 5.1 and Server Express 4.0 to 5.1 |
| 13 to 18 | Net Express 5.1 WS2 to Visual COBOL and Enterprise Developer 2.2 Update 2 |
| 19 | their 3.0 and 4.0 |
| 20 | 5.0 |
| 21 | 6.0 and 7.0 |
| 22 | 8.0 and 9.0 |
| 23 | 10.0 |
| 24 | 11.0 |

The books of each level:

- Up to level 12 the books are those of the directives of Object COBOL 4.1 and Server Express 1.0, 2.0, 2.2 SP1 and 4.0 SP2 (cyadir, by the heading of each directive, 317 names).
- For levels 16 to 19 the lists of the directives (HRCDRHCDIR0W) on amc.rocketsoftware.co.jp are used: of Enterprise Developer 2.1 and 2.2 for 16, of 2.2 Update 1 for 17, of 2.2 Update 2 and 2.3 for 18, and of Visual COBOL and Enterprise Developer 3.0 and 4.0 for 19 (`MF_LEVELS_16_TO_19`, 2026-12-17).
  - These lists leave some directives out, as all the IL directives up to 2.2 Update 1 and `DISPSIGN` in 4.0, so a directive whose own page (its ID in Visual COBOL 11.0) is on the site of one of these products counts for its level as well; 101 directives with such an ID were looked up so.
  - A directive which the lists of changes (Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0) name as new in a product later than the one whose list is there counts from that product: `NATIONAL`, `COMMAND-LINE-LINKAGE` and `EBC-COL-SEQ` from 2.3 Update 2 (p. 72), of level 18.
  - So `ILPARAMS` is refused at 16 and not at 17, `EOF-1A` at 17 and not at 18, `DISPSIGN` at 18 and not at 19, and `TRUNCALLNAME`, of the books up to level 12, is in the lists of 2.1 to 2.3 but not in those of 3.0 and 4.0.
- For levels 20 to 24 the contents (`mf-toc.html`) of Visual COBOL and Enterprise Developer of these versions, and for 24 also the pages of its directives. At level 24 and without a level the directives are those of these pages, which tell themselves what is not supported.
- Of levels 13 to 15 (Net Express 5.1 WS2 to 6.0 SP1, Visual COBOL R1) no list of the directives is here: the books of Net Express 3.0 to 6.0 and Server Express 4.0 to 6.0 here have none, but for Server Express 4.0 SP2 of level 12 (search record in [evidence.md](evidence.md#mf-directives-13-15)). So for these three levels the directives are inferred from the two ends: a directive is taken to be there if the books up to level 12 and the lists of level 16 both have it, and is refused otherwise, with a reason which says that it is so inferred.
- What `DIALECT` and the like set is not checked so, as their lists are those of the pages of 11.0.

`FLAGCD`, which with `FLAG` flags the directives in conflict with that dialect, is such a directive of levels up to 12:

- The books of the directives of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1 (cyadir) have it, and so does that of Server Express 4.0 SP2 (cyadir of its Japanese manual on the mirror of Rocket). There it changes nothing, unless it makes errors of these flags with `FLAG`: the severity `S` or `E`, or none with `FLAGAS"S"` or `"E"`. That is refused, as the page does not list which settings conflict.
- The contents of Visual COBOL and Enterprise Developer 5.0 to 11.0 and the 430 pages of the directives of 11.0 (HRCDRHCDIR01) do not have it, so it is refused from level 20 on and without a level.
- The list of the directives of Enterprise Developer 2.1 and 2.2 (HRCDRHCDIR0W) has it, those of 2.2 Update 1 to 4.0 do not: so at level 16, and at 13 to 15, which are taken to have what 12 and 16 both have, it is taken as at level 12, and at 17 to 19 it is refused.

#### Other directives of Micro Focus

Directives which find sources and copybooks, which give warnings, or which are for precompilers and files not done here (the pages of Visual COBOL 11.0):

- `COPYSEARCH` with `"MF"`, `"RM"` or `"RM-EXPANDED"` tells in which folder copybooks are looked for first (see "Where copybooks are looked for").
- `OSEXT` has no effect, as sources are named whole; nor has `SHOWPERFORMOVERLAP`, which only gives the warnings COBCH1663 and COBCH1664.
- `LIBRARIAN` and `PANVALET` are taken at both levels; `-INC` and `++INCLUDE` include their file where they stand, as `COPY` without `REPLACING` does (HRLHLHCOMP0G to 0I; HRCDRHCDIR8W, HRCDRHCDIR93):
  - with `"2"`, the default level, the file is included; with `"1"` the statement is ignored, without a message, in any case;
  - one whose file is not included makes `check` and `run` refuse the program, as a `COPY` without its copybook: without its directive (Micro Focus does not recognise it and gives an error, HRCDRHCDIR8W, 93), a file not found, a keyword not in upper case, no name, an inclusion of itself, and the cases below;
  - the name is the word after the keyword; the rest of the line is a comment;
  - `TRUNCINC` cuts the names of `++INCLUDE`, by default to 10 characters; a value outside 8 to 255 is refused (HRCDRHCDIRCC); it may only be set before the first line of COBOL code ("$SET: Initial", BRiMJM_KwBhc0QKOTiep9A of Visual COBOL 12.0, lEF4ca4sYyeWktZC6C4gow), so a later `$SET TRUNCINC` or `NOTRUNCINC` is refused; a longer name with an extension is not included, as the page does not tell whether the extension is cut;
  - with `INC-FORMAT"PC"`, the default, a period in the name gives the extension and `COPYEXT` is not tried; with `INC-FORMAT"MAINFRAME"` no file is included, as its page does not tell which file a superset.subset name is (GUID-EDF17D22);
  - `++INCLUDE` is taken in column 8, as the Language References have it (HRLHLHCOMP0I; HETE0En8QamYlmViTKEfDA of Visual COBOL 12.0); the pages of `PANVALET` say area A or B (HRCDRHCDIR93; J4cMXaAKOg3eOwXUuYa1dg of 12.0), so `++INCLUDE` in another column, of a comment line or first on a line of program text, is not included and the message names both pages; with `PANVALET"1"` a comment line stays silent; in free format, of which the pages say nothing, it is refused in any column (see [evidence.md](evidence.md#micro-focus-include-column)); elsewhere it is no directive;
  - with `PANVALET-INCLUDES-IN-COMMENTS`, the default, `++INCLUDE` from column 8 of a comment line is done too (GUID-5E14B067);
  - `PANVALET` with `LIBRARIAN` gives the warning that the program is not compatible with the mainframe (HRCDRHCDIR93).
- `PREPROCESS(BASIS)` is refused, and so are `BASIS`, `INSERT` and `DELETE` in the source: the BASIS mechanism edits another source file by the sequence numbers of its lines (HRLHLHCOMP0C to 0F), which is not done here. Strict mode takes their syntax with the directive; the mechanism is for fixed format only (HRLHLHCOMP0C), which strict mode does not check.
- `DB2` (EXEC SQL as calls of DB2 LUW), `PCOMP` (a program of the user as precompiler), `XMLGEN` (an XML model file for the XML Extensions), `HOSTRW` (files of the report writer with ASA characters), `EXECSQL-FLAG` (EXEC statements checked as the DB2 preprocessor or coprocessor has them) and `ACUOPT` (options of the compiler of ACUCOBOL-GT) are refused with that reason; their defaults `NODB2`, `NOXMLGEN`, `NOHOSTRW` and `NOEXECSQL-FLAG` are accepted.

With `IGNOREEXEC` the EXEC statements of the procedure division are comments (GUID-BD48A3B0 of Visual COBOL 11.0): the parser takes them out of the tree, whether the directive comes from outside the source or from `$SET`, until `NOIGNOREEXEC`. Those of the data division stay. As with the other directives which count for the whole source, it is refused after the start of the first program.

`SOURCETABSTOP"n"` (HRCDRHCDIRCE), from 1 to 255, from outside the source or in `$SET` before the first program, pads each tab with spaces to the next stop, every n columns from the first; the default is `"8"`, that of the command line (the IDE has `"4"`).

- This is done as the lines are read, before the directives and the areas, in place of the tab length and tab stops of the project: the stops decide the areas of fixed and variable format, and a tab in a literal becomes spaces too.
- The stops are counted in bytes of `--encoding`, as the columns are, so a character of two bytes before a tab takes two of the columns up to its stop ([input.md](input.md#the-encoding-of-the-source), [evidence.md](evidence.md#mf-tab-stops-in-bytes)).
  - The evidence is indirect (◐): the page gives only "the next specified tab position", the tabs are expanded before the areas are told (GUID-66D06BD6), and the columns are bytes (HRCDRHCDIRCH, HRLHLHINTR01U999).
  - Tests: `tab_stops_count_bytes_of_the_encoding` (apps/cobaltite-cli/tests/input.rs), `tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce` (crates/cobaltite-core).
- The spaces which `ALPHA-LIT-CONT"margin"` adds to a continued literal are counted in the same columns, from the column after the last character of the line through 72.
  - Before 2026-12-22 (T0218) the place after that character in the line was taken as its column, which gave a line with padded tabs too many spaces.
  - Tests: `literals_continued_after_tabs_hrcdrhcdirce` (crates/cobaltite-interp/tests/micro_focus.rs), `columns_past_the_end_of_the_line_hrcdrhcdirce` (crates/cobaltite-core).
- With `NO-SOURCETABSTOP` a tab is not padded: it is one column, and stays x"09" in a literal, which is what the page has it for.
- A `--tab-length` which differs from the stops of `SOURCETABSTOP` (an explicit 8 too, where `SOURCETABSTOP"4"` is given) and any `--tab-stops` are refused with `--dialect MF` for every command, rather than left without effect.
- The same holds for a project and for the settings of the desktop application and the language server: where the syntax is that of Micro Focus (`dialect = "mf"`, unless `syntax` or the rules name another), a `tab-length` which is not set in `cobaltite.toml` is that of `SOURCETABSTOP` (1 with `NO-SOURCETABSTOP`), so the columns are shown as they are read; one which is set to another value, also in an override, and any `tab-stops` are refused, as is a tab length or tab stops in the settings which differ from them.
- `cobaltite detect` reads with the same tab stops ([dialect-versions.md](dialect-versions.md#how-detect-decides)). It no longer also tries stops every 4 columns, the default of the IDE only, so that a reading which a build on the command line does not give cannot decide the dialect.
- The Japanese text of the page says that `NO-SOURCETABSTOP` inserts the spaces, which goes against that purpose; the page of Visual COBOL 8.0 says the same, and the older manuals (Net Express 3.0 to 4.0, Server Express 2.0 and 4.0 SP2, Object COBOL 4.1) do not have the directive.

`ALPHA-LIT-CONT"margin"`, the default, keeps the spaces through column 72 in a literal which goes on on the next line, as the standard has it; with `ALPHA-LIT-CONT"CR"` the literal ends at the end of the line, with the spaces which are on it and no others (GUID-134D0D5E of Visual COBOL 11.0, "an emulation of other compilers, such as Fujitsu's").

- Both can be in `$SET` anywhere, and come from outside the source too.
- In fixed format a continued line with text after column 72 is refused with `"CR"`, as the page does not tell whether the literal then goes on to the end of the line; the English pages of Visual COBOL 8.0 and 9.0 and the Language Reference of NetCOBOL 12.2 (1.5.8) tell no more.

`BINLIT"NUMERIC"` and `BINLIT"BOOLEAN"` (GUID-9B910ADC), whether `b""` literals are numbers or booleans, have no effect, as such literals are refused for Micro Focus with either.

`SOURCE-ENCODING` (GUID-8D8BB85B) and `RUNTIME-ENCODING` (GUID-12D27CD2): the source is read as the project or `--encoding` tells, a file with the byte order mark of UTF-8 in UTF-8 ([input.md](input.md#byte-order-mark)), but alphanumeric data is encoded as the source is by these directives:

- `ANSI` by default, UTF with a byte order mark (which the reader takes away; `run` and the other commands look for it in the file, the language server does not know it), and as `RUNTIME-ENCODING` says if it is given, UTF-8 for any UTF.
- When the two are the same, the bytes of a literal are those of the file.
- When they differ, or the encoding of the source is not known, characters other than ASCII in alphanumeric literals are refused, as the code pages `ANSI` and `OEM` of the system, from which or into which they are converted, are not known here; ASCII is the same in all of them.
- `SOURCE-ENCODING` takes `ANSI`, `OEM`, `UTF8` and `UTF16`, and is refused in `$SET`, which its page does not allow; `RUNTIME-ENCODING` takes `ANSI`, `OEM` and `UTF8`, before the first program.

#### More on FLAG of Micro Focus

The rules in the text of the manual which have icons are marked too, where they allow syntax the grammar sees (`tools/mf-manuals/texticon-candidates.sh` sorts them out of `reference/micro-focus/boxes/texticons.txt`, and `tools/mf-manuals/texticon-review.tsv` has the decisions): of 439 sentences which allow or forbid something and lack a dialect of FLAG, 34 are kept. A sentence which forbids something for ANS85 alone makes that a limit of ANS85, of VS COBOL II, for which ANS85 stands, and of all dialects of FLAG which have ANS85, so only MF has it, or the dialects of a sentence which allows it. Reported now are:

- `THEN` for `THAN` (`OSVS`, `MF`; in `START` `MF` alone, HRLHLHPDF60A, HRLHLHPDFC05).
- `= TO`, `> THAN` and `< THAN` (`OSVS`).
- `NEXT SENTENCE` with `END-IF` or `END-SEARCH` (`VSC2`, `MF`; HRLHLHPDF90A, HRLHLHPDFC01).
- The receiving item of `STRING` reference-modified (`MF`, `OS390`; HRLHLHPDFC07).
- Reference modification in `CORRESPONDING` (not ANS85, HRLHLHPDF60U).
- `THEN` or `AND` between two imperative statements (`OSVS`, HRLHLHCPRO01U), which the grammar now takes as such instead of skipping it.
- Statements after `STOP RUN` in the same sequence (`OSVS`, `VSC2`, `MF`; HRLHLHPDFC06).
- `VALUES` in format 1 (`OSVS`, HRLHLHPDF40R).
- `REDEFINES` after other clauses (`MF`) and with a qualified object (`OSVS`; HRLHLHPDF40K).
- `X` literals (`VSC2`, `MF`), `Z` and `H` literals (`MF`) and concatenated literals (`ISO2002`, `MF`, `XOPEN`; HRLHLHCLANU01).
- The period left out after the paragraph names of the identification division and the program name, and a period after each clause of `I-O-CONTROL` (`OSVS`, `VSC2`; HRLHLHPDFX01, HRLHLHPDF20A).
- A literal as the program name (`OSVS`, `VSC2`, `MF`; HRLHLHPDFX02).
- `ADVANCING PAGE` with `END-OF-PAGE` (not ANS85, HRLHLHPDFC0E).
- The header of the environment division left out (`MF`, HRLHLHPDF201).

The other sentences are not marked:

- They name no syntax which the grammar sees (the categories of operands, a context such as the section or the level, what is done when the program runs, explanations).
- Or they are counts (subscripts, qualifiers, `AFTER` phrases, the characters of a `PICTURE`).
- Or they are in the characters of a literal or a `PICTURE` string (the sign of an integer, an odd number of hexadecimal digits, the currency sign) or in listing directives (`SKIP1` without a period, which are taken out before parsing).
- Or they were marked already from their boxes (the divisions and headers left out, `ZEROS` in a sign condition, `GIVING` and `OMITTED` of `CALL`).

By the icons, `FLAG"ISO2002"` reports `X` literals, although the standard of 2002 has them: the only sentence on them has `VSC2` and `MF`.

What the grammar cannot tell is found from the rest of the program:

- A split key (`K` of `RECORD KEY IS K = A B`) in `READ` and `START` (READ format 5, START format 2).
- A procedure pointer as the program of `CALL` (GUID-53ED6D97).
- A data name after `+` or `-` of an index name in a subscript, which a constant of level 78 is not (HRLHLHCLANU045F002).
- For `FLAG"VSC2"` with `VSC2"3"` or `"4"`, the default, `NOT INVALID KEY` and `END-WRITE` of a `WRITE` to a file which is not relative, indexed or line sequential, which only format 3 has (HRLHLHPDFC33IMG; format 4 has them for all).
- A procedure division without its header (HRLHLHPDF602IMG) is reported at the word before it; it is taken only after another part of the program, up to the end of the program, and in fixed and variable format only from a word in area A, the name of a paragraph or section or `DECLARATIVES`; so statements alone, as in a copybook, are no program, and what a division before it could not take is not tried as one.
- A comment entry after the program name, `PROGRAM-ID. P. THIS IS A COMMENT.` (HRLHLHPDFX05IMG; directive `PROGID-COMMENT`, HRCDRHCDIR94), is reported at its first word; it begins in area B with a word which is not `IS`, `AS` or one of the words of the attributes, and ends at the end of the line in free format, or before a word which starts another paragraph or division there, as free format has no area A, and before the next word in area A otherwise (Net Express 3.1, lrpdfx), so `REPLACE OFF.` in area A after it stays a statement.
- Function names are `C01` to `C12` (HRLHLHPDF205).
- An arithmetic expression as a subscript, as `T(I * 2)`, is reported: with these `FLAG`s no function can be defined (the `REPOSITORY` paragraph, prototypes and definitions are reported), so a name with parentheses after it and without `FUNCTION` is a table (HRLHLHCLANU045F004).
- `NUMVAL-F`, `TEST-NUMVAL`, `TEST-NUMVAL-C` and `TEST-NUMVAL-F` are reported as `ABS` is: their diagrams have no box, but their pages begin with the icons `ISO2002`, `ENT` and `MF` (GUID-5166B535, BDDC067E, 3BEA678D, 65449310 of Visual COBOL and Enterprise Developer 6.0 to 11.0).
- Data names in the `LABEL` clause of the file description of a report are reported for `VSC2`, as their box has the icon `OSVS` alone (HRLHLHRWRI01IMG, the same in all 18 versions here).

With `FLAG"VSC2"`, the level of `VSC2` counts (HRCDRHCDIR76; cyadir of Object COBOL 4.1):

- At level 1 a scope terminator is reported in a statement which has no conditional phrase, as `END-ADD` without `ON SIZE ERROR`; at levels 1 and 2 also `NOT` phrases, `CLASS` and `SYMBOLIC CHARACTERS`, and `ALSO` of `EVALUATE` at level 1.
- `END-IF`, `END-EVALUATE`, `END-PERFORM` and `END-SEARCH` stay at every level: what these statements have are conditional expressions (lrglos of Net Express 3.1), not conditional phrases, whose examples are `AT END` and `ON SIZE ERROR`, and the diagram of `IF` has `END-IF` with the icon `VSC2`.
- Level 4 is the same as level 3: the page of Object COBOL 4.1 and Server Express 1.0 says so, and the table of reserved words has the same words for both. The page in English (Reuze 6.0d, and the help of a COBOL for DOS, found by a web search for the levels of `VSC2`) says the same of the levels.

#### Which options change what programs do

| | Change what programs do |
| --- | --- |
| IBM | `ADV`, `APOST`, `ARITH`, `CURRENCY`, `DEFINE`, `DISPSIGN`, `DYNAM`, `INITIAL`, `INTDATE`, `LP`, `NSYMBOL`, `PGMNAME`, `QUALIFY`, `QUOTE`, `SSRANGE`, `TRUNC`, `VLR`, `ZWB` |
| Micro Focus | the directives listed below the table ²⁷, and their forms with `NO` |
| GnuCOBOL | `ASSIGN` with `DYNAMIC` or `EXTERNAL`, `ODOSLIDE` |

²⁷ The directives of Micro Focus which change what programs do:
`ACU-UNDERSCORE`, `ACUCOMMENT`, `ADV`, `ALPHA-LIT-CONT`, `ALPHASTART`, `ALTCOMMENT`, `APOST`, `AREACHECK`,
`ARITHMETIC`, `ASSIGN`, `BYTE-MODE-MOVE`, `CASE`, `CHARSET`, `CHECKDIV`, `CHECKREFMOD`, `COBOL370`,
`COMMAND-LINE-LINKAGE`, `COMP`, `COMP-1`, `COMP-2`, `COMP-5`, `COPYEXT`, `CURRENCY-SIGN`, `DBCS`, `DBCSSOSI`,
`DECLARE`, `DEFAULTBYTE`, `DIALECT`, `DISPLAY`, `DISPLAY-AT`, `DISPLAY-PICU`, `DOSVS`, `DPC-IN-DATA`,
`DPC-IN-SUBSCRIPT`, `DYNAM`, `EBC-COL-SEQ`, `ENTCOBOL`, `EOF-1A`, `EXITPROGRAM`, `EXTINDEX` (up to level 12),
`FASTINIT`, `FCDCAT`, `FDCLEAR`, `FCDALIGN`, `FILESHARE`, `FOLD-CALL-NAME`, `FP-ROUNDING`, `GNTLITLINKSTD`,
`HOST-NUMCOMPARE`, `HOST-NUMMOVE`, `HOSTCONTZERO`, `IBMCOMP`, `IDENTIFIERLEN`, `IGNOREEXEC`, `INIT-BY-TYPE`,
`INITPTR`, `INTDATE`, `LANGLEVEL`, `LITVAL-SIZE`, `LOCALSOURCEFORMAT`, `MAINFRAME-FLOATING-POINT`, `MAPNAME`, `METHODDEFAULT`,
`MF`, `MFCOMMENT`, `MFSYNC`, `MS`, `MVS`, `NATIVE`, `NORM`, `NSYMBOL`, `NULL-ESCAPE`, `ODOSLIDE`,
`OLDBLANKLINE`, `OLDINDEX`, `OLDNEXTSENTENCE`, `OOCTRL`, `OPTIONAL-FILE`, `OS390`, `OSVS`, `P64`,
`PERFORM-TYPE`, `PROTOTYPE`, `QUOTE`, `RDW`, `RECMODE`, `REMAINDER`, `REPORT-LINE`, `RESTRICT-GOTO`,
`RETRYLOCK`, `RM`, `RM-FILE-ERRORS`, `RTNCODE-SIZE`, `RTNCODE-TYPE`, `RUNTIME-ENCODING`, `SAA`, `SEG`,
`SEQUENTIAL`, `SIGN`, `SIGNDISCARD`, `SORTTYPE`, `SOURCE-ENCODING`, `SOURCETABSTOP`, `SSRANGE`, `STICKY-LINKAGE`,
`STICKY-PERFORM`, `SYNC`, `SYSPUNCH`, `TRACE`, `TRUNC`, `TRUNCALLNAME` (up to level 12), `TRUNCCALLNAME`,
`TRUNCCOPY`, `VSC2`, `WRITELOCK`, `WRITETHROUGH`, `XOPEN`, `ZEROLENGTHFALSE`, `ZWB`, and their forms with `NO`.

- **No effect** have those which are for the listing, the messages, the speed or the way programs are linked, such as
  `LIST`, `MAP` and `OPT`. They are in lists in [options.rs](../crates/cobaltite-rules/src/options.rs). So are those of which
  only the default does what we do, as `NATIVE"ASCII"` for Micro Focus. For Micro Focus these are the settings of
  `DIALECT"MF"` (HRCDRHCDIRB7), and the default on the page of each other directive in the manual of Visual COBOL
  11.0, as `TERMPAGE` or `CANCEL`, where it does not depend on another setting.
- **All others are refused** by `run` and `java`, with their place, whether they are not supported or not known. `check` has an
  uncertain message for them.
- `DIALECT"x"` of Micro Focus sets the directives which the page of the dialect lists (HRCDRHCDIR2P), each as if it
  were given by itself. `DIALECT"MF"` and `DIALECT"ANS85"` are taken; another dialect is refused, with the first
  directive of its page which is not supported. `DIALECT"MF"` sets the directives to their defaults, but its page
  has neither `NOTRUNCCALLNAME` nor `NODPC-IN-SUBSCRIPT`, which then stay as they are. `DIALECT"SAA1"` and `"SAA2"`
  have no page in Visual COBOL and Enterprise Developer; they set the directives of their lists in cyadir of Server
  Express 1.0, 2.0 and 2.2 SP1, the same in all three, among them `ODOOSVS`, and so are refused.
- `SIGN` of Micro Focus (HRCDRHCDIR61):
  - With `SIGN"EBCDIC"` or `SIGN"IBM"` the sign of a zoned item which is not
    separate is in its digit as in the table of the DISPLAY format (HRLHLHCLANU933): `{` and `A` to `I` for positive
    numbers, `}` and `J` to `R` for negative ones (the rule `storage.embedded-sign`). The test `NUMERIC` takes only
    these there, as it needs a valid sign (HRLHLHPDF60H), so a digit without a sign is not numeric then. A digit with
    the sign of `SIGN"ASCII"` is read as well, as the page says the runtime does.
  - `SIGN"LEADING"`, `"TRAILING"` or
    `"INCLUDED"`, `"LEADING-SEPARATE"`, and `"TRAILING-SEPARATE"` or `"SEPARATE"` place the sign of items without a
    `SIGN` clause, unless there is `NUMERIC SIGN` (the rule `storage.default-sign`).
  - `CHARSET"ASCII"` sets `SIGN"ASCII"` and `DEFAULTBYTE"32"` (HRCDRHCDIR1T).
  - The page tells `ncr` and `vax` in full: the signs of
    `EBCDIC`, but positive `COMP-3` items have `x"B"` (`ncr`), and those without a sign `x"C"` (`vax`).
  - For `acu`,
    `mbp` and `realia` it gives no characters, but its words are those of the options `-Dca`, `-Dcb` and `-Dcr` of
    ACUCOBOL-GT, whose Reference Manual (8.1.3, 5-69 and 5-70) has them: positive numbers have the digit itself,
    negative ones `}` and `J` to `R` (`acu`), the digit in `x"40"`, `@` and `A` to `I` (`mbp`), or the digit in `x"20"`,
    space and `!` to `)` (`realia`); positive `COMP-3` items have `x"F"` with `acu`. These are taken.
  - The page also says
    that the runtime reads the signs of other conventions, but those of `mbp`: with all but `ASCII` and `mbp` the signs of
    `ASCII` are read as well, and `x"B"` is a negative `COMP-3` sign but with `ncr`, as the page says of `ASCII`.
  - Java refuses all signs but those of `ASCII`.
- `CHARSET"EBCDIC"` of Micro Focus (HRCDRHCDIR1T; 8.11 of the Programmer's Guide to Writing Programs of Server
  Express 2.0, prnals): data and literals are EBCDIC, "exactly the same as it would when compiling with a mainframe
  compiler", and are converted to ASCII only where they leave the program.
  - It sets `DEFAULTBYTE"0"` at once, so data
    without `VALUE` is low values, and `SIGN"EBCDIC"` and `NATIVE"EBCDIC"` at the end, so that nothing after it changes
    them.
  - The code pages are those of the default `MFCODESET"0437"`: EBCDIC CCSID 37 and the PC code page 437
    (HHDATHCONF03 of Visual COBOL 8.0). The table is that of IBM CDRA for them, package `002501B5`, the files
    `01B50025.S-RC-D` and `002501B5.S-RC-D`, variant `S-RC-D` (round trip, the default of CDRA), from `cdctables.zip`
    of IBM, downloaded 2026-12-17 (the SHA-256 are in [reference](../reference/README.md) and in
    [charset.rs](../crates/cobaltite-runtime/src/charset.rs)).
  - The two tables are inverse to each other, so all 256 bytes are
    converted and come back as they were; "ASCII" beyond 0x7F is the code page 437, which the manual names (8.11).
  - A literal with characters beyond ASCII is refused, as the manual takes the source in that code page, and which of its
    characters those of the source in UTF-8 are is not known here.
  - Literals, figurative constants, `VALUE`s and what the runtime makes, as spaces for padding and the digits of
    numbers, are EBCDIC: `"A"` is `X"C1"`, `SPACE` `X"40"`, `ZERO` `X"F0"`. A hexadecimal literal is the bytes it gives.
  - Zoned numbers have the digits `X"F0"` to `X"F9"` and the sign in a digit as on the mainframe: `X"C0"` to `X"C9"`
    for positive numbers, `X"D0"` to `X"D9"` for negative ones (HRLHLHCLANU933); a separate sign is `X"4E"` or `X"60"`.
    A digit with the sign of `SIGN"ASCII"` is not read then, as `SIGN` tells that only of ASCII data.
  - Characters compare by their bytes, the order of EBCDIC: lower case letters, upper case letters, then digits
    (8.11.3). `ALPHABET … IS NATIVE` is that order; `STANDARD-1`, `STANDARD-2` and `ASCII` are refused with it.
  - `DISPLAY` and `STOP` with a literal convert what they show to ASCII, `ACCEPT` converts what it gets to EBCDIC,
    also for a number. The name of a program in an item is converted for `CALL`, `CANCEL` and `SET … TO ENTRY`; a
    literal is the name itself.
  - What the description of the input gives programs is EBCDIC, as all data, in `run` and in compiled programs alike:
    - `parm`, `parameters` and what a program which is not there sets by `calls`: texts are converted, also into
      groups and edited items, and `rest = "spaces"` is `X"40"`;
    - numbers are put as by a `MOVE`: zoned digits `X"F0"` to `X"F9"` with the sign of IBM, packed and binary numbers
      as they are; `{ hex = … }` gives the bytes themselves;
    - a text with characters beyond ASCII is refused before the first program starts, as for literals.
  - Records of line sequential files, of files written with `ADVANCING` and of printers are ASCII on disk: they are
    converted after `READ` and before `WRITE`, `REWRITE` and the lines of reports (8.11.1). So spaces at the end are
    left out, tabs become spaces and a NUL comes before a control character as for ASCII records: `X"05"` is written
    as a NUL and a tab. `FILE STATUS` is EBCDIC, as all data, and the name of a file, as a literal or in an item, is
    converted to ASCII.
  - "Both the called and the calling programs must be compiled with the same setting for the CHARSET directive"
    (8.11.1). So a run has one set of characters, and `run` and compiled programs refuse programs with both.
  - The table of the DISPLAY format (HRLHLHACHA01) has `(` and `)` for `X"C0"` and `X"D0"` in the manuals of Net
    Express 3.1, Visual COBOL 8.0 and 11.0 and Enterprise Developer 11.0, but `{` and `}` in those of Object COBOL 4.1
    and Server Express 2.0 (lracha). `{` and `}` are taken: the table of signs gives them for these bytes
    (HRLHLHCLANU933), and so does CDRA, while `(` and `)` are `X"4D"` and `X"5D"` in CCSID 37.
  - Indexed files: 8.11.3 counts "writing data to indexed files" among what the order of EBCDIC changes, while the page
    `NATIVE` (HRCDRHCDIR4I of Visual COBOL 11.0) says "索引ファイルの場合は、キーが常に ASCII 照合順序で並べられています"
    (keys of indexed files are always in the order of ASCII). We read the page `NATIVE` as about `NATIVE"EBCDIC"`
    with ASCII data, and 8.11.3 as about EBCDIC data: in both the keys are in the order of their stored bytes, which
    are EBCDIC with `CHARSET"EBCDIC"`. Records of other files are kept as they are, in EBCDIC: "data accessible
    to the user (such as file records and Working-Storage) should always appear exactly as on the mainframe" (8.11.1).
  - `SORT` and `MERGE` order characters by their bytes, the order of EBCDIC, and numbers by their values; what
    they fill records with is the EBCDIC space.
  - Edited items are made as for ASCII and converted: signs, points, spaces, currency signs, asterisks and inserted
    characters are EBCDIC, and a `MOVE` from one reads them so.
  - Intrinsic functions work on the same ASCII characters and give EBCDIC ones, as `UPPER-CASE`, `NUMVAL` or
    `CURRENT-DATE`; `ORD`, `CHAR`, `MAX`, `MIN`, `ORD-MAX` and `ORD-MIN` take the bytes themselves, in the order of
    EBCDIC (`ORD("A")` is 194), and so do `HEX-OF` and `BIT-OF`, and what `HEX-TO-CHAR` and `BIT-TO-CHAR` give. The
    currency sign of `NUMVAL-C` is that of the program, in EBCDIC as a literal.
  - Refused for now, with the reason: national and DBCS items (also `NATIONAL-OF` and `DISPLAY-OF`), `COMMAND-LINE-LINKAGE` where the program gets the command line (no manual tells whether it is converted; see [evidence](evidence.md#micro-focus-command-line-linkage-with-charsetebcdic)),
    the extensions of Micro Focus to `ACCEPT` and `DISPLAY` (8.11.2 says that they are not supported with EBCDIC
    data), the screen, the communication module, `EXEC SQL`, the commands of `EXEC CICS` which read the description
    of the input or write to the output, `EXEC DLI`, XML and JSON, objects and debugging. The other commands of
    `EXEC CICS` run in EBCDIC, with the EIB ([CICS](cics.md#charsetebcdic)). Java refuses `CHARSET"EBCDIC"`. `NATIVE"EBCDIC"` without it is refused, as it would
    compare ASCII characters in the order of EBCDIC; `CHARSET"ASCII"` sets `NATIVE"ASCII"` at once (HRCDRHCDIR4I).
  - The dialects which set it (`DIALECT"OSVS"`, `"DOSVS"`, `"VSC21"` to `"VSC24"`, `"COBOL370"` to `"COBOL372"`,
    `"ENTCOBOL"`, `"MVS"`, `"OS390"` and `"BS2000"`) set the directives of their pages, and are refused with the
    first of them which is not supported, as any `DIALECT`: `NOANS85` for `DIALECT"OSVS"`, `COBFSTATCONV` for `DIALECT"MVS"`.
    A dialect is taken only when every directive of its page is (HRCDRHCDIR2P). Checked one by one (2026-12-17; the
    test `micro_focus_dialects_and_what_keeps_them_refused` in options.rs pins the lists): `ACU`, `ANS85` and `MF`
    are taken. The others are kept refused by these directives (see below for why each is refused and what was searched):
    - The cheapest of them, `"VSC23"`, `"VSC24"`, `"COBOL370"` to `"COBOL372"`, `"ENTCOBOL"` and
      `"OS390"`: by `COBFSTATCONV`, `HOSTFD`, `INDD` and `OUTDD` alone.
    - `"VSC21"` and `"VSC22"`: also by `NOANS85`.
    - `"OSVS"` and `"DOSVS"`: also by `NOANS85` and `ODOOSVS`.
    - `"MVS"`: also by `PERFORM-TYPE"MVS"` and by `FLAGAS"S"` with `FLAG"MVS"`.
    - `"ISO2002"`: by `NOANS85` and `ISO2002`.
    - `"BS2000"` and `"BS2000-OFFLOAD"`: by `NOANS85`, `BS2000`, `ISO2002`,
      `FLAGAS"S"` with `FLAG"BS2000"` and `SWITCH-TYPE"3"` or `"2"`.
    - `"SAA1"` and `"SAA2"`: by `COMS85`, `FLAGCD"W"`, `NESTCALL`, `NOCOBOLDIR` and `ODOOSVS` (and `"SAA1"` by `NOANS85`).
    - `NESTCALL`, `NOCOBOLDIR` and
      `SWITCH-TYPE"2"` are refused without a reason, and were not looked into, as each comes only with directives
      which are refused for one (`ODOOSVS`, `BS2000`).
- `FDCLEAR` of Micro Focus (HRCDRHCDIR35): set before the program, `FDCLEAR` or `FDCLEAR"1"` fills the record area
  of a file with the byte of `DEFAULTBYTE` after each `WRITE`, except for files in `SAME RECORD AREA`, which the page
  leaves out. `FDCLEAR"2"`, which clears the area after
  the first `OPEN` as well, is refused, as the page does not tell whether that is the first `OPEN` of the file or of
  the run, and so is `FDCLEAR"3"`, as it does not tell which files are print files. Of the copies here only Visual COBOL
  11.0 has the page with the numbers; Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1 (cyadir) have `FDCLEAR` without
  them, and no other page tells what a print file is: `ASSIGN-PRINTER` (HRCDRHCDIR1E) and the mainframe print files of
  `FILETYPE"11"` (HRCDRHCDIR37, fhexfh of Object COBOL 4.1) are not said to be what it means.
- In strict mode, the directives `COBOL370`, `ENTCOBOL`, `MVS`, `OS390`, `SAA`, `ISO2002`, `BS2000` and `XOPEN` of Micro Focus
  reserve the words of the columns `C370`, `ENT`, `MVS`, `OS390`, `SAA`, `I2`, `BS` and `XO` of the table of reserved words
  (HRLHLHARES01U005), as `OSVS`, `DOSVS` and `VSC2` do theirs; `COBOL370` and `SAA` without a level are level 2
  (HRCDRHCDIR8L, 97).
  - Whether or not their `DIALECT` is refused, the words follow its page (HRCDRHCDIRB0 to BC):
    `DIALECT"MF"` leaves `MVS`, `ISO2002` and `BS2000` as they are, as its page does not have them.
  - `XOPEN` has the
    levels 3 and 4 (HRCDRHCDIR7E) and the column `XO` the levels 1 and 2, but each word of the column has both, and the
    column of Net Express 4.0 (lrares) has no levels, so the level does not change the words.
    `XOPEN`, in strict mode or not, also sets `RTNCODE-SIZE"4"` at once (HRCDRHCDIR7E); other levels than 3 and 4 are
    refused.
  - `MS` reserves
    the column `MS`. `MS` has the levels 1 and 2, as has its column, where 33 words are of level 2 alone;
    `MS` without a level is `MS"2"`, and `IBM-MS` and `PC1` are `MS"1"` (HRCDRHCDIR4H of Visual COBOL 8.0, the only
    manual here with the page; 3L and 52 of 11.0).
  - `DG` has no levels (HRCDRHCDIR2O).
  - These columns are the same in Visual
    COBOL and Enterprise Developer 6.0 to 11.0; 3.0 to 5.0 have the names of SQL types and some words of the screen
    more, and Net Express 3.0 to 4.0, Server Express 2.0 and Object COBOL 4.1 give all words of `MS` as `MS2`,
    without `DG`. The pages of `DIALECT` all have `NOMS`, `NOIBM-MS`, `NOPC1` and `NODG`.
  - `DG` is refused when a program is executed, as what it changes for Data General Interactive COBOL 1.3,
    such as the switches A to Z and the locks of files, is not done here (HRLHLHDDGI01).
  - Nor does `DG` reserve words, in strict mode
    or not: that chapter tells so in all versions here (HRLHLHDDGI01 of Visual COBOL and Enterprise Developer 3.0 to
    11.0, lhddgi01 of Server Express 4.0 SP2). The table of reserved words has a column `DG` from Visual COBOL 3.0 on,
    but its key, which names the directive of each other code, has no `DG` in any version here (HRLHLHARES01U005 of
    Visual COBOL and Enterprise Developer 3.0 to 11.0), and the tables of Enterprise Developer 2.1 to 2.3, Net Express
    3.0 to 5.0, Server Express 2.0 to 4.0 SP2 and Object COBOL 4.1 have no such column; so the column tells the words of Data General
    Interactive COBOL, not what the directive does, and the two pages do not disagree.
- `MS`, `MS"2"`, `IBM-MS` and `PC1` set `DEFAULTBYTE"0"` and `ACCEPTREFRESH` (HRCDRHCDIR4H of Visual COBOL 8.0, cyadir of
  Object COBOL 4.1). What else they change is in the chapter of Microsoft COBOL of the language reference
  (HRLHLHDMSO01, the same in Visual COBOL and Enterprise Developer 5.0 to 11.0, and lhdmso01 of Net Express 5.0), and
  `run` and `java` do it as follows:
  - `COMP` is `DISPLAY`. `COMP-0` with at most four digits and no decimals is `PIC S9(4) COMP`, otherwise `DISPLAY`. Five digits
    are `DISPLAY` from level 19 on and without a level (`--dialect MF:n`), and refused below it, as the books of
    level 12 do not agree (below).
  - The registers `LIN` and `COL` are `PIC S9(4) COMP`. A position `(LIN + 2, COL - 1)` takes a register, a name or an
    integer, each with an integer added or taken away.
  - `ACCEPT` and `DISPLAY` with screen phrases take a group as one elementary item, and start at the cursor when they
    have no position; an item of the screen section still starts at line 1, column 1. `ERASE` clears from the cursor on.
  - `ACCEPT` without `UPDATE` starts with spaces in the field, not with the value of the item, and the item gets
    what the field holds at the end. For a numeric or edited field the chapter does not tell what it gets then, so `run` refuses that `ACCEPT` without
    `UPDATE`. `LENGTH-CHECK` implies `EMPTY-CHECK`.
  - With `ACCEPTREFRESH` (HRCDRHCDIR10), before the `ACCEPT` of a screen of the screen section each item of a `USING`
    is moved into its field, and each field with `TO` alone is set to spaces or zero. `run` refuses a field with both
    `FROM` and `TO`, as the page does not tell which wins.
  - The colours 0 to 15 of `MS` (8 to 15 with highlight in the foreground and blink in the background), `PRINTER IS`
    and `SWITCH-n` in `SPECIAL-NAMES` were already supported. `PROMPT` without a character shows a space, as before.
    `EXHIBIT`, whose default under `MS` is `NAMED`, is still refused for Micro Focus.
  - `UNLOCK` frees the locks of `LOCKING IS MANUAL` (atamso of Server Express 4.0 SP2), all that the run unit holds
    on the file (HRLHLHPDFC0A of Visual COBOL 11.0); with one run unit it only sets the status `00`. The file has to
    be open, and otherwise the run ends, as the page tells no more. The page of
    `UNLOCK` is that of Micro Focus, so this holds without `MS` too.
  - `MS"2"` (Microsoft COBOL V2) adds `LOCKING IS EXCLUSIVE`, `MANUAL` or `AUTOMATIC` to `SELECT` and `OPEN`
    (`NO LOCKING` is `EXCLUSIVE`); a sequential file can only have `EXCLUSIVE`, and other values are reported for it.
    `WAIT` of `READ` and `LOCK` and `WAIT` of `START` change nothing in a run. Only one program runs at a time here, so
    the kind of locking changes nothing either.
  - `DISPLAY` and `ACCEPT` without a position or screen phrase stay those of the console. On a terminal the output is
    the same.
  - Chapter 11 of the "Language Reference – Additional Topics" of Server Express 4.0 SP2 (`atamso.htm`, in Japanese)
    has the rules of HRLHLHDMSO01, with two differences:
    - It makes `COMP-0` `PIC S9(4) COMP` up to `S9(5)`, as does
      its message 1213 (`emsynt.htm`), while the English pages of the same level, lhdmso01 of Net Express 5.0 and Server
      Express 4.0 SP2, and HRLHLHDMSO01U906 of Visual COBOL 3.0 to 11.0 say `S9(4)`. So five digits are `DISPLAY` from
      level 19 (Visual COBOL 3.0) on and without a level, and refused below it: level 12 has both, and of levels 13 to
      18 and below 12 no such page is here.
    - With `LOCKING IS MANUAL` it has `UNLOCK` free all locks, which is done (above).
    - It tells nothing of a numeric field without `UPDATE`, of `FROM`
      and `TO` together, or of `BACK` and `FORE`. The web was searched for these too (2026-12-17), finding
      HRLHLHDMSO01U909 of Visual COBOL 2.3 to 6.0, HRCDRHCDIR10 of 2.3 to 4.0 and HRLHLHDMSO01U906 of 3.0 to 9.0
      among others; nothing changed (search record in [evidence.md](evidence.md#mf-ms-web-search)).
- Micro Focus does not reserve `COLUMNS` (HRLHLHARES01U005), and its report writer has only `COLUMN NUMBER`
  (HRLHLHRWRI0S). A word after a level number which an integer follows is not taken as a name, so
  `05 COLUMNS 1 PIC X` in a report is the column clause of ISO 2002, which strict mode reports, and not a parse error;
  `05 COLUMNS COLUMN 1 PIC X` and `05 COLS COLUMN 1 PIC X` declare `COLUMNS` and `COLS`.
- Visual COBOL 11.0 renamed `MFLEVEL` and `MF` to `LANGLEVEL`, `MFCOMMENT` to `ALTCOMMENT` and `MFSYNC` to `SYNC`,
  and the value `"MF"` to `"ROCKET"` in `ARITHMETIC`, `COPYSEARCH`, `DIALECT`, `FLAG`, `FP-ROUNDING`, `PERFORM-TYPE`
  and `SIGN`; the old names still work and do the same ("What was new in 11.0", page 28 of the Cumulative Changes of
  12.0). The new names are taken as the old ones. `SIGN"MF"` is `SIGN"ASCII"` (HRCDRHCDIR61). `FP-ROUNDING` has no
  value `"MF"` on its page (HRCDRHCDIR8R) and `COPYSEARCH` is not supported, so these stay refused with either name.
- `CHECKDIV"ACOS"` of Micro Focus (HRCDRHCDIR1U; the page of Visual COBOL 11.0 alone names it, those of Server Express
  2.0 and ReUZE 6.0 do not, and nothing more was found on the web): in `DIVIDE` without `ON SIZE ERROR`, a divisor of
  zero gives the quotient and the remainder the value of the dividend; `DIVIDE ... INTO` without `GIVING` leaves its
  targets, the dividends, as they are (the rule `run.division-by-zero = "dividend"`). With `ON SIZE ERROR` it is a size
  error as always. A division in another statement without `ON SIZE ERROR`, such as `COMPUTE` or a condition, by
  something other than a literal which is not zero, is refused, as the page tells only of the quotient and the
  remainder.
- `CHECKDIV"ILZERO"`, which 12.0 added, is refused: the page of `CHECKDIV` of 12.0 (Z6vC1BSsRIsd7rmAXRBZ4A, fetched
  2026-12-22) and its release notes tell it "when compiling for JVM COBOL code" only (a division by zero without
  `ON SIZE ERROR` gives 0). The pages of `CHECKDIV` (HRCDRHCDIR1U) and `TRUNC` (HRCDRHCDIR73) of 8.0 and 11.0 have
  neither it nor `TRUNC"ACU"`.
- `TRUNC"ACU"` is only in what `DIALECT"ACU"` and `ACU` set (GUID-338E190E of 8.0, GUID-04C1CFF2 of 11.0) and in
  the notes of 12.0, which tell that from then on a `MOVE` to a `COMP-5` item cuts the number in decimal (page 23 of
  the Cumulative Changes).
  - It sets `run.comp-5-moves = "picture"`: a `MOVE`, also `MOVE CORRESPONDING` and the `MOVE`
    of a function, cuts the number to the digits of the picture of a `COMP-5` item; arithmetic does not.
  - For `COMP`,
    `BINARY` and `COMP-4` no page of Micro Focus tells what it does. ACUCOBOL-GT without truncation options has "full
    ANSI COBOL rules", each item holding numbers up to its picture (Truncation Options, BKUSUSCOMPUS2.2.10.1 of extend
    9.2.5, 10.0.1 and 10.5.1; Visual COBOL 3.0 and 6.0 give the options there, GUID-FEFEB219, but not the default), so it sets `run.binary = "picture"`, as `TRUNC"ANSI"`.
  - Both rules are open: the
    first is not so before 12.0, which has the level of 11.0, and the second is only taken from ACUCOBOL-GT.
  - A `MOVE`
    to such an item and to another in its record is refused, as the item gets its number after the others.
- Of what `DIALECT"ACU"` sets (GUID-04C1CFF2), `COMP1"BINARY"` makes a `COMP-1` item `S9(4) COMP`, whatever its
  picture, "the behaviour of ACUCOBOL-GT and RM/COBOL" (GUID-45C29E5B; the rule `storage.comp-1 = "s9(4)-comp"`);
  `COMP6"1"`, `"2"` and `"3"` change only `COMP-6` items (HRCDRHCDIR21), which are refused for Micro Focus; and with
  `DISPLAY"CRT"` a `DISPLAY` without `UPON` is as with `UPON CRT` (GUID-4A9B6F3D), until `DISPLAY"CONSOLE"`. Its page
  lets `$SET DISPLAY` be anywhere; within a program it is refused, as the other directives which count for a whole program.
  With `IDENTIFIERLEN"n"` only the first 30 or 31 characters, or 62 or 128 bytes, of a name count (GUID-E0DE015B;
  128 is the default), so that names which differ only after them would be one: a longer name of an item, condition,
  index, constant, file, paragraph or section, or another name, is refused rather than cut. The parser takes words of
  any length, so a name of 100 characters is taken with the default.
- How long a name can be is the rule `names.length`, in characters, checked after parsing, as the parser takes words of any
  length: 30 for IBM ("The maximum size of a COBOL user-defined word is 30 bytes", 6.4), Fujitsu (B1WD-3304-05ENZ0) and
  the standard of 1985 (IV-5); 31 for Hitachi (24 of the 拡張仕様編, 3021-3-605-60); 63 for GnuCOBOL, measured with cobc
  3.2, also with `-std=ibm`, `mf`, `acu`, `rm`, `gcos`, `mvs`, `bs2000` and `realia`, and 30 with `-std=cobol85`. A
  longer name is an error of the program. For Micro Focus `IDENTIFIERLEN` counts instead.
- With `ACU-UNDERSCORE` of Micro Focus, which `DIALECT"ACU"` and `ACU` set, underscores in COBOL words are hyphens
  (GUID-EBF6F038), so `WS_A` is `WS-A`, also in reserved words such as `WORKING_STORAGE`. Its page says COBOL words, so
  literals and what is between `EXEC` and `END-EXEC` are left as they are, and so are the names in `COPY`, which come
  before. It holds from where it is set, up to `NOACU-UNDERSCORE`.
- With `ACUCOMMENT` of Micro Focus, which `DIALECT"ACU"` and `ACU` set too, a line with `|` in its indicator area is a
  comment line, in free format one with `|` in the first column; `$SET` can turn it on and off anywhere. Its page
  (GUID-200F1867, online for Visual COBOL 2.3 to 7.0; only in the tables of contents of Enterprise Developer 5.0 to 11.0 and
  Visual COBOL 5.0 to 11.0 here) says "lines of code starting with a pipe", without a column. ACUCOBOL-GT has `|` only in
  its terminal format, where it starts the identification area, a comment to the end of the line, anywhere outside a
  literal (2.2.2 of the Reference Manual of 8.1.3), and the terminal format of Micro Focus does not have it
  (GUID-E09B1605). The indicator area is taken, as where the other comment lines are marked; a `|` elsewhere is
  not taken, and fails to compile.
- `REMAINDER"1"`, the default, computes the remainder "by the algorithm of ANSI 85", and `REMAINDER"2"` with an
  auxiliary quotient which has a sign and digits enough, as IBM's compilers (HRCDRHCDIR96). By the rules of `DIVIDE`
  that quotient is identifier-3 (HRLHLHPDF80E), and ANSI X3.23-1985 tells that where it is edited or `ROUNDED` it is a
  field with the digits, the point and the sign or none of identifier-3, truncated (VI-81).
  - So with `"1"`,
    `DIVIDE -7 BY 2 GIVING Q REMAINDER R` with `Q PIC 9` gives `Q` 3 and `R` -13, and `DIVIDE 100 BY 3` with it 3 and 91;
    with `"2"`, -1 and 1.
  - This is the rule `run.remainder` (`"stored-quotient"` or `"whole-quotient"`), which
    `ISO1985` has as `"stored-quotient"`.
  - A quotient in `COMP-5`, `COMP-X`, or `COMP` without `TRUNC`, can have more
    digits than its picture, and with `"1"` and without `ROUNDED` such a `DIVIDE` is refused.
  - cobc 3.2 takes the whole
    quotient with `-std=default`, `ibm`, `mf` and `cobol85` (-7 / 2 into `PIC 9` gives `R` -1), as before; for IBM
    its manual says "the quotient" (DIVIDE, page 338 of the Language Reference of Enterprise COBOL 6.4), so the whole
    one is open there.
- `SYNCHRONIZED` of Micro Focus is documentary only with `NOIBMCOMP`, the default: "When NOIBMCOMP is specified,
  the SYNCHRONIZED clause is treated as documentary only" (HRLHLHPDF40N; lrpdf4 of Object COBOL 4.1, Net Express 3.0
  and Server Express 2.0, and lhpdf40n of Server Express 4.0 SP2 and Net Express 5.0 say the same), and in byte-storage
  mode it has no effect (lhclan of Server Express 4.0 SP2). So no item gets slack bytes.
  - The Japanese HRLHLHPDF40N of Visual COBOL and Enterprise
    Developer 3.0 and 4.0 says the reverse, and the Japanese HRLHLHCLANU936 that the clause "enables" word-storage mode
    where the English one aligns "if word-storage mode is enabled": both are mistranslations.
  - `IBMCOMP` turns word-storage mode on: `COMP` and `COMP-5` items take 2, 4 or 8 bytes by their digits (table 5
    of lhclan, HRLHLHCLANU935), `COMP-X` ones are not changed (HRLHLHCLANU943), and those with `SYNC` go on a boundary
    of their size, counted from the start of the record ("S9(5) ... would be aligned to the next nearest 4-byte
    boundary", HRLHLHCLANU936); a table with such items has its occurrences padded, as in the figure of HRLHLHCLANU938,
    where occurrences of 16 bytes begin at 2 and 18 and the record has 50.
  - `POINTER`, `PROCEDURE-POINTER`,
    `PROGRAM-POINTER`, `INDEX`, `COMP-1`, `COMP-2` and `OBJECT REFERENCE` items with `SYNC` are uncertain under
    `IBMCOMP` and have no offset: "padding bytes can be generated" before pointers (HRLHLHCLANU944, 945, GUID-1DBCBAE5),
    and no page tells how many, nor anything for the others.
  - `ALIGN"n"` only puts level-01 and level-77 items on
    boundaries in memory (HRCDRHCDIR14), and so changes no offset in a record.
  - `MFSYNC`, `SYNC` since Visual COBOL 11.0,
    puts `COMP`, `COMP-X` and `COMP-5` items with `SYNC` of 2, 4 and 8 bytes on a boundary of their size, up to its
    value: 2, 4 (also without one) or 8 (HRCDRHCDIR83, which only Visual COBOL 11.0 has; `NOMFSYNC` is the default). It
    does not tell the other sizes, nor how it goes with `NOIBMCOMP`, under which the clause is documentary only, so with
    it such items are uncertain (the rules `storage.sync.binary` and `storage.sync.comp-x` are unknown), up to
    `NOMFSYNC` for `COMP-X` and `IBMCOMP` or `NOIBMCOMP` for the others.
  - `ACUSYNC`, which `DIALECT"ACU"` sets, "changes
    SYNC to match ACU programs": a group is aligned on its most restrictive item with `SYNC` and padded to a multiple of
    it, so that one with a `DOUBLE SYNC` item is always on 8 bytes (GUID-363C40C7 of Visual COBOL 11.0, its only page).
    It tells neither the boundary of each usage nor how it goes with `IBMCOMP` or `REDEFINES`, so with it all items with
    `SYNC` but `DISPLAY`, national and packed ones are uncertain (the rule `storage.sync.groups` is unknown).
  - The tests
    `micro_focus_sync_is_documentary_by_default`, `micro_focus_sync_with_ibmcomp`, `micro_focus_mfsync_is_uncertain`
    and `micro_focus_acusync_is_uncertain` in `crates/cobaltite-semantics/tests/model.rs` give the offset and length of
    each usage with `SYNC`, and `synchronized_items` in `crates/cobaltite-interp/tests/micro_focus.rs` runs them.
- Addresses of Micro Focus have 4 bytes, as in its 32-bit environment: `POINTER`, `PROCEDURE-POINTER` ("at least 4
  bytes", HRLHLHCLANU945) and `PROGRAM-POINTER`, which is a procedure-pointer (HRLHLHPDF40Q).
  - `OBJECT REFERENCE` has 4
    in any case (HRLHLHPDF40Q of Visual COBOL and Enterprise Developer 4.0 to 11.0, lhpdf40q of Server Express 4.0 SP2
    and Net Express 5.0), and `INDEX` 4, 8 only with `AMODE"64"` (HRLHLHPDF40Q), which is refused.
  - `P64`, reserved for
    the COBOL system and set for the 64-bit environment (HRCDRHCDIR92), gives `POINTER` 8 bytes, and `PROCEDURE-POINTER`
    and `PROGRAM-POINTER` too ("with a mainframe dialect or the P64 directive, 8 bytes", HRLHLHCLANU945 of Visual COBOL
    and Enterprise Developer 8.0 to 11.0). `NOP64`, the default, gives back 4 bytes and `RTNCODE-SIZE"4"`.
  - `P64` also sets `RTNCODE-SIZE"8"` at once (HRCDRHCDIR92), a `RETURN-CODE` of 8 bytes. Whether it does so on
    Windows depends on the version, so programs with `P64` run as follows:
    - Levels 16 to 19 (`MF:16` to `MF:19`): on any platform. The pages of Enterprise Developer 2.1 to 4.0 and
      Visual COBOL 3.0 and 4.0 (HRCDRHCDIR92, HRCDRHCDIR5S) name no platform.
    - From level 20 (`MF:20`) on, and with `MF` alone: where the rules say `platform = "unix"`, as HRCDRHCDIR5S of
      Visual COBOL and Enterprise Developer 5.0 to 11.0 has it "on UNIX alone". On Windows that page and
      HRCDRHCDIR92 disagree, and without `platform` it is not known which holds: such programs get layouts but are not
      run, and the message names `P64`, the two pages and how to set `platform`.
    - Up to level 15: not run, see `RTNCODE-SIZE"8"` below.
    - A `RTNCODE-SIZE` after `P64` sets the size and lets the programs run.
    - The other directives which `P64` sets, `FCD3`, and `INTLEVEL"5"` in Enterprise Developer 2.1 to 4.0, change
      nothing: `FCD3` is the default already, and `INTLEVEL` concerns intermediate code.
    - Tests: `micro_focus_run_time_directives` in `crates/cobaltite-rules/src/options.rs`, and the tests of
      `RTNCODE-SIZE"8"` below.
  - `COBOL370`
    gives `PROCEDURE-POINTER` and `PROGRAM-POINTER` 8 bytes ("controls whether 4 or 8 bytes are allocated",
    HRLHLHPDF40Q; lhclan of Server Express 4.0 SP2 and Net Express 5.0, HRLHLHCLANU945 of Enterprise Developer 2.1), and
    `NOCOBOL370` takes them back.
  - HRLHLHCLANU945 of 8.0 to 11.0 does not name its "mainframe dialect", where 2.1 to
    7.0 have "the COBOL370 directive"; it is taken as the dialects of IBM from COBOL/370 on, as "the only distinction
    Micro Focus COBOL makes between COBOL/370 and IBM VS COBOL II is that for the procedure-pointer format, the default
    length is eight bytes rather than four bytes" (HRLHLHNOTN of 2.1 to 11.0; lrfrnt of Object COBOL 4.1, Net Express
    3.0 to 4.0 and Server Express 2.0 to 4.0). So `DIALECT"ENTCOBOL"`, `"MVS"` and `"OS390"`, which set `NOCOBOL370`,
    give 8 bytes from 8.0 (level 22) on and 4 before; `"COBOL370"` to `"COBOL372"` give 8 by the `COBOL370` which they
    set; `"OSVS"`, `"DOSVS"` and `"VSC21"` to `"VSC24"` keep 4. `"BS2000"`, for a mainframe of Siemens, is not
    decided. All of these are refused for other directives which they set (see `DIALECT` below).
  - `THREAD-POINTER` is as long as an address (note ⁶).
  - No manual here tells the sizes of
    `FUNCTION-POINTER`, `EVENT-POINTER`, `MONITOR-POINTER`, `MUTEX-POINTER` and `SEMAPHORE-POINTER`, so items with them
    are refused. Searched: the Language Reference of
    Object COBOL 4.1, Server Express 2.0 and 4.0 SP2, Net Express 3.0 and 5.0, Visual COBOL and Enterprise Developer 3.0
    to 11.0; on the web on 2026-12-17 for those names with "Micro Focus" and "bytes", and for "P64" with "pointer"; a
    newer HRLHLHCLANU945 there gives 4 bytes in 32-bit and 8 in 64-bit for pointers and procedure-pointers, and nothing
    on those.
  - The tests `micro_focus_64_bits` and
    `micro_focus_cobol370_procedure_pointers` in `crates/cobaltite-semantics/tests/model.rs` and
    `micro_focus_run_time_directives` in `crates/cobaltite-rules/src/options.rs` pin these.
- With `COMP2"DECIMAL"` of Micro Focus, which `DIALECT"ACU"` and `DIALECT"RM"` set, a `COMP-2` item has a digit in each
  byte, the behaviour of ACUCOBOL-GT, and signed ones a byte for the sign after them (GUID-01D331BD, Visual COBOL 8.0;
  the rule `storage.comp-2 = "decimal"`); with `COMP2"FLOAT"`, the default, it is a floating-point item of eight bytes.
  - The page does not tell which byte the sign is. In ACUCOBOL-GT it is x'0D' if negative, and if positive x'0B' with
    `-Dca`, its default, and x'0C' with `-Dcb`, `-Dci`, `-Dcm`, `-Dcn` and `-Dcr` (5-70 of the Reference Manual of 8.1.3;
    GUID-B64330E4, Visual COBOL 8.0, for the default).
  - These options are the values of `SIGN` of Micro Focus: its page
    (HRCDRHCDIR61) has the same words for `acu`, `mbp`, `ncr`, `realia` and `vax` as GUID-B64330E4 has for the options,
    and with `mbp` it says that MBP COBOL has no COMP-2, so `SIGN` counts for these items. So it is x'0B' with
    `SIGN"ACU"`, which `DIALECT"ACU"` sets, and x'0C' with the others; with `SIGN"VAX"` the items are refused, as the
    table leaves out `-Dcv`. Only x'0D' is negative when it is read.
  - As ACUCOBOL-GT aligns only binary items with
    `SYNC` (5.7.1.11), these are aligned on single bytes.
- With `LOCALSOURCEFORMAT` of Micro Focus, which `ACU` and `DIALECT"ACU"` set (GUID-338E190E), a `SOURCEFORMAT` set in a
  copybook ends with it, and the format of the source which copies it is in effect again (GUID-7E443122, Visual COBOL
  8.0, in Japanese, which the first download of the books here left out). Its default is `NOLOCALSOURCEFORMAT`, so
  without it the format set in a copybook stays after it. `$SET` can turn it on and off anywhere. Other dialects keep
  the rule of the standard, where the format ends with the copybook.
- `ACU` of Micro Focus, which `DIALECT"ACU"` and `ACUOPT` set, sets `ACUSYNC`, `ACUCOMMENT`, `ACU-UNDERSCORE`,
  `LOCALSOURCEFORMAT`, `MFSYNC"8"`, `ALIGN"8 OPT"`, `COMP-5"1"`, `COMP-6"3"`, `DISPLAY"CRT"`, `IDENTIFIERLEN"62"`,
  `NOMFCOMMENT`, `NORESEQ`, `SIGN"ACU"` and `TRUNC"ACU"` (GUID-338E190E, Visual COBOL 8.0), and allows the extensions of
  ACUCOBOL-GT in its chapter (GUID-E09B1605). Of those:
  - `LENGTH OF` an item of a table needs no subscripts, and that
    of a table without its own subscript is the whole table, 240 for 20 occurrences of 12 bytes, in the procedure
    division and in level 78 constants.
  - `H"..."` is the same as `X"..."`.
  - `B#`, `O#`, `X#` and `H#` write a number in
    binary, octal or hexadecimal, up to 4294967295, as it becomes "an unsigned long", which has 32 bits "in most cases"
    (larger ones are refused), and `DISPLAY` shows it in decimal digits.
  - Floating-point literals of the procedure
    division are refused with it, as it keeps them as `USAGE DOUBLE` (also 2.1.2.1, page 2-5, of the ACUCOBOL-GT 8.1.3 manual),
    whose value can differ from the decimal one, such as that of `0.3E0`.
  - `ACCEPT FROM CENTURY-DATE`, `ACCEPT FROM
    ENVIRONMENT`, `SET ENVIRONMENT`, `INSPECT ... TRAILING` and the other extensions there are refused, as before.
  - `NOACU` after `ACU` is refused, as its page does not tell which directives it sets back.
- With `FP-ROUNDING"COBOL370"`, `"ENTCOBOL"`, `"MVS"`, `"OS390"`, `"OSVS"` or `"VSC2"` all receivers of an arithmetic
  statement are rounded if a sending item is in floating point, and, but with `"OSVS"`, also if a receiver is
  (HRCDRHCDIR8R); `NOFP-ROUNDING`, the default, and `FP-ROUNDING"ISO2002"` round only with `ROUNDED`. Computing with
  `COMP-1` and `COMP-2` is refused for Micro Focus, so what is left is a floating-point literal: with these values
  `COMPUTE N = +7.6E0` gives `N PIC 999` 8, as the example of the page, and 7 without them. A literal in the
  statements of `ON SIZE ERROR` does not count. Whether the remainder of `DIVIDE` is rounded then the page does not
  tell, so `REMAINDER` with such a literal is refused.
- `ODOOSVS` is refused, and so are the dialects which set it (`OSVS`, `DOSVS`). It makes the length of a group with a
  table of variable length, and the place of what follows such a table, be found when the object of `OCCURS DEPENDING
  ON` is changed, not when they are used (HRCDRHCDIR8Z of Visual COBOL 11.0; cyadir of Object COBOL 4.1 and Server
  Express 2.0). None of these, nor lrpdf4 of Net Express 3.0 to 4.0, Server Express 2.0 and Object COBOL 4.1, nor the
  Migration Guide of Enterprise COBOL 6.4, which tells that OS/VS COBOL always took the current value of the object
  (page 76), says which changes count (one by a `MOVE` to a group, through `REDEFINES`, by `READ` or by a program
  which was called) or what the lengths are before the first change. Enterprise Developer 3.0 to 11.0 and Visual
  COBOL 3.0 to 10.0 here have only a line in the page of `OCCURS` (HRLHLHPDF40F) and the lists of `DIALECT`.
- `RTNCODE-SIZE"2"`, which the dialects of IBM set, makes `RETURN-CODE` `PIC S9(4) COMP`, and `"4"`, the default,
  `PIC S9(9) COMP` (HRCDRHCDIR5S); `"8"` makes it `PIC S9(18) COMP` in 8 bytes (the same page of Enterprise
  Developer 2.1 to 11.0 and Visual COBOL 3.0 to 11.0), in the interpreter, compiled programs and Java, where it is a
  `long`. With `RTNCODE-SIZE"2"` and `TRUNC` it holds 4 digits, without `TRUNC` what 2 bytes do. A program without
  `RETURNING` gives the one which called it what it leaves in the system area, so a `CALL` between two programs whose
  `RETURN-CODE` differ in size is refused, as some of the bytes are then undefined or lost.
  - Without `P64` the system area has 4 bytes, as addresses (HRLHLHPDF804): a `RETURN-CODE` of 8 bytes comes back
    through it as a `MOVE` to `COMP-5` of 4 bytes, so its high bytes are cut.
  - Up to level 15 `RTNCODE-SIZE"8"` is refused: the books of the directives here give it as `PIC S9(16) COMP`
    (cyadir of Server Express 2.0, 2.2 SP1 and 4.0 SP2) or do not have it (Object COBOL 4.1, Server Express 1.0),
    and none of levels 13 to 15 is here.
  - Java, as the interpreter, refuses a `CALL` or `INVOKE` between programs whose `RETURN-CODE` differ in size when
    it is made, so one which is never made does not stop the run.
  - What the system gets from 8 bytes: see the run status in [semantic-rules.md](semantic-rules.md).
  - Tests: `return_code_of_eight_bytes_hrcdrhcdir5s` in `crates/cobaltite-interp/tests/micro_focus.rs` and
    `crates/cobaltite-java/tests/micro_focus.rs`, `return_codes_of_other_sizes_hrcdrhcdir5s` in the latter, and
    `return-code-8-mf` and `return-code-8-area-4-mf` in `apps/cobaltite-cli/tests/compile`.
- `RTNCODE-TYPE"COMP5"` of Micro Focus (GUID-A34A0AD2 of Visual COBOL 11.0) makes `RETURN-CODE` `COMP-5` in the size
  which `RTNCODE-SIZE` gives, so that with `RTNCODE-SIZE"2"` it holds what 2 bytes do with `TRUNC` too; `"COMP"` is
  the default. The page says it is for native COBOL only, so Java refuses `"COMP5"`.
- `SORT-RETURN` of Micro Focus is `PIC S9(4) COMP` whatever size `RETURN-CODE` has: with `TRUNC` it holds 4 digits, without `TRUNC` what its 2 bytes do. This holds in the interpreter and in compiled programs; Java refuses `SORT-RETURN`.
  - Sources: HRLHLHCLANU020 of Visual COBOL 3.0 to 11.0 and Enterprise Developer 2.1 to 11.0, and lrclan of Net Express 3.0 to 4.0, Mainframe Express 2.5 SP1 and 3.0 and Object COBOL 4.1.
  - Note 5 of that page, on `XOPEN`, `RTNCODE-SIZE` and `RTNCODE-TYPE`, is on `RETURN-CODE` alone.
  - Tests: `sort_return_is_s9_4_comp_hrlhlhclanu020` in `crates/cobaltite-interp/tests/micro_focus.rs` and `sort-return-mf` in `apps/cobaltite-cli/tests/compile`.
- `TRUNCCOPY` cuts the names of copybooks in `COPY` to its length, from 8 to 255 (HRCDRHCDIR9A of Visual COBOL 11.0,
  cyadir of Object COBOL 4.1); the dialects of IBM set `TRUNCCOPY"8"`, the others `NOTRUNCCOPY`, the default. The
  pages do not tell whether a literal, which can have a folder and an extension, is cut, so `COPY` with a longer
  literal is refused. Object COBOL 4.1 also cuts the names of `++INCLUDE`, which `TRUNCINC` does (see `LIBRARIAN` and `PANVALET`).
- `COPYEXT` gives the extensions which `COPY` tries in turn for a name without one, and only these, `""` for none (HRCDRHCDIR27 of Visual COBOL 11.0); a name with an extension is that of its file.
  - Its default is `"cbl,CPY"` on Windows and `",cbl,cpy"` on UNIX, so it is taken from `platform` of the rules (see semantic-rules.md); without that, a copybook is refused where the two would take other files, as with `BARE` and `BARE.cpy` in one folder.
  - Each dialect of `DIALECT` sets it: `"cbl,CPY,"` for `MF` (HRCDRHCDIRB7), `"CPY,CBL"` for those of IBM.
  - The folders are those of before: that of the main program, also for a copybook which a copybook copies, not that of the copybook which copies it, then those of copybooks (HHBUCHCOMP0D; 6.6.1 "Search order" of the Compiler chapter of Server Express 4.0 SP2, cycomp). Whether the next extension or the next folder comes first, neither page tells, so a copybook is refused where the two orders take other files.
  - `EXEC SQL INCLUDE` of OpenESQL looks as `COPY` does, as it "is the same as the COBOL COPY" (HRDBRHESQL0J).
  - Other dialects take the very name first, then any extension of copybooks.
- `SAA` of Micro Focus (HRCDRHCDIR97) reserves the words which the table of reserved words gives to its level
  (HRLHLHARES01U005), such as `FORMAT` and `TRANSACTION`; without a level it is `SAA"2"`. What else it sets,
  `DBSPACE` and `DBCS"2"`, only counts for DBCS items, which are refused.
- `NORM` sets `COMP-6"2"`,
  `SEQUENTIAL"RECORD"`, `TRUNC"ANSI"`, `NOOLDINDEX`, `OPTIONAL-FILE`, `NORETRYLOCK` and `ALIGN"8 OPT"` (HRCDRHCDIR5R),
  but not within the page of a dialect, which gives what is set in the end: that of `ANS85` has `NOOPTIONAL-FILE`
  before `NORM`.
- `NOANS85` and `ANS85"SYNTAX"`
  are refused, as they give the file statuses of ANSI'74 (HRCDRHCDIR18; fhmisc of Server Express 2.0), which the
  manuals give for few of the conditions with other statuses in ANSI'85: 9/013 for a missing file (fhmisc), and 00
  for 04, 05 and 07 (emfsta of Server Express 2.0), but not those for 14 and 35 to 49. So is `DIALECT"ISO2002"`,
  which sets `NOANS85`.
  - `NOANS85` changes three things more which no page describes: the
    `ALPHABETIC` test does not take lower case, `PERFORM` sets its control variables in the order of ANSI'74, and a
    move to a group of variable length does not take its largest length (HRCDRHCDIR18; cyadir of Object COBOL 4.1 and
    Server Express 1.0 to 4.0 SP2 the same).
  - The directive `ISO2002`, which `DIALECT"BS2000"` sets, is refused as well:
    its page (HRCDRHCDIR3V of Visual COBOL 8.0 and 11.0; cyadir of Server Express 4.0 SP2 has only its name) names the
    values which ISO2002 adds to the file statuses and the behaviour of `RETURNING` of `PROCEDURE DIVISION` and `CALL`
    without describing them, and the Language Reference only marks the syntax of ISO2002.
  - Checked again on 2026-12-17, with nothing more found: search record in
    [evidence.md](evidence.md#mf-noans85-iso2002).
- `RM` of Micro Focus (HRCDRHCDIR5R) sets `COMP-6"1"`, `DISPLAY"CRT"`, `SEQUENTIAL"LINE"`, `NOTRUNC`, `OLDINDEX`,
  `NOOPTIONAL-FILE`, `RETRYLOCK` and `ALIGN"2 FIXED"`, and signed numeric items have their sign trailing and
  separate.
  - `RM"ANSI"` sets the same, but `SEQUENTIAL"RECORD"` and not `DISPLAY"CRT"`, and the sign is trailing and
    not separate. `NORM` gives back the sign there was before.
  - `SEQUENTIAL"LINE"` makes files whose organization is
    sequential, told or not, line sequential (HRCDRHCDIR5X).
  - With `OLDINDEX` an index and a `USAGE INDEX` item have
    2 bytes, a binary subscript without a sign up to 65535, and an index of a longer table is refused (HRCDRHCDIR4P).
  - `RETRYLOCK`, and the `LOCK MODE IS AUTOMATIC` which `RM` takes for each file, are about the locks of other
    programs, which `cobaltite run` does not see (see the locks above).
  - The chapter on RM/COBOL (lhdrmf01 of Net
    Express 5.0, HRLHLHDRMF01 of Visual COBOL 11.0) tells more of `RM`: `MOVE` of characters to a numeric item of
    `USAGE DISPLAY` puts them there justified right, with spaces on the left (HRLHLHDRMF01U917, BKCGCGRMCIS002F002 of
    Visual COBOL 8.0); to other numeric items it is refused, as the pages show only `DISPLAY`.
  - With `RM`, not
    `RM"ANSI"`, `EXIT PROGRAM` closes the files which the program has open when it goes back to the one which called
    it (HRLHLHDRMF01U912); in a program with `EXTERNAL` files it is refused, as the page does not tell whether it
    closes them.
  - Subscripts are not checked (HRLHLHDRMF01U913), which changes nothing, as here subscripts out of range
    end the program in any case, and nonnumeric literals in the data division can have 2047 characters, which are
    taken without `RM` too.
  - `FILE STATUS` with both keeps the statuses there are from level 19 (3.0) on, and is refused
    up to level 18: Net Express 5.0 and Enterprise Developer 2.1 map the statuses onto those of RM/COBOL with `RM`
    (lhdrmf01, HRLHLHDRMF01U923 of 2.1), but the table of them (fhscod of Server Express 1.0 and 2.0) is for
    `CONVERTSTATUS` with `rmstat`, which needs `NOANS85` (fhcnfg). From 3.0 to 11.0 the same page gives them with
    `FILETYPE"21"`, which `DIALECT"RM"` sets, and with another dialect only through `COBFSTATCONV` or `CONVERTSTATUS`
    (HRLHLHDRMF01U923, BKCGCGRMSCS003), so `RM` alone does not change them; a missing file gives 35. The pages of 2.2
    and 2.3 (levels 17 and 18) are not here, and the site refused to give them (2026-12-17).
  - `RM"BEEP"` is refused, as its page does not tell whether it sets
    `RM"ANSI"` as well.
  - `DIALECT"RM"` (GUID-FFB75D4D) sets `RM"ANSI"`
    without the directives which `RM"ANSI"` sets by itself, and is refused: besides directives which are not
    supported, such as `FILETYPE"21"`, it sets a subset of the flags of `IBMCOMP` which its page does not name, and a
    flag for `GIVING` and `RETURNING` of `CALL`. `LOCK MODE IS AUTOMATIC` for all files, which it sets too, would
    change nothing, as for `RM`.
- The rest of the alphabetical list of the directives of Visual COBOL 11.0 (HRCDRHCDIR0W), 111 which were refused
  without a reason, each from its page (2026-12-17; the test `micro_focus_rest_of_the_list` in options.rs pins each,
  and their defaults are taken):
  - Done: with `OLDNEXTSENTENCE` (HRCDRHCDIR4Q) `NEXT SENTENCE` does what `CONTINUE` does; with `ALPHASTART"0"`
    (HRCDRHCDIR15) the numbers in an `ALPHABET` clause count the characters from 0, so that 66 is `B`; with
    `OLDBLANKLINE` (HRCDRHCDIR4O) `BLANK LINE` of the screen section clears what is right of the item, as `ERASE EOL`.
  - Taken without effect: the directives which their pages give for .NET or JVM COBOL only (`ILGEN` and the other
    `IL` ones, `JVMGEN`, `JVMCLASSPATH`, `JVMDECIMAL`, `JVMTARGET`, `MANAGED-FNC-PARAM-BY`) with `NO`; without it they
    are refused, as programs here are not compiled to such code. `FASTLINK`, `FIXOPT`, `INTLEVEL`, `LOCALCOUNT`,
    `PROGID-INT-NAME` and `JAVA-CALLABLE`, which are for the object code, the intermediate code or a class for Java to
    call the program. Those which only count for what is refused in any case: `PRINT-EXT`
    (`ASSIGN TO PRINTER` without a file name), `SHARE-OUTDD` (threads on `OUTDD`), `DISPSIGN` (the dialects of the
    mainframe), `NLS-CURRENCY-LENGTH` (`NLS`), `OLDSTRMIX` (national items) and `DATA` (`AMODE`).
  - Refused, each with why: `WB`, `WB2`, `WB3` and `LNKALIGN`, which their pages do not allow in the source; `USE`,
    which reads directives from a file; `CALLSORT` other than `"EXTSM"`; `DATACOMPRESS`, `KEYCOMPRESS` and
    `IDXFORMAT` other than `"0"`, `IXNLSKEY`, `IXNUMKEY`, `LOCKTYPE"1"` and `"2"`, and `FCDREG`, as files are not kept in
    those forms or with those blocks here; `ACTUAL-PARAMS`, `NCHAR"1"`, `JAPANESE"1"`
    and `OLDCOPY`, for source which is not read so here (`LIBRARIAN`, `PANVALET` and, since T0226, `DIRECTIVES-IN-COMMENTS` are taken, see above); `SYMBSTART` other than `"0"` and `"1"`
    (`"0"` is accepted since 2026-12-22); `CURRENT-DATE"DDMMYY"`, as the special register `CURRENT-DATE` is not supported;
    `CALL-RECOVERY` and `DATA-CONTEXT`, for CICS; and those whose pages do not tell enough or whose behaviour is not
    done here: `CMPR2`, `DE-EDIT"1"`, `DEFAULTCALLS`, `FASTCALL`, `INITCALL`, `INITIAL"2"`,
    `LINKALIAS` other than `"ALL"`, `LITVAL-SIZE` above `"4"` or with addresses of 8 bytes, `NLS`, `NUMPROC`,
    `OLDREADINTO`, `PROTECT-LINKAGE` and `SIGN-FIXUP` (`RWHARDPAGE` is accepted since T0217).
- `HOSTARITHMETIC` is accepted anywhere, `NATIVE-FLOATING-POINT` before the first program (2026-12-22).
  - `HOSTARITHMETIC` (HRCDRHCDIR8C of Visual COBOL 8.0 and 11.0; cyadir of Server Express 4.0 SP2, the same text) sets the rule `run.size-error-decimal = "host-arithmetic"` (since 2026-12-22). Without `ON SIZE ERROR` a result too large for a `DISPLAY` or `COMP-3` target loses its high-order digits; with it the target is unchanged.
  - The cases which its page leaves out (a source in floating point, `**` or a function, more than 31 digits) and numeric-edited targets stay undefined, as without it: the program ends at such a size error ([semantic-rules.md](semantic-rules.md#micro-focus)). `COMP-6` items stay refused for Micro Focus.
  - Its page lets a `$SET` anywhere count for the whole program: here it counts for the whole source, the last one counting.
  - `NATIVE-FLOATING-POINT` (HRCDRHCDIRBD) makes `COMP-1` and `COMP-2` IEEE whatever `MAINFRAME_FLOATING_POINT` or the tuner `mainframe_floating_point` says (HCOMCMFLTPS002, HCOMCMFLTPS007). IEEE is the only format here, so what it changes is that a run whose programs all have it starts when those ask for the hexadecimal format (see the run-time configuration below).
  - Its "$SET: Initial" keeps it before the first program; a later `$SET` is refused.
  - Its default is `NONATIVE-FLOATING-POINT`, although the Japanese cyadir of Server Express 4.0 SP2, 5.0 and 5.1 says `NATIVE-FLOATING-POINT`: the English original of 5.1 WrapPack 2 and every other page say `NONATIVE` ([evidence.md](evidence.md#native-floating-point-default)).
- The 72 directives which only the books up to level 12 have (cyadir of Object COBOL 4.1 and Server Express 1.0 to
  4.0 SP2; see `MF_LEVELS` in options.rs), each from its entry there (2026-12-17; the test
  `micro_focus_directives_up_to_level_12` in options.rs pins each). From level 13 on they are refused where the
  lists of that level do not have them: at 16 to 19 by the lists of the directives of their products, which have
  `EDITOR`, `ENSUITE`, `HOSTSIGNS`, `KEEPINT` and `TRUNCALLNAME` up to 18 and `FAULTFIND`, `FLAGCD` and `GNTANLZ`
  at 16 (taken there as up to 12), at 13 to 15 where 16 does not have them, at 20 to 23 by the contents of
  their products, and at the last level as none of the 430 pages of the directives of Visual COBOL 11.0
  (HRCDRHCDIR01) has them; `COMS85` by COBCH1895 (see [communication.md](communication.md)). Up to level 12:
  - Done: with `EXTINDEX` (0107 of Object COBOL 4.1) the index names of the tables of an `EXTERNAL` record are
    `EXTERNAL` as well, the same in all programs which have them (Java refuses them, as an index there is a field of
    its program); `TRUNCALLNAME` (0172a of Server Express 4.0 SP2) cuts the names which `CALL` calls, as
    `TRUNCCALLNAME` does later. `FLAGCD` is described above.
  - Taken without effect: those for the listing, for files to build and debug with, and for the code generated for
    16-bit machines (`64KPARA`, `64KSECT`, `ASMLIST`, `ASSUME`, `BROWSE`, `CHECKSTACK`, `CHIP`, `DATALIT`, `DEFFILE`,
    `DEFFILETYPE`, `DLL`, `FAULTFIND`, `FIXING`, `FLAG-CHIP`, `GNTANLZ`, `GNTLEVEL`, `INCLUDE-FILLER`, `KEEP-INT`,
    `LINKLIB`, `MASM`, `MFSCCS`, `MODEL`, `OPTSIZE`, `OPTSPEED`, `PARAS`, `PROTMODE`, `PUBLICENTRY`,
    `REALOVL`, `REGPARM`, `SEGCROSS`, `SEGSIZE`, `SHOWSHUFFLE`, `SMALLDD`, `SOURCE-EXT`, `TABLESEGCROSS`, `TARGET`,
    `TRICKLECHECK`, and `SIGNCOMPARE`, as intermediate code compares as with it); `NESTCALL`, `NESTLOCALSTORAGE`,
    `MF-OO` (whose reserved words the grammar of the level has) and `LINKCOUNT` (0154 of Object COBOL 4.1, the most
    items of the Linkage Section and `EXTERNAL` ones), which allow what is allowed here anyway; and the defaults of
    those which follow. The 18 `$SET` lines of the class-library sources of Personal COBOL for Windows 1.1 (`MFOO`,
    `LINKCOUNT(n)`, `NOSMALLDD`, `LOCALCOUNT(n)`) are so taken with `--dialect MF:OC4.1` or any level up to 12, while
    the last level refuses all but `LOCALCOUNT` (test `personal_cobol_class_library_directives`).
  - Taken only from outside the source: `ANALYZE`, `EANIM`, `EDITOR`, `GANIM`, `LOGICOPT`, `RNIM`, `STRUCT` and
    `XNIM`, which are for tools and which their entries do not allow in `$SET` (refused there).
  - Refused, each with why: `CICS-CPY`, `CICSOPT` and `CICSOPTIMIZE`, which change how the BLL cells of CICS are
    handled; `BADSIGNS` and `HOSTSIGNS`, as they do not tell
    what a sign which is not valid gives; `CALLADIS`, `CALLMAP` and `CALLMCS`, as they do not tell how the program
    which they name is called; `CONVERTPTR` and `RDEFPTR`, which tie an item which redefines a `POINTER` to the bytes
    of the address in the machine; `ENSUITE` and `OLDFILEIO`, for internal use only; `EXPANDDATA`, with which
    `IS INITIAL` and `CANCEL` do not set the first values again, and `OBJLITE`, which does not tell when `CANCEL` does
    not; `ISO2000`, which does not tell which behaviours it changes (Server Express 2.2 SP1); `OLDSTRSUB`, which does
    not tell after which of the moves of the statement each subscript is evaluated; `SYSIN`, as for `INDD`; and
    `EARLY-RELEASE`, which does not tell which syntax it adds.
- `ZEROLENGTHFALSE` of Micro Focus (HRCDRHCDIR7G): all comparisons between two groups of length 0, and between an
  item of length 0 and a figurative constant, are false, whatever the relation.
- `ADV` of Micro Focus "has no effect unless FILETYPE"11" is set" (HRCDRHCDIR7J of Visual COBOL 8.0 and 11.0; cyadir of
  Object COBOL 4.1 and Server Express 1.0 and 2.0), and `FILETYPE"11"` is refused, so it is taken without effect.
- `AREACHECK` of Micro Focus (HRCDRHCDIR8F; cyadir of Server Express 2.0): a word of the procedure division which starts a
  line in area A is taken for the name of a paragraph or section, whatever is before it. Any other word there is refused,
  and so is such a name after a sentence without its period, for which the page only tells that the message is less
  severe. Without it sentences can start in area A as well.
- `HOST-NUMMOVE` and `HOST-NUMCOMPARE` of Micro Focus (HRCDRHCDIR8U, 8T): a `MOVE` from a numeric item of
  `USAGE DISPLAY`, and a comparison with one, stop the program when its characters are not a valid number. The pages
  only tell that they are like the mainframe for "a subset" of such moves and comparisons, not "100%", and in the same
  words both that they avoid run-time error 163 and that they give it where the mainframe has S0C7; Server Express 1.0
  and 2.0 give the values `"1"` and `"2"` without telling what they do. Valid numbers are moved and compared as without
  them. An item in an arithmetic expression of the comparison counts too, one in the arguments of a function does not.
  Java refuses such comparisons.
- `PERFORM-TYPE` of Micro Focus (HRCDRHCDIR53; cyadir of Object COBOL 4.1 and Server Express 1.0 and 2.0): with `"OSVS"`,
  `"VSC2"`, `"COBOL370"`, `"ENTCOBOL"` and `"OS390"`, and with `"RM"`, the end of a procedure comes back from any
  `PERFORM` which ends there and has not come back, the last one first: each such end has a bucket which a `PERFORM`
  fills and the end takes and clears (HRCDRHCDIR6T). So a `GO TO` out of an inner `PERFORM` to the end of an outer one
  comes back from the outer one, where `"MF"`, the default, goes on. The program stops where the manuals do not tell
  what happens: with more `PERFORM`s which end at the same place than two, one for `"RM"`; when a `PERFORM` is executed
  again before it came back, as after a `GO TO` out of its range and back; and, but for `"RM"`, with `PERFORM`s of a
  section and of its last paragraph at once, whose ends Server Express 2.0 calls the same point and Visual COBOL 11.0
  different ones. `PERFORM-TYPE"MVS"`, which only the page of `DIALECT"MVS"` names (HRCDRHCDIRB8; the pages of `PERFORM-TYPE` of Visual COBOL 11.0, Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1 do not have it), is refused. Java
  refuses all but `"MF"`.
- `STICKY-PERFORM` of Micro Focus (HRCDRHCDIR6T): with `PERFORM-TYPE"OSVS"` or one like it, or `"RM"`, `EXIT PROGRAM`
  and `GOBACK` do not clear the buckets, so that what a program had not come back to is there in its next call; `CANCEL`
  clears them. With `PERFORM-TYPE"MF"` it has no effect.
- `STICKY-LINKAGE` of Micro Focus (HRCDRHCDIR6S): without it each call unlinks the records of the linkage section which
  are not parameters, so that what `SET ADDRESS` gave them is gone in the next call. `STICKY-LINKAGE"1"` unlinks only the
  parameters of the entry point which is called, and the others keep their address; as `ENTRY` with `USING` is refused,
  those are the parameters of the header. `STICKY-LINKAGE"2"`, with which a call does not unlink the parameters which it does
  not pass either, keeps all links but in the initial state (see "Run-time directives, second batch"). Java refuses records which are
  unlinked in a program which is called.
- `BYTE-MODE-MOVE` of Micro Focus (HRCDRHCDIR8G): a `MOVE` from an alphanumeric item or group to one which starts
  within it, after its start, moves one byte after the other, so that what was moved is moved again:
  `MOVE X(1:5) TO X(2:5)` makes all of `X` its first character. Without it, the default, several bytes are moved at
  once, how many depends on the system, so such a `MOVE` stops the program; so does one to a justified item, and one to
  more items after such a one, as it is not known whether they get what the source was or what it is then. Other
  dialects take the source before they move it. Java refuses such moves where the items can overlap.
- `NODYNAM` of Micro Focus (HRCDRHCDIR8O): `CANCEL` does nothing, for programs called with a literal or with an item.
- `MAPNAME` of Micro Focus (HRCDRHCDIR8X): the names of the outermost programs and those of `CALL` with a literal are
  cut to 8 characters, a digit at their start is made a letter, `0` `J` and `1` to `9` `A` to `I`, and each hyphen `0`.
  The names of the programs in others are not changed, so a `CALL` whose name it changes and which is the name of such
  a program is refused; so are `CANCEL` and `SET ... TO ENTRY` with a name which it changes, of which the page tells
  nothing, and two outermost programs to which it gives the same name. It changes the names of `ENTRY`, which
  are only in outermost programs, as well. `cobaltite java` refuses it, as the page says that it is supported for
  native COBOL only.
- `HOSTCONTZERO` of Micro Focus (HRCDRHCDIRCT): with `RECORD CONTAINS 0` the length of the records comes from the
  catalog of Enterprise Server, so such a file is refused with it.
- `RDW` of Micro Focus (HRCDRHCDIR95): the 4 bytes before the record area of a file have the length of the record which
  `READ` gave. They are not kept here: a subscript which reaches them, 0 or less, ends the program as any subscript out
  of range does, and pointers cannot go up or down with it, as one could point to them.
- `EXITPROGRAM"GOBACK"` of Micro Focus (GUID-4C982429): `EXIT PROGRAM` is as `GOBACK`, which in a called program
  is as `EXIT PROGRAM` (HRLHLHPDF908), so that only the main program differs: there it ends the run, with
  `RETURNING` too, instead of going on to the next statement. With `RM` a called program closes its files as before.
- `RESTRICT-GOTO` of Micro Focus (GUID-52D8FC04): a `GO TO` to a paragraph or section out of the section it is in is
  an error.
- `INIT-BY-TYPE` of Micro Focus (GUID-FC6FFD2F): the items of the working-storage section without a `VALUE`, not
  `EXTERNAL` and not in a `REDEFINES`, get a value by their type: alphabetic, alphanumeric and edited items spaces,
  numeric edited ones zero with `OSVS` (which `DIALECT"OSVS"` sets), numeric items zero, pointers and object
  references null, and the index names of its tables 1. `USAGE INDEX` items without a `VALUE` are refused with it, as
  the page ("index items are initialized to the value 1", the same in Visual COBOL 2.3 and 4.0) does not tell whether
  they are meant.
- `RM-FILE-ERRORS"1"` of Micro Focus (GUID-E8684D0C): a file status whose first digit is greater than 2 ends the
  run even when the file has a `FILE STATUS`, unless a declarative is performed for it; `"2"` does so for an invalid
  key too (status `2x`), unless the statement has an `INVALID KEY` phrase. The end of a file is no error with either.
  Files which are `EXTERNAL` have to agree on it. `NORM-FILE-ERRORS`, the default, takes it back; plain
  `RM-FILE-ERRORS` without a number is refused, as the page does not tell what it does then.
- `SIGNDISCARD` of Micro Focus (GUID-FC4EC52A, the same in Visual COBOL 8.0; nothing more on the web): `MOVE` of a
  signed numeric item of `USAGE DISPLAY` to a group takes the group as an alphanumeric item, so the digits go there
  without the sign, justified left and filled with spaces, and a number with decimals is refused as it is for an
  alphanumeric item. Without it the bytes are moved as they are, with the sign.
- `COMMAND-LINE-LINKAGE` of Micro Focus (GUID-5C6BEF2F; the run-time tunable `command_line_linkage`, HRRTRHRTCF05,
  which the directive overrides): the first program of the run gets the command line as its one parameter, as in
  the example there.
  - The length in two bytes, as `PIC 9(4) COMP`, and then the text, which is the arguments after
    the name of the program with a space between them, as `ACCEPT ... FROM COMMAND-LINE` has it. There are no more
    bytes: the `PIC X(256)` of the example is not said to be filled, so an item past the text is refused, as with
    `parm` of a description of the input.
  - A first program without parameters gets nothing; one with more, or with
    it `BY VALUE`, ends the run with a message, and so do `parm` or `parameters` in the description, and CICS or
    IMS.
  - A program which another calls is as without it, as the directive page says it is only for the top program
    of the run unit.
  - In Java a program with parameters is not run first, so the translation refuses it there.
  - The page shows the parameter only by its example: it does not say whether the name of the program is in the text, nor how the arguments are separated, which are taken from `ACCEPT ... FROM COMMAND-LINE`. The page of `command_line_linkage` (HRRTRHRTCF05, in Japanese for Visual COBOL 3.0 to 11.0 and Enterprise Developer 5.0 to 11.0 in `reference/micro-focus/`) shows the same structure and says only that the text is the arguments which are passed; it answers neither question either.
- The directives of Micro Focus for .NET and JVM code (HRCDRHCDIR01 of Visual COBOL 11.0) are left out, as Cobaltite does not produce such code. All the others have a rule here, or are accepted, refused or without effect by the lists of [options.rs](../crates/cobaltite-rules/src/options.rs).
- `DECLARE"1"` of Micro Focus (GUID-7A717371; GUID-E7356F19 for the `DECLARE` statement): the items of `DECLARE`
  are in the LOCAL-STORAGE SECTION and keep what they have from one entry into their section or paragraph to the
  next, so a `PERFORM` does not give them back what they had before it. With `DECLARE"2"`, the default, they are
  allocated anew at each entry, and an item without a value is undefined then. The page says `DECLARE"1"` is not
  supported in a program with parameterized sections, so it is refused there; another value than 1 or 2 is
  refused too.
- `EOF-1A` of Micro Focus (GUID-F58A04C3): a character x"1A" ends the source file, and the rest of it, but for the
  end of that line, is left out; in a copybook the source goes on after the `COPY`. `NOEOF-1A` takes it as a
  character as others. Which is the default goes by the platform, as the page tells: `EOF-1A` on Windows,
  `NOEOF-1A` on UNIX. The platform is that of the rules (`platform = "windows"` or `"unix"`), not the computer the
  source is read on; when it is not known, a program with an x"1A" which would end the source is not executed, as
  then it is not known where the source ends. x"00" x"1A" is a character x"1A" (`NULL-ESCAPE`), also at the end of
  a file ("except when preceded by a null character", 30.2.1.1 of fhfile, Object COBOL 4.1), so the sources of
  Micro Focus are read with their x"1A" at the end; those of the other dialects are read without it, also when it
  is on lines of its own.
- `NULL-ESCAPE` of Micro Focus (GUID-4B78F3D5), the default: a character x"00" stands for the control character
  after it, which is taken as it is, so x"00" x"1A" is a character x"1A" also with `EOF-1A`. The page only tells
  that it escapes characters which cannot be printed, so x"00" before a character which can be printed, before a
  tab or at the end of a line is not supported: a program with it is not executed.
  With `NONULL-ESCAPE` x"00" is a character as others, as for the other dialects. Both directives, and `EOF-1A`,
  can be anywhere, also from outside the source.
- `SEQUENTIAL"ADVANCING"` of Micro Focus (HRCDRHCDIR5X) makes files whose organization is sequential, told or not,
  line advancing files, as `LINE ADVANCING FILE` does (HRLHLHPDF209), which are for a printer. Their format is that
  of printer sequential files in fhorgs of Net Express 3.1: `OPEN` writes a carriage return, and `WRITE` the record
  without its spaces at the end and a carriage return after it, with line feeds, or a form feed for `PAGE`, before
  it for `AFTER` and after it for `BEFORE`; without `ADVANCING` it is `AFTER ADVANCING 1 LINE` (HRLHLHPDF209).
  `OPEN INPUT` and `I-O` are refused, as such files "should not be opened for INPUT or I/O", and so are `GIVING`,
  `LINAGE`, `REPORT` and `NOADV` for them, as no page tells what they do together. `SEQUENTIAL"ANSI"` is refused:
  the books of the directives of Object COBOL 4.1, Server Express 1.0 to 4.0 SP2 and Visual COBOL 11.0 call it no
  more than "ANSI-conforming RECORD SEQUENTIAL", and neither the books of file handling here nor the web (searched
  for that phrase and for `SEQUENTIAL"ANSI"`, 2026-12-17) tell more.
- `PROGID-COMMENT` of Micro Focus (HRCDRHCDIR94) makes `PROGRAM-ID` of its format 1, with a comment entry after the
  program name, in place of format 2, with `AS` and the attributes (HRLHLHPDFX02 of Enterprise Developer 11.0). So
  in strict mode a comment entry is reported without it, the default, and `AS` and the attributes with it; `FLAG`
  reports a comment entry in any case. `ASSIGN-PRINTER` (HRCDRHCDIR1E) and `FILETYPE` other than
  `"0"` (HRCDRHCDIR37) are refused, as where `ASSIGN TO PRINTER` without a file name writes, and files in other
  formats, are not done here.
- `DEFAULTBYTE"n"` of Micro Focus (HRCDRHCDIR2L): each byte of the working-storage section without a `VALUE`, also
  in numbers of any `USAGE` and in indexes, and with `FDCLEAR` each byte of the record area after a `WRITE`, is the
  byte `n`, 0 to 254, as it is, whatever the character set of the data: the page names `DEFAULTBYTE"64"` for a space
  of EBCDIC. `DEFAULTBYTE"32"` is the default, and with `"0"` the data have `LOW-VALUES`. The rule
  `run.data-without-value` takes such a byte as a number.
- `DISPLAY-AT"fore back"` of Micro Focus (GUID-3EEF8A6D): `DISPLAY` and `ACCEPT` with `AT` (or another phrase for
  the place), and neither `FOREGROUND-COLOR` nor `BACKGROUND-COLOR`, take these two colours, 0 to 15. Those which
  tell both keep theirs; those without a place and items of the screen section are not changed. With only one of the
  two it is refused, as the page does not tell whether the other one is taken from the directive then.
  `NODISPLAY-AT`, the default, takes it back.
- Taken without effect for Micro Focus:
  - `GNTLITLINKSTD` (calling convention 8 in `.gnt` files on 32-bit x86, GUID-941DC9BB, HRCDRHCDIR0H).
  - `FCDALIGN` (how the FCDs of `SYSIN`, `SYSOUT` and `SYSPUNCH` are aligned, GUID-333747C2).
  - `EBC-COL-SEQ"1"` and `SORTTYPE"DFSORT"`, the defaults (GUID-AFB39961, GUID-F509BF2B).
  - `PROTOTYPE` with `RELAXED` and `OPTIONAL`, whatever the severity (HRCDRHCDIR7K).
  - `DISPLAY-PICU` (GUID-D7ABC936, 8.0 on), as `PIC U` items, which Micro Focus has from 6.0 on, are refused (see [there](#utf-8-items-of-micro-focus)).
  - The defaults `METHODDEFAULT"reference"`, `NOCHECKREFMOD`, `NOMAINFRAME-FLOATING-POINT` and `NOFCDCAT`.
  - `AUTOLOCK`, `WRITELOCK` and `FILESHARE`, which is the two together (HRCDRHCDIR1F, HRCDRHCDIR7C,
    HRCDRHCDIR36), change the locks which other programs see, which `cobaltite run` does not (see the locks above).
  - `WRITETHROUGH` (HRCDRHCDIR7D) writes past the buffers of the system, which only a crash shows.
  - `P64` and `NOP64` are taken (see the addresses of Micro Focus above).
- Refused:
  - `EBC-COL-SEQ"2"`, the order of the code set table which `MFCODESET` sets.
  - `SORTTYPE"SYNCSORT"`, as the page tells no more than its name.
  - `METHODDEFAULT"value"`, `CHECKREFMOD` and `MAINFRAME-FLOATING-POINT`, which their pages tell are for JVM COBOL only.
  - `FCDCAT` (GUID-9803B53C), which uses the catalog of Enterprise Server.
  - The other values of `PROTOTYPE`, as calls are not checked against call prototypes here.
- `ZWB` of Micro Focus only narrows the comparisons which `HOST-NUMCOMPARE` applies to, to those of unsigned items
  (cyadir of Server Express 2.0; Visual COBOL 11.0 tells only that it is not for users, HRCDRHCDIR9B), and
  `HOST-NUMCOMPARE` stops the program at any comparison which it can apply to, so `ZWB` is taken without effect.
  `SYSPUNCH"n"` (HRCDRHCDIR7I) is only the length of the records of `SYSPUNCH`, and `DISPLAY UPON SYSPUNCH` is refused,
  so it is taken without effect too.
- Refused for Micro Focus: `COBFSTATCONV` (HRCDRHCDIR1W; cyadir of Server Express 2.0 and Object COBOL 4.1), as the
  module which the environment variable `COBFSTATCONV` names, which converts the file statuses, is not called;
  `HOSTFD` (HRCDRHCDIR8S), as the record area of a file is there only while the file is open, and using it else "may"
  give an error, which is not followed here; `INDD` and `OUTDD` (HRCDRHCDIR3O, 4Z; cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1), which
  make `ACCEPT` and `DISPLAY` read and write a file, as no version tells when the file is opened and closed, nor what
  happens to a shorter record or at the end of the file. Object COBOL 4.1 adds only that the files are line sequential and longer records are cut (`SYSIN`, which they replaced).
- `ARITHMETIC"VSC2"`, `"ENTCOBOL"` and `"OS390"` of Micro Focus (HRCDRHCDIR1A of Visual COBOL 8.0, in Japanese; HRLHLPDF603S005 of Enterprise Developer 2.1, in English, quoted below, and of Visual COBOL 8.0, in Japanese):
  the intermediate results of the mainframe, with `"VSC2"` those of `ARITH(COMPAT)` of Enterprise COBOL, "the same
  results as COBOL/370 1.1, thru COBOL for OS/390 & VM 2.1" (table 24 of its Migration Guide of 6.4), with the other
  two those of 31 digits, as `ARITH(EXTEND)`. Micro Focus stops cutting them as the mainframe does where they have
  more than 18 digits before or after the point, and in floating point, so such expressions are refused with these.
- `ARITHMETIC"OSVS"` of Micro Focus: the intermediate results of OS/VS COBOL (`run.arithmetic = "os-vs"`). HRLHLPDF603S005 of Enterprise Developer 2.1 says that the rules "are documented in appendices of the IBM VS COBOL for OS/VS manual": Appendix D "Intermediate Results" of IBM VS COBOL for OS/VS, Release 2.4, GC26-3857-3 (1983), pp. 419 to 421. What the appendix leaves open is refused. The test `os_vs_arithmetic` in `micro_focus.rs` of cobaltite-interp pins each point.
  - Places before the point: those of the largest value of the intermediate result. An item counts with the value of its picture (9V99 is 9.99), a literal with its own value, a divisor with its least value other than zero (p. 420). So `L * 1` with `L PIC 9(18)` has 18 places, where VS COBOL II counts 19.
  - Places after it: the larger of d1 and d2 for `+` and `-`, d1 + d2 for `*`, dmax for `/`, and d1 × n for `**` by an integral literal n (p. 420). VS COBOL II keeps d1 − d2 decimals in a quotient if they are more than dmax.
  - Figure 105 (p. 421) cuts them to 30 digits as for VS COBOL II. The text layer of the scan garbles the figure; it was read from the page image.
  - The last operation stores into the receiver itself, as "ADD ir5 TO ir1 yielding Y" in the example on p. 420. With more than one receiver, or none (a condition), it gives an intermediate result too. A store into the receiver is no intermediate result, so neither Figure 105 nor its 30 digits count for it.
  - A statement with a single pair of operands gives an intermediate result "when the TRUNC option is specified for COMPUTATIONAL items" (p. 419). The test `os_vs_single_pair` pins it.
    - TRUNC cuts what is stored into a COMPUTATIONAL (binary) receiving field to its picture (p. 67), as `TRUNC"ANSI"`, the default of Micro Focus, does for `COMP` items. So a single pair into such an item is computed as an intermediate result by the rules above.
    - Whether a `COMP` operand into another receiver counts too, p. 419 does not tell: it is executed only where both readings store the same, and refused otherwise.
    - `DIVIDE` with `REMAINDER` into such a quotient is refused where the intermediate result would store something else, as the quotient is computed for the receiver, with the remainder. So is one whose intermediate result has other places than the quotient's receiver: the remainder is computed from the quotient truncated to its receiver (p. 170), and it is not told which quotient an intermediate result would give it.
    - The pairs are those of the statement: `B ** 3` is one pair, although it is computed as products.
  - As with `"VSC2"`, more than 18 places before or after the point, and floating point, are refused (HRLHLPDF603S005). For a store into the receiver, which is no intermediate result, the page does not tell how Micro Focus computes more than 18 places either.
  - Refused, as the appendix does not tell what happens: Figure 105 cutting places before the point; Figure 105 cutting decimals where the places before the point are not certain, that is after a subtraction or an addition of signed numbers (the sum of the largest values, or the largest value which the result can take) or with the integer place which `ROUNDED` "may" add (p. 419); `ROUNDED` where counting its decimal in dmax changes an intermediate result; `**` with any other exponent than an integral literal from 1 to 30, as p. 420 gives such a power dmax decimals but not how its value is computed; intrinsic functions and their computed arguments, as OS/VS COBOL has none; items which can hold more digits than their pictures, such as `COMP-5`; an expression for a floating-point receiver.
  - The Migration Guide of Enterprise COBOL 6.4 adds that `ON SIZE ERROR` of `MULTIPLY` and `DIVIDE` counted for intermediate results too. Here no intermediate result can be too large, as the cases where Figure 105 cuts places before the point are refused.
  - cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1 only says "Truncate according to the rules of OS/VS COBOL".
  - The other book which HRLHLPDF603S005 names, the COBOL for OS/390 & VM 2.2 Programming Guide (SC26-9049-05, Appendix A, pp. 559 to 567), gives the rules of COBOL/370 and later, those of `"VSC2"`, `"ENTCOBOL"` and `"OS390"`, and nothing of OS/VS COBOL.
- `NOSEG` of Micro Focus (HRCDRHCDIR5V): all segment numbers count as 0, so no segment is independent, and an
  `ALTER` in one stays as it left it (`run.independent-segments = "as-left"`).
- `TRACE` of Micro Focus (HRCDRHCDIR71): with `NOTRACE`, the default, `READY TRACE` and `RESET TRACE` do nothing.
  With `TRACE` they are refused, as the page does not tell how the names of the paragraphs and sections are shown.
- `REPORT-LINE"n"` of Micro Focus (HRCDRHCDIR5M): a line of a report can be `n` characters long, 256 by default.
  Longer lines are refused, as no manual tells what happens to them. `NEXT PAGE` in the report heading of a report
  without `PAGE LIMIT` is refused for Micro Focus, which fills a page with empty lines up to that limit.
- `RECMODE"OSVS"`, `"VSC21"` and `"VSC22"` of Micro Focus (HRCDRHCDIR5H of Visual COBOL 8.0): the records of a file
  have one length only if all are described with it; `RECORD CONTAINS n` does not make them so, as it does with
  `RECMODE"COBOL370"` and the like (`run.files.record-contains = "by-records"`). `RECMODE"RMCOBOL"` does the same,
  and a range in `RECORD CONTAINS` makes the records variable even if all are described with one length
  (`"by-records-or-range"`). With `RECMODE"V"` the records of all sequential files are variable, with their lengths
  in the file, unless `RECORDING MODE F` makes them fixed (`"variable"`).
- Taken without effect, as the grammar has what they change: `OSVS`, `DOSVS`, `MVS`, `OS390`, `ENTCOBOL` and
  `COBOL370"n"` reserve the words of those compilers, and their pages name nothing else but `DBSPACE` and `DBCS"3"`,
  the defaults (HRCDRHCDIR4Y, 8N, 8Y, 91, 9D, 8L), but `COBOL370` also gives `PROCEDURE-POINTER` items 8 bytes
  (see the addresses of Micro Focus above); `VSC2"n"` reserves the words of VS COBOL II and, with `"1"` and
  `"2"`, takes away the syntax which its releases 1.0 and 2.0 lack (HRCDRHCDIR76). `DBCS"n"` and `DBCSSOSI`
  (HRCDRHCDIR2I, 8M) only tell how DBCS literals and items are written, which are refused for Micro Focus.
- Refused for Micro Focus: `BS2000` (HRCDRHCDIR1K; cyadir of Server Express 2.0 and 2.2 SP1 the same), whose page tells only that it changes certain features of the
  compiler, not which; "Siemens BS2000 COBOL Syntax Support" (lhdsni01 of Server Express 4.0 SP2 and Net Express 5.0) lists the
  syntax which behaves differently with it, which is not supported here, and leaves the rest to the manual of Siemens; `SWITCH-TYPE"3"` (HRCDRHCDIR6V), for the switches `TSW-n` and `USW-n` of BS2000 COBOL, which
  need an add-on of BS2000 for the run-time system, which no manual describes.
- Searched on the web on 2026-12-17 for the directives of Micro Focus which are refused here because the books here do
  not tell enough (`COBFSTATCONV`, `HOSTFD`, `INDD`, `OUTDD`, `BS2000`, `SWITCH-TYPE"3"`, `ARITHMETIC"OSVS"`,
  `PERFORM-TYPE"MVS"`, `RTNCODE-TYPE`, `DPC-IN-DATA`); where and with which words: search record in
  [evidence.md](evidence.md#mf-refused-directives-web). What was found:
  - The pages of `RTNCODE-TYPE` and `DPC-IN-DATA` (GUID-A34A0AD2,
    GUID-CBAA6E54 of Visual COBOL 11.0), which are now supported.
  - For `COBFSTATCONV`, that the statuses are converted
    only by a program which the environment variable `COBFSTATCONV` names (on 16 bits, Object COBOL 4.1 §4.6.1) or the
    option `CONVERTSTATUS` of the file handler (BKFHFHFSTAS007, HRFLRHEXFH0V of Enterprise Developer 11.0;
    REUZE Developer 6.0d), which give the statuses of IBM with `hoststat` without listing them anywhere, so it stays
    refused, as neither is read here.
  - For `HOSTFD`, that COBRT114 and COBRT203 (HRERRHRERR2B, 4D) name a record
    area which is not there as only one of their possible causes, so it stays refused.
  - Two articles of the old
    knowledge base (KB 3780 among them) on `INDD` tell only what its page does.
  - Nothing else was found on the others.
- `TRUNCCALLNAME"n"` of Micro Focus (HRCDRHCDIR99): the name of the program which `CALL` calls, a literal or in an
  item, is cut to `n` characters. The manual does not tell whether the names of the programs in the same source are
  cut as well: a call is refused when such a program has the name which another is cut to, or when the name is in an
  item which can hold it. `CANCEL` and `ENTRY` with a name of more than `n` characters are refused, as the page
  tells only of the names which `CALL` calls.
- `DPC-IN-SUBSCRIPT` of Micro Focus (HRCDRHCDIRCG): with `DECIMAL-POINT IS COMMA`, a comma between digits in a
  subscript, as in `A(1,2)`, is a decimal point; such a subscript is refused. With a space next to the comma it is
  a separator, as `A(1, 2)`.
- `DPC-IN-DATA` of Micro Focus (GUID-CBAA6E54 of Visual COBOL 11.0): with `DECIMAL-POINT IS COMMA`, `XML GENERATE`
  writes numbers with a comma for the point with `"XML"`, the default, `JSON GENERATE` with `"JSON"`, both with
  `"ALL"`, and neither with `NODPC-IN-DATA`. For IBM `JSON GENERATE` writes a period "regardless of" the clause
  (Language Reference of Enterprise COBOL 6.4), and numbers with decimals in `XML GENERATE` stay refused there.
- `NOMF` of Micro Focus (HRCDRHCDIR4E): names of more than 30 characters are refused, as the page says that
  `LANGLEVEL"10"` and below cut data names to 30 characters, but not which level `NOLANGLEVEL` is.
- `FOLD-CALL-NAME"UPPER"` of Micro Focus (HRCDRHCDIR3F): the names which `CALL` and `CANCEL` use are in upper
  case, as they are without `CASE` anyway. `FOLD-CALL-NAME"LOWER"` puts those of `CALL`, `CANCEL`, `ENTRY` and
  `PROGRAM-ID` in lower case (the rule `run.program-names = "lower-case"`), so a program with it and one without
  do not find each other by name, as on a system whose file names have case. With `CASE` both are refused.
- `MFCOMMENT` and `NOMFCOMMENT` of Micro Focus (HRCDRHCDIR4F) can be given anywhere: a line with `*` in its first column is a comment line, or not, from there on. `SOURCEFORMAT"FREE"` sets `NOMFCOMMENT`. So is a line with a control character below the space in its first column (the sequence number in HRLHLHINTR01U905 and HRLHLHCPRO01U979 of Visual COBOL 8.0, and in `lrintr` and `lrcpro` of Net Express 3.0 to 4.0 and Server Express 2.0). Other dialects are not changed by this (test `control_characters_by_sequence_numbers`).
  - A tab there is put to its stop first by `SOURCETABSTOP` (HRCDRHCDIRCE), the default, so the line is program text, which starts at that stop; with `NO-SOURCETABSTOP` it stays one character below the space, and the line is a comment line.
  - No page states this order outright. The evidence is indirect: "Building the project" of Upgrading to Visual COBOL for Visual Studio 10.0 (Upgrading_to_VC_for_VS_100.pdf, p. 15; the same text in Cumulative Changes from Net Express to Visual COBOL for Visual Studio 10.0, pp. 148-149; GUID-66D06BD6 is its HTML page) says that as a COBOL tab is eight characters and the IDE's four, "lines of code might be starting in the sequence number and indicator areas section (columns one to seven) of the program instead of from column eight", and that `SOURCETABSTOP(n)` fixes this, n being "the number of space characters by which to expand tab characters during compilation". So the areas are told after the tabs are expanded.
  - GUID-52F3D647 of Visual COBOL 3.0 for Eclipse, in Japanese, says the same; `rhcdirce` of Net Express 5.1 WP1, "when it is parsed by the checker", is reported and not in reference/.
  - Checked and silent on the order: HRLHLHINTR01U903, U904, U906, U907, U008 and U999, HRLHLHCPRO01U065, U066, U070, U981 and U989, `MFCOMMENT`, `SEQCHK` (HRCDRHCDIR5W), `RESEQ` (HRCDRHCDIR5O), `SOURCEFORMAT` (HRCDRHCDIR63) and the compatibility guides of Server Express 4.0 SP2.
- `ADDRSV`, `ADDSYN`, `MAKESYN`, `OVERRIDE` and `REMOVE` of Micro Focus change the reserved words from where they
  stand, in `$SET` or from outside the source (HRCDRHCDIR12, 13, 4C, 50 and 5L of Visual COBOL 11.0, and
  `cyadir.htm` of Server Express 2.0). `ADDRSV "w" ...` reserves one or more words; `REMOVE "w" ...` takes them out
  of the list, so that they can be names. `ADDSYN "r" = "w"` makes a word which is not reserved stand for the
  reserved word `r`; `OVERRIDE` does so for one or more pairs, and `r` is then no reserved word; `MAKESYN "r1" = "r2"`
  makes the reserved word `r2` stand for `r1`. The `=` must have spaces around it. What is not a reserved word cannot
  be aliased, nor can a reserved word be the new word of `ADDSYN` or `OVERRIDE`; such a directive is an error. These
  were not compared with the compiler. The words of `[names.words]` of the rules are for Micro Focus as well.
- For IBM, options are for the next program in the file, and the one after it starts anew. For Micro Focus and
  GnuCOBOL they stay for all which follow. An option which is too late in the file to count for what it should, such as
  `$SET NOTRUNC` between two programs, is refused.
- Programs of one run can have different options. Each does what its own say.
- IBM options checked by their pages in the Programming Guide of 6.4 (SC27-8714-03; test
  `ibm_mdeck_javaiop_currency_sc27_8714_03_pages_358_379_386`):
  - `MDECK` is refused in `CBL` and `PROCESS`: "You cannot specify the MDECK option in a PROCESS (or CBL) statement"
    (p. 386). `NOMDECK`, the default, is taken, as `NOADATA` and `NOEXIT` are.
  - `NOJAVAIOP` (`NOJIOP`), the default, is taken without effect (p. 379). `JAVAIOP` (`JIOP`) stays refused.
  - `CURRENCY` with a digit, one of `A B C D E G N P R S U V X Z` or their lower case, the space or one of
    `* + - / , . ; ( ) " =` is refused, as the literal must not be one of these (p. 358).
  - The literal of `CURRENCY` keeps its case: `CURRENCY('f')` makes `f` the sign, not `F` (p. 358; test
    `ibm_currency_literal_case_quotes_hex_sc27_8714_03_p358`). It has to be in quotation marks or apostrophes, so
    `CURRENCY(F)` and a figurative constant are refused, as are null-terminated, DBCS and national literals.
  - A hexadecimal literal is taken, as the page allows one: `CURRENCY(X'24')` is `$`. Its bytes are a character in the
    encoding of the source, as for the `CURRENCY SIGN` clause. Bytes which are not one character there are refused.
- `TRUNC(OPT)` is as `TRUNC(STD)`, but marked as `open`: the result is only certain if numbers fit their pictures.
- `ARITH(EXTEND)` computes with 31 digits. Floating point is refused with it, but where it is computed as with `ARITH(COMPAT)` (see below), and so are powers which are not exact. So is
  `COMBINED-DATETIME` with `INTDATE(LILIAN)`.
- `cobaltite java` refuses `ARITH(EXTEND)` and `DISPSIGN(SEP)`.
- `cobaltite java` executes reference modification with `SSRANGE(ZLEN)` as the interpreter does where the part is read or moved to (test `ibm_parts_of_length_0` of cobaltite-java, which compares both). It refuses such a part in a group whose size varies with `OCCURS DEPENDING ON` and as an argument of `CALL`, by reference or by content. The same holds for `SSRANGE"3"` of Micro Focus, which the test checks too.
- With `SSRANGE(ZLEN)` reference modification can have the length 0 when the program is executed ("SSRANGE" in
  the Programming Guide of 6.4). Its start still has to be within the item. Such a part is an item of no characters,
  which statements treat by their rules for items of any size: `MOVE` from it fills the target with spaces, or with
  zeros if that is a number, `MOVE` to it changes nothing, a comparison takes it as spaces, and `DISPLAY`, `STRING`
  and `INSPECT` find nothing in it. A literal 0 as the length is wrong anyway, as the Language Reference wants a
  positive length. Otherwise the length has to be at least 1, and the program ends with an error if it is not.
  `ABD` and `MSG` only tell what happens when a check fails, which is an error here either way.
- With `NODYNAM`, the default of IBM, `CALL` with a literal makes the program a part of the one which calls it, and
  `CANCEL` does nothing to it. A program which is called so and also dynamically, by `CALL` with an item or with
  `DYNAM`, would be there twice, and is refused when that happens. `SET` to the address of a program finds it in the
  same way.
- With `PGMNAME(COMPAT)`, the default of IBM, the name of a program which is not in another one is that of its module: in
  upper case, cut after 8 characters, with `0` for each hyphen, and a letter for a first character which is no letter.
  `PGMNAME(LONGUPPER)` does not cut it, and `PGMNAME(LONGMIXED)` takes it as it is written, from a literal: a `PROGRAM-ID`
  which is a word is refused there. A dynamic call and `CANCEL`
  find such a program by the name of its module, whatever the option. Names of programs in others are only in upper case.
- With `QUALIFY(COMPAT)`, the default of IBM, a name must be unique by the rules of the standard of 1985, and so it
  must for the other compilers; cobc 3.2 does so with any `-std`. With `QUALIFY(EXTEND)` a name with the names of all
  the groups which it is in is the one meant, even if another one has these names among more. For an item of level 01
  that is the name alone.
- With `NOZWB` a signed integer with `USAGE DISPLAY` is compared with characters as `DISPLAY` shows it, with its sign
  in a digit, so that it can be compared with `SPACES`. With `ZWB`, the default of IBM, it is compared without its sign. An
  item with `P` in its picture loses its sign either way, and one whose sign is a character of its own is refused with
  `NOZWB`, as the manual does not tell what is compared then. `cobaltite java` refuses such a comparison with `NOZWB`.
- With `NOADV` the first byte of each record of a file which is written with `ADVANCING` is for the control character of
  the printer, and not written. A file with `LINAGE` or `REPORT` is refused then, as the manual does not tell whether its
  records have that byte.
- `VLR` is for the records of a sequential, relative or indexed file which have different lengths. With `VLR(STANDARD)`,
  the default, `READ` sets the `FILE STATUS` to 04 for a record which is shorter or longer than the records of the program.
  With `VLR(COMPAT)` it does so if the record does not fit `RECORD VARYING FROM … TO …`, or the records of the program
  where the clause does not tell. That is the table in "VLR" in the Programming Guide of 6.4. It is for relative and indexed
  files as well, as the Language Reference of 6.4 has it for each `READ` ("READ statement notes", and 04 in "File status
  key"), and table 11 of the Migration Guide of 6.4 has 04 for VSAM files. A relative or indexed file with records longer
  than the area cannot be opened here (39), so that they are never cut; the manuals do not tell more about that. Sequential
  files of records of one length, without the length in front of each, still give 04 only for a last record which is
  not complete.
- Refused is `NUMCHECK` with `ABD` where it is for binary items: with `BIN`, without any type of data, or with more
  than one type and neither `BIN` nor `NOBIN`, for which "NUMCHECK" in the Programming Guide of 6.4 does not tell. A binary
  item, but no `COMP-5`, whose number has more digits than its picture would end the program where it is used as a
  sending item. The manuals do not tell which uses those are: the Language Reference of 6.4 only says that the standard
  of 2002 defined the terms. Not told is whether a binary item is checked as a subscript, in reference modification, as
  the object of `OCCURS DEPENDING ON`, as an argument of `CALL` ("Restriction" there names only `ZON` and `PAC` for
  `BY REFERENCE`), or in `PERFORM … TIMES` and `VARYING`, `SET`, `SEARCH` and `GO TO … DEPENDING ON`. Checking in
  some of these where the mainframe does not, or the other way round, would end a program where it goes on, or the
  other way round. Refused as well is `NUMCHECK` with `ABD` for zoned or packed numbers, by the same
  rules for the types of data. Such a number which is not valid ends the program here too (the rule `run.invalid-zoned`
  above), but where its value is read, which is not where `NUMCHECK` checks it: before each statement for each sending
  item, alphanumeric senders moved to numbers with `ALPHNUM`, and with `LAX` some values count as valid ("NUMCHECK" in the
  Programming Guide of 6.4, SC27-8714-03, pp. 388-390). `NUMCHECK` with `MSG` has no effect, as it only adds a message.
- Nor do the manuals tell which checks of `NUMCHECK` the compiler removes. So whether a program with such data ends at run time depends on an analysis which no page describes, for binary items and for zoned or packed ones alike.
  - From 6.3 on, invalid data found at compile time gives an error-level message "and the check is removed", with `MSG` or `ABD` (Migration Guide of 6.4, GC27-8715-03, pp. xl, 172).
  - "There may be fewer messages at higher OPT levels" (Programming Guide of 6.4, p. 389).
  - The search is recorded in [evidence.md](evidence.md#ibm-numcheck-arith-extend-gnucobol-callfh-remove).
- With `ARITH(EXTEND)` an arithmetic statement is executed whose receivers and operands are all `COMP-1` or `COMP-2` items, without multiplication or exponentiation. It is computed in single or long precision, as with `ARITH(COMPAT)` ("Floating-point data and intermediate results" in the Programming Guide of 6.4, SC27-8714-03, p. 800).
  - A floating-point literal or an external floating-point item among them makes it extended precision, which is refused.
  - The test `ibm_extended_floats_sc27_8714_03_p800` of cobaltite-interp compares such statements with both options. Compiled programs use the same lowering; Java refuses `ARITH(EXTEND)` as a whole.
- Refused is any other floating point with `ARITH(EXTEND)`, also a comparison with a floating-point literal, which is computed in hexadecimal floating point of 128 bits
  ("Intermediate results and arithmetic precision" and "Floating-point data and intermediate results" in the
  Programming Guide of 6.4). For that the manuals do not tell: how many hexadecimal digits the result of each operation has,
  and how it is rounded to them; how many digits a fixed-point item gets from such a number ("Conversions and precision" has 9
  for `COMP-1` and 18 for `COMP-2`, nothing for extended precision); and the results of the functions in floating
  point, such as `SQRT` and `LOG`, in extended precision. With `ARITH(COMPAT)` the results of operations are taken
  as the nearest number there is, as above; the functions in extended precision would need more than that.

Found out with cobc 3.2: it takes any name after `$SET` and `>>SET`, and those which it does not know, such as
`TRUNC`, `APOST` and `IBMCOMP`, have no effect. It ignores `CBL`, `PROCESS` and `>>PROPAGATE`, with a warning. We do the same.
So `DEFINE` in a `CBL` or `PROCESS` line gives no value to `>>DEFINE … AS PARAMETER` (measured with `-std=default`, `ibm`
and `mf`; test `gnucobol_ignores_define_in_cbl_cobc_3_2_measured`).
The reader skips that `DEFINE`, and `NODEFINE`, by the dialect it is given. A library caller which parses with no
dialect, or with another one than its rules are for, gets the program refused, not run with them read otherwise: with
the rules of GnuCOBOL when they counted, with those of IBM when they were ignored (Programming Guide of 6.4,
SC27-8714-03, pp. 360-361; test `define_in_cbl_read_otherwise_refused_cobc_3_2_measured_sc27_8714_03_pp_360_361`).
What we do not support and it does is refused: other values of `ASSIGN`, and `CALLFH` with a handler other than `EXTFH`, which each
file statement then calls with an FCD3 (the GnuCOBOL 3.2 manual has only "-fcallfh=name specifies name to be used for I/O as external
provided EXTFH interface module"). `CALLFH` alone and `CALLFH"EXTFH"` are accepted, as cobc 3.2 generates the same code as without
them (measured with `-C`). `REMOVE` is refused, as cobc 3.2 aborts with any `REMOVE` (status 127 on Windows, a floating point
exception on Linux); see [evidence.md](evidence.md#ibm-numcheck-arith-extend-gnucobol-callfh-remove). `ADDRSV`, `ADDSYN`, `MAKESYN` and `OVERRIDE` change the reserved words from where they
stand, also in copybooks and for the programs which follow. `COMP1"BINARY"` makes `COMP-1` an item as
`BINARY-SHORT SIGNED`, whose picture does not count; the last `COMP1` in a file counts for all of it, wherever it is
(the rule `storage.comp-1`, `"float"` or `"binary-short"`). `ASSIGN"EXTERNAL"` and `ASSIGN"DYNAMIC"` count for the
names in the `ASSIGN` clauses after them, also in the same program, even between `ASSIGN` and the name, and for the
programs which follow. After `ASSIGN"EXTERNAL"` such a name is not made an item where it is not declared.

### Options of cobc

Some options of cobc are rules, which `--rules` and the `rules` of a project give:

| cobc 3.2 | Rules |
| --- | --- |
| `-std=ibm`, `-std=mf` | `GC,GC+IBM`, `GC,GC+MF` |
| A `long` of C of 8 bytes, as on Linux, or of 4, as on Windows | `GC,GC-LP64`, `GC,GC-LLP64` |
| `-fintrinsics=PI,E`, `-fintrinsics=ALL` | `intrinsics = ["PI", "E"]` or `["ALL"]` under `[names]`, in a rule file |
| `-freserved=EXAMINE`, `-fnot-reserved=FILE`, `-freserved=FOO=DISPLAY` | `EXAMINE = "reserved"`, `FILE = "not-reserved"`, `FOO = { alias = "DISPLAY" }` under `[names.words]` |
| `-freserved-words=ibm`, and the other lists which cobc has | `reserved-words = "ibm"` under `[names]` |
| `-fregister=LIN,COL` | `"LIN"` and `"COL"` added to `registers` under `[names]`, after those of the dialect |
| `-fhp-octal-literals=ok` (or `warning`, `archaic`, `obsolete`) | `hp-octal-literals = true` under `[types]` |

With `hp-octal-literals` `%377` is the number 255, as cobc 3.2 takes it: also where characters are wanted, and
`DISPLAY %17` shows `15`. It has up to 22 octal digits. Without the rule such a literal is an error, as with cobc.
`-fhp-octal-literals=skip` and `ignore`, with which cobc takes it for 0, are not modelled.

An alias must stand for a word which the dialect reserves. A reserved word whose syntax the dialect does not have
can then not be a name, but is not understood either.

The reserved words of GnuCOBOL, and the lists of `-freserved-words` (`acu`, `bs2000`, `cobol85`, `cobol2002`,
`cobol2014`, `gcos`, `ibm`, `mf`, `mvs`, `realia`, `rm`, and `default`, which is as without it), are what
`cobc --list-reserved` of 3.2 gives with them, without those which it calls context sensitive. A list in a file of
one's own is not supported. `[names.words]` changes the words of the list. A word which GnuCOBOL reserves and these
do not is a name where the source declares it; used as a keyword, strict mode reports it, as cobc does not compile
anything then. What `$SET` with `OVERRIDE` frees is not looked at there. `names.reserved-words` is refused for
other dialects, and `[names.words]` for all but GnuCOBOL and Micro Focus, which changes its words with directives too
(see [Options in the source](#options-in-the-source)).

With `intrinsics` the name of an intrinsic function is that function without `FUNCTION`, also where an item has
the name. `check` knows it; `run` and `java` refuse such a function, as they do with `FUNCTION ALL INTRINSIC` in
the `REPOSITORY`.

Without an option, cobc 3.2 also does these, and so do we with `--dialect GC`:

- A copybook which is not in the library which `COPY ... IN` or `OF` names is taken from elsewhere, as if
  there were no library, with a warning.
- A name which is not defined only gets a warning after a condition on integers, literals of characters and
  constants which is never true, such as `IF K < 16` with `78 K VALUE 115`: in the statements after it up to the
  next condition or `ELSE`, also after the `END-IF`, until the end of the sentence. The model is in
  `crates/cobaltite-semantics/src/never.rs`, with `EVALUATE`, `WHEN` and `PERFORM ... UNTIL`; the rule is
  `names.warn-after-constant-conditions`. `check` has a remark for it, and `run` refuses it.

### LINE SEQUENTIAL files of Micro Focus

By its manual, with the default run-time switches N (on) and T (off): a NUL is written before each
character up to x"1F", and taken away again when read; a tab without one becomes spaces up to the next
column after a multiple of 8; spaces are not written as tabs. Lines end with x"0D0A" on Windows and
x"0A" on UNIX (BKFHFHORGSS005), by `platform` of the rules, not the machine that runs Cobaltite (see
[semantic-rules.md](semantic-rules.md)); without it they are neither read nor written. Such files can be opened `I-O`, and `REWRITE` replaces the line which was read last
with one which is as long on disk, or gives 44 if it is longer. What the manual does not tell ends the program
as not supported: `REWRITE` with a line which is shorter on disk, a line which is longer than the record,
whose rest the next `READ` gets, and a control character without a NUL before it. Java does the same.

### Files which are not there, for Micro Focus

With the directive `OPTIONAL-FILE`, the default (HRCDRHCDIR4W), `OPEN I-O` and `OPEN EXTEND` take a file as `OPTIONAL`
unless it is `NOT OPTIONAL` (`OPEN` in HRLHLHPDFA07): one which is not there is made, and the status is 05, which is for
an `OPTIONAL` file that was not there. This is so for sequential, line sequential, relative and indexed files. Before,
only a file with `OPTIONAL` was made, and the others gave 35, as for IBM and GnuCOBOL. With `NOOPTIONAL-FILE`, `I-O` gives
35. `EXTEND` of such a file is refused then, as `OPEN` tells that it is made and the directive that it is an error.

### Environment variables of files, for IBM

A file is where the environment variable `DD_` and its name says, or the one with the name alone, or else at the name
itself; for IBM the name is the external name of the assignment-name, after `label-` and `S-` or `AS-` (p. 142 of
SC27-8713-03). The interpreter, the native code and Java do the same.

For IBM the variable with the name alone holds the options of a dynamic allocation, not a path (the
rule `run.files.variable-contents = "allocation"`, "Assignment name for environment variable", pp. 143-145):

- `PATH(` and an absolute path for QSAM and line-sequential files, which is then the file.
- Or `DSN(` and a data set of z/OS, with the options which pp. 144 and 145 draw for QSAM and for VSAM files. A data
  set cannot be allocated here, so `OPEN` gives the status 98, as it does for options which are not valid (p. 143),
  also for `SORT ... USING` and `GIVING`; the options are checked as drawn, the values themselves are those of z/OS.

The other dialects take the value as a path:

- GnuCOBOL (cobc 3.2 with
  `-std=default` and `ibm`, measured by hand) take the value as a path, `"path"`, and so does RM/COBOL (User's Guide
  of RM/COBOL 12, pp. 24-25 and 68-70): `PATH(...)` is then a name in a folder `PATH(` which is not there.
- Micro Focus takes it as a path too, but finds it in its own way, below.

### Environment variables of files, for Micro Focus

Micro Focus maps the name of a file, a literal, the contents of a data item or the name of `ASSIGN TO EXTERNAL`,
element by element (the rule `run.files.variable-contents = "micro-focus"`; ファイル名マッピング, BKFHFHNAMEU002 of
Enterprise Developer 11.0, the same as Filename Mapping, xyn1742952235418 of Visual COBOL 11.0).

How an element is mapped:

- The elements are the parts between separators, `\` on Windows and `/` on UNIX.
- For each, a `$` before it is left out and the
  variable `dd_` and the element is looked for, then `DD_` and the element ("Filename Mapping" of mgfile, Server
  Express 4.0 SP2, Examples 1 and 2), and the element alone only with `ASSIGN TO EXTERNAL` or with the `$`.
- The value found takes the place of the element, which is otherwise kept, but for an element with `$` in a name with a
  separator, which is left out with its separator.
- So `ASSIGN TO "$file1"` is at `dd_file1`, then `file1`, or else at
  `$file1` (HHFLCHNAME06), and a literal `"F"` is not at the variable `F`.
- Of `ASSIGN TO EXTERNAL UT-S-MASTER` the
  name is what is after the last hyphen, `MASTER` (HRLHLHPDF209, BKFHFHNAMES006); with nothing after it the program
  is not executed.
- The options `PATH(` and `DSN(` of IBM are not read.
- The separator is that of the platform, which
  the rules tell (`platform = "windows"` or `"unix"`), not the computer the program runs on; when it is not known, a
  name which the two would map apart is not opened and the program stops, saying why.

Not supported, and refused when they come:

- `$$` and a Fileshare server.
- A value with `;`, which gives several paths (BKFHFHNAMES009).
- A value which begins with `<`, `>` or `|`, which is a pipe (BKFHFHNAMES012).
- An element with `$` at the end of a name
  with a separator which no variable maps, as the page does not tell what is left then.

Quotes and escapes, both set in the run-time configuration (see below):

- A name with spaces is in quotes,
  which are not part of it (Example 2 of ファイル名の動的割り当て, BKFHFHNAMES005), on every platform: the quote is
  the tuner `filename_quote_char`, `"` by default, and two of them stand for one (HRRTRHRTCF11, which names no
  platform).
- With the tuner `filename_escape_char` the character after it is part of the name as it is, and the
  escape is not (HRRTRHRTCF12); an escape before `$`, `\` or `/`, or at the end, is refused, as no page tells what
  the mapping does with it.

The procedure of the mapping is that of the version which the rules give (`syntax = "MF:<version>"`); without a
version it is that of the last one, as above. The pages of the versions differ in three ways, and each version
follows its own pages:

- Every element is mapped from Server Express 4.0 SP2 and Net Express 5.0 on (fhname of Server Express 4.0 SP2 and
  5.0 and of Net Express 5.0; fhname_7 of Net Express 5.1 WrapPack 1 and Server Express 5.1 WrapPack 2;
  BKFHFHNAMEU002 of Enterprise Developer 3.0 to 11.0). Enterprise Developer 2.1 to 2.3, whose pages are not on the
  mirror, come between versions which map every element, and do the same.
- Only the first element is mapped in Server Express 1.0, 2.0 and 2.2 and Net Express 3.0, 3.1 and 4.0 (their
  fhname; for Server Express 2.2 its Japanese page, the only one found). The rest of the name is kept as written.
- `DD_` is looked for after `dd_` from Server Express 4.0 SP2 on (mgfile of 4.0 SP2, BKFHFHNAMEU002). Each earlier
  fhname names only `dd_`, without saying that `DD_` is not looked for (Object COBOL 4.1 looks for both), so there
  a name which only a `DD_` variable maps is refused.
- `.` in the element is written `_` in the name of the variable in Server Express 1.0 to 2.2 ("you must replace the
  "." with the underscore character", fhname); not in Net Express, nor from Server Express 4.0 SP2 on.

Object COBOL 4.1 (`MF:OC4.1`, and level 10) has a procedure of its own (2.3 of its fhname):

- only the first element, by `dd_` or `DD_` with `.` written `_`, and with `ASSIGN TO EXTERNAL` by the element
  alone;
- a name which starts with the separator, `-` or a digit is not mapped;
- refused: `$`, of which the page tells nothing; an EXTERNAL name with a hyphen, of which only "the last element
  of the filename following the final hyphen is significant", not what file it is; and `dd_` and `DD_` both set,
  to different paths.

Level 11 alone (`MF:11`) is Net Express 3.0 and 3.1 on Windows and Server Express 2.0 and 2.2 on UNIX: the platform
of the rules tells which.

Where the pages do not tell the version apart, a name is opened only if every procedure that the version can have
gives the same file; otherwise the program stops, saying which files the procedures give:

- level 12: Net Express 4.0 maps the first element, Server Express 4.0 SP2 every element.
- Server Express 4.0 SP1 (`MF:SX4.0SP1`): its English File Handling is on no mirror and in no capture of the
  Wayback Machine. Its Japanese fhname has the same bytes as that of 2.2, and the Japanese pages of Server Express
  5.0 and 5.1 still say the first element where the English ones say every element, so the Japanese pages after
  2.2 do not tell the procedure.
- levels 1 to 9: mapping by `dd_` is there (COBOL 4.0.5 for DG/UX), but no page of its procedure was found, so
  every procedure above counts.

`ASSIGN TO DYNAMIC data-item` takes the name of the file from the item when the file is opened (HRLHLHPDF209;
BKFHFHNAMES005 and its example HHFLCHNAME02), mapped as the contents of other items, so by `dd_` and `DD_` but
not by the name alone. A literal is not allowed with it (HRLHLHPDF209). Where the program does not declare the
item, the compiler of Micro Focus makes one, PIC X(255) (BKFHFHNAMES005), and so does Cobaltite: an item of level
77 in the working-storage section, without VALUE, which the program can move to. The sentence of HRLHLHPDF209
(also lhpdf209 of Server Express 4.0 SP2 and lrpdf2 of Object COBOL 4.1) "If the DYNAMIC option is used, the word
specified for the external file-name is interpreted as external-file-reference" goes against the same page ("the
value of literal-1 or data-name-1 ... is the specified file's name") and BKFHFHNAMES005; the latter two are followed.

COBDATA gives locations, apart by `;` on Windows and by `:` on UNIX, in which a file whose name, after the
mapping above, has no `\` or `/` is looked for (環境変数, HRENRHENVV01 of Visual COBOL 11.0, the same from 4.0
on).

- What that page leaves open is from COBDATA of Server Express 4.0 SP2 (cyaenv, 付録 A): an empty location is
  the current directory, the first location in which the file can be read is taken, and a file which is in none is
  made in the first.
- A name which begins with `-` is refused while COBDATA is set, as that page says neither `dd_`
  nor COBDATA maps it and the pages of 11.0 do not tell; so is any name while the platform is not known, as the
  separator of the locations goes by it.

The tests `variables_hold_paths_for_micro_focus`, `assign_to_dynamic` and
`platform_constants_not_known` of `cobaltite-interp`, `filename_mapping_of_micro_focus` and `cobdata` of
`cobaltite-runtime` and `filename_mapping` and `assign_to_dynamic` of `cobaltite-java` pin it. The interpreter,
the native code and Java do the same.

With `DIALECT"ACU"`, a name with a sub-path is looked for in the locations of COBDATA as well, as a name without
one is: "Users modernizing RM/COBOL or ACUCOBOL-GT legacy code can use a sub-path in the file assignment, but only
by compiling with the relevant DIALECT or IDXFORMAT values" (HRENRHENVV01 of Enterprise Developer and Visual COBOL
3.0 to 11.0).

- So `d/in.txt` with `COBDATA=/a:/b` is `/a/d/in.txt` or `/b/d/in.txt`, the first that can be read.
- Only `DIALECT"ACU"` does it here: `DIALECT"RM"` and an `IDXFORMAT` other than `"0"` are refused when compiled, and
  the `ACU` directive alone is not DIALECT.
- Refused: a name from the root (`/` or `\` first, or a drive on Windows), as the page does not tell whether it
  is put after a location.
- Tests: `cobdata` of `cobaltite-runtime`, `cobdata_subpaths` of `cobaltite-java`, and `cobdata-acu-mf` of the
  compile tests of `cobaltite-cli` (the interpreter and native code).

The extended file mapper, Mfextmap (BKFHFHNAMEU003 and BKFHFHNAMES016 to BKFHFHNAMES019 of Enterprise Developer
11.0, with the example HHFLCHNAME04; Visual COBOL has no such pages), is read when the run-time configuration file
has `set environment_mapper=TRUE` (HRRTRHRTCF06; the default is FALSE; see the run-time configuration below).

- Where `mfextmap.dat` is looked for (BKFHFHNAMES017): in each folder of MFEXTMAP when it is set, and the first
  folder which has the file gives the entries; when none has it, the environment alone counts. Without MFEXTMAP:
  the current folder, then each folder of COBDIR.
- Several paths: MFEXTMAP and COBDIR can each have several ("Both MFEXTMAP and COBDIR can have multiple paths
  defined", BKFHFHNAMES017 and Mapper File Location of fhname, Net Express 5.1), apart by `;`, the form of COBDIR
  on Windows (`[;] path-name [; path-name ] ...`, 1.12 of prwrit, Object COBOL 4.1). An empty path is the current
  folder.
- Each of its lines is an assigned name and then the physical name, in quotes when it has spaces
  (BKFHFHNAMES016), and in the mapping above its names count as environment variables.
- The tuner is for native COBOL only (HRRTRHRTCF06), so the
  interpreter and the native code read the mapper and Java does not.

Refused, saying why:

- The mapper on UNIX, as
  MFEXTMAP is among the environment variables of Windows (HRENRHENVV01) and not of UNIX (BKCYCYAENV), and Object
  COBOL 4.1 says it is not there on UNIX, and on a platform which is not known.
- A name which `mfextmap.dat` and the
  environment give with other values, or which matches only in another case, as no page tells which wins.
- Options after the physical name, such as `(printer)`, which no page describes.

The test `external_file_mapper` of `cobaltite-runtime` pins it.

A literal name keeps its spaces, as the compiler puts it in quotes (BKFHFHNAMES004). The value of a data item
with spaces in it, not in quotes, is refused when the file is opened:

- BKFHFHNAMES005 says that on Windows such a
  name has to be in quotes, and no page of 11.0 or before tells what it is without them (read: BKFHFHNAMES002,
  BKFHFHNAMES005, HRRTRHRTCF11 `filename_quote_char`, cyaenv of Server Express 4.0 SP2, and HRCLRHCALL0A, where a
  name ends at its first space, but that is the name of a program).
- The value is in quotes on UNIX too: only the
  Windows example of BKFHFHNAMES005 has them, but HRRTRHRTCF11 names no platform, and they were refused before
  for that example alone.

The tests `filename_mapping_of_micro_focus` and `quotes_and_escapes_of_the_configuration`
of `cobaltite-runtime` pin it; the interpreter, the native code and Java do the same, Java with the default quote,
as it reads no configuration (below).

Checked and found silent, 2026-12-19: the fhname of Server Express 1.0 to 5.1, Net Express 3.0 to 5.1 WrapPack 1
and Server Express 5.1 WrapPack 2, Object COBOL 4.1 (fhname 2.3 and 2.3.5, pradva 2.4, prwrit 1.12), Enterprise
Developer 3.0 to 11.0 (BKFHFHNAMEU002, BKFHFHNAMES016 to BKFHFHNAMES019, HRLHLHPDF209, HRLHLHCLANU005, HRRTRHRTCF06),
the English File Handling pages of Enterprise Developer 11.0, Server Express 4.0 SP2 cyaenv and cyconf, and the
samples and `oocobol.err` of Personal COBOL 1.1 (1996):

- Case of the word of `ASSIGN TO EXTERNAL` for `dd_`: HRLHLHCLANU005 makes lower-case letters equal to upper-case
  ones in COBOL words and folds externalized names without a literal to upper case, but does not list
  external-file-reference; no page tells the case which `dd_` gets. Cobaltite takes the word in upper case.
- `$` in the last element of a name with a separator, which no variable maps: the fhname pages say that the element
  is left out "together with the first slash", and none tells what is left when the element is the last.
- Mapper against the environment with other values, and a name which matches only in another case: Mapper File
  Location of fhname and BKFHFHNAMES017 say the environment alone counts when the file is not there, and
  BKFHFHNAMEU002 calls the mapper entries extended environment variables, but no page tells which wins when both
  have the name.
- Options after the physical name: BKFHFHNAMES016 and Mapper File Structure of fhname (Net Express 5.1) give
  `myfile "my file name(printer)"` as the place for a file handler option, but no page of those versions tells
  which options exist or what they do.

### Device names of Micro Focus

With `device_name_detection` TRUE, its default (HRRTRHRTCF1S), a file whose name, after the filename mapping, is
the name of a device is opened on the device; the name can come by the static, the dynamic or the external
assignment (BKFHFHNAMES011). Which names, on which platform:

| Name | UNIX | Windows | What it is |
| --- | --- | --- | --- |
| `:CI:`, `stdin` | ✔ | ✔ | the standard input, which `ACCEPT` reads |
| `:CI`, `RDR` | refused | ✔ | the same |
| `:CO:`, `stdout` | ✔ | ✔ | the standard output, which `DISPLAY` writes |
| `:CO` | refused | ✔ | the same |
| `:CE:`, `stderr` | ✔ | ✔ | the standard error, which `DISPLAY UPON SYSERR` writes |
| `ERR`, `ERR:` | refused | ✔ | the same |
| `CON`, `CON:` | refused | ✔ | the console: the standard input for `OPEN INPUT`, the standard output for `OUTPUT` and `EXTEND` |
| `NUL`, `:BB` | refused | ✔ | what is written is discarded |
| `LPT1`, `LPT2` | files | refused | printers |
| `PRN`, `LST`, `LPT`, `:LP`, `LPT3` and on | refused | refused | printers |
| `COM1`, `COM2` and on, `AUX` | refused | refused | communications ports |
| `PUN` | refused | refused | the standard auxiliary stream |

Where the names come from:

- On UNIX the devices are those of Server Express 4.0 SP2, in the case they are in (15.2.1 of prdevc); `LPT1` and
  `LPT2`, which `PRINTER` and `PRINTER-1` are assigned to, are files in the current directory (15.2.3 of prdevc;
  BKCGCGRMCIS002F004). The other names of HRRTRHRTCF1S, which names no platform, and of BKFHFHNAMES011, and the six
  names in another case, are refused there, as no page tells which counts on UNIX.
- On Windows the names are those of
  the 32-bit run-time system of Object COBOL 4.1 (Table 14-1 of prdevc) and of HRRTRHRTCF1S, in any case, as
  BKFHFHNAMES011 and HHFLCHNAME05 assign `con` and `lpt1:`; a colon may follow `CON`, `PRN`, `LPT1` to `LPT3`, `COM1`
  and `COM2` (BKFHFHNAMES011), and `ERR` (Table 14-1).
- Printers and ports are refused, as no page tells what is printed or sent.
- Where the platform is not known, a name is refused unless it is the same on both.

Only sequential and line sequential files can be on a device (16.2.2 of prdevc, Object COBOL 4.1):

- Relative and
  indexed files are refused, and so are sequential files with records of varying length, as no page tells whether
  their headers are read and written there.
- `OPEN I-O` of a device, reading the standard output, the standard error
  or `NUL`, and writing the standard input are refused, as no page tells what they do.
- A record is read from what
  `ACCEPT` reads, a line for a line sequential file and as many bytes as the longest record for others, so that
  `ACCEPT` gets what comes after it; what is written goes where `DISPLAY` writes, in order with it.
- `SORT` and `MERGE` read and write them the same way with `USING` and `GIVING`.
- With `device_name_detection` FALSE the names are names of files.
- JVM COBOL uses the file handler of Micro Focus by default (GUID-531C23B5), without the devices `LPT2` and on
  (BKDNDNMIGRS006), and `device_name_detection` is a tuner of native COBOL, so Java takes the names as devices, as the
  default does.

The tests `device_names_of_micro_focus` and `files_on_devices` of `cobaltite-runtime`,
`devices_of_micro_focus` and `device_name_detection` of `cobaltite-interp`, `devices` of `cobaltite-java` and
`devices-mf` of the compiled programs pin it.

### The run-time configuration of Micro Focus

The run-time configuration file is read when the run starts, before the first statement, by the rule
`run.configuration = "micro-focus"` (HRRTRHRTCF01 of Enterprise Developer 11.0).

Where it is:

- COBCONFIG names it; without
  COBCONFIG it is `$COBDIR/etc/cobconfig` on UNIX (14.2 of cyconf, Server Express 4.0 SP2) and `$COBDIR\cobopt.cfg`
  on Windows (3.5.3 of fhname, Net Express 3.1).
- Where the platform is not known, the run is refused only if one of the two is there.
- A file which is not there is no error (HRRTRHRTCF01).

What it holds:

- Its lines are as HRRTRHRTCF01S001 tells:
  `set tuner=value`, `setenv name value`, `#` comments and blank lines, at most 80 characters; a number with a
  leading 0 is octal and with `0x` hexadecimal (14.3 of cyconf).
- A line which is wrong, or a value out of the range
  of its tuner, stops the run, as COBRT079 does (HRERRHRERR1T), unless `cobconfig_error_report` was set to FALSE
  before it, when the line is left out (HRRTRHRTCF04).
- A name which is no tuner is not told of (14.4 of cyconf);
  a tuner written in other letters is refused, as no page tells whether the case counts.
- `setenv` sets the variable
  for the run, over the environment, on UNIX (HRRTRHRTCF01); on Windows, and where the platform is not known, it is
  refused.

Of the 53 tuners of HRRTRHRTCF02, these change what Cobaltite does, and are done by their pages:

| Tuner | Page | What it does |
| --- | --- | --- |
| `cobconfig_error_report` | HRRTRHRTCF04 | FALSE: wrong lines after it are left out |
| `command_line_accept` | HRRTRHRTCF0R | TRUE: the first ACCEPT behaves as ACCEPT FROM COMMAND-LINE, and the first READ of a line sequential file on the standard input gets the command line; those after it read the input (Passing the Command Line, Micro Focus COBOL for UNIX, MPE/iX 5.0). What the pages do not agree on is refused: an ACCEPT of another program, or a READ, after an ACCEPT took it; an ACCEPT, or a READ of another file or opening, after a READ took it; a first ACCEPT into an item which is not alphanumeric; a first READ of a file which is not line sequential |
| `current_year`, `current_month`, `current_day` | HRRTRHRTCF0V, HRRTRHRTCF0U, HRRTRHRTCF0T | the date which `ACCEPT` and the functions get; the others stay those of the computer |
| `current_hour`, `current_minute`, `current_second` | HRRTRHRTCF1A, HRRTRHRTCF1B, HRRTRHRTCF1C | the same for the time |
| `datewarp_dynamic`, `timewarp_dynamic` | HRRTRHRTCF1D, HRRTRHRTCF1N | TRUE: the date or the time goes on from what is set, as the clock does |
| `device_name_detection` | HRRTRHRTCF1S | TRUE, the default: names of devices are devices (device names, above); FALSE: they are names of files |
| `environment_mapper` | HRRTRHRTCF06 | the external file mapper, above; Windows only |
| `filename_quote_char`, `filename_escape_char` | HRRTRHRTCF11, HRRTRHRTCF12 | the quote and the escape of file names, above |

A date which is not one, such as `current_day=31` with a month of 30 days, or a date or time set in part
dynamically and in part not, is refused, as the pages do not tell what then.

`mainframe_floating_point` (HRRTRHRTCF1I, FALSE by default, native COBOL only) and the environment variable `MAINFRAME_FLOATING_POINT`, which wins over it ("環境変数の設定はチューナーの設定よりも優先されます"; HCOMCMFLTPRUNNING), choose the format of COMP-1 and COMP-2: `true` the hexadecimal format of IBM, any other value IEEE ("「true」以外に設定した場合は、「false」に設定した場合と同じ効果があります", HCOMCMFLTPS006, HCOMCMFLTPS007; cyaenv of Server Express 4.0 SP2).

- Taken: the tuner FALSE, and a variable other than `true`, as IEEE is what the rules of Micro Focus give (NONATIVE-FLOATING-POINT, the default, HRCDRHCDIRBD).
- A `setenv` in the configuration file wins over the environment.
- Not refused when every program of the run was compiled with `NATIVE-FLOATING-POINT`, which makes them IEEE whatever the variable and the tuner say (HRCDRHCDIRBD, HCOMCMFLTPS002, HCOMCMFLTPS007). If one program of the run lacks it, the run is refused as below.
- Refused when the run starts: the hexadecimal format, from the variable `true`, or from the tuner TRUE when the variable is not set. The pages give its range (HCOMCMFLTPS010) and say that the results are "IBMメインフレームと互換性のある" (cyaenv), but they do not tell how the run computes with it, nor what DISPLAY shows of such an item; here the format is fixed when the program is lowered.
- Refused: `TRUE`, `True` and other spellings of `true`, as the pages do not tell whether they count as `true`.
- In JVM COBOL the directive MAINFRAME-FLOATING-POINT chooses the format instead (GUID-1A961A27).

Checked on 2026-12-19: HRRTRHRTCF1I, HRCDRHCDIRBD, GUID-1A961A27, HRENRHENVV01, BKCYCYAENV, HCOMCMFLPT, HCOMCMFLTPUSING, HCOMCMFLTPS002, HCOMCMFLTPRUNNING, HCOMCMFLTPEVAR, HCOMCMFLTPS005 to HCOMCMFLTPS008, HCOMCMFLTPS010 (Enterprise Developer 11.0) and cyaenv of Server Express 4.0 SP2.

Each of the other 38 tuners was decided
by its page (2026-12-19). Those which by their pages change only the speed, the memory, what is traced, logged or
dumped, a debugger, or what is outside the program take any value which their pages allow, and a value which their
syntax does not allow stops the run with COBRT079:

| Tuners | Pages | Why nothing that the run gives changes |
| --- | --- | --- |
| `default_cancel_mode`, `subsystem_cancel_mode` | HRRTRHRTCF0Y, GUID-F8CFC95F | "プログラムの動作については、論理キャンセルでも物理キャンセルでも変わりはありません" |
| `dynamic_dictionary_limit`, `memory_free_check_size`, `memory_strategy`, `shared_memory_segment_size` (from 8192) | HRRTRHRTCF10, HRRTRHRTCF0N, HRRTRHRTCF0O, HRRTRHRTCF18 | memory, and checks of memory which a program here cannot damage; `memory_strategy` takes only the combinations which its page allows |
| `core_filename`, `stackdump_on_error`, `stackdump_filename`, `debug_on_error`, `debugger_command`, `profile_behavior`, `mfpm_logging(option)`, `os_error_log` | HRRTRHRTCF1U, GUID-01F265AD, GUID-416FFB20, HRRTRHRTCF0W, HRRTRHRTCF0X, HRRTRHRTCF16, HRRTRHRTCF1L, HRRTRHRTCF1R | dumps, a debugger, the profiler, traces and the event log of Windows |
| `signal_regime(sig)`, `signal_regime=1`, `reduce_java_signals`, `putenv_interface`, `no_mfredir`, `remote_64bit_access` | HRRTRHRTCF0J, GUID-CB638058, GUID-9725BA66, HRRTRHRTCF1Q, GUID-ECF9AC56 | signals from outside, the options of the JVM, the function which sets the environment, the search for _MFREDIR, remote file systems |
| `lock_mode`, `printer_redirection` | HRRTRHRTCF0C, HRRTRHRTCF0E | how locks are put in the files for other processes, only with FILEMAXSIZE=4; whether printed lines go through the spooler of Windows |
| `keisen_white`, `dbcs_text_enable_clip` | GUID-16C13212, GUID-348A29A9 | colours and pixels in a GUI window of Windows |
| `mfpm_access_cancelled_data`, `mfpm_external_data31`, `entry_point_mapper_alias_exists_error`, `entry_point_mapper_search_order` | HRRTRHRTCF1J, HRRTRHRTCF1K, HRRTRHRTCF1P, HRRTRHRTCF1F | they count only for AMODE programs, which the directive AMODE makes and which are refused, or with the entry point mapper, which is refused below |

`core_on_error` takes 0 and 3, and 131 on Windows: at 1, 2, 129 and 130 the process ends after the core file
without the files being closed, which "データ ファイルが破損されることがあります" says can damage them, without
telling how; 129 to 131 are only for Windows (HRRTRHRTCF0M). These are taken only with their defaults:

| Tuner | Page | Why another value is refused |
| --- | --- | --- |
| `acu_library` | GUID-DD639017 | what aculibs then gives F-ERRNO and the other external items comes from filesys.def and the file system, which no page lists |
| `ansi_input_mode` | HRRTRHRTCF03 | which characters the ANSI and OEM sets have depends on the code pages of Windows, which the page does not name |
| `arguments_are_initial` | HRRTRHRTCF0P | it tells apart a run by a trigger (`run`, `cobrun`) and one by an executable, and a run here is neither |
| `command_line_linkage` | HRRTRHRTCF05 | it works only in a linked executable; the directive COMMAND-LINE-LINKAGE is done. Its default is FALSE on Windows and TRUE on UNIX, so it is refused where the platform is not known |
| `entry_point_mapper` | HRRTRHRTCF1E | the page does not tell where the names which it maps come from |
| `error_on_duplicate_entry_point` | HRRTRHRTCF1T | RTS 119 comes when a program is loaded, and the page does not tell when that is |
| `intra_process_record_locking` | HRRTRHRTCF0S | FALSE leaves the sharing and locks of a file open twice in the process to the operating system, which the page does not tell of |
| `screen_cols`, `screen_lines` | HRRTRHRTCF0F, HRRTRHRTCF0G | the screen is the terminal's or that of the description of the input; the pages do not tell what 0 is or what happens when the console cannot have that size. Any value is refused, as the default is not one which can be written |
| `strict_file_locking` | GUID-0DC41FD2 | the earlier locking and sharing which FALSE gives back are not told of |

The configuration is for native COBOL; JVM COBOL reads COBCONFIGJVM, a Java properties
file whose keys no page lists (HRRTRHRTCF01), so Java refuses the run when COBCONFIGJVM is set. The tests
`tuners_of_the_configuration_file`, `where_the_file_is` and `date_and_time_of_the_configuration` of
`cobaltite-runtime`, `run_time_configuration` of `cobaltite-interp` and `configuration_of_jvm_cobol` of
`cobaltite-java` pin it; the native code does the same as
the interpreter.

### What can be executed

| | State |
| --- | --- |
| `MOVE`, `INITIALIZE`, `SET` | ✔ `INITIALIZE REPLACING` with an item after `BY` not for a group with `OCCURS DEPENDING ON` |
| `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE`, `COMPUTE` with `ROUNDED`, `ON SIZE ERROR` | ✔ for Micro Focus (and RM/COBOL), a size error without `ON SIZE ERROR` whose value the manual leaves undefined ends the program; `HOSTARITHMETIC`, `TRUNC` and items which hold their bytes are executed as their pages say ([semantic-rules.md](semantic-rules.md#micro-focus)) |
| `IF`, `EVALUATE`, `PERFORM`, `GO TO`, `EXIT`, `CONTINUE`, `STOP RUN`, `STOP` with a literal, `GOBACK` | ✔ |
| `CORRESPONDING` for `MOVE`, `ADD` and `SUBTRACT` | ✔ not if one of the items has a name which is there more than once, nor if one of the moves is not permitted |
| `ALTER` | ✔ not of a `GO TO` with `DEPENDING ON`, which cobc 3.2 allows. For IBM and the standard, sections from 50 are as at first each time control comes from a section with another number, except when it comes back from a `PERFORM` in them. For GnuCOBOL they stay as they were |
| `STRING`, `UNSTRING`, `INSPECT` | ✔ |
| `SEARCH`, `SEARCH ALL` | ✔ not with a `WHEN` without statements, nor `VARYING` the item with the number of occurrences |
| `DISPLAY` | ✔ for Micro Focus not of `COMP-3` with a sign, `SIGN LEADING` which is not separate, nor `COMP-X` |
| `CALL`, `CANCEL`, nested programs, `LOCAL-STORAGE` | ✔ between the given sources, others as described by `--input` |
| Parameters of the first program | ✔ as described by `--input`, also as `PARM` |
| `ENTRY` of Micro Focus | ◐ with the name alone, in an outermost program, after the program itself was called; not with `USING`, nor when control comes to it from the statement before it, see [mfunit.md](mfunit.md#entry) |
| `BY VALUE` and `RETURNING` in `CALL` and in the header of the `PROCEDURE DIVISION`, `OMITTED` | ◐ see [below](#by-value-and-returning) |
| Sequential and `LINE SEQUENTIAL` files, records of different lengths, `FILE STATUS` | ✔ for Micro Focus with the headers which its manual describes, but without the time when the file was made. Short records take 8 bytes with their header, as we read it |
| Indexed files, with alternate keys | ✔ kept as sequential files; those of other products are not read |
| Relative files | ✔ kept as GnuCOBOL does it |
| `SORT` and `MERGE` for files, `RELEASE`, `RETURN` | ✔ |
| `SORT` for tables | ✔ |
| `SORT-RETURN` | ✔ for IBM not with 16 in it where the manual does not tell what happens |
| `COLLATING SEQUENCE` of the program, `SORT` and `MERGE` | ✔ not `EBCDIC`, and not for indexed files |
| `LINAGE`, `LINAGE-COUNTER`, `WRITE` with `END-OF-PAGE` | ✔ not for `EXTERNAL` files, nor can such a file be read, or the program change `LINAGE-COUNTER` |
| `RECORD CONTAINS`, also with other lengths than the records have | ✔ |
| `RECORD DELIMITER`, `PADDING CHARACTER`, `VALUE OF`, `LABEL RECORDS` | ✔ |
| `CODE-SET` | ✔ only for an alphabet with the characters of ASCII |
| `SAME RECORD AREA` | ✔ |
| `CLOSE` with `LOCK`, `REEL`, `UNIT` and `NO REWIND`, `OPEN` with `NO REWIND` | ✔ there are no tapes, so `REEL` and `UNIT` leave the file open, and the `FILE STATUS` is 07 |
| `OPTIONAL` files | ✔ |
| Switches: `UPSI-0` to `UPSI-7`, for GnuCOBOL also `SWITCH-0` to `SWITCH-36` | ✔ at first off, or as told by `--switches` or `--input` |
| Names for devices in `SPECIAL-NAMES`, for `DISPLAY`, `ACCEPT` and `ADVANCING` | ✔ not `SYSPUNCH`. With `ADVANCING`, IBM has only `C01` for the next page and `CSP` for the same line here, as the others depend on the printer; for GnuCOBOL all of them go to the next page; for Micro Focus `C01` to `C12`, `S01` to `S05` and `CSP` act as `AFTER ADVANCING 1 LINE` |
| Concatenation expressions (`&`) | ◐ of literals and constants of level 78, for Micro Focus and GnuCOBOL: one literal with their values one after the other, with a figurative constant as one character of the class of the others; not of alphanumeric and national literals together, of numbers, or with a figurative constant with `ALL`, and for Micro Focus not with more than 160 characters (HRLHLHCLANU014F006; cobc 3.2 takes more, also with `-std=mf`). Those with other operands are of managed COBOL, and refused with the reason: it converts an operand which is no string by `ToString` or `toString` (GUID-CF8F85BD of Visual COBOL 8.0, the only version which says so), and what that gives for a `PIC X` item, with or without its trailing spaces, or for a number, no Language Reference of Visual COBOL or Enterprise Developer 3.0 to 11.0 tells; the older ones have only literals. These are parsed, and their names checked |
| `CLASS` in `SPECIAL-NAMES` | ✔ characters are those of ASCII, and so are their numbers |
| `NUMERIC SIGN` in `SPECIAL-NAMES` | ✔ for the items without a `SIGN` clause, of their own or of a group they are in. cobc 3.2 takes only `TRAILING SEPARATE`; the others are not refused for GnuCOBOL |
| `READ PREVIOUS` | ✔ only for the indexed files of GnuCOBOL, see above |
| `LOCK MODE`, `SHARING`, `UNLOCK` and the phrases for locks | ◐ only for GnuCOBOL, and `UNLOCK` (and `LOCKING` with `MS`) for Micro Focus; other programs are not kept out, see above |
| Debugging lines, `USE FOR DEBUGGING`, `DEBUG-ITEM` | ✔ for IBM only for procedures, as in its manual. For GnuCOBOL and the standard also for items and files, but not where cobc leaves out an item: what `STRING`, `UNSTRING`, `INSPECT`, `ACCEPT`, `CALL`, `INTO` and `ADD` or `SUBTRACT CORRESPONDING` change, unless it is `ALL REFERENCES`; and with that in `INTO`, `FROM`, `RELEASE`, the keys of `SORT`, and the phrases of `PERFORM` other than `UNTIL`. Nor for a part of an item, nor in other declaratives |
| Declaratives for errors of files: `USE AFTER ERROR` | ✔ not for the files of `USING` and `GIVING` |
| Reports: `REPORT SECTION`, `INITIATE`, `GENERATE`, `TERMINATE`, `SUPPRESS`, `USE BEFORE REPORTING` | ✔ those of COBOL 85, not `CODE`, `GLOBAL` and what later standards have, such as `PRESENT WHEN`, `OCCURS`, several columns and expressions for `SOURCE`. The program cannot change `LINE-COUNTER`. For GnuCOBOL less, see above |
| Other declaratives, `GO TO` out of one | ✘ |
| `ACCEPT` from the standard input, the date and the time | ✔ also as described by `--input`. For IBM and the standard an item with more than 80 characters gets several lines, as records of 80 characters, except `FROM CONSOLE` |
| `ACCEPT` and `DISPLAY` for the screen, `SCREEN SECTION` | ◐ for Micro Focus, with the window syntax of ACUCOBOL-GT, and for GnuCOBOL, see [Micro Focus](#the-screen-of-micro-focus) and [GnuCOBOL](#the-screen-of-gnucobol) |
| `ACCEPT` and `DISPLAY` for the command line and the environment | ✔ for GnuCOBOL and Micro Focus, see [above](#the-command-line-and-the-environment) |
| The communication module: `CD`, `RECEIVE`, `SEND`, `ENABLE`, `DISABLE`, `PURGE`, `ACCEPT MESSAGE COUNT` | ✔ for the COBOL 85 standard, and in the same way for GnuCOBOL, as cobc 3.2 does nothing for them; ✔ for Micro Focus up to level 12, the parts of 1985 with `COMS85`; ✘ for IBM, which does not have it; ✘ for Hitachi (its `CD` is the data communication function of OpenTP1, 3021-3-605-60 ch. 8) and Fujitsu (B1WD-3304-05ENZ0 ch. 2), which do not have it either. See [communication.md](communication.md) |
| All intrinsic functions of COBOL 85 | ✔ |
| `ABS`, `BIT-OF`, `BIT-TO-CHAR`, `BYTE-LENGTH`, `COMBINED-DATETIME`, `CONCATENATE`, `DATE-TO-YYYYMMDD`, `DAY-TO-YYYYDDD`, `DISPLAY-OF`, `E`, `EXP`, `EXP10`, `FORMATTED-CURRENT-DATE`, `FORMATTED-DATE`, `FORMATTED-DATETIME`, `FORMATTED-TIME`, `FRACTION-PART`, `HEX-OF`, `HEX-TO-CHAR`, `HIGHEST-ALGEBRAIC`, `INTEGER-OF-FORMATTED-DATE`, `LOWEST-ALGEBRAIC`, `NATIONAL-OF`, `NUMVAL-F`, `PI`, `SECONDS-FROM-FORMATTED-TIME`, `SECONDS-PAST-MIDNIGHT`, `SIGN`, `STORED-CHAR-LENGTH`, `SUBSTITUTE`, `SUBSTITUTE-CASE`, `TEST-DATE-YYYYMMDD`, `TEST-DAY-YYYYDDD`, `TEST-FORMATTED-DATETIME`, `TEST-NUMVAL`, `TEST-NUMVAL-C`, `TEST-NUMVAL-F`, `TRIM`, `YEAR-TO-YYYY` | ✔ for dates, times and digits which are not valid the program ends with an error, where GnuCOBOL gives spaces or 0 |
| The subscript `ALL` for functions with any number of arguments, such as `SUM(T(ALL))` | ✔ also with `--dialect GC`, though cobc 3.2 does not have it |
| `DISPLAY` of a function which gives a number | ✔ for GnuCOBOL; the manual of IBM does not have it |
| Other intrinsic functions | ✘ |
| `DISPLAY`, `COMP`, `COMP-3`, `COMP-5` and edited items | ✔ |
| `BINARY (n)`, `COMP-5 (n)` and the like of Micro Focus, with n bytes | ◐ where the bytes hold every value of the picture, as any other binary item; with fewer bytes no page tells what happens to a number which does not fit (HRLHLHPDF40Q) |
| Level 78 constants of Micro Focus with expressions | ◐ integers, `LENGTH OF` and `SIZE OF` an item without `OCCURS` or a literal, and `NEXT` and `START OF` an item in the `LINKAGE SECTION` or in an `EXTERNAL` record, where they count from its level 01 item (HRLHLHPDF40R, HRLHLHEXAM0B). Elsewhere they count from the start of the `DATA DIVISION`, and where its records lie is not told, so only the difference of two such offsets in one record is worked out, as `NEXT - START OF R` (a record is laid out all the same; `widget.cbl` of Personal COBOL 1.1); nor is it told whether `LENGTH OF` an item with `OCCURS` is that of one occurrence. These, and `DATE-COMPILED`, are refused |
| `COMP-1`, `COMP-2` | ✔, but not where a function needs an integer, nor with `REMAINDER`, nor with `ROUNDED` for GnuCOBOL |
| National items, `PIC N` | ◐ only for IBM, see [above](#executing-programs); for Micro Focus refused with the reason, see [there](#national-and-dbcs-items-of-micro-focus); other dialects refused with the option they need or because they have none, see [there](#national-and-dbcs-items-of-other-dialects) |
| DBCS items, `PIC G` | ◐ for IBM only what does not depend on their code page; for Micro Focus with the directive `DBCS`, in the code page of the source (Shift_JIS or EUC-JP), with the refusals listed [there](#national-and-dbcs-items-of-micro-focus) |
| `PIC U` | ✘ refused with the pages of its three forms (IBM: always UTF-8, see [there](#national-and-dbcs-items-of-other-dialects)); Micro Focus from 6.0 (level 21) with its pages, below that as not in the version, see [there](#utf-8-items-of-micro-focus) |
| `DYNAMIC LENGTH`, for `PIC X` and `PIC U` | ✘ refused in every dialect, with the page: the length of such an item varies at run time, from zero to its `LIMIT`, and so does that of a group which holds one (IBM: Enterprise COBOL 6.4 Language Reference, pp. 177, 195–196; Micro Focus: GUID-281996F7 of Visual COBOL 7.0 to 12.0; Hitachi: COBOL2002 言語 拡張仕様編 3021-3-605-60, 22.5.1, p. 435; others: ISO/IEC 1989:2014, 13.18.19). They have no layout, and `check` reports `check.layout.length`. Until T0347 they were laid out and executed as fixed items of their picture. cobc 3.2 has no such clause (a syntax error with every `-std`). Test: `crates/cobaltite-interp/tests/dynamic_length.rs` |
| Pointers, `ADDRESS OF`, `ALLOCATE`, `FREE`, `BASED` | ◐ see [above](#pointers) |
| `OCCURS DEPENDING ON` at the end of a group | ✔ |
| `OCCURS DEPENDING ON` with something after it or within a table | ✔ for IBM: what is after it moves with the number of occurrences, and occurrences are as long as what is in them. With `-std=ibm` of GnuCOBOL only with something after it, and not with `REDEFINES` in the record, as cobc 3.2 does not find the items then. Not for the others: cobc refuses it with `-std=default`, and is not consistent with `-std=mf`. Not where the record also has `SYNCHRONIZED` binary items, nor in `RENAMES`, as keys of a file, in reports, or with the subscript `ALL`. `INITIALIZE` of such items is an error for IBM |
| `GLOBAL` data, files and declaratives | ✔ |
| `EXTERNAL` data | ✔ for IBM not with a `VALUE` |
| `EXTERNAL` files | ✔ if all programs describe them in the same way, and the items with their names, keys and lengths are `EXTERNAL` as well |
| `EXEC SQL`, also `PREPARE`, `EXECUTE` and cursors | ◐ only with `--input`, which has [what it gives](input.md#sql) |
| `FETCH` of several rows or not of the next one, `INSERT`, `UPDATE`, `DELETE` of several rows, tables as host variables | ◐ [with `--input`](input.md#several-rows-and-not-the-next-one) |
| `DESCRIBE`, `PREPARE ... INTO` | ◐ for the `SQLDA` of Db2, without `INPUT` and labels |
| `OPEN`, `FETCH`, `EXECUTE` with a descriptor | ◐ for the `SQLDA` of Db2 with pointers, with the `SQLTYPE` 448, 452, 456, 480, 484, 492, 496, 500 and 504; host-variable arrays for a rowset of `FETCH` and for `EXECUTE` with `FOR n ROWS`. Compiled programs refuse 480 of IBM, which is hexadecimal |
| Result sets of procedures | ✘ |
| `EXEC CICS` | ◐ only with `--input`; the [common commands](cics.md#commands). Tasks which `START` starts are executed one after the other, in an order which is Cobaltite's own, as the API reference leaves it to CICS. Commands for files and queues with `SYSID` of a remote system of the description are shipped to its files and queues; `START` there is only written; `LINK` and `CANCEL` there are refused ([function shipping](cics.md#function-shipping)). Containers take code pages by IANA name or CCSID and `CONVERTST(NOCONVERT)`; data whose CCSID would change is refused, except between the UTF-16 CCSIDs 1200, 1201 and 1202 ([conversion of containers](cics.md#conversion-of-containers)). With `CHARSET"EBCDIC"` only the commands whose characters are names and texts which CICS sets run, with the EIB in EBCDIC, and `LINK` and `XCTL` to programs which only the description tells of, whose values are put converted to EBCDIC; the rest is refused ([CHARSET"EBCDIC"](cics.md#charsetebcdic)) |
| `EXEC DLI`, `CALL 'CBLTDLI'`, `CALL 'AIBTDLI'` | ◐ only with `--input`, which has the PCBs, the databases and the messages; the [common calls and commands](dli.md#calls-and-commands) |
| `JSON GENERATE`, `XML GENERATE` | ◐ for IBM, Micro Focus and GnuCOBOL, see [XML and JSON](#xml-and-json) |
| `JSON PARSE`, `XML PARSE` | ◐ for IBM and Micro Focus; cobc 3.2 does not have them |
| Object-oriented COBOL: classes, methods, `INVOKE`, object references | ◐ for IBM, of classes written in COBOL, see [above](#object-oriented-cobol-of-ibm); for Micro Focus, of classes written in COBOL and their class extensions, with Base, Behavior and some of CharacterArray, ByteArray, Dictionary, IdentityDictionary, SystemDictionary, SymbolTable, CobolComp5Association, Bag, Array, OrderedCollection, SortedCollection, ValueSet, IdentitySet, COBOLComp5, SignedCobolComp5, cobolcompx, cobolpicx, CobolPicX32, PicXToObject, Callback, entryCallback, ExceptionManager, Filename and event of the class library, by Server Express 2.0, see [above](#object-oriented-cobol-of-micro-focus) |
| `RECURSIVE` | ✔ for IBM, but not with pointers. For Micro Focus a program with a `LOCAL-STORAGE SECTION` is recursive, and so are the programs in it; one with `RECURSIVE` and without that section is refused, as the manual tells both that it is recursive and that only a program with a `LOCAL-STORAGE SECTION` can be called again (HRLHLHPDFX02, HRLHLHPDF306) |

## Translating to Java

`cobaltite java` makes a class of each program, for Java 17 or later, and refuses a
program with anything which is not supported. It follows the rules of
`--dialect IBM`, and nearly all of those of `--dialect GC`, `--dialect ISO:1985` and `--dialect MF`. A program which needs another one
is refused with the name of the rule, such as `run.arithmetic = "limited-31"`: see
[todo.md](todo.md#translating-to-java).

For Micro Focus these are also:

- Data without a `VALUE`, which has spaces, arithmetic with 40 digits, its `DISPLAY` of numbers, and
  `COMP-5` and `COMP-X`, also `BINARY(n)` and `COMP-5(n)`, which keep the last bytes of a number with its sign.
- Its files: records of different lengths with their headers, and `LINE SEQUENTIAL`.
- Constants of level 78, `TYPEDEF`, `FDCLEAR`, `DECLARE`, parameterized sections and pointers are translated too; a parameter `BY REFERENCE` of a section
  is the storage of its argument, also when the section uses that by its own name or gets the same record twice.
- Recursive programs are translated as well.
- `COMP-1` and `COMP-2` of Micro Focus are
  translated as far as `cobaltite run` executes them: moved, shown with an exponent and in groups, while computing and
  comparing with them is refused by both.
- Under the directive `NCHAR`, items of class NCHAR (`PIC N`, `USAGE NCHAR` or `JAPANESE`) are refused, as the Java runtime has no
  DBCS items; `cobaltite run` executes them (HRLHLHEDBC0O, HRLHLHEDBC0Y). Without it, items in `USAGE NCHAR` or `JAPANESE` in a group used as a whole are its bytes, as `cobaltite run` refuses all else with them.

| | State |
| --- | --- |
| `MOVE`, `INITIALIZE`, `SET`, arithmetic with `ROUNDED` and `ON SIZE ERROR` | ◐ exponents only as integer literals from 1 to 100, for IBM also from -100 to -1, and any in floating point. For GnuCOBOL any exponent, for Micro Focus any integer. For Micro Focus a size error without `ON SIZE ERROR` whose value is undefined ends the program, as in `run` ([semantic-rules.md](semantic-rules.md#micro-focus)) |
| `IF`, `EVALUATE`, `PERFORM`, `GO TO`, `EXIT`, `STOP RUN`, `STOP` with a literal, `DISPLAY`, `SEARCH` | ✔ `STOP` with a literal as SC27-8713-03, p. 457 has it; refused in a run which uses the screen |
| `PROGRAM COLLATING SEQUENCE`, `COLLATING SEQUENCE` of `SORT` and `MERGE` | ✔ for comparisons of characters, keys, `MAX`, `MIN`, `ORD-MAX`, `ORD-MIN`, and `ORD` and `CHAR` where the rules of the dialect say so |
| `DISPLAY`, `COMP`, `COMP-3`, `COMP-5` and edited items, tables, pictures with `P`; `COMP-6` (two digits in each byte, no sign) and items with a digit in each byte (`COMP-2` with `COMP2"DECIMAL"`) | ✔ not `ROUNDED` into an edited item with `P` |
| `COMP-1`, `COMP-2` | ◐ for IBM, also with floating-point literals, no division in fixed point together with a function in floating point and `ON SIZE ERROR`; with `ARITH(EXTEND)` only where it computes as `ARITH(COMPAT)` (SC27-8714-03, p. 800) |
| `REDEFINES`, `RENAMES`, `IS NUMERIC` | ✔ |
| Data without a `VALUE` | ✔ starts with the bytes it has with `cobaltite run`, such as `LOW-VALUES` for IBM. A `DISPLAY` or `COMP-3` number whose bytes are not a number is in a `Cobol.Area` only where it may be used before it is set |
| Groups used as a whole | ✔ numbers keep the characters which are put into their group, as with `cobaltite run`. Not yet for a record which a nested program reads, and for groups which `CALL` sets: there spaces in a number become zeros, and anything else which is not a number ends the program |
| `CALL`, `CANCEL`, `LINKAGE SECTION`, `LOCAL-STORAGE SECTION` | ◐ for the programs given together. A program which is recursive (`RECURSIVE`, for Micro Focus also a `LOCAL-STORAGE SECTION`) can be called again before it came back, also through others, also with programs in it, parameterized sections and `DECLARE`, but not one which uses pointers or has parameters `BY REFERENCE` of sections, as the interpreter refuses that; others are refused if they can be |
| Pointers, `ADDRESS OF`, `SET ADDRESS OF` | ◐ a pointer is a number, the address which `cobaltite run` gives, so the same addresses are shown ²⁸ |
| `BY VALUE`, `RETURNING` | ◐ items need the same description as the parameters. For GnuCOBOL not `RETURNING` with an item. `OMITTED` ✘ |
| `ENTRY` of Micro Focus | ◐ as `cobaltite run` has it ([mfunit.md](mfunit.md#entry)), also with `CALL` of a name in an item; a `CANCEL` makes a new object, whose entry points wait for the next `CALL` of the program. Refused besides: `ENTRY` in a block of statements in another statement, as in an `IF` without its end, which HRLHLHPDF902 does not allow when translating to JVM COBOL; `NEXT SENTENCE` before an `ENTRY` of the same sentence; a `CALL` of an entry point of a program which can be running then, or which has items after `USING` in its header |
| Names of programs, entry points, methods and files in the encoding of the source (Shift_JIS, EUC-JP) | ◐ as `cobaltite run` reads them (HRLHLHPDF902, HRLHLHOOXT07, BKFHFHNAMEU002): a literal when the program is translated, refused if its bytes are no character; an item when it runs, by a decoder of the WHATWG encoding standard in the runtime (`Cobol.nameOf`), the same as that of `cobaltite run` for every sequence of one and two bytes (`names_in_source_encoding`). Only UTF-8, Shift_JIS, EUC-JP, ISO-8859-1 and US-ASCII; another encoding is refused where a name is read when the program runs. On UNIX a file name beyond ASCII goes to the file system as the bytes of the program; Java gives it characters in the encoding of file names of the JVM (`sun.jnu.encoding`), so it refuses such a name where those bytes differ, as for a Shift_JIS program on a JVM in UTF-8; it checks the parts which go to the file system after the filename mapping, so a Japanese element which `dd_` maps to a path of ASCII is opened. A name with a character of more than one code (X'ED40' and X'FA5C' of Shift_JIS are both U+7E8A) is refused where the interpreter uses the bytes: a variable which the program sets, a part of a file name, a variable of the system looked up on UNIX. So are the names which the class library takes in data ("respondsTo" clbeha0m, "implements" clbeha0b, a Callback clcalb06, an entryCallback clentr09, a SortedCollection), and the names and values of environment variables which the program sets (`DISPLAY UPON ENVIRONMENT-NAME` and `ENVIRONMENT-VALUE`, HRLHLHPDF80D; `SET ENVIRONMENT` of GnuCOBOL), which the filename mapping reads before those of the system (BKFHFHNAMEU002), and the names of signals, sockets and methods of the component framework (clbase0a); `getMessage` of a Callback gives back the bytes of the program (clentr06). The programs of `run_time_names_*` of the interpreter run in both and are compared (`check_groups`). Not yet: `ACCEPT` from the arguments, the command line and environment variables, and `DISPLAY UPON ARGUMENT-NUMBER` and `COMMAND-LINE` |
| Nested programs, with `COMMON` and `GLOBAL` | ✔ |
| Classes, methods, `INVOKE`, object references | ◐ for Micro Focus, of classes written in COBOL ²⁹. For IBM ✘: its classes are Java classes on z/OS, and Java code for them would have to fit those, see [Translating to Java](java.md) |
| `SEQUENTIAL` and `LINE SEQUENTIAL` files, also with several record layouts | ✔ |
| `OPTIONAL` files | ✔ with the statuses of the interpreter, also for missing directories |
| Debugging lines of programs `WITH DEBUGGING MODE` | ✔ |
| `USE FOR DEBUGGING` | ◐ left out, as by `cobaltite run` without `--debugging`: there is no switch for debugging in Java |
| `INDEXED` and `RELATIVE` files | ✔ the same files as with `cobaltite run`; `READ PREVIOUS` and `UNLOCK` for GnuCOBOL |
| `SORT` and `MERGE` for files, `RELEASE`, `RETURN` | ✔ |
| `RECORD VARYING ... DEPENDING ON` | ✔ |
| `RECORD CONTAINS` with another length than the records have | ✔ as with `cobaltite run`: the record area is as long as the clause, and where all records have its length, `WRITE` of a shorter one gives the file the rest of the area. Not for `SORT` files, which are refused with it (IBM: SC27-8713-03, pp. 186-187; Micro Focus: HRLHLHPDF40J, HRCDRHCDIR5H) |
| Declaratives for errors of files: `USE AFTER ERROR` | ◐ the same as with `cobaltite run`, also `USE GLOBAL` ones of a program around the one of the file. That one is needed again before it has come to its end is only found while it was performed after an error, not while a `PERFORM` executes it |
| `ALTER` | ✔ as with `cobaltite run`, also in independent segments, which it renews where the rules say so |
| Reports: `INITIATE`, `GENERATE`, `TERMINATE`, `SUPPRESS`, `USE BEFORE REPORTING` | ✔ as with `cobaltite run`, for GnuCOBOL, IBM by COBOL 85, and Micro Focus |
| `CLASS`, `SORT` for tables, `SORT-RETURN`, `RECORD CONTAINS` with another length than the records have in a `SORT` file, the communication module, `SIGN"EBCDIC"` and `CHARSET"EBCDIC"` of Micro Focus | ✘ |
| Switches | ✔ at first as `cobaltite java --switches` tells, which all programs have together in the class `CobolSwitches` |
| `LINAGE`, `LINAGE-COUNTER`, `WRITE` with `END-OF-PAGE` | ✔ the same pages as with `cobaltite run`, but not `LINAGE-COUNTER` of a file of a program around this one |
| `EXTERNAL` data and files | ✔ all programs share them, as with `cobaltite run`. A program which describes an `EXTERNAL` record longer than a program before it fails when it is first called, also if it does not use the record (T0317). An `EXTERNAL` file has to have the same description, `FILE STATUS` or not, and `ADVANCING` or not in all programs which are translated together |
| `JSON` and `XML` statements | ✘ |
| `STRING`, `UNSTRING`, `INSPECT`, `ACCEPT` | ✔ for IBM `ACCEPT` not with more than 80 characters, except `FROM CONSOLE` |
| `ABS`, `BIT-OF`, `BIT-TO-CHAR`, `BYTE-LENGTH`, `CHAR`, `CONCATENATE`, `CURRENT-DATE`, `DATE-OF-INTEGER`, `DATE-TO-YYYYMMDD`, `DAY-OF-INTEGER`, `DAY-TO-YYYYDDD`, `FACTORIAL`, `FRACTION-PART`, `HEX-OF`, `HEX-TO-CHAR`, `INTEGER`, `INTEGER-OF-DATE`, `INTEGER-OF-DAY`, `INTEGER-PART`, `LENGTH`, `LOWER-CASE`, `MAX`, `MIN`, `MOD`, `NUMVAL`, `NUMVAL-C`, `ORD`, `ORD-MAX`, `ORD-MIN`, `RANGE`, `REM`, `REVERSE`, `SECONDS-PAST-MIDNIGHT`, `SIGN`, `SUBSTITUTE`, `SUBSTITUTE-CASE`, `SUM`, `TEST-DATE-YYYYMMDD`, `TEST-DAY-YYYYDDD`, `TRIM`, `UPPER-CASE`, `YEAR-TO-YYYY` | ◐ `ORD` only of a single character, no reference modification of the result of `TRIM` and `SUBSTITUTE`, and not with national characters or the subscript `ALL` for those of characters |
| `ACOS`, `ANNUITY`, `ASIN`, `ATAN`, `COS`, `EXP`, `EXP10`, `LOG`, `LOG10`, `MEAN`, `MEDIAN`, `MIDRANGE`, `PI`, `PRESENT-VALUE`, `SIN`, `SQRT`, `STANDARD-DEVIATION`, `TAN`, `VARIANCE`, `RANDOM`, `NUMVAL-F` | ◐ only for IBM and GnuCOBOL |
| The subscript `ALL` | ✔ in `SUM`, `MAX`, `MIN`, `RANGE`, `ORD-MAX`, `ORD-MIN`, `MEAN`, `MEDIAN`, `MIDRANGE`, `VARIANCE` and `STANDARD-DEVIATION`, and for GnuCOBOL also in `PRESENT-VALUE`, for IBM also in floating point and with arguments which are computed |
| `DISPLAY` of a function which gives a number | ◐ for GnuCOBOL, also with the subscript `ALL`; not of `MEDIAN` of `RANDOM` |
| Other intrinsic functions | ✘ |
| `OCCURS DEPENDING ON` for a group used as a whole | ◐ only if the item has no sign |
| Items after a table with `OCCURS DEPENDING ON`, and tables with one in them | ✘ |
| `EXEC SQL` | ◐ with a description of the input, as `run --input`, without a database: host variables and indicators (`COMP-1` and `COMP-2` too: hexadecimal by the rules of IBM, binary by those of Micro Focus), SQLCA and SQLSTATE, WHENEVER, statements of one row, cursors, dynamic SQL, the SQLDA of Db2 and of Oracle Method 4, the descriptors of ANSI dynamic SQL, the statements of LOBs and BFILEs, the routines of SQLLIB, and most Pro*COBOL and OpenESQL answers; `[database]` of Pro*COBOL through the Oracle JDBC driver (ojdbc11, tested with 23.26.4.0.0 and Oracle Database Free 23.26.4), with what the driver does otherwise than OCI refused ([java.md](java.md#a-database-through-jdbc)); DATE, RAW, BINARY_FLOAT and BINARY_DOUBLE, also of cursor variables, as the texts which the database makes, as in `run` (T0344); at a database of the character set of NLS_LANG the bytes of host variables go as they are (as an oracle.sql.CHAR, T0292) and texts of CHAR data come as they are (by `getBytes`, T0314, [evidence](evidence.md#jdbc-bytes)) at a database in AL32UTF8; at one in JA16SJIS, where the driver converts them (T0293), texts go as characters but those of host variables whose bytes the characters would not keep, which go as RAWs in UTL_RAW.CAST_TO_VARCHAR2 in SQL statements (T0350; refused in blocks, except in their host tables, in CALL and above 2000 bytes, and a second connection without orai18n.jar, ORA-17056), CHAR and VARCHAR2 columns of queries come as their stored bytes from the server (UTL_RAW.CAST_TO_RAW, T0337; refused there: FOR UPDATE of a join and functions of a WITH), texts of RETURNING and what a block gives back in a host variable or a host table as their bytes too (DUMP, UTL_RAW.CAST_TO_RAW, T0353, T0358), LONG columns and cursor variables through DBMS_SQL (T0357), and what would differ from `run` is refused (T0323): a LONG of more than 32767 bytes, of a scrollable cursor or beside a column of another type than CHAR, VARCHAR2, LONG and NUMBER, CHAR data of a cursor variable beside such a column, a host table which a block uses whole and CALL with a text, which the driver gives only as characters, from which the server drops a first byte of JA16SJIS at the end (GUID-B53EF51C, T0353, T0357), and CLOBs and codes in the text of statements where their bytes would change. Not yet: what `NOT_YET` of `crates/cobaltite-java/tests/sql.rs` lists (bytes of parameters which the description does not have, through a MOVE, the blocks of the interpreter of PL/SQL, and the SQLCA which GEN-SQLCA of OpenESQL adds, which has no items of the program). The rules are a second implementation, pure Java (`CobolSql.java`); the tests shared with the interpreter keep the two the same ([java.md](java.md#exec-sql)) |

²⁸ Pointers in Java:

- Translated: `SET`, `SET UP BY` and `DOWN BY` (for Micro Focus within the record), all comparisons, `DISPLAY`,
  `MOVE` of a pointer, groups with pointers used as a whole, `INITIALIZE`, also `REPLACING DATA-POINTER`, `CALL`
  with pointers, records of the `LINKAGE SECTION` and of files.
- Parameters whose address the program uses, which are then where the argument is, also when the program which
  calls only passes on its own parameter, copies `BY CONTENT` and `BY VALUE` for them, which have storage of their
  own until the call ends.
- Parameters of parameterized sections, `BY REFERENCE` where the argument is and `BY CONTENT` a copy with storage of
  its own for each argument.
- `GIVING ADDRESS OF` of Micro Focus, `ALLOCATE` and `FREE`, and `SET ... TO ENTRY` with `CALL` through the pointer.
- Storage which is gone after `CANCEL`, or for `LOCAL-STORAGE` after the call, ends the program where its address
  is used, as in the interpreter.
- Refused: a record where a pointer says passed on to a parameter whose address is used, as Java does not know
  which storage it is in, and the address of a program in another one.

²⁹ Classes of Micro Focus in Java:

- With Base and Behavior of the class library, the NilObject, CharacterArray, ByteArray, Dictionary,
  IdentityDictionary, SystemDictionary, SymbolTable, Association, CobolComp5Association, Bag, Array,
  OrderedCollection, SortedCollection, ValueSet, IdentitySet, COBOLComp5, SignedCobolComp5, cobolcompx, cobolpicx,
  CobolPicX32, PicXToObject, Callback, entryCallback, Filename and the ExceptionManager with "raiseException" of
  Base, whose sort method, method, program and exception handler the runtime has the code call, as `run` has them.
- A method can invoke itself; the WORKING-STORAGE of a method, which all its invocations share; the
  `PROCEDURE DIVISION` of a class; `WITH DATA`; class extensions, which a `CALL` registers.
- Refused: a group or an area in the WORKING-STORAGE of a method, a group, table or redefinition which a class
  inherits `WITH DATA`, the class WORKING-STORAGE or `PROCEDURE DIVISION` of a class extension, "copy" of an object
  whose data has groups or tables, and two methods of one paragraph whose names differ only in case.
- `ON EXCEPTION` of `INVOKE` is not in the format of Micro Focus, and the IR refuses it.

Two things are not defined in COBOL, and can differ from `cobaltite run`: what is in
an item without `VALUE`, and a `PERFORM` which is executed again before it has
come back. A note tells of the second.

## Compiling programs

`cobaltite compile` makes a native program with LLVM ([native.md](native.md)), which does what
`cobaltite run` does. A program with anything which is not supported yet is refused with its
position.

| | State |
| --- | --- |
| `MOVE`, `INITIALIZE`, arithmetic and `COMPUTE`, with `ROUNDED` and `ON SIZE ERROR` | ✔ by the rules of every dialect which `run` has |
| `IF`, `EVALUATE`, `PERFORM` in all its forms, `GO TO`, `GO TO … DEPENDING ON`, `ALTER`, `EXIT`, `STOP RUN`, `GOBACK` | ✔ |
| Tables, `OCCURS DEPENDING ON`, reference modification, edited items, `COMP`, `COMP-3`, `COMP-5`, `COMP-1`, `COMP-2` | ✔ |
| `DISPLAY`, `ACCEPT` from the standard input, of the date, the day and the time | ✔ |
| `ACCEPT` and `DISPLAY` on the screen, the `SCREEN SECTION`, `CALL X"AF"` | ✔ on the terminal, or with the `keys` of a description of the input |
| `INSPECT`, `STRING`, `UNSTRING`, `CLASS`, `PROGRAM COLLATING SEQUENCE` | ✔ |
| Intrinsic functions | ✔ not `EXCEPTION-STATUS` nor `EXCEPTION-FILE` |
| Switches | ✔ with `compile --switches` |
| `CALL` of a literal or of a name in an alphanumeric item, `CANCEL`, `LINKAGE SECTION`, nested programs, `GLOBAL`, `COMMON`, `INITIAL` | ✔ for the programs compiled together, and those which a description of the input tells about, `BY REFERENCE`, `BY CONTENT`, `BY VALUE`, `OMITTED` and `RETURNING`, `RECURSIVE` and `LOCAL-STORAGE`, and through a pointer to a program |
| `ENTRY` of Micro Focus | ◐ as `run` has it, with the same refusals ([mfunit.md](mfunit.md#entry)) |
| Sequential, line sequential, relative and indexed files: `OPEN`, `CLOSE`, `READ` (next, previous, by a key), `WRITE` with `ADVANCING`, `REWRITE`, `DELETE`, `START`, `UNLOCK` | ✔ also `LINAGE`, records whose length is in an item, declaratives, also `USE GLOBAL` ones of a program around the one of the file, `EXTERNAL` files, files in `INITIAL` programs, and a name, FILE STATUS, RELATIVE KEY or length of records in the `LINKAGE SECTION`, in the `LOCAL-STORAGE SECTION`, moved by `OCCURS DEPENDING ON` or in a record which is where a pointer says, found when they are used, as the interpreter finds them |
| `EXTERNAL` data | ✔ |
| Independent segments, which `ALTER` starts anew where the dialect says so | ✔ |
| Arguments, the command line and the environment (`ACCEPT … FROM ARGUMENT-VALUE`, `ENVIRONMENT` and the like, `SET ENVIRONMENT`) | ✔ the program gets its arguments when it is executed |
| `USE FOR DEBUGGING` | ✔ switched on by `COBALTITE_DEBUGGING=1` when the program is executed, as `run --debugging` does |
| `STOP` with a literal | ✔ |
| `--input` (a description of the input), `--mcs` | ✔ as `COBALTITE_INPUT` and `COBALTITE_MCS` when the program is executed |
| `SORT` and `MERGE` with `USING`, `GIVING`, `INPUT PROCEDURE`, `OUTPUT PROCEDURE`, `RELEASE`, `RETURN`, `SORT-RETURN`; `SORT` of a table | ✔ |
| The report writer | ✔ |
| The communication module | ✔ with the messages of a description of the input, or the system of `COBALTITE_MCS` |
| Pointers, `ADDRESS OF`, `ALLOCATE`, `FREE`, `BASED`, `PROCEDURE-POINTER`, `FUNCTION-POINTER`, `PROGRAM-POINTER`, `SET … TO ENTRY` | ✔ as the interpreter has them, with its addresses |
| `EXEC SQL`, also `PREPARE`, `EXECUTE`, cursors, `DESCRIBE`, an `SQLDA` and `WHENEVER` | ✔ with a description of the input, which has [what it gives](input.md#sql), as `run --input` |
| `EXEC CICS` | ◐ with a description of the input, as `run --input`; `LINK` ends the run as not supported where a program at the new link level has storage which still has a `COMMAREA` or whose address was given (see [native.md](native.md)); the tasks which `START` starts come after the first one, as with `run`; function shipping and the code pages of containers as with `run`. With `CHARSET"EBCDIC"` only the commands whose characters are names and texts which CICS sets run, with the EIB in EBCDIC, and `LINK` and `XCTL` to programs which only the description tells of, whose values are put converted to EBCDIC; the rest is refused ([CHARSET"EBCDIC"](cics.md#charsetebcdic)) |
| DL/I | ◐ `EXEC DLI` with a description of the input, as `run --input`, and the PCBs as the parameters of the first program, and `CALL 'CBLTDLI'` and `CALL 'AIBTDLI'` |
| `JSON GENERATE`, `JSON PARSE`, `XML GENERATE`, `XML PARSE` | ✔ as `run` has them |
| Object-oriented COBOL | ◐ for Micro Focus, of classes written in COBOL, with Base and Behavior of the class library and the NilObject, which `NIL` and a null object reference refer to, CharacterArray, ByteArray, the collections and the classes of intrinsic data, class extensions, the `PROCEDURE DIVISION` of a class and `WITH DATA`, and SortedCollection, Callback, entryCallback, Filename and the ExceptionManager with "raiseException" of Base, whose sort method, method, program and exception handler the runtime calls, as `run` has them; refused when it is executed: an item which is not an object reference after `RETURNING` of "invoke" of a Callback or an entryCallback. For IBM ✘ |

It is tested on Linux and on Windows, see [native.md](native.md#windows). On Linux, of the
COBOL 85 test suite, all 392 programs are compiled by the rules of `IBM`, and 395 of 403 by
those of `GC` and of `ISO:1985`, all but the 8 of the communication module, which need a
description of their input; each gives the report which `cobaltite run` gives.

## What it was compared with

| What | With | Result |
| --- | --- | --- |
| Syntax trees | Koopa in Java, on the COBOL 85 test suite | the same, except for noted corrections |
| Strict mode for `GC` | GnuCOBOL 3.2, on its own test suite | objects to 7 of the programs which it compiles |
| Record layouts for `GC` | GnuCOBOL 3.2, 12,266 items of random records | no differences |
| Where items are used | `cobc -Xref`, 423 programs of the NIST suite | about 97 % of 129,223 references the same; the rest was sampled |
| Executing programs for `GC` | GnuCOBOL 3.2, 179 random programs with arithmetic, strings and `SEARCH` | 39,402 lines of output, no differences; leaves out mistakes of GnuCOBOL, see [fuzz_cobc.rs](../crates/cobaltite-interp/examples/fuzz_cobc.rs) |
| Indexed and relative files, `SORT` and `MERGE` for `GC` | GnuCOBOL 3.2, 8 programs written for it | the same, except for the mistakes named above and what is not defined |
| Executing programs for `IBM` | GnuCOBOL 3.2 with `-std=ibm`, the same kind of programs | the same where the two have the same rules; not compared with a compiler of IBM |
| Executing programs for `ISO:1985`, `IBM` and `GC` | COBOL 85 test suite (NIST), 403, 392 and 403 programs which test themselves | all are executed to the end, with 9,582 tests passed and none failed for `ISO:1985`, 9,435 and none for `IBM`, 9,546 and 35 for `GC`, where GnuCOBOL does otherwise than the standard. For `IBM` 11 more are left out, for modules which it does not have; [details](todo.md#the-cobol-85-test-suite) |
| Translating to Java | `cobaltite run`, 1,300 random programs with arithmetic and `MOVE`, 1,900 with `PERFORM` and `GO TO`, 200 with records, `CALL` and files, 300 with nested programs and shared parameters, 300 with `OCCURS DEPENDING ON`, 300 with records of different lengths; by the rules of `GC` 250 with quotients, 150 with records of different lengths, 100 with files with keys, 8,900 statements with functions which have no exact result (and 8,900 for `IBM`), 500 with extreme values for them, and about 100 each with arithmetic, texts, control flow, records and nested programs | the same; where a `PERFORM` is executed again before it has come back, the same as GnuCOBOL 3.2 |

The messages of the syntax are compared too. "Incomplete parse" is just after the last token which was
matched, as in Koopa, and that can be lines before the text which could not be parsed, such as
the period after the name of a paragraph. The command line therefore adds where that text starts
("The text which could not be parsed starts at 9:5."), and the editor and the language server mark
the error there.

## Platforms

| | Command line | Desktop application |
| --- | --- | --- |
| Windows 11, x64 | ✔ | ✔ |
| Linux | not tried | not tried |
| macOS | not tried | not tried |
