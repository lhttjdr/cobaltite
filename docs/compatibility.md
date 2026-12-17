# Versions and what is supported

English · [简体中文](zh/compatibility.md) · [日本語](ja/compatibility.md)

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
| Enterprise COBOL for z/OS | 3.x, 4.1 | nothing | ◐ | ◐ | ◐ | – | ✘ |
| `IBM` | 4.2 (`IBM:4.2`) | manual | ✔ | ✔ | ✔ | – | ✔ [language reference](https://publibfp.dhe.ibm.com/epubs/pdf/igy3lr50.pdf) |
| | 5.1 (`IBM:5.1`) | lists of changes | ✔ | ✔ | ◐ | – | ✘, only the [migration guide of 6.4](https://publibfp.dhe.ibm.com/epubs/pdf/igy6mg40.pdf) |
| | 5.2, 6.1, 6.2, 6.3 (`IBM:5.2` ...) | reserved words, lists of changes ⁵ | ✔ | ✔ | ◐ | – | ✔ [5.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy5lr20.pdf), [6.1](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr10.pdf), [6.2](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr20.pdf), [6.3](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr30.pdf) |
| | 6.4 (`IBM:6.4`) | manual, in part; lists of changes ⁵ | ✔ | ✔ | ✔ | – | ✔ [language reference](https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr40.pdf) |
| | 6.5 | nothing | ◐ | ◐ | ◐ | – | ✘ |
| ILE COBOL | IBM i 7.3 | manual | ✔ | ✔ | ✘ | – | ✔ [language reference](https://www.ibm.com/docs/en/ssw_ibm_i_73/rzasb/sc092539.pdf) |
| `ILE` | others | nothing | ◐ | ◐ | ✘ | – | ◐ [COBOL/400 of 1994](https://fenix.tecnico.ulisboa.pt/downloadFile/3779575735022/COBOL%20IBM.pdf) |
| OS/VS COBOL, VS COBOL II | | single clauses | ✘ | ✘ | ✘ | – | ✘ |
| **Micro Focus** | | | | | | | |
| Micro Focus COBOL | levels 1 to 9 (`MF:1` to `MF:9`) ⁶ | manual, in part ¹ | ◐ ¹⁷ | ◐ ¹⁸ | ◐ ¹⁹ | – | ✘ none before Object COBOL 4.1 |
| `MF` | Object COBOL 4.1 (`MF:OC4.1`, `MF:10`) | manual, in part ¹ | ◐ ¹⁷ | ✔ ¹⁸ | ✔ ¹⁹ | – | ◐ the Language Reference and other books of Object COBOL 4.1 and 4.1.20: see [reference](../reference/README.md) |
| | Net Express 3.0 (`MF:NE3.0`) | manual, in part ¹ | ◐ ¹⁷ | ✔ ¹⁸ | ✔ ¹⁹ | – | ◐ the Language Reference: see [reference](../reference/README.md) |
| | Net Express 3.1, Server Express 2.0 and 2.2 SP1 (`MF:NE3.1`, `MF:SX2.0`, `MF:SX2.2`, `MF:11`) | manual, in part ¹ | ◐ ¹⁷ | ✔ ¹⁸ | ✔ ¹⁹ | – | ◐ the Language References, and other books of Server Express 1.0 and 2.0: see [reference](../reference/README.md) |
| | Net Express 4.0 (`MF:NE4.0`) | manual, in part ¹ | ◐ ¹⁷ | ✔ ¹⁸ | ✔ ¹⁹ | – | ◐ the Language Reference: see [reference](../reference/README.md) |
| | Server Express 4.0 SP1 (`MF:SX4.0SP1`) | manual, in part ¹ | ◐ ¹⁷ | ✔ ¹⁸ | ✔ ¹⁹ | – | ◐ the table of reserved words: see [reference](../reference/README.md) |
| | Server Express 4.0 SP2 (`MF:SX4.0SP2`) | manual, in part ¹ | ◐ ¹⁷ | ✔ ¹⁸ | ✔ ¹⁹ | – | ◐ the Language Reference (in Japanese), pages of those of Server Express 4.0, 5.0 and 5.1: see [reference](../reference/README.md) |
| | Net Express 5.0 and 5.1, Server Express 5.0 (`MF:NE5.0`, `MF:SX5.0`, `MF:NE5.1`, `MF:12`) | manual, in part ¹ | ◐ ¹⁷ | ✔ ¹⁸ | ✔ ¹⁹ | – | ◐ the Language Reference of 5.0, pages of that of 5.0 WrapPack 3, the reserved words of 5.1 WrapPack 1: see [reference](../reference/README.md) |
| | Net Express 5.1 WrapPack 2 to 6.0 SP1, Visual COBOL R1 (`MF:13` to `MF:15`) | reserved words of later versions, manual, in part ¹ | ◐ ¹⁷ | ◐ ¹⁸ | ◐ ¹⁹ | – | ◐ pages of the Language References of Net Express 6.0, Server Express 6.0 and Studio Enterprise Edition 6.0: see [reference](../reference/README.md) |
| | Enterprise Developer 2.1, Visual COBOL and Enterprise Developer 2.2 (`MF:2.1`, `MF:2.2`, `MF:16`) | reserved words, manual, in part ¹ | ◐ ¹⁷ | ✔ ¹⁸ | ✔ ¹⁹ | – | ◐ the Language Reference of Enterprise Developer 2.1 (426 pages), the reserved words of 2.1 and 2.2 (in Japanese): see [reference](../reference/README.md) |
| | 2.2 Update 1 (`MF:2.2U1`, `MF:17`) | reserved words | ◐ ¹⁷ | ✔ ¹⁸ | ◐ ¹⁹ | – | ◐ the reserved words and `MFLEVEL` (in Japanese): see [reference](../reference/README.md) |
| | 2.2 Update 2 and 2.3 (`MF:2.2U2`, `MF:2.3`, `MF:18`) | reserved words | ◐ ¹⁷ | ✔ ¹⁸ | ◐ ¹⁹ | – | ◐ the reserved words and `MFLEVEL` (in Japanese): see [reference](../reference/README.md) |
| | 3.0 and 4.0 (`MF:3.0`, `MF:4.0`, `MF:19`) | manual ²⁰, reserved words | ◐ ¹⁷ | ✔ ¹⁸ | ✔ ¹⁹ | – | ✔ the Language References, in Japanese: see [reference](../reference/README.md) |
| | 5.0 (`MF:5.0`, `MF:20`) | manual ²⁰, reserved words | ◐ ¹⁷ | ✔ ¹⁸ | ✔ ¹⁹ | – | ✔ the Language References, in Japanese: see [reference](../reference/README.md) |
| | 6.0 and 7.0 (`MF:6.0`, `MF:7.0`, `MF:21`) | manual ²⁰, reserved words | ◐ ¹⁷ | ✔ ¹⁸ | ✔ ¹⁹ | – | ✔ the Language References, in Japanese: see [reference](../reference/README.md) |
| | 8.0 (`MF:8.0`) | manual ²⁰, reserved words | ◐ ¹⁷ | ✔ ¹⁸ | ✔ ¹⁹ | – | ✔ the Language References, in Japanese, of [8.0](https://www.amc.rocketsoftware.co.jp/manuals/VC80/Eclipse/): see [reference](../reference/README.md) |
| | 9.0 (`MF:9.0`, `MF:22`) | manual ²⁰, reserved words | ◐ ¹⁷ | ✔ ¹⁸ | ✔ ¹⁹ | – | ✔ the Language References, in Japanese: see [reference](../reference/README.md) |
| | 10.0 (`MF:10.0`, `MF:23`) | manual ²⁰, reserved words | ◐ ¹⁷ | ✔ ¹⁸ | ✔ ¹⁹ | – | ✔ the Language Reference, in Japanese: see [reference](../reference/README.md) |
| | 11.0 (`MF:11.0`, `MF:24`; `MF`) | manual ²⁰, reserved words | ◐ ¹⁷ | ✔ ¹⁸ | ✔ ¹⁹ | – | ✔ the Language Reference, in Japanese: see [reference](../reference/README.md) |
| | 12.0 (`MF`) | release notes; as 11.0 | ◐ ¹⁷ | ◐ ¹⁸ | ◐ ¹⁹ | – | ◐ [Cumulative Changes 12.0](https://docs-be.rocketsoftware.com/bundle/visualcobol_rn12_120_pdf/raw/resource/enus/visual_cobol_cumulative_changes_sx_to_vc_eclipse_vvc120.pdf) |
| ACUCOBOL-GT | 6 | manual, in part ¹ | ◐ | ✘ | ✘ | – | ✘ |
| `ACU` | 8.1.3 | manual ¹⁰ | ◐ | ✘ | ✘ | – | ◐ [reference manual](http://web.archive.org/web/2022/https://supportline.microfocus.com/documentation/books/acu/813/acugt_reference_manual_v813.pdf), without its appendices |
| | 9.0 to 10.2 | nothing | ◐ | ✘ | ✘ | – | ◐ release notes |
| RM/COBOL, `RM` | 12 ² | manual ¹⁰ | ✔ | ✔ | ✘ | – | ✔ [12](http://web.archive.org/web/20260927113603/https://supportline.microfocus.com/documentation/books/Relativity/v12/rmlangref_e02_v12.pdf) |
| **Fujitsu** | | | | | | | |
| NetCOBOL | 10.2 (`FUJITSU:10.2`) | manual ² | ✔ | ✔ | ✔ | – | ✔ [language reference](https://resources.global.fujitsu/software/manual/b1wd-1361/03z001/b1wd-1361-03z0.pdf) |
| `FUJITSU`, `FUJITSU64` | 10.4, 11.0, 11.1, 12 (`FUJITSU:10.4` ...) | reserved words, release notes | ✔ | ◐ | ◐ | – | ✔ [11.0](https://resources.global.fujitsu/software/manual/b1wd-3304/01enz000/b1wd-3304-01enz0.pdf), [11.1](https://resources.global.fujitsu/software/manual/b1wd-3304/05enz000/b1wd-3304-05enz0.pdf), [12.2](https://resources.global.fujitsu/software/manual/b1wd-3477/04enz000/b1wd-3477-04enz0.pdf); ✘ 10.4 |
| | 13 (`FUJITSU:13`) | user's guide ² | ◐ | ◐ | ◐ | – | ◐ [user's guide](https://resources.global.fujitsu/software/manual/b1wd-3698/01z000/b1wd-3698-01z0.pdf) |
| NetCOBOL for .NET | | single clauses | ✘ | ✘ | ✘ | – | ✘ |
| **Hitachi** | | | | | | | |
| COBOL2002, `HITACHI`, `HITACHI64` | not noted ² | manual | ✔ | ✘ | ✔ | – | ◐ extensions only: [04-70](https://itpfdoc.hitachi.co.jp/manuals/3021/3021360560/H0360560.PDF), [01-02 to 03-05](https://itpfdoc.hitachi.co.jp/manuals/3020/30203D45Q0/B03D45Q0.PDF) |
| **HP** | | | | | | | |
| NonStop COBOL | TNS/E | manual | ✔ | ✔ | ✘ | ✘ | ✔ [manual](https://support.hpe.com/hpesc/public/api/document/a00022741en_us) |
| `TANDEM` | TNS, TNS/X | nothing | ◐ | ◐ | ✘ | ✘ | ✔ TNS/X: the same; ✘ TNS |
| **Open source** | | | | | | | |
| GnuCOBOL | OpenCOBOL 1.1, GnuCOBOL 2.0 | manual, in part | ◐ | ◐ | ◐ | ✘ | ◐ [1.1](https://gnucobol.sourceforge.io/guides/OpenCOBOL%20Programmers%20Guide.pdf), [grammar of an early 2.0](https://gnucobol.sourceforge.io/guides/grammar.pdf) |
| `GC` | 3.2 | manual and compiler | ✔ | ✔ | ✔ | ✔ ³ | ✔ [manual](https://gnucobol.sourceforge.io/), of 3.2-dev |
| | others | nothing | ◐ | ◐ | ◐ | ✘ | ✘ |
| **Standard** | | | | | | | |
| ISO COBOL | 1968, 1974 | nothing | ✘ | ✘ | – | – | ✘ |
| `ISO` | 1985 (`ISO:1985`) ⁹ | NIST test suite, draft of 2014 | ✔ | ◐ ⁷ | ◐ ⁹ | ◐ ⁸ | ✔ [as FIPS 21-2](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf) |
| | 2002 (`ISO:2002`) | draft of 2014 | ✔ | ✔ | – | ◐ ⁸ | ◐ [draft of 2001](http://web.archive.org/web/2002/http://www.ncits.org/tc_home/j4htm/iso_iec_fcd1989.pdf) |
| | 2014 (`ISO:2014`) | draft | ✔ | ✔ | – | ◐ ⁸ | ◐ [draft of 2009](http://web.archive.org/web/20110721193009/http://www.cobolstandard.info/j4/files/std.zip) |
| | 2023 (`ISO:2023`) | published lists of changes | ◐ | ✘ | – | ✘ | ◐ [sample](https://cdn.standards.iteh.ai/samples/74527/8c3bd1fa28cd4ba8b3786298facf714a/ISO-IEC-1989-2023.pdf), contents only |

`IBM` and the like is what `--dialect` takes.

¹ The rest is common knowledge, so there are fewer warnings than there should be.

For Micro Focus, the grammar follows the Language References which are here (see the last column) where they were read: the 586 boxes of dialects, with their icons, and the rules which the grammar cites. For 3.0 to 11.0 every diagram is compared with the grammar (below), so their syntax is after the manual; before 3.0 it stays "in part". Missing books (as of 2026-12-17): for `MF:1` to `MF:10`, every Language Reference before Object COBOL 4.1, COBOL 3.2 included; that of Server Express 1.0, whose level no source here names (HRCDRHCDIR4E puts Server Express 4.0 to 5.1 at 12); for `MF:12`, those of Net Express 5.1 and of Server Express 4.0 (but SP2), 5.0 and 5.1 but some pages (that of Net Express 5.0 is here, 418 pages); for `MF:13` to `MF:15`, those of Net Express 5.1 with WrapPacks, 6.0 (some pages are here) and Visual COBOL R1; for `MF:16` to `MF:18`, those of Visual COBOL R3 and 2.x, but Enterprise Developer 2.1 in English (426 pages) and the reserved words of Enterprise Developer 2.2 in Japanese, whose whole Language Reference is on the site of amc (`ED22`) and not yet downloaded; for 12.0, its Language Reference (only the release notes are here). For 3.0 to 11.0 no book is missing: the whole Language Reference in Japanese is here. Why the cells of these rows are ◐, the notes ¹⁷ to ¹⁹ tell.

The diagrams of Enterprise Developer 11.0 (544, and 84 of the JVM COBOL reference which were found in the fifth batch, 628; Visual COBOL 11.0 has the same) are compared with the grammar chapter by chapter. Each is also transcribed once into a spec, which the test `diagrams_of_micro_focus` checks against the grammar: the levels of its versions take each alternative, optional part and repetition, and `FLAG` reports what goes through a box with none of its icons (`crates/cobaltite-parser/tests/diagrams/`, with the format in its README). The 6 others are of the kind `no-rule`, which no rule of the grammar parses, so that a spec would check nothing: the arguments of `NUMVAL` and `NUMVAL-C` and the string of the `CONTROL` clause, which are only looked at when the program runs (HRLHLHPDF735IMG to HRLHLHPDF739IMG, GUID-895E0A58, GUID-EE1CD0E2). The picture string of an external floating-point item (HRLHLHPDF401IMG) is transcribed as the parts of one picture string: the parser takes any picture string, and the analysis checks its form with the rules of Micro Focus and IBM, a sign before the significand and before the exponent, 1 to 16 digits with one decimal point, and the exponent `99` (rule 12 of HRLHLHPDF40G; p. 214 of the Language Reference of Enterprise COBOL 6.4); GnuCOBOL takes other forms, as `9(3)E+99`. `FLAG` does not report the form, as it does not look inside picture strings. Transcribed: 622 of 628 (99.0%, 2026-12-17), as the test prints it. The diagrams which only Visual COBOL and Enterprise Developer 3.0 to 10.0 have (their list is `lists/old.tsv`, 338 which are syntax) are transcribed too, with the versions of each, so that the specifications give the syntax of each level: 333 of 338 (98.5%, 2026-12-17), as the test prints it. The 5 others are `no-rule`, as the same diagrams of 11.0: the arguments of `NUMVAL` and `NUMVAL-C` of 3.0 and 4.0 (lrpdf735, lrpdf736, lrpdf738, lrpdf739) and the string of the `CONTROL` clause (lrpdf510), which are only looked at when the program runs. Transcribed in full: the data division, the screen section included, 77 diagrams (2026-12-17; the specs are in [mf/](../crates/cobaltite-parser/tests/diagrams/mf/), and the test `diagrams_of_micro_focus` passes them all); so is the first part of the procedure division, its header, the conditions, the functions, `ACCEPT`, `ADD` and the managed statements, 108 diagrams (2026-12-17). Changed by them: `SYNC` without `ON` and without `END-SYNC`, and `VALUE` before `KEY` in `PERFORM VARYING` over a collection (GUID-B920BABB, GUID-4FAFD785). The second part, from `READ` on: Micro Focus now reports `INVALID` and `NOT INVALID` without `KEY` in `WRITE` at every level and in `REWRITE` from level 20 on, which draw `KEY` underlined (lrpdfc34 of Net Express 3.1, lrpdfc33 and lrpdfc34 of Server Express 4.0 SP2 and of 3.0 to 5.0, HRLHLHPDFC33IMG and HRLHLHPDFC34IMG; HRLHLHPDFC03IMG of 5.0 on, while lrpdfc03 of Object COBOL 4.1 to 4.0 does not underline it); `DELETE`, `READ` and `START` draw it not underlined in every version, as the standard of 1985 has it (HRLHLHPDF818IMG, HRLHLHPDFB09IMG, HRLHLHPDFC17IMG). A bare `END-READ` or `END-REWRITE` is reported by `FLAG"ANS74"`, as 3.0 and 4.0 box it `ANS85` (lrpdfb06 to b10, lrpdfc03), although HRLHLHPDFB06IMG to B10IMG and HRLHLHPDFC02IMG draw it without a box. `FLAG` now reports a `WHEN` of `SEARCH ALL` which has the key on the right, `value = key`, boxed `OSVS` (HRLHLHPDFC06IMG); the keys are those of the `KEY` phrases of `OCCURS`, as the grammar takes any condition after `WHEN`. In `SET` (HRLHLHPDFC03), `SIZE` and `CONTENT` without `OF` are now parsed, and the words which one format alone has carry its icons for `FLAG`: `ADDRESS OF`, `NULL` and `NULLS` VSC2 (format 3), `ENTRY` MF (format 8), the monitor values MF, `=`, `SIZE`, `CONTENT`, literals and arithmetic expressions NET JVM (formats 18 to 21), `ON`, `OFF` and `TRUE` ANS85. `FLAG` tells the formats which only the usages of the names tell apart by the usages of the data division: a pointer, format 3 VSC2 with `TO` and format 5 ISO2002 MF with `UP` or `DOWN`; a procedure pointer, format 8 MF; an object reference, format 9 ISO2002 MF; the pointers of events, monitors, mutexes and semaphores, formats 10 to 17 MF; a condition value, format 20 NET JVM; and `START` with one name which is a data item and no file is format 3, of a thread, MF (HRLHLHPDFC45IMG). Format 21, of a data item of .NET, no usage tells from format 6 (todo.md); pages without icons which draw the same syntax (GUID-EB68BB01 of the JVM COBOL reference, HRLHLHCLAN35IMG and HRLHLHCLAN36IMG of identifiers) have known lines where FLAG follows the boxes of HRLHLHPDFC03. `FLAG` now reports `GIVING` and `RETURNING` of `STOP RUN`, format 2, boxed MF (HRLHLHPDFC20IMG), and `STOP ITERATOR`, NET JVM (GUID-BA83AAC3). In `STRING`, a last group without `DELIMITED` is refused before level 20, as lrpdfc21 of 3.0 and 4.0 draws `DELIMITED` in every group (HRLHLHPDFC07 of 5.0 on boxes the group ANS85 ISO2002 MF). `IN` and `ORDER` after `DUPLICATES` of `SORT` are each optional (HRLHLHPDFC15IMG, HRLHLHPDFC16IMG; they were one bracket). `RECORD` or `RECORDS` after `UNLOCK`, and `OR` between the delimiters of `UNSTRING` (boxed OSVS MF), may be left out from level 20 on, as lrpdfc26 and lrpdfc27 of 3.0 and 4.0 draw them required (HRLHLHPDFC26IMG, GUID-A38A015F of 5.0 on). The narrower `XML PARSE` of Enterprise Developer 3.0 and 4.0 (lrpdfc48, with `PROCESSING PROCEDURE` required) has a spec of its own, as Visual COBOL 3.0 and 4.0 draw HRLHLHPDFC48IMG of 5.0 on. Changed so far by the statements from `ALTER` to `XML`: `EXECUTE` as well as `EXEC` (HRLHLHPDF924IMG, HRLHLHPDF906IMG); `DELIMITED SIZE` without `BY` in `ENTRY` of a call prototype (HRLHLHPDF902IMG); `MODE IS BLOCK` of `DISPLAY` and `ENTRY` are now reported where their boxes say (HRLHLHPDF822IMG, HRLHLHPDF902); in `INVOKE`, `LENGTH` without `OF`, the operands after one `BY CONTENT` or `BY VALUE` all passed so, and `AS OBJECT` reported for the standard of 2002 (HRLHLHPDF922IMG); `OPEN` of synchronization items reported where the dialect is not Micro Focus (HRLHLHPDFA12IMG). Done: the data division, 77 diagrams (2026-12-17). Changed by it: `AS` of `EXTERNAL`, which the grammar did not take (HRLHLHPDF316IMG, the one diagram of the clause, for files and data: `AS` has `ISO2002` and `MF`, `BY` `MF`); `OCCURS` repeated, an array of arrays (HRLHLHPDF333IMG); a qualified or subscripted name in `LINE`, `COLUMN`, `FOREGROUND-COLOR` and `BACKGROUND-COLOR` of a screen item, and `LINE` with a name and no sign (HRLHLHPDF519IMG, HRLHLHPDF508IMG, HRLHLHPDF512IMG, HRLHLHPDF503IMG); `PROMPT` without `CHARACTER` before its value, and `BLOCK CONTAINS` without `RECORDS` or `CHARACTERS`, now reported (HRLHLHPDF524IMG, HRLHLHPDF312IMG); the icons `NET` and `JVM` of `CUSTOM-ATTRIBUTE` and `NET` of `EVENT` (GUID-BAE7479C, GUID-2A637728). The boxes with `MF` inside the screen section need no marks of their own: the section is boxed `XOPEN` and `MF`, and no dialect of FLAG has `XOPEN` without `MF`. Transcribed too: the identification and environment divisions, the compilation group and the compiler-directing statements, 72 diagrams (2026-12-17). Changed by them: `TO` and `ON` of `APPLY REORG-CRITERIA` optional, as they are not underlined (HRLHLHPDF211IMG); `SEQUENCE` ends the computer name of `OBJECT-COMPUTER` (HRLHLHPDF203IMG, HRLHLHPDF204); the operators, iterators, enumerations, delegates, value types and attributes in a class `NET` and `JVM` for FLAG, as at the top level; the header of the identification division before `FUNCTION-ID` is that of the function, not a program without `PROGRAM-ID` (HRLHLHPDZ118IMG); leaving out the whole identification division `MF`, now reported for ISO2002 (HRLHLHPDZ113IMG); a list of `CONSTRAINTS ... IMPLEMENTS` without its period no longer takes the `END` of `END CLASS` (HRLHLHPDF212IMG); FLAG reaches the compiler-directing statements, which are read before the program, by the icons of their pages, as it flags all syntax which the dialect does not have (HRCDRHCDIR39): `EJECT` and `SKIP1` to `SKIP3` `OSVS` `VSC2` `MF` (HRLHLHCOMP0P, HRLHLHCOMP0Q), `TITLE` `VSC2` `MF` (HRLHLHCOMP0R), `$DISPLAY`, `$IF`, `$ELSE`, `$END` and `$REGION` `MF` (HRLHLHCOMP0K to HRLHLHCOMP0N, GUID-9D3EA245), `>>DEFINE`, `>>IF` and `>>EVALUATE` `ISO2002` `ENT` `MF` (GUID-1A4F8633, GUID-FA468BC8, GUID-6AF0F900), `JAVA-CALLABLE` and `JAVA-SHAREABLE` `ENT` `MF` (GUID-A5EBE446 of 9.0), `REPLACE` `ANS85` (HRLHLHCOMP03); an empty compilation group, or one of directives alone, reported without a word for the dialects of FLAG without `ISO2002` and `MF` (GUID-2E962680) and for GnuCOBOL, as cobc 3.2 refuses both ("PROGRAM-ID header missing"); text after the condition of `>>IF` on its line, which Micro Focus now objects to, as the directive fits on its line and text-1 starts on a new one (GUID-FA468BC8); a boolean literal as a condition, `>>IF B"1"` (GUID-0A232387), which was taken as an unknown condition and is now parsed and worked out. Not changed: a program of `END PROGRAM name.` alone, which the drawing allows (HRLHLHPDZ113IMG), stays refused, as program-name-1 is the name which a Program-ID paragraph before it declares (HRLHLHPDF102; End Markers in `lrpdf1` of Net Express 4.0). The other differences between these drawings and the grammar are written in the specs as `known:`, each with the page which explains it; by page: HRLHLHPDF101, `END FACTORY` and `END STATIC` each close their own part (HRLHLHPDF102), `USING` of `CLASS-ID` and `INTERFACE-ID` is `NET` `JVM` (CLASSIDID2010IMG, INTERFACEID2010IMG), and a source of nothing is the empty compilation group, not a program of nothing; HRLHLHPDF102, no `END PROGRAM` under FLAG"ANS74", whose standard has no end markers; HRLHLHPDF209, `ASSIGN` and `FILE STATUS` are one clause for all files, as format 1 (HRLHLHPDF206IMG) has them without a box, `PASSWORD` needs OSVS, DOSVS or VSC2, which reserve it, and `LOCK MODE` and `SHARING` are not told apart by organization; HRLHLHPDF20A and HRLHLHPDFX01, `APPLY` and `REMARKS` need the directives which reserve their words (HRLHLHARES01U005); HRLHLHPDFX04, `STATIC` is reserved only for managed COBOL; HRLHLHCOMP0D to HRLHLHCOMP0I, `BASIS`, `DELETE`, `INSERT`, `-INC` and `++INCLUDE` need `PREPROCESS(BASIS)`, `LIBRARIAN` or `PANVALET` (HRLHLHCOMP0C, HRCDRHCDIRB7), which are refused. Done too: the identification and environment divisions, the compilation group and the compiler-directing statements, 72 diagrams (2026-12-17). Changed by them: a qualified or subscripted identifier as an operand of `COPY ... REPLACING`, for all dialects, as the standard has it too (HRLHLHCOMP02IMG); the icons `ISO2002` and `MF` of `LEADING` and `TRAILING`; a second source unit in a compilation group, now reported for ANS85, COBOL370, OS390 and ENTCOBOL, and a compilation group without one, taken for Micro Focus and the standard of 2002 (HRLHLHPDF101); the operator after `END OPERATOR` (HRLHLHPDF102; the format of HRLHLHPDF101 leaves it out, so it is optional); the icons `NET` and `JVM` of `END STATIC`, of `STATIC`, the attribute clause and `USING` of `CLASS-ID`, of `SYNC`, `EXTENSION`, the access modifiers, `REDEFINE`, `ABSTRACT`, `FOR`, the attribute clause and `USING` of `METHOD-ID`, of the attribute clause and `USING` of `INTERFACE-ID`, and of `CONSTRAINTS`, `CLASS-ATTRIBUTES` and `ASSEMBLY-ATTRIBUTES`; the icons of the specifiers of `REPOSITORY`; `EXCLUSIVE` and `ROLLBACK` (`MF`) and `MULTIPLE` (`ISO2002`) of `LOCK MODE`, and `=` (`MF`) and `SOURCE IS` (`ISO2002`) of a split key (GUID-7691A938); the header of the configuration section left out, `MF` (GUID-D063F048). Not changed: `BASIS`, `DELETE`, `INSERT`, `-INC` and `++INCLUDE` stay for the directives which give them (`PREPROCESS(BASIS)`, `LIBRARIAN`, `PANVALET`); `OFF OVERRIDE` of `>>DEFINE`, which the diagram does not have, goes to the unknown directives anyway; the delegate has `NET` and `JVM` in one diagram and `NET` in the others, which no dialect of FLAG tells apart. Done too: the concepts of the language (part 1) and the additional topics of part 3 (the report writer, debugging, segmentation, the double-byte characters, the extensions of object-oriented COBOL and of XML, and the other dialects), 77 diagrams (2026-12-17). Changed by them: an arithmetic expression as a subscript after a qualifier, which only a name without one could have, reported as that one is for ANS85, COBOL370, OS390 and ENTCOBOL (HRLHLHCLANU045F002, HRLHLHCLAN26IMG); `OMITTED` as an argument of an inline method invocation (HRLHLHCLAN33IMG); `ADDRESS OF PROGRAM` for Micro Focus, without `PROCEDURE` and `FUNCTION`, which that page does not have (HRLHLHCLAN36IMG); a segment number in the header of a declarative section, and at least one operand of `USE FOR DEBUGGING` (HRLHLHDEBU04IMG, HRLHLHPDF601IMG); the division header before `CLASS-OBJECT` (HRLHLHOOXT05IMG); `INVOKED` needed and `AS` not, also after `OR` (HRLHLHOOXT08IMG; the grammar had it the other way round), where a signature with `FUNCTION` defines no statement; `USAGE` left out before `DISPLAY` in a report group, and `SEPARATE` needed by `SIGN` there (HRLHLHRWRI21IMG, HRLHLHRWRI0Y). The boxes of the file description of the report writer and of `CODE` (HRLHLHRWRI01IMG, HRLHLHRWRI05IMG) can be read when enlarged three times, and match the grammar. Not changed: `ZEROS` of `BLANK WHEN` in a report group has `OSVS` and `MF` but not `VSC2`, and no dialect of FLAG with `VSC2` has the report writer; the formats of RM/COBOL and BS2000 are those of `DIALECT"RM"` and `DIALECT"BS2000"`, which are refused. Transcribed as specs: all 77 (2026-12-17). The 12 formats of RM/COBOL and BS2000 set the refused dialect, and known lines pin what happens now: the sentences which no level of Micro Focus takes are refused, and FLAG reports the others, as their pages have no icons and the syntax is for the dialect alone (HRLHLHDRMF01, HRLHLHDSNI01). A text name qualified by a library name (HRLHLHCLAN22IMG) has the icons `MF` and `XOPEN` under its format, but the page of `COPY` draws it outside any box (HRLHLHCOMP02IMG), which FLAG follows; known lines pin the disagreement. Changed by them: FLAG reports the object-oriented syntax of Micro Focus for the dialects without `MF` (the class control paragraph, `OBJECT SECTION` in a class, `WITH DATA`, `EXTERNAL` and `EXTEND` of `CLASS-ID`, `CLASS-OBJECT`, methods inside the class body, a literal as a method name, the inline invocation; HRLHLHOOXT01IMG to 09IMG), `IDENTIFIED BY`, `MF` (HRLHLHXMLS04IMG), the literals `N` and `NX`, `ISO2002` `MF`, `U` and `UX`, `ENTCOBOL` `MF`, and `N` of the double-byte characters, `VSC2` `MF` (HRLHLHCLAN31IMG, HRLHLHCLAN32IMG, GUID-384CA591, GUID-9CE96DF9, HRLHLHDBCS01IMG), `DISPLAY-1`, `VSC2` `MF`, and `NCHAR` and `JAPANESE`, `MF` (HRLHLHDBCS02IMG, HRLHLHEDBC01IMG); a relative subscript of a data name, `ANS85`, now reported for ANS74, while that of an index name is of the standard of 1974 and is not; `(DN2 + DN3)` is an arithmetic expression, not a relative subscript (GUID-651DDF89). `READY TRACE` and `RESET TRACE`, which the directives read before the program, are reported by FLAG of the dialects without the icons `OSVS` and `VSC2` of their pages (HRLHLHDEBU08, HRLHLHDEBU09), as the other compiler-directing statements are. Not changed: a name without `FUNCTION` is a function only after the `REPOSITORY` paragraph names it, so without one it stays a data name (HRLHLHCLAN30IMG). Done too: the first part of the procedure division (its header, the conditions, the functions, `ACCEPT`, `ADD` and the managed statements), 108 diagrams (2026-12-17). Changed by it: `END-SYNC` optional (GUID-B920BABB); `ACCEPT ... FROM ENVIRONMENT` for Micro Focus, format 6 of Enterprise Developer 4.0 to 11.0 (GUID-8DFE6307), which the grammar had for `DIALECT"ACU"` alone; `ESCAPE` without `KEY`, and the exception phrases with the other operands of format 3, now reported for Micro Focus (HRLHLHPDF803IMG); `RANDOM` with empty parentheses (HRLHLHPDF745IMG) and `PERFORM ... FOREVER` now only for GnuCOBOL, as no manual of Micro Focus has them (checked for `FOREVER`: `PERFORM` of Enterprise Developer and Visual COBOL 3.0 to 11.0, Net Express 3.0 to 4.0 and Server Express 2.0, where the word is only one of the `RETRY` phrase of ISO2002); the icon `MF` of `FRACTION-PART`, `LENGTH-AN`, `DECLARE` and `INSTANCE OF`, and `NET` and `JVM` of `CREATE` and `RESET` of a collection, of the collection and resource forms of `PERFORM`, and of `GIVING` in place of `USING`, `AS` after a parameter and after the returned item, and `YIELDING` in the header of the procedure division (GUID-A39F9673); `COL` of `ACCEPT` format 4, boxed `MF` (HRLHLHPDF804IMG). Not changed: an in-line `PERFORM` of one statement without `END-PERFORM`, which the diagram of 11.0 does not show, stays for Micro Focus, as Enterprise Developer and Visual COBOL 3.0 and Net Express 3.0 to 4.0 have a syntax rule with the icon `MF` that `END-PERFORM` can be left out after a statement. Done too: the statements from `ALTER` to `XML`, 108 diagrams (2026-12-17). Changed by them: `CHAIN ... USING` without `BY REFERENCE` before `OMITTED`, and with at least one operand (GUID-0A73140E); `SET SIZE OF` with a value for each dimension (GUID-C49355E8) and sub-arrays in parentheses in `SET CONTENT OF` (HRLHLHPDFC03); `BY`, `INTO` and `BY` optional in `START` of a thread (HRLHLHPDFC45IMG); `XML PARSE` without a procedure before any statement (HRLHLHPDFC48IMG); `COMMIT` alone (HRLHLHPDF815IMG); `NAMED` and `CHANGED` once for all operands of `EXHIBIT`, which GnuCOBOL takes before each (HRLHLHPDF12907IMG); `GIVING` only after `EXIT PROGRAM` (HRLHLHPDF911IMG); more procedure names in `GO TO` only with `DEPENDING` (HRLHLHPDF913IMG, HRLHLHPDF914IMG); the icons: no statement after `WHEN`, `MF` in `SEARCH` and `VSC2` `MF` in `SEARCH ALL` (HRLHLHPDFC05IMG, HRLHLHPDFC06IMG, read enlarged three times), the parts of `INVOKE` boxed `MF` (HRLHLHPDF922IMG), more groups of `SET ... TO TRUE` or `FALSE`, `MF` `JVM` `NET` (GUID-5A2A8882), `UNSTRING` without `OR`, `OSVS` `MF`, a literal, an expression and `LENGTH OF` after `BY CONTENT` of `CALL`, `VSC2` `MF`, while an identifier is `ANS85` (GUID-53ED6D97), `END-IF` after `NEXT SENTENCE`, `VSC2` `MF` (GUID-49AC93D0), and `ADDRESS OF` and `NULL` in a comparison of pointers, `VSC2` `MF` (HRLHLHPDF60E). The second alternative of `GO TO` format 1 is boxed `MF`, and `END-STRING` `ANS85`, which the grammar has. The 442 diagrams of the first count are compared. A second count found 121 more images on the pages of 11.0, under headings other than the general format: 95 syntax diagrams which can be compared with the grammar, 7 which no rule parses (the contents of the control item of `CONTROL` for RM/COBOL, the argument formats of `NUMVAL` and `NUMVAL-C`, the PICTURE string of external floating-point data), and 19 that are not syntax (flowcharts, figures, the notation legend, two that are not images). That makes 544 diagrams in 11.0. The 95 are compared too (2026-12-17). Changed by them: `SERIALIZABLE` in `CLASS-ID` (GUID-FCE41781); an array type, `OCCURS` with sizes or `ANY`, after the type of a parameter, of the returned item and of the parameters of the procedure division header (GUID-C37C8AC1); the method signature anywhere in the list of `METHOD-ID` (GUID-E8D2C1D1); `AND` optional between the two values of a JSON boolean (GUID-003D2E80); `AS` optional, and one `DISJOINING` only, in `COPY ... JOINING` for Micro Focus (HRLHLHCOMP02, formats 3 and 4); `DATE-COMPILED` in a constant (HRLHLHPDF40R); declaratives in the procedure division of an interface, object or factory (HRLHLHPDF615IMG); `>>EVALUATE FALSE`, whose `>>WHEN` is taken when its condition is false (GUID-6AF0F900), which was compared with `FALSE` as a value; the periods after `DECLARATIVES` and `END DECLARATIVES` required, which the grammar let Micro Focus leave out although no diagram shows that (HRLHLHPDF601IMG of 5.0 to 11.0 and `lrpdf601.gif` of 3.0 and 4.0 draw them outside any box); `EQUALS` without `TO` (HRLHLHPDF621IMG); at least one file in `USE` (HRLHLHPDFC28IMG to C30IMG); only zeros, spaces, low and high values after `WHEN` of `JSON GENERATE` and `XML GENERATE` (GUID-27D6C615, GUID-846684AB); the icons: a declarative section header without its period, `OSVS` `MF` like that of any other section (HRLHLHPDF601IMG), and the XML syntax, `MF` (HRLHLHXMLS01 to 13), which FLAG now reports. Not changed: the box of `THREAD-LOCAL` in the skeleton of the file description has `ANS85` in format 1 (HRLHLHPDF301IMG) but `MF` in format 3 and on the page of the clause (HRLHLHPDF303IMG, HRLHLHPDF40O); the grammar keeps `MF`. `POSITIONING` of `WRITE` is now only `AFTER POSITIONING` with an identifier or an integer and `LINES` (HRLHLHPDFC32IMG; "AFTER POSITIONING" in the rules of Object COBOL 4.1 and Net Express 3.0 to 4.0). A declarative section without its `USE` sentence follows the rule of HRLHLHPDF601, `VSC2` `MF` in every manual which has it (Object COBOL 4.1, Net Express 3.0 to 4.0, Server Express 2.0 and 4.0, Enterprise Developer 11.0), rather than the box of the diagram, `MF` alone; FLAG"VSC2" no longer reports it. Paragraphs before the first section are reported like those after `DECLARATIVES`, as the box of HRLHLHPDF601IMG (and of `lrpdf601.gif` of 3.0) with `ISO2002` `OSVS` `VSC2` `MF` is outside the brackets of `DECLARATIVES`; the diagram of segmentation (HRLHLHSEGM01IMG) boxes a left-out section header `OSVS` `MF`, but the general format is followed. `RETURNING` in format 1 of the procedure division header gets no `FLAG` term: its box reads `RM`, `ENTCOBOL`, `VSC2*`, `OSVS`, `OS390` and `MVS` (the same image in Enterprise Developer and Visual COBOL 3.0 to 11.0), two of which are no icons of the notation, while the rules give `RETURNING` in a program `MF` (Net Express 3.1 and 4.0, Server Express 4.0) or `ISO2002` `MF` `NET` `JVM` (11.0); the diagram of the older books, `lrpdf603.gif`, is not in the Wayback Machine for Object COBOL 4.1, Net Express 3.0, 3.1 and 4.0 or Server Express 2.0 and 4.0 (checked 2026-12-17). Read again enlarged three times, the boxes which could not be read before: `ROUNDED` of `COMPUTE` is boxed `MF` in the diagram of 5.0 to 11.0 (HRLHLHPDF816IMG) but not in `lrpdf816.gif` of 3.0 and 4.0, and it is of the standard of 1974, so it keeps no `FLAG` term; the configuration section (GUID-D063F048: the header `MF`, the section and the computer paragraphs left out `ANS85` `OSVS`, `REPOSITORY` `ISO2002`), the file description of line sequential files (HRLHLHPDF302IMG: the whole format `MF`, `ANS85` where format 1 has it) and an entry without a name (GUID-BAE7479C: `ANS85`) agree with the grammar. The parentheses around `LENGTH OF identifier-4` in `SET ... UP BY` (HRLHLHPDFC11IMG of 4.0 to 11.0) are not taken: the rule of the same page and the diagrams of 3.0 (`lrpdfc11.gif`), Net Express 3.1 and Object COBOL 4.1 have none. `LINE` and `COLUMN` of a screen item without a value (the next line or column) are now reported for the dialects without them, GnuCOBOL among them: a mark followed only by a negative lookahead recorded nothing, so these take the `%at` form. The diagrams which only Enterprise Developer and Visual COBOL 3.0 to 10.0 have (the fifth batch, 2026-12-17): 464 images, of which 10 are the same as in 11.0 and 10 are not to be had (3 are no images, 6 are not on the site for Enterprise Developer 5.0, see reference/README.md, and one of Visual COBOL 8.0); 444 were compared, 21 of them no syntax. 84 of them, of the JVM COBOL reference of Visual COBOL 8.0, are the same bytes as those of 11.0, whose pages were missing here; they are diagrams of 11.0, and its total is 628 (544 and these 84). Taken from the older diagrams for Micro Focus: `ADD` without `TO` before `GIVING` (`lrpdf807` of 3.0 and 4.0 boxes "... TO" ANS85 OSVS, so leaving it out is of the standard of 1974, and the rules of all versions add up the operands before `GIVING`); `CALL [... AS] NESTED` and `CALL ... AS` a prototype (`lrpdf829` of 3.0, ISO2002 MF); `SHARING WITH READ ONLY` (`lrpdf206` to `209` of 3.0; at level 19 only, as 4.0 does not have it); and the header of the working-storage section left out where it comes first after `DATA DIVISION`, at levels 20 and 21 (GUID-CDE1F36E of 5.0 to 7.0 boxes its brackets MF, as those of `DATA DIVISION` and `FILE SECTION`; without the header of the division a wrong entry would start another data division, so not there). Not taken: `COMMUNICATION SECTION`, which the outline of 3.0 names but no manual of Micro Focus gives syntax for; and what looks drawn wrong: `literal SIZE identifier` in `CHAIN` (3.0; 11.0 has `integer SIZE integer`), `END PROGRAM` without a period (`lrpdf113`), `TO` not underlined in `SET` of an object reference, the ellipsis on the sources in `SET` of .NET data. The rest is the same as in 11.0, a part of it, or differs only in icons. Where the diagrams of 3.0 to 5.0 differ from those of 6.0 to 11.0, the grammar tells the levels apart (19 is 3.0 and 4.0, 20 is 5.0, 21 is 6.0 and 7.0, 22 is 8.0 and 9.0), and the known lines of the older specs became assertions. Before level 21: `RELATIVE KEY` only right after `ACCESS MODE`, and required with `RANDOM` and `DYNAMIC` of a relative file (`lrpdf208`, HRLHLHPDF208IMG of 4.0 and 5.0); `WITH` before `LOCK ON` and `ROLLBACK`; `SUPPRESS` with a literal without `ALL`, which 6.0 to 11.0 draw as required (GUID-7691A938); and none of `DUPLICATES` and `SUPPRESS` on the prime key, `NO DUPLICATES` and `GROUP-USAGE UTF-8`, which came with 6.0 (HRLHLHPDF206IMG, GUID-7691A938, HRLHLHPDF422IMG). Before level 20: `SYMBOLIC CHARACTERS` only, `NUMERIC SIGN` without `LEADING` and without `CHARACTER`, no `XML-SCHEMA` (`lrpdf204`, HRLHLHPDF205 of 3.0); no literal after `FROM` in `RELEASE` and `REWRITE` (lrpdfb11, lrpdfc40, lrpdfc02, lrpdfc03); no `THREAD-LOCAL` in the file description (lrpdf302); in `METHOD-ID` no `SYNC`, `STATIC`, `EXTENSION`, attribute clause or `USING`, and the access modifiers, `FINAL` and `ABSTRACT` only after `IS` (lrpdf109). Kept at level 19, although lrpdfx03 of 3.0 and 4.0 does not draw them: `STATIC`, `PUBLIC`, `INTERNAL`, `IMPLEMENTS`, the attribute clause and the modifiers without `IS` in `CLASS-ID`, which the class header of the managed COBOL reference of 3.0 has (GUID-44DDA603). Refused from level 20: `IS` before each of `PARTIAL`, `FINAL` and `ABSTRACT` in `CLASS-ID`, which 3.0 and 4.0 write (lrpdfx03; 5.0 to 11.0 write one `IS` before them all, CLASSIDID2010IMG), but for `IS FINAL IS ABSTRACT` of object COBOL (HRLHLHOOXT02); and `CUSTOM-ATTRIBUTE IS` in `METHOD-ID` (lrpdf109), whose place the attribute clause takes, `ATTRIBUTE` alone (GUID-AFDE1C5D, GUID-88EDFF44). A program without its header and divisions is taken at every level, 19 too (lrpdf113 of 3.0). Kept at every level, as the rules allow what a drawing leaves out: a device name without a file name (HRLHLHPDF209 of 11.0: `DISK` alone names the file of `VALUE OF FILE-ID`, or else file-name-1, and the keyword is ignored only when a name follows), `BINARY SEQUENTIAL` (GUID-C343BC7C and HRLHLHDRMF01U904 of 3.0), `FILE STATUS` without `IS` (the example of HRLHLHXMLS01 of 11.0), `PICTURE SYMBOL` (the rules of HRLHLHPDF205 of 3.0), `NUMERIC SIGN TRAILING` without `SEPARATE` (GUID-120E9C49 of 3.0 to 11.0), `CONSTRAINTS`, `CLASS-ATTRIBUTES` and `ASSEMBLY-ATTRIBUTES` (GUID-5D2A7FDC of 3.0 to 11.0), the end markers of .NET (pages of 3.0: HRLHLHCPRO01U944, HRLHLHPDFX11, HRLHLHCPRO01U992, HRLHLHPDFX13, HRLHLHPDFX12), and `END METHOD` without a name (GUID-123C80FB). `FLAG` takes the boxes of the level: an icon in a mark may name levels (`ICONISO2002>=21`), and the diagram test checks `FLAG` at the last level of the versions of a spec. So `LOCK MODE` is boxed MF and XOPEN before level 21, ISO2002 too from 21 on; before 21, `OPTIONAL` of relative and indexed files and `INDEXED` without `ORGANIZATION` are boxed ANS85 (XOPEN from 21 on), and `ALTERNATE` without `RECORD` OSVS, VSC2 and MF; `WHEN SET TO FALSE` is boxed MF at 19, ISO2002 from 20, ENT from 21 (HRLHLHPDF415IMG, GUID-EF1A710F); a split key in `READ` MF at 19, ISO2002 and MF from 20 (`lrpdfb10`, HRLHLHPDFB10IMG); in `SET`, `ADDRESS` without `OF` ISO2002 and MF below level 22, as 4.0 to 6.0 have format 4 beside format 3, with `OF` not underlined (HRLHLHPDFC55IMG, HRLHLHPDFC10IMG), and `FALSE` of format 2 under the icon ANS85 of the format at 19 and 20, boxed MF, ENT and ISO2002 from 21 (HRLHLHPDFC09IMG, GUID-5A2A8882); `USING` of `CLASS-ID` and `REDEFINE` of `METHOD-ID` under the icons ISO2002 and MF of their pages at 19, without a box (lrpdfx03, lrpdf109), boxed NET and JVM from 20. `FLAG` does not report format 21 of `SET` (NET JVM, GUID-CAD90412), which sets a data item of .NET: only the types of the .NET assemblies, which Cobaltite does not read, tell it from format 6 (identifier-5 TO identifier-6, HRLHLHPDFC12IMG); known lines in the specs of GUID-CAD90412 pin this. Where 3.0 alone differs from 4.0 (the line sequential format boxed ISO2002 too, `lrpdf207`; COMP-5 boxed MF, XOPEN and OS390), level 19 stands for 4.0 as well, and `FLAG` follows 4.0. The 84 diagrams of the JVM COBOL reference of 11.0 brought, for Micro Focus: an indexer, `INDEXER-ID` with the header of a procedure division and `END INDEXER` (GUID-3148BD21); a type of attributes, `ATTRIBUTE-ID` ... `END ATTRIBUTE` (GUID-61E69698), and `NAME` before a property in an attribute (GUID-88EDFF44); the words `PROCEDURE DIVISION` before the accessors of a property (GUID-DC9A6B61); `YIELDING` in a signature (GUID-6B8BB4BF); `PARAMS` in the header of a procedure division (GUID-ED0FD1A6); `CONSTRAINTS` with `IS` left out, as it is not underlined in HRLHLHPDF212IMG either, and with type specifiers (GUID-C9A2889E); level 78 with a type, `STATIC`, an access modifier and attributes (GUID-AD6B1202, GUID-F371F594); and the expressions `TABLE OF` without a type or with `SIZE`, `PARAM`/`PARAMETER` before a named argument and `PROP`/`PROPERTY` before the initializer of a property, `NAME OF TYPE ...` (`NAME OF` a member alone stays a qualified data name), `CONTAINS`, `AWAIT` and `INVOKE AWAIT` (NET), `RUN` and `METHOD` (GUID-CF8F85BD). From Enterprise Developer 9.0, which 10.0 left out: `PERFORM VARYING AUTO`, `THROUGH` a literal, `VARYING ... UNTIL EXIT`, `USING` with more declarations or `AUTO` (GUID-0A827FF0), and `BY REFERENCE`, `VALUE` or `CONTENT` in a section called as a function (GUID-507DB86F). 10.0 and 11.0 report these (`MF<23`), and parameterized sections as a whole (GUID-5F718DAC, GUID-7241BE36 and GUID-B798A606 of 9.0, which have no page in 10.0 and 11.0); test: `micro_focus_by_the_jvm_cobol_reference`. `OTHERWISE` in `IF` (GUID-59F456BD) is not taken without `OSVS`, `DOSVS` or `VSC2"1"` or `"2"`: only these reserve it (HRLHLHARES01U005, not managed COBOL), and syntax which needs a word is only there where it is reserved (HRLHLHNOTN). `COMPUTE` of boolean items (format 2 of HRLHLHPDF809) was already taken through the boolean operators of an arithmetic expression. Of the images under other headings than the general format, these changed the grammar (2026-12-17): `EXCLUSIVE` without `OR` in a constant expression, as `OR` is not underlined (GUID-B76959B4); the position specification, `ERASE`, and the operands and `UPON` of `EXHIBIT` of Microsoft COBOL only with `MS` (HRLHLHDMSO01U908, U910, U911), and `LOCKING` and `START ... LOCK WAIT` reported by FLAG of every dialect, as that chapter has no icons (U913, U914, U916); `CALL PROGRAM` of Data General Interactive COBOL with `DG` (HRLHLHDDGI01U914, HRCDRHCDIR2O); format 4 of `VALUE` of Siemens BS2000 COBOL with `BS2000`, which `DIALECT"BS2000"` sets (HRLHLHDSNI01U936); `>>EVALUATE FALSE` with the icon `MF` alone (GUID-6AF0F900); the label declaratives with `OSVS` and `VSC2` (HRLHLHPDFC0C); `INVALID KEY` of a `WRITE` to a sequential file (`OSVS`, `VSC2`, `MF`) and `TYPE` type-name (GUID-40C97453) reported by FLAG. The procedure division (HRLHLHPDF601IMG, HRLHLHPDF602IMG) boxes the period after a paragraph name and after a section header `OSVS` with a dashed line. No notation explains a dashed box: HRLHLHNOTN of 11.0, and lrfrnt of Net Express 4.0 and Object COBOL 4.1, explain boxes, their icons and double-ruled boxes only; lrpdf602.gif of Server Express 4.0 SP2 draws the same dashed box, and lrpdf6 of Net Express 3.0 and 4.0, Object COBOL 4.1 and Server Express 2.0 says nothing about leaving the period out; two web searches found nothing (2026-12-17). So the grammar is left as it was: the period after a paragraph name may be left out only before a statement, and the one after a section header before what follows it; FLAG"VSC2" and FLAG of the dialects without the icon `OSVS` report both. The header of the procedure division, boxed `MF` in format 2, can be left out only if no division comes before it and the division begins with a sentence (HRLHLHPDF601 of 11.0 and Visual COBOL 8.0; lrpdf6 of Net Express 3.0 and 4.0, Object COBOL 4.1, Server Express 2.0): such a program is taken at the start of the source or after `END PROGRAM`, and a procedure division without its header after another division is refused, which the grammar took before (2026-12-17). A segment number is an integer literal (HRLHLHSEGM01S008F001), so a paragraph name after a section header without its period is no longer taken as one. Transcribed too: the 84 diagrams of the JVM COBOL reference (2026-12-17). Its pages draw no boxes nor icons, so their specs only check that Micro Focus takes each sentence (`flag: none`); `FLAG` is checked by the diagrams of the Language Reference. Changed by them: `ADD ... TO` with more than one operand before `GIVING`, which `FLAG` reports for the dialects without `JVM` (GUID-44434CA3); the arguments of `RUN` of a delegate, named ones too (GUID-23BEDA32); `AWAIT` and `RUN` before an operand start an expression, not a name; `OF` of `SIZE OF` optional, except before `ERROR`, and a literal after it (GUID-59636E7F); any number of clauses and a period after them in `CLASS-ATTRIBUTES` and `ASSEMBLY-ATTRIBUTES`, where an empty paragraph was left to water (GUID-7F66976D, GUID-D063F048); local data items without a header in a property and an indexer, as in a method (GUID-CECE5B23, GUID-C995F192); `INDEXER-ID` without a name, its type first, as every example of the manuals writes it (GUID-DE841EF9); `ATTRIBUTE` and an access modifier after the name of a level-78 field, which were taken for its type (GUID-DFCD0020); signs repeated before an operand, as `- - ID1`, and any expression before `INSTANCE OF`, at level 22 and later (GUID-CF8F85BD). Taken as slips of the drawing, and pinned by `known` lines of the specs: `BY` not underlined in `INSPECT ... REPLACING TRAILING` (GUID-33597538; underlined everywhere else); the ellipsis after the type of `RETURNING` in a method signature (GUID-39FA2022; a method returns one item); names after a data name without `OF` or `IN` (GUID-A564417D; a qualifier takes one, HRLHLHCLANU045). Words in capitals which this reference never underlines (`NEW`, `AS` of a cast, `TYPE OF`, `METHOD`) are taken as required; the period of `ATTRIBUTE-ID`, drawn after the name, is written after the phrases, as the example of GUID-88EDFF44 has it; and the periods of `CONSTRAINTS`, not drawn, as the example of the page and HRLHLHPDF212IMG have them.

² The manuals are, for RM/COBOL: Language Reference Manual, second edition, and the
Syntax Summary of Micro Focus; for Fujitsu: COBOL文法書 of NetCOBOL V10.2 (B1WD-1361-03Z0) and
ユーザーズガイド of V13 (B1WD-3698); for Hitachi: 言語 拡張仕様編 (3021-3-605-60) and 使用の手引.

¹⁰ What the manual does not mention is marked as missing. That of ACUCOBOL-GT has its functions
and reserved words in another book, which we do not have, so there are no warnings about these.
Windows and controls of ACUCOBOL-GT are only understood in part.

³ With its default configuration, 64-bit. Not with `-std=ibm`, `-std=mf` and
others, which store binary items in other sizes.

⁵ From the language references and the migration guide, with what updates (PTFs)
added to each version. What came with an update is taken to be there from the start.

⁶ The numbers are the levels of the directive `MFLEVEL` (`LANGLEVEL` since 11.0): 10 is COBOL 3.2, 11 Net
Express 3.0, 12 Net Express 4.0 to 5.1 and Server Express 4.0 to 5.1, 13 to 18 Net Express 5.1 WrapPack 2
to Visual COBOL and Enterprise Developer 2.2 Update 2, 19 their 3.0 and 4.0, 20 5.0, 21 6.0 and 7.0, 22 8.0
and 9.0, 23 10.0 and 24 11.0 (HRCDRHCDIR4E of 2.2 Update 2 and 11.0). Server Express 2.0 and 2.2 SP1 and Net
Express 3.1 are of level 11, the highest of their tables of reserved words. Each product with a table of
its own is a version (`MF:NE4.0`), and a level with products stands for the latest of them (`MF:12` is
`MF:NE5.1`); a level without one, as `MF:5`, takes the table of the nearest product. All are in
[dialect-versions.md](dialect-versions.md). 12.0 adds no level (Cumulative Changes 12.0).

¹⁷ Strict mode does not go by each level in full. A level changes the reserved words, and syntax which needs a
word is only there where the word is reserved (HRLHLHNOTN); besides, some 50 marks of the grammar have a level
(`MF<12`, `MF>=21` and the like). All other syntax is that of the grammar, which follows the diagrams of 3.0
to 11.0: what a later version added without a new word is not reported at an earlier level, and what 10.0
left out of 9.0 (`PERFORM VARYING AUTO` and the others named [below](#dialects-and-versions), and parameterized
sections, of which 10.0 and 11.0 have no page) is reported at levels 23 and 24 (`MF:10.0`, `MF:11.0`, `MF`), by
the marks `MF<23` of the grammar or as skipped text. Before 3.0 some Language References are missing (see
below). For all levels: `FLAG"BS2000"`, `"MVS"` and `"SAA"` with `FLAGAS"S"` or `"E"` are refused, as no icon
stands for them, and `FLAGCD` is refused. To do: syntax by the level it came with, from the lists of changes
of each version (Cumulative Changes 12.0 goes back to Server Express).
Strict mode gets ✔ when the diagrams are specifications from which the tests are made, and these cover the
syntax of the level (see the todo list); comparing them once by hand, as was done, is not enough for it.

¹⁸ Each version takes the table of reserved words of its own product (`words/mf`; `lrares` of Object COBOL
4.1, Net Express 3.0, 3.1 and 4.0 and Server Express 2.0 and 2.2 SP1, `lhares01` of Net Express 5.0 and 5.1
WrapPack 1 and Server Express 4.0 SP1, SP2 and 5.0, HRLHLHARES01U005 and HRLHLHARES04 of 2.1 to 11.0; checked 2026-12-17),
and `MF"n"` in the source chooses its words up to that level (HRCDRHCDIR4E); a level above that of the
version is refused, as no manual says what it does. Products of one level whose tables differ are versions
apart: at 11 Net Express 3.0 reserves `FORMAT`, 3.1 and Server Express 2.0 and 2.2 SP1 do not; at 12 Net
Express 4.0 (words of object orientation only with `MF-OO`, no names of SQL types, `FORMAT`), Server Express 4.0 SP1 (that of Net Express 4.0 with `NESTED`,
and the words of object orientation at level 11), Server Express 4.0 SP2 and Net Express 5.0 and 5.1, which differ in `INTRINSIC`; at 22 9.0 has `FIXED` only as
context-sensitive, unlike 8.0, 10.0 and 11.0. Tables which are the same are one: 2.1, 2.2 and 2.2 Update 1;
2.2 Update 2 and 2.3; 3.0, 4.0 and 5.0, but for the table of Enterprise Developer 3.0, which lacks `JSON`,
`END-JSON`, `ALLOCATE` and `FREE` though its pages have these statements, so it is taken as incomplete; 6.0
and 7.0; 8.0, 10.0 and 11.0. Left out: what the tables of 2.1 to 5.0 call context-sensitive, and
`CHAR-VARYING` from 6.0 on, which their tables still give to every dialect, the standards of 1974 and 1985
too, but which is an SQL type as the others are (GUID-4F4D6B22 of 11.0) and the only one their context
tables leave out. Tests: `micro_focus_versions_of_reserved_words`, `micro_focus_levels_within_a_version`,
`micro_focus_object_orientation_directive` and `levels_of_micro_focus` in
`crates/cobaltite-parser/tests/dialects.rs`. Levels 13 and 14 take the table of Net Express 5.0, which is that of REUZE Developer 6.0d but for a second row of
`BINARY` (`lhares01` on microfocus.com, 2026-12-17): its levels go up to MF14, "Net Express 6.0 and Server Express
6.0", and none of its words has 13 or 14. ◐: levels 1 to 9 have only the marks of the table of Object COBOL 4.1, a
product of level 10; 15 only those of Enterprise Developer 2.1, as no table of Net Express 6.0 SP1, 5.1 WrapPack 5,
Studio Enterprise Edition 6.0 or Visual COBOL R1 was found (microfocus.com: `documentation/` with
`net-express/nx60`, `nx60sp1`, `nx60sp2`, `nx51ws02` to `nx51ws06`, `server-express/sx51`, `sx51ws05`, `sx60`,
`sx60sp1`, `studio-enterprise-edition/see60`, `visual-cobol/vcr1`, `vcr2`, `reuze/51`, `60`, `60sv` and
`lhares01.htm` answer 404; Wayback Machine:
`supportline.microfocus.com/documentation/books/` `nx51ws02` to `nx51ws06`, `nx60`, `nx60sp1`, `nx60sp2`,
`sx51ws02`, `sx51ws05`, `sx60`, `sx60sp1`, `se60`, `see60`, `studio60`, `vcr1` to `vcr3`, `vc20` to `vc22`,
`ed20`, `ed21`, `mx31` to `mx40`, `lhares01.htm` and `HRLHLHARES01.html`, and the infocenter
`com.microfocus.eclipse.infocenter.studee60ux`, whose other pages are there; amc: `ED21`, `ED22`, `ED22U1`,
`ED22U2` and `ED23` only; 2026-12-17). Server Express 5.0 has the table of Net Express 5.0 (`lhares01.htm` of `supportline.microfocus.com/Documentation/books/sx50/` in the Wayback Machine, seven captures of 2006 to 2012 with one digest), not the Japanese `lhares01.htm` of `SE50` and `SE51` on the amc mirror (2006), which is the table of Net Express 4.0 without the `NESTED` of 4.0 SP1, so not brought up to date. Server Express 4.0 without a service pack and 5.1 have no table here: the Wayback Machine has no `lrares.htm` or `lhares01.htm` of `sx40`, `sx40sp1`, `sx51` or `sx51ws02`, on supportline or on microfocus.com (2026-12-17). 12.0 has no table.

¹⁹ `THREAD-POINTER` is as long as an address, 8 bytes with `P64`: it holds the handle of a thread, which the library routines take as a `cblt-pointer` (`USAGE POINTER`), and the examples pass such an item `BY VALUE` as the thread-id of `CBL_THREAD_IDDATA_GET` (mtwrit and mtcblr of Server Express 2.2, BKMTMTWRITS012 and 014 of Visual COBOL 8.0). No manual gives the size of `FUNCTION-POINTER`, `EVENT-POINTER`, `MONITOR-POINTER`, `MUTEX-POINTER` and `SEMAPHORE-POINTER` (searched on the web too, 2026-12-17), so items with them are refused ("the length of ... is not known"). Tests: `nchar_items` in `crates/cobaltite-interp/tests/micro_focus.rs` and `micro_focus_dialects` in `crates/cobaltite-rules/src/options.rs`. `SYNCHRONIZED` and 64 bits are done (see [more on record layouts](#more-on-record-layouts), notes ²¹ and ²²); the size of `PROCEDURE-POINTER` "with a mainframe dialect" is not decided, but those values of `DIALECT` are refused. ◐: the versions without a Language Reference of their own (levels 1 to 9, 2.2 Update 1 to 2.3, 13 to 15, and 12.0) take the layouts of the nearest version which has one. `SYNCHRONIZED` and 64 bits are done (see [more on record layouts](#more-on-record-layouts),
notes ²¹ and ²²); so is the size of `PROCEDURE-POINTER` "with a mainframe dialect" (see the addresses of Micro
Focus in [options in the source](#options-in-the-source)), though those values of `DIALECT` are refused.

²⁰ All diagrams of the Language References of 3.0 to 11.0 are compared with the grammar (2026-12-17, see
[below](#dialects-and-versions)), but for 10 images which are not to be had (6 of Enterprise Developer 5.0,
one of Visual COBOL 8.0, 3 which are not images).

⁷ Those on which GnuCOBOL and the manual of IBM agree.

⁸ With GnuCOBOL 3.2 and its options `-std=cobol85`, `-std=cobol2002` and
`-std=cobol2014`, on the programs of its test suite. Most of the differences are
syntax which the standard does not have and strict mode does not report.

⁹ Programs can be executed by this standard. It leaves layouts to compilers, so they are those of
GnuCOBOL, and `cobaltite layout` marks what depends on that with `!`. The rules, and how each is
known, are in [ISO1985.toml](../crates/cobaltite-rules/rules/ISO1985.toml).

### Precompilers

Pro\*COBOL of Oracle is taken with `--sql oracle` (`sql = "oracle"`). No option chooses its version, so
each row tells how far that version's programs are understood. The columns are those above, and
**Running**: how far `--input` executes its SQL, with answers from a [description](input.md#sql).

| Precompiler | Version | Syntax after | Strict mode | Reserved words | Running | Reference |
| --- | --- | --- | --- | --- | --- | --- |
| Pro\*COBOL | 1.8 (Precompilers 1.8) | manual, in part ¹¹ | ✘ ¹² | ✘ ¹³ | ◐ ¹⁴ | ✔ supplement and programmer's guide, HTML ([reference](../reference/README.md)) |
| | 8.0.5, 8.1.5, 8.1.6 and 8.1.7 ¹⁵ | manual of 10.2; this one for some points ¹¹ | ✘ ¹² | ✘ ¹³ | ◐ ¹⁴ | ✔ [reference](../reference/README.md) |
| | 9.0, 9.2 | manual of 10.2; this one for some points ¹¹ | ✘ ¹² | ✘ ¹³ | ◐ ¹⁴ | ✔ [reference](../reference/README.md) |
| | 10.1, 10.2 | manual ¹¹ | ✘ ¹² | ✘ ¹³ | ◐ ¹⁴ | ✔ [reference](../reference/README.md), also in Japanese |
| | 11.1, 11.2 ¹⁵ | manual of 10.2; this one for some points ¹¹ | ✘ ¹² | ✘ ¹³ | ◐ ¹⁴ | ✔ [reference](../reference/README.md); in Japanese 11.2, and 8 chapters of 11.1 |
| | 12.1, 12.2 | manual of 10.2; this one for some points ¹¹ | ✘ ¹² | ✘ ¹³ | ◐ ¹⁴ | ✔ [reference](../reference/README.md), also in Japanese, with release notes |
| | 18, 19 | manual of 10.2; this one for some points ¹¹ | ✘ ¹² | ✘ ¹³ | ◐ ¹⁴ | ✔ [reference](../reference/README.md), also in Japanese, with release notes |
| | 20, 21 | manual of 10.2; this one for some points ¹¹ | ✘ ¹² | ✘ ¹³ | ◐ ¹⁴ | ✔ [reference](../reference/README.md); 20 also in Japanese, 21 with release notes |
| | 23 | manual of 10.2; this one for some points ¹¹ | ✘ ¹² | ✘ ¹³ | ◐ ¹⁴ | ✔ [reference](../reference/README.md), with release notes |
| | 26 | manual of 10.2; this one and its syntax diagrams for some points ¹¹ | ✘ ¹² | ✘ ¹³ | ◐ ¹⁴ | ✔ [reference](../reference/README.md), also in Japanese |

¹¹ The grammar and what is executed follow the Programmer's Guide of 10.2, whose pages the documents cite
(G). Where it is unclear or silent, the other versions were read, and [input.md](input.md) and
[todo.md](todo.md) name them at each point: for example the pseudotypes, `WHENEVER ... DO CALL`, and
`COMMIT ... RELEASE`, which follows the syntax diagram of 26. Precompilers 1.8 was read only for such
points.

¹² No version of Pro\*COBOL is chosen: the statements of all versions are taken in any, so those which
came later, such as the statements of LOBs in 8.1.5 and `ENABLE THREADS` in 8.1.6, are not reported for
an older one. SQL which the grammar does not know is skipped and reported, as for other precompilers.

¹³ Its keywords (appendix B) are not refused as names, as the manual contradicts itself: its own
programs use some of them as host variables. See todo.md.

¹⁴ The same for each version. Executed: queries, cursors (also scrollable ones, and `WITH HOLD`),
`INSERT`, `UPDATE`, `DELETE` and `RETURNING`, host tables and `FOR`, `VARCHAR` and `EXEC SQL VAR`,
indicators, dynamic SQL of methods 1 to 4 and ANSI dynamic SQL, `COMMIT`, `ROLLBACK` and savepoints,
`WHENEVER`, `CONNECT` and `AT`, the pseudotypes as host variables, `ALLOCATE` and `FREE` (also of tables),
runtime contexts, `ENABLE THREADS`, the statements of LOBs with BFILEs from the description, cursor variables
which a block of PL/SQL opens with the rows of its answer, the flags of `SQLWARN` (also from an answer) and a
text cut in characters for `PIC N`, the SQLCA which MODE=ORACLE needs in the scope of each statement (GLOBAL
with NESTED=YES, EXTERNAL from `SQLCA.ANX`), the types of bytes VARCHAR, VARRAW, RAW, LONG RAW, LONG VARCHAR
and LONG VARRAW for a `PIC X` in ANSI dynamic SQL, and the options in
[Options of Pro\*COBOL](input.md#options-of-procobol), with ASSUME_SQLCODE, DBMS, PICX, SELECT_ERROR,
COMMON_PARSER, DEFINE, NESTED and ORACA. With ORACA=YES the ORACA is filled after each statement:
the text, the file and the line of the statement; the statistics of the cursor cache are not known
after COMMIT and ROLLBACK, as there is no database. The routines of SQLLIB `SQLGLM`, `SQLGLS`, `SQLADR`, `SQLPRC`, `SQLPR2` and
`SQLNUL` are called as well, and method 4 with its SQLDA works in compiled programs too.
Refused, with the reason: what the manual calls an error of LOBs and cursor variables without saying which,
cursor variables in dynamic SQL, which the manual does not support, and those in
[Statements of Pro\*COBOL which are refused](input.md#statements-of-procobol-which-are-refused). A block of
PL/SQL is executed as a `CALL`
is, by its answer; the PL/SQL in it is not, though its structure is parsed to find its tables and what it
does with its host variables (see [Finding dynamic SQL](input.md#finding-dynamic-sql)).
What else is open is in todo.md.

¹⁵ The manuals differ in what each version has: 8.0.5 has cursor variables, but no LOBs, `SQL-CONTEXT`,
`SQL-ROWID` or ANSI dynamic SQL; 8.1.5 has them, and runtime contexts, but says "Multithreaded
applications are not supported in Pro\*COBOL"; 8.1.6 adds `ENABLE THREADS` and THREADS=YES. From 11.1
on, `COMMON_PARSER=YES` does not take a host variable without a colon in `INTO`; its default, `NO`, is
taken here unless `--precompiler-option COMMON_PARSER=YES` is given, which refuses it. With DBMS=V7 or V8
a host table without indicators which gets a text too long is refused, as the guide of 8.0.5 has ORA-01406
for it (10-6).

OpenESQL, the precompiler of Micro Focus, is chosen with `sql = "openesql"` (`--sql openesql`); its SQL is
parsed whatever `--sql` says.

| Precompiler | Version | Syntax after | Strict mode | Reserved words | Running | Reference |
| --- | --- | --- | --- | --- | --- | --- |
| OpenESQL (Micro Focus) | Visual COBOL 11.0 | manual ¹⁶ | ✘ | ✘ | ✔ ¹⁶ with `sql = "openesql"` or the directive `SQL` | ✔ 埋め込み SQL 文, Japanese HTML ([reference](../reference/README.md)) |

¹⁶ Each statement of 埋め込み SQL 文 (HRDBRHESQLOE01) is parsed, with the formats of its syntax and the
examples of its pages (the test `openesql` of the parser): `EXECSP`, `QUERY ODBC`, `BEGIN TRAN`,
`SAVE TRANSACTION`, `GET NEXT RESULT SET`, `RESET CONNECTION`, `SYNCPOINT`, `GET HDBC`, `GET HENV`,
`BIND`, `GET` and `UNBIND CONNECTION`, `INTO` before an `INSERT`, `UPDATE` or `DELETE` with the
`OUTPUT` of SQL Server, `FOR` before `AT`, the options of `DECLARE CURSOR`, its cursors of stored
procedures, of `QUERY ODBC` and of `OUTPUT`, `:R = CALL` and named and directed parameters, the six
formats of `CONNECT` with `WITH PROMPT` and `RETURNING`, `SET AUTOCOMMIT`, `CONCURRENCY`, `OPTION`,
`SCROLLOPTION`, `TRANSACTION ISOLATION`, `TRACELEVEL` and `ERRORMAP`, `SET :H = CURRENT CONNECTION`,
`CURRENT DATABASE` and `OPTION`, `GET CURRENT DIAGNOSTICS`, `DESCRIBE CURSOR`, `FETCH PREVIOUS`,
`WHENEVER ... PERFORM` without `DO`, `ROLLBACK TO` without `SAVEPOINT`, `TRAN` of `COMMIT` and
`ROLLBACK`, `INSERT` without `INTO`, and `INTO` after `FROM`, as in the example of `SET OPTION`. The
example of `QUERY ODBC` has `TABLETYPE` where its syntax has `TYPE`; both are taken. What OpenESQL
shares with Pro\*COBOL and Db2 is one grammar; the semantics know which host variables these statements
set (`GET HDBC`, the result of `CALL`, `RETURNING` of `CONNECT`), and `WHENEVER ... PERFORM` performs the
paragraph, as `DO PERFORM` does. Without `sql = "openesql"`, `cobaltite run` refuses what is only of OpenESQL.
The directive `SQL` of Micro Focus in the source chooses OpenESQL too, as `DBMAN=ODBC` is its default for native
code (HRDBRHSQLO0H); what its options do is in [input.md](input.md#openesql).
With it, these statements are executed with the answers of the description, as the others are
([input.md](input.md#openesql)), and the built-in `SQLCA` is that of the page SQLCA データ構造体 (HRDBRHESQL15):

- `BEGIN TRAN`, `SYNCPOINT`, `RESET CONNECTION`, `BIND` and `UNBIND CONNECTION`, `SAVE TRANSACTION`, `TRAN` of
  `COMMIT` and `ROLLBACK`, and the settings of `SET` get `sqlcode`, or what `other-sql` says. `SET :H = CURRENT
  CONNECTION`, `GET HDBC`, `RETURNING` of `CONNECT`, `INTO` before an `INSERT`, `UPDATE` or `DELETE` with
  `OUTPUT`, and `:R = CALL` get a row; `EXECSP` and named and directed parameters are those of a `CALL`. A
  cursor can be of a stored procedure, of `QUERY ODBC` or of `OUTPUT`; `KEYSET`, `DYNAMIC` and `STATIC`
  scroll, and `FORWARD` does not (SET SCROLLOPTION). `AT` after `FOR` is that of the statement, and `FOR`
  before `SELECT ... INTO` is as with Pro\*COBOL: as many rows as the smallest of the tables, of `FOR` and of
  the rows (SELECT INTO).
- `WHENEVER SQLWARNING` is the SQLCODE +1, and another positive one than 100 is none of the conditions
  (WHENEVER). A `SELECT ... INTO` which finds more rows keeps the first, with +1, `21000` and `SQLWARN4`, as
  without `CHECKSINGLETON`, `NOCHECKSINGLETON` and `ANSI92ENTRY` (SELECT INTO, CHECKSINGLETON). `FETCH` puts the
  rows which it got into `SQLERRD(3)` (FETCH). `SQLERRD(1)` and `SQLERRD(2)` are the number and the severity
  of an error of the server, which the description does not give: a program which looks at them is refused.
- Still refused, as the pages leave it open: `FOR` before `EXECUTE IMMEDIATE`, which has no host
  variables; `QUERY ODBC` and `OUTPUT` without a cursor or `INTO`; `SET AUTOCOMMIT ON`, which commits each
  statement, with nothing on what that does to the cursors which are open (CLOSE_ON_COMMIT only tells that
  `COMMIT` closes those without `WITH HOLD`); and `FETCH PREVIOUS`, which the page of FETCH has beside `PRIOR`
  as 一つ前の行 and 前の行. Refused as they cannot be done here: `WITH PROMPT`, which asks in a dialog;
  `DATASET`, only for the OpenESQL Managed Runtime; `DESCRIBE CURSOR`, as the SQLDA of OpenESQL is not
  executed. `CALL` with tables calls the procedure as if once for each row, of all of them or as many as `FOR`
  says, and one argument which is a table makes all others tables (ストアド プロシージャおよび結果セットの操作);
  `CALL` with only some arguments tables, or with tables and a return value, is refused. `GET NEXT RESULT SET` gives 0 while
  there is another result set and 100 and `02000` after the last (GUID-B5756FC8; the answer of `OPEN` has them
  in `result-sets`, [input.md](input.md#openesql)); `AT` before it is refused.

Searched on the web (2026-12-17) for these: "OpenESQL FETCH PREVIOUS PRIOR difference Micro Focus embedded
SQL" (the English pages have the same words; Informix has them as synonyms, which is not the manual of
OpenESQL), "OpenESQL "SET AUTOCOMMIT ON" cursor closed commit Micro Focus" (CLOSE_ON_COMMIT and the
AUTOCOMMIT directive of Visual COBOL; Ingres, another product, commits at CLOSE), and "Micro Focus OpenESQL
CALL "FOR :host_integer" stored procedure host arrays" (the page of stored procedures, which is now in
reference). Searched on the web (2026-12-17) for what the manual leaves
open, with "OpenESQL "QUERY ODBC" TABLETYPE Micro Focus" and "Micro Focus OpenESQL "SET :host_variable"
"OPTION" DATEDELIM embedded SQL": the results show the same example with `TABLETYPE` in the English pages of
Visual COBOL 3.0 and 6.0 on microfocus.com; nothing was found on what `SET :H = OPTION` with a value means, nor on the character
of `DATEDELIM` without quotes, which is not taken.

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
| 64-bit | ✘ | ✔ ²² | ✔ | ✔ | ✔ |
| `SYNCHRONIZED` | ✔ | ✔ ²¹ | ✔ | ✘ ⁴ | ✔ |
| `USAGE BIT` | – | ✘ | ✔ | ✔ | ✔ |

⁴ Such items are reported as uncertain, and have no offset.

²¹ By default (`NOIBMCOMP`) the clause is documentary only (HRLHLHPDF40N); with `IBMCOMP`, `COMP` and `COMP-5`
are aligned on their size (HRLHLHCLANU936, 938). Uncertain, with no offset: `POINTER`, `PROCEDURE-POINTER`,
`PROGRAM-POINTER`, `INDEX`, `COMP-1`, `COMP-2` and `OBJECT REFERENCE` with `SYNC` under `IBMCOMP` (HRLHLHCLANU944
and 945 give no count of padding bytes); binary items with `SYNC` under `MFSYNC` (HRCDRHCDIR83); every alignable
item under `ACUSYNC` or `DIALECT"ACU"` (GUID-363C40C7). Tests: `micro_focus_sync_is_documentary_by_default`,
`micro_focus_sync_with_ibmcomp`, `micro_focus_mfsync_is_uncertain` and `micro_focus_acusync_is_uncertain` in
`crates/cobaltite-semantics/tests/model.rs`, and `synchronized_items` in `crates/cobaltite-interp/tests/micro_focus.rs`.

²² With `$SET P64` or `--directives P64`, for layouts only: `POINTER`, `PROCEDURE-POINTER` and `PROGRAM-POINTER`
take 8 bytes (HRCDRHCDIR92; HRLHLHCLANU945 of 8.0 to 11.0), `OBJECT REFERENCE` and `INDEX` stay 4 (HRLHLHPDF40Q).
Runs are refused, as `P64` sets `RTNCODE-SIZE"8"`. Tests: `micro_focus_64_bits` in
`crates/cobaltite-semantics/tests/model.rs` and `micro_focus_run_time_directives` in
`crates/cobaltite-rules/src/options.rs`.

### What does not depend on the dialect

- Names, flow of control and use of data are found for all dialects.
- Projects and the desktop application offer the dialects with record layouts, and all
  dialects and versions for strict mode.

Programs are executed by the rules of IBM, Micro Focus, GnuCOBOL or the COBOL 85 standard only, see
[below](#executing-programs). For Micro Focus 54 of the 57 rules are known. Programs which depend on
the others are refused, and a rule file can [add them](semantic-rules.md#run-time-rules).

### Numeric literals as arguments of CALL

They are compared with the parameter only where it is known how they are passed:

| Dialect | `CALL 'SUB' USING 5` |
| --- | --- |
| IBM | a remark: its Language Reference allows this only `BY VALUE` |
| GnuCOBOL | `COMP-5` of 4 bytes if it fits, else of 8; always 8 with a decimal point, which is dropped. Measured with cobc 3.2 |
| Micro Focus | an integer of 32 bits without its decimal point, in `COMP-X` if it is not negative and in `COMP` if it is. Also with addresses of 8 bytes: the sentence of HRLHLHPDF804 has no condition, while the one on `BY VALUE` beside it tells 32 and 64 bits apart |
| NetCOBOL | refused: its Language Reference has no numeric literal among the arguments of `CALL` |
| COBOL2002 | only `BY VALUE`, where it is 4 bytes in binary; elsewhere it is refused |
| the others | not known: ACUCOBOL-GT, RM/COBOL, HP NonStop COBOL and the ISO standard (1985, 2002, 2014 and 2023) |

### Null-terminated literals of Micro Focus

`Z"…"` is an alphanumeric literal with a null byte `X"00"` after its characters, which `LENGTH OF` counts:
"a nonnumeric literal can be null-terminated (i.e. have a null byte x"00" at the end of the lietral) by
expressing it as: Z"string"" (lhclan of Server Express 5.1, Net Express 5.0 WS3 and 6.0; HRLHLHCLANU014F001).
The older Language References do not have that sentence, but the books of Server Express 2.0 and 4.0 SP2
use such literals (prenvi, where `strlen` of C measures `z"Hello world"` without the null, and opfwcm), so
they are taken from level 11 on; Object COBOL 4.1, level 10, has none, and below 11 strict mode reports
them (tests `null_terminated_literals` of the parser and the interpreter, and `oo-components-mf` compiled
and in Java). For the other dialects they are refused.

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

`run` and `compile` execute them. `PERFORM` and a function give each parameter `BY VALUE` a copy, which is first
moved as `MOVE` would, and make a parameter `BY REFERENCE` the argument itself; `BY CONTENT` passes a copy of it.
The section's way wins over that of the statement, as example 6 of GUID-B798A606 says. A parameter without an
argument gets its default. The `RETURNING` item is moved to the item after `RETURNING` of the `PERFORM`, or is the
value of the function; functions are performed before their statement, those in arguments first. `DECLARE` gives
its items their values each time it is executed. A section can perform itself, as the Fibonacci example of
GUID-5F718DAC does: each `PERFORM` keeps the parameters, the `RETURNING` item and the locals of the section, and what
its statements use, and gives them back after it. In a recursive program each call has its own items of `DECLARE` and
of parameterized sections, as at first, as `DECLARE"2"`, the default, allocates them each time their block is entered,
and `DECLARE"1"` puts them in `LOCAL-STORAGE` (GUID-E7356F19). Control which goes on into a parameterized section ends the
program, as HRLHLHPDF601 does not allow it. The examples of GUID-B798A606 give the output shown there; that of
example 2 has `i0 =` for `i1 =`, that of example 6 one digit less than `BINARY-LONG` has, and example 4 writes
`b(a(8,9 + c(5)))` with an output for two arguments, while a comma is only a separator with a space after it
(HRLHLHCLANU904), so `8,9` is a decimal here. Enterprise Developer 9.0 has the same page; 10.0 and 11.0 have none.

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
| CICS Transaction Server | 5.2; 5.3 for `DOCUMENT` and `WEB` and the values of EIBFN, with pages of 5.4 and 5.5 for media types and CVDAs | the commands |
| Language Environment | z/OS 1.13 | the symbolic feedback codes |
| Hitachi HiRDB | 10 | SQLCA, SQLDA, SQLCSNA |
| Micro Focus Dialog System | 2; for character mode that of Net Express 3.0 | the control blocks `DS-CNTRL.MF`, and `DS-CNTRL.ANS` for character mode. The two with the same name have other items. Which one is meant is told by the names in the program itself, such as `DS-SYSTEM-ERROR-NO` or `DS-PANEL-NAME` for character mode. Without any it is the one for graphical screens. `--dialog-system graphical` or `character`, and `dialog-system` in a `cobaltite.toml`, say it. |
| Db2 for z/OS, Oracle Pro\*COBOL, IBM MQ, OpenTP1 | we did not note it | copybooks, and what the precompilers make of items |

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
| Calls between programs, also by `EXEC CICS LINK` and `XCTL`, and by `RETURN TRANSID` and `START` if `[cics.transactions]` in `cobaltite.toml` (or `--transaction`) says which program a transaction starts; with containers and the data of `START`. A call with an item goes to the programs which its `VALUE`, `MOVE` of a literal and `MOVE` from another item of which these are known give; for the others `check` tells why they are not known, such as `ACCEPT` or a parameter | `check` with several files | ✔ in projects |
| Items and constants of the wrong type or length | `check` | ✔ |
| Flow of control | `flow`, as text | ✔ as a diagram |
| Where items are set and used | `uses` | ◐ references, without telling which |
| Flow of data to files, tables, screens and programs | ✘ | ✔ as a diagram |
| Definitions, references, search in a project | ◐ `find`, see [below](#exporting-a-project-and-finding-in-it) | ✔ |
| Executing programs | `run`, `ir` | ✔ in a terminal, with a description (`--input`) or arguments; without `--switches`, `--mcs` and `--debugging` |
| SQL which programs put together, found by executing them | `sql` | ✔ in the diagram of data |
| Messages between programs which run at the same time, see [communication.md](communication.md) | `mcs`, and `--mcs` for `run` | ✘ |
| Translating to Java | ◐ `java` | ◐ the same |
| Editing sources | – | ✘ |
| Export of calls, external programs and copybooks to CSV, see [below](#exporting-a-project-and-finding-in-it) | `export` | ◐ the overview, export to CSV |

### Exporting a project, and finding in it

`cobaltite export --project DIR -o OUT` indexes the project as the desktop application and the
language server do, with the same index, and writes four CSV files (RFC 4180) to the folder `OUT`.
Paths are relative to the project.

| File | Columns |
| --- | --- |
| `calls.csv` | `file`, `line`, `caller`, `callee`, `kind`, `name`, `found`, `unknown`: one row for each program a call can go to; `found` is the file of that program in the project, empty for an external program; for a call of which the programs are not known, one row with an empty `callee` and why they are not known in `unknown` |
| `external.csv` | `program`, `caller`, `file`, `line`: the calls to programs which are not in the project |
| `missing-copybooks.csv` | `copybook`, `library`, `file`, `programs`, `copied in`, `line`: the copybooks which were not found; `file` is the program's file, `copied in` the file with the `COPY` |
| `copybooks.csv` | `copybook`, `path`, `file`, `programs`, `copied in`, `line`: where each copybook which was found is copied, and by which programs |

`kind` is `static` for a call with a literal and `dynamic` for one with an item. Options of the
compiler which make a call with a literal dynamic, such as `DYNAM` of IBM, are not looked at. The
programs of a call with an item are those which `check` finds: its `VALUE`, `MOVE` of a literal and
`MOVE` from another item of which these are known.

`cobaltite find --project DIR …` answers with the same index, as CSV on the standard output:

| Form | Answer |
| --- | --- |
| `find callers PROG` | the calls to `PROG`, with the columns of `calls.csv` |
| `find callees PROG` | the calls from `PROG` |
| `find path FROM TO` | the shortest chain of known calls from `FROM` to `TO`: `step`, `program`, `file`, `line` of the call; exit code 1 if there is none |
| `find table NAME [OPERATION]` | `program`, `table`, `operation`, `file`, `line`: the programs which use the table, by its whole name or its last part (`CUSTOMER` finds `SHOP.CUSTOMER`); `OPERATION` is `SELECT`, `INSERT`, `UPDATE`, `DELETE` or `MERGE` |
| `find copies COPYBOOK` | where the copybook is copied, with the columns of `copybooks.csv` |

The tables come from the `EXEC SQL` in the source only, not from dynamic SQL, which only
[`cobaltite sql`](input.md#finding-dynamic-sql) finds. The table a statement changes has the
statement's operation, the tables it reads have `SELECT`; `DECLARE CURSOR` counts as `SELECT`.

## Source formats and embedded languages

| | State |
| --- | --- |
| Fixed, free, variable, TANDEM format | ✔ |
| Other formats, such as COBOLX of GnuCOBOL | ✘ |
| Conditional compilation: `>>IF`, `>>EVALUATE`, `$IF` | ✔ |
| `COPY` with `PREFIXING`, `SUFFIXING` and `JOINING` | ◐ by the manual of Micro Focus (HRLHLHCOMP02 of Visual COBOL 11.0), not compared with the compiler. `PREFIXING` and `SUFFIXING` put their words before and after the names after a level number but `FILLER`, after `REDEFINES` but in an entry of level 01, the names and qualifiers after `RENAMES`, and in `OCCURS` the index names and the names and qualifiers after `KEY IS`; other references to these names are not changed. A copybook with `ADDRESS` in it is left out, as the page also names address names, which it does not explain (the English page of Visual COBOL 7.0, kept by the Wayback Machine on 2024-11-11, says "address name" too). The formats have no dialect icon there either, so they are taken where `PREFIXING`, `SUFFIXING`, `JOINING` and `DISJOINING` are reserved: from `MF"13"` with the products whose table has them (3.0 to 11.0, HRLHLHARES01U005), not with 2.3 or earlier, `NOMF` or `DIALECT"OSVS"`; elsewhere the copybook is left out, with a problem (tests `copy_prefixing`, `copy_joining_names` and `copy_formats_need_their_words` in `crates/cobaltite-parser/tests/micro_focus.rs`). `JOINING w AS PREFIX` without `DISJOINING` puts `w-` before the names after a level number and after `REDEFINES` but in an entry of level 01, and `AS SUFFIX` `-w` after them; for Fujitsu only for its descriptors of `XMDLIB` and `XFDLIB`, also in level 01 (NetCOBOL V11.1 Language Reference). With `DISJOINING` it replaces the parts of words up to or from a hyphen. Elsewhere the copybook is left out, with a problem |
| Conditional precompilation of Pro\*COBOL: `EXEC ORACLE DEFINE`, `IFDEF`, `IFNDEF`, `ELSE`, `ENDIF` | ◐ each on a line of its own, as a directive; one over more lines refuses the program, as does any of them where the precompiler is not that of Oracle (`--sql oracle`). A symbol is defined by `EXEC ORACLE DEFINE` or by `-D`, as by `DEFINE=` of the precompiler. Pro\*COBOL defines some symbols itself where it is installed, of which its manual names CMS, MVS, UNIX and VMS: unless defined, these refuse the program. Any other symbol counts as not defined, and a remark names those which did (G 2-18) |
| `EXEC SQL` | ◐ common statements; the rest is skipped. Comments `/* ... */`, also the hints of Oracle, are comments, as in its SQL Language Reference: not in the text of a statement; `--` is not. With `sql = "oracle"` (`--sql oracle`), a name without a colon in the `INTO` of `SELECT` and `FETCH` is a host variable if it is an item, as Pro\*COBOL takes it: its FIPS flagger lists this as an extension of Oracle, in all its manuals from Precompilers 1.8 to 26ai (FIPS option). From 11.1 on, its unified parser (`COMMON_PARSER=YES`) does not take it, and with that option (`--precompiler-option COMMON_PARSER=YES`, see input.md) it is refused; the default is `NO`. Not for other precompilers. The copybook of `EXEC SQL INCLUDE` is looked for in the order of the INCLUDE option in the manual of Pro\*COBOL: in the folder of the program, which stands for the current directory of the precompiler, then in the folders of copybooks in their order, and last in the built-in copybooks, for its folder of standard files |
| `EXEC CICS` | ✔ commands and their options; EIB fields |
| `EXEC DLI` | ✔ |
| `CALL 'CBLTDLI'` | ◐ for the flow of data a call like any other; executed with `--input`, see [dli.md](dli.md) |
| `EXEC HTML` and others | ◐ the text is kept, and not looked into |

How long parsing takes, in µs a line, as `parse_speed time` and `parse_speed time sql`
measure it on the machine of the tests: made-up COBOL of 1,000 to 30,000 lines takes 37
to 44, as before. Embedded SQL takes longer, and longer the deeper subqueries are nested,
as each level of parentheses in `SQL.kg` has a `%upto` and a `%balancing` of its own:

| Subqueries nested | 1 | 2 | 3 | 4 | 5 | 6 | 2,000 lines of SQL |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Before | 176 | 318 | 481 | 663 | 873 | 1,106 | 581 |
| Now | 117 | 197 | 285 | 389 | 514 | 658 | 345 |

Every limiter is tried at every token, and every balancer at every token looks for what
opens or closes a pair; each try reads on, and so has the others try theirs. Now a try
first looks at the token which comes next, once for each place, and a parser which can
not start with it is not tried. This is done only where trying would not tell the
balancers about the tokens it reads: in the tries of the balancers themselves, and where
there is no balancer. Elsewhere the balancers remember what they found while a limiter
was tried, and not trying changes the trees (`embedded_select_with_a_subquery`): a
balancer notes a pair at the token before its parenthesis, and tries what closes it with
the limits which apply. In `WHERE X NOT IN ( SELECT Y FROM T2 ) ORDER BY A` the
`%notnested ')'` of the subquery stops the stream at its `)`, so the balancers of the
`WHERE` around it do not find that `)` closes their pair when the parser reads `T2`.
They find it only while the `whereBoundary` of the `WHERE` is tried at `T2`, as limits
do not apply then, and keep it for when the parser reads `T2` again. Koopa does the same:
keeping such matches is its fix for this program (37fc33c, which brought the test), but
nothing there tells why the balancers can not find the `)` again by themselves. The
trees did not change: the tests, the golden files in full, and `parse_speed digest` of
the made-up SQL (`parse_speed write-sql`) and of the programs of the tests give the same
as before.

Remembering what came of rules where balancers listen, by all that the balancers
remember and the limiters in their order, and putting back what they were left with,
gave the same trees, but took longer: only 22% of the matches at six levels were found
again, as in the others what the balancers remember or the order of the limiters is not
the same (939 µs a line at six levels, 495 for 2,000 lines of SQL). So it is not done.

## Executing programs

`cobaltite run` refuses a program with anything which is not supported. It follows the
rules of `--dialect IBM`, the default, `--dialect MF`, `--dialect GC` or `--dialect ISO:1985`, and refuses the
other dialects. Those of IBM and Micro Focus are from their manuals; those of GnuCOBOL are what cobc 3.2
does with its default configuration. For the standard see ⁹ [above](#dialects-and-versions).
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
  rule 8). COBOL2002 has constants only in `BY VALUE`, where a numeric one is 4 bytes in binary (16.3.2 of
  the 拡張仕様編, 17.1.3 of the ユーザーズガイド). Both are refused elsewhere.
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
have them because an editor has removed them. In the format VARIABLE it is column 250, as with cobc 3.2.
`REPLACING` and `REPLACE` find the words of debugging lines as if the `D` were not there, by the manual of
IBM, and for all other dialects but GnuCOBOL: for cobc 3.2 these lines are comments. `cobaltite run`
and `java` execute them if the program is `WITH DEBUGGING MODE`. With cobc that clause is also for all
programs which come after it in the file.
In the text which `REPLACING` and `REPLACE` compare, a hyphen is no separator, by the standard (4.2.1, Separators) and the
Language Reference of Micro Focus: `==AB1234==` does not match in `AB1234-NAME`. Parentheses and colons are separators,
so pseudo-text such as `==(TAG)==` matches in `(TAG)-WEEK`, as in the example of Micro Focus for partial words.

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

#### National and DBCS items of Micro Focus

For Micro Focus they are refused too, with this reason. What its manuals tell:
- `USAGE NATIONAL` is UTF-16 (HRLHLHPDF40Q from 6.0 on; HHNLCHUNIC01), in the byte order of the
  machine, which is the low byte first on Intel, unless the directive `UNICODE"PORTABLE"` is given
  (HHNLCHUNIC03; HRCDRHCDIR8B); as these items are refused, `UNICODE"PORTABLE"` changes nothing
  here. `NX"…"` gives the code units, the high byte first (HHNLCHUNIC05).
- `N"…"` is converted to UTF-16 at run time, from the code page of the locale (HHNLCHUNIC02). With the
  default `NSYMBOL"DBCS"` it is a DBCS literal, and `PIC N` without `USAGE` is DBCS (HRCDRHCDIR8A).
- National `SPACE` is `NX"0020"`, `HIGH-VALUE` `NX"FFFF"`, `QUOTE` `NX"0022"` (HRLHLHCLANU014F004, 6.0 on);
  justified items are padded with `NX"0020"` (HRLHLHPDF40B). `NATIONAL"2"` allows numbers and edited
  items with `USAGE NATIONAL`, `NATIONAL"1"` is the default (GUID-485FD903).

What they do not tell, in no version: how a national item is displayed or accepted (HRLHLHPDF80D,
HRLHLHPDF801), how it is compared, with which collating sequence, and with alphanumeric items (HRLHLHPDF60A,
HRLHLHPDF60C), and how alphanumeric items and numbers become national in a `MOVE`. Up to 4.0 that `MOVE` is
not allowed, with no conversion; from 5.0 on the table of HRLHLHPDFA02 allows it, but no rule says how.
`ZERO` and `LOW-VALUE` are not given for national items. Two pages disagree on what `PIC N` is: USAGE
(HRLHLHPDF40Q) makes it national, HRLHLHCLANU950 makes it `DISPLAY-1`; `NSYMBOL` settles that. DBCS items
are padded and compared with the space of two bytes of the code page, which is not known. We looked in the
Japanese manuals of Visual COBOL and Enterprise Developer 3.0 to 11.0, with the pages on Unicode of the
Programmer's Guide (HHNLCHUNIC01 to 05) and the directives `NATIONAL`, `NSYMBOL`, `UNICODE`, `NCHAR` and `DBCS`
of 5.0, 8.0 and 11.0, in Net Express 3.0 to 4.0, Server Express 1.0 to 5.0 and Object COBOL 4.1. Net Express
4.0 is the first with national literals and `USAGE NATIONAL`; the older ones only have `NATIONAL-OF`,
`DISPLAY-OF` and `CHAR-NATIONAL`. Moves between national items alone could be executed, but a program cannot
show or compare them.

Items with `USAGE NCHAR` or `JAPANESE`, the extensions of Micro Focus for characters of two bytes, take two
bytes for each `N`, `B`, `/` and `0` of their picture, and `SYNCHRONIZED` is ignored (HRLHLHEDBC0N,
HRLHLHEDBC0O of Visual COBOL and Enterprise Developer 3.0 to 11.0). So records which have them are laid out, and
can be moved and written as a whole. The items themselves are refused. Their characters are in the code page of
the locale, Shift JIS or EUC (HRLHLHEDBC0N; National Language Support of Object COBOL 4.1). The code page
decides the space of two bytes with which `MOVE` pads and comparisons fill in (HRLHLHEDBC0T, HRLHLHEDBC0Y). And
`MOVE` turns characters of one byte into the characters of two bytes which match them, but no manual has that
table. We looked in the Japanese manuals of Visual COBOL and Enterprise Developer 3.0 to 11.0, Net Express
3.0 to 4.0, Server Express 1.0 to 5.0 and Object COBOL 4.1.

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
in the text. Enterprise COBOL 6.4 has no `FRACTION-PART`, `CONCATENATE`, `SUBSTITUTE` and
`SUBSTITUTE-CASE`. Their names are then those of functions of the user, as its Language Reference has
it, and the program is refused. So are the functions which the version of IBM in `syntax` of the rules
does not have yet, by the Language Reference of that version: `TRIM` with `IBM:6.1`, for example. 5.1 has
those of 5.2, as the Migration Guide of 6.4 tells what 5.1 changed. Of a version which is not among these,
the functions are not known, and every one is refused.

For Micro Focus the same goes by the level of `MFLEVEL` in `syntax` (`syntax = "MF:21"`), with the
functions of its Language References (`OF_MF` in `crates/cobaltite-ir/src/functions.rs`). The level, as the version of IBM, is that of `--dialect` when it has one, as `--dialect MF:12`, also with `--rules`, and otherwise that of `syntax`; the options in the source take it too (`FLAGCD`). Net Express 3.0,
3.1 and 4.0, Server Express 2.0 and Visual COBOL and Enterprise Developer 3.0 and 4.0 (levels 11 to 19)
have the same 56 functions (`lrpdf7.htm`, `HRLHLHPDF795`). 5.0 (level 20) adds `ULENGTH`, `UPOS`, `USUBSTR`,
`USUPPLEMENTARY`, `UVALID` and `UWIDTH`; 6.0 (21) `BIT-OF`, `BIT-TO-CHAR`, `BYTE-LENGTH`, `HEX-OF`,
`HEX-TO-CHAR`, `NUMVAL-F`, `TEST-NUMVAL`, `TEST-NUMVAL-C`, `TEST-NUMVAL-F`, `TRIM`, and `BOOLEAN-OF-INTEGER` and
`INTEGER-OF-BOOLEAN`, which have pages but no line in the table; 7.0, of the same level, `TEST-DATE-YYYYMMDD`
and `TEST-DAY-YYYYDDD`; 8.0 (22) `COMBINED-DATETIME`, the five `FORMATTED-` functions,
`INTEGER-OF-FORMATTED-DATE`, `SECONDS-FROM-FORMATTED-TIME`, `SECONDS-PAST-MIDNIGHT`, `TEST-FORMATTED-DATETIME`
and `UUID4`; 9.0 `CONTENT-OF`, which only its books have, not those of 10.0 and 11.0. A level has the
functions of all its products. Visual COBOL and Enterprise Developer 2.1 to 2.3 (levels 16 to 18) have the 56 too
(HRLHLHPDF795 of ED21, ED22, ED22U1, ED22U2 and ED23 on amc.rocketsoftware.co.jp). Levels 13 to 15 (Net Express 5.1 WS2
to 6.0 SP1, Visual COBOL R1, HRCDRHCDIR4E), whose books are not here, are taken to have the 56 of the levels before and
after them. Object COBOL 4.1 (level
10, its default) has 53 of the 56, all but `YEAR-TO-YYYY`, `DATE-TO-YYYYMMDD` and `DAY-TO-YYYYDDD` (section 11.9
of `lrpdf7.htm`). Levels 7 and 8 have the 42 of the 1989 Addendum, the other 11 are refused: Microsoft COBOL 4.5
(level 7, "MF(7)") supports them fully (README.DOC of its first disk, "Intrinsic Functions"), and the help of Microsoft
COBOL 5.0, whose default is `MF "8"` (topic MF of cobol2.hlp), lists these 42 (topic "Intrinsic Functions" of
cobol1.hlp). Below level 7 there are none: `FUNCTION` is a new reserved word "when using MF(7)" (CBL-CMPT.DOC of 4.5;
`lrares.htm`). No book or release note of level 9 (COBOL 3.1, COBOL Workbench 3.1) was found, so its functions are not known and
every one is refused; it has those of level 8 and maybe some of the 11 which level 10 adds. Searched on 2026-12-17: the
books here (Server Express 4.0 SP2, Object COBOL 4.1, the change notes of COBOL 4.0.5 for DG/UX); the manuals on
amc.rocketsoftware.co.jp and all of that site in the Wayback Machine (nothing older than Net Express 4.0 and Server
Express 2.2); archive.org, where "Micro Focus COBOL for DOS, Windows and OS/2" (1993) can only be borrowed and its text
is not given, and the other Micro Focus items are books of Personal COBOL, Object COBOL and Workbench; the disks of
Microsoft COBOL 4.5 and 5.0 (archive.org); the help of Microsoft COBOL 5.0 (cobol1.hlp, cobol2.hlp, cobol3.hlp, as HTML on
dos-help.soulsphere.org), which is level 8; bitsavers, which has no Micro Focus folder. Names which no level has, such as `CONCATENATE`, are refused as for IBM.

An edited picture can have `P` after all of its digits, as in `ZZZPP`, or before them if they are only
`9`. Others are refused, such as `VPPZZ`, of which cobc 3.2 makes something odd. For a number which is too
large for such an item there is a size error, which cobc finds only if it has as many digits
more as there are `P`.

`NUMVAL-C` takes the currency sign of its second argument, or else the one of the program.
Letters of it have to be in the same case. cobc 3.2 gets a number from most texts which do not
have the right form, for which `cobaltite run` ends with an error, and its `TEST-NUMVAL-C` only
knows the first character of the sign. Neither is followed.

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
for IBM: "READ statement notes" and "Processing files with variable-length records or multiple
record descriptions" in the Language Reference of 6.4, and "VLR" in the Programming Guide of 6.4. That
is so for sequential, relative and indexed files. The exception are line-sequential files, where it is
spaces ("Reading records from line-sequential files" in the Programming Guide of 6.4), as for all
compilers here. This is the rule `rest-of-area = "undefined"`. The interpreter, Java and compiled
programs end the program with the same error when a statement uses such bytes before something was put
there: `MOVE`, `DISPLAY`, comparisons, computing, subscripts and reference modification, and the part of
the record which `WRITE` and `REWRITE` write. That can only be told while all which changes the memory is
seen, so it is forgotten at the start of the other statements, such as `ACCEPT`, `STRING` and `INSPECT`,
and at `CALL` and the like. Only the program's own items in the record area are checked, not those which
point there, and only for files whose records can be shorter than the area by their descriptions.
`crates/cobaltite-ir/src/undefined.rs` has these rules. The bytes themselves are spaces,
which is what a program sees where it is not told. `READ ... INTO` moves only the record which was read,
so the rest of the item which gets it has spaces, as `MOVE` pads it. Java checks the places of a statement
at its start, so a `PERFORM VARYING` whose `FROM` or `BY` uses such an item is not translated. For GnuCOBOL
the rest of the area stays as it was (`kept`).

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
  picture)`. Spaces are not zeros either, as `SPZERO` is not a default (HRCDRHCDIR64). `CHECKNUM`, `SPZERO` and the
  switch `-F` are not followed; `SPZERO` in the source is refused for this reason.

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
- Search terms: "Enterprise COBOL zoned decimal invalid zone ignored arithmetic PACK S0C7 only digit nibble"; "Micro Focus COBOL NOCHECKNUM invalid numeric data zoned decimal behavior spaces treated as zero"; "Enterprise COBOL ZONEDATA option zone bits ignored PACK instruction invalid zone migration V4 V5"; "z/Architecture Principles of Operation PACK zone fields ignored not checked for valid codes"; "Micro Focus COBOL incompatible data numeric display item non-numeric characters result undefined 163"; "Visual COBOL CHECKNUM directive invalid numeric data default behavior without CHECKNUM spaces in PIC 9 field"; "F run-time switch CHECKNUM intermediate code invalid numeric data 163 rocketsoftware"; "Micro Focus COBOL native code numeric display invalid data zone ignored arithmetic gnt space x"20" treated as zero without SPZERO"; "Enterprise COBOL zoned decimal X'40' space arithmetic S0C7 or not zone ignored ADD MOVE PIC 9 spaces data exception".

The class condition `NUMERIC` does not depend on this rule. Java reads such numbers in the same way (`Cobol.fromZoned`),
also with error 163 for Micro Focus, and so do compiled programs, also where the code reads the number itself.
A `MOVE` from such an item to another one of `USAGE DISPLAY` is not covered: cobc copies the characters as they are
there, see [todo](todo.md#execute-more-of-cobol).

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
`THREAD-POINTER` is as long as an address (note ¹⁹). No manual tells the size of the others: neither the `USAGE` clause of Visual COBOL and Enterprise
Developer 3.0 to 11.0, nor that of Net Express 3.1 and 4.0 or Server Express 2.0. The pages on the routines
`CBL_EVENT_OPEN` and the like are not among those we have. Their `OPEN`, `CLOSE`, `SET` and `WAIT` also need
the threads of the run-time system, and so do `START` and `WAIT` with a `THREAD-POINTER`.

Addresses are those of the interpreter, not of a computer: a number in the bytes of the item, so that it is kept by
`MOVE` of a group or a file. They are never given out twice, so a pointer to storage which is gone, such as the
`LOCAL-STORAGE` of a program which has ended, one which was cancelled, or what `FREE` gave back, is an error where it is
used, as is an item of `LINKAGE` without an address, `CALL` of `NULL`, and `FREE` of an address which `ALLOCATE` did not
give. The manual of IBM says that what happens then is not defined; cobc 3.2 reads other storage, crashes or does nothing.
For GnuCOBOL that is the only difference we know of, except that the numbers of the addresses are others.
`ALLOCATE` without `INITIALIZED` gives zeros. A parameter which the caller did not give has no address for IBM, as its
manual says, and for GnuCOBOL its `ADDRESS OF` is `NULL`, as cobc 3.2 does it.

For Micro Focus, `INITIALIZE` sets pointers to `NULL` with the directive `INITPTR`, which is on by default. With
`NOINITPTR` it leaves them as they are. `INITIALIZE ... REPLACING DATA-POINTER BY` or `PROGRAM-POINTER BY` an item sets
each pointer of that kind to it, as `SET` would. With the directive `FASTINIT`, which is on by default, in each table
of groups the first element gives its `FILLER` items and pointers to the other elements before the items are set;
not after a table with `OCCURS DEPENDING ON`, nor in an item of variable length. `NOFASTINIT` leaves them. Of `FASTINIT` the manuals here have only that sentence of HRLHLHPDF90B: its own page (GUID-4ADDAE29) is in the tables of contents of Visual COBOL and Enterprise Developer 5.0 to 11.0, but not among the pages, so the cases above stay refused.
`REPLACING OBJECT-REFERENCE` is refused, as object references are only executed for IBM, and `REPLACING
FUNCTION-POINTER` is refused for all, as are the categories of pointers for IBM and GnuCOBOL. No page tells the size of `FUNCTION-POINTER`, so such items are refused: Visual COBOL and Enterprise Developer 3.0 to 11.0 have it only in the table of reserved words (MF12), in what `JSON GENERATE`, `JSON PARSE` and `XML GENERATE` leave out, and in an example of `JSON GENERATE` which redefines a `PIC S9(9) COMP-5` with one (GUID-7D25F3CC); Net Express 3.0 to 4.0, Server Express 2.0 and Object COBOL 4.1 only have function pointers of C.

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
  terminal", or "equivalent ASCII characters").
- `HIGHLIGHT`, `LOWLIGHT`, colours and `WITH COLOR` in `DISPLAY WINDOW`: whether they count for the statements in the
  window. Colours and `REVERSE-VIDEO` in a window with `REVERSED`: whether they are exchanged too.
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

Not checked yet: that the statements and `EXIT PROGRAM` are each alone on a line, the fixed format, and that there is
no `COPY REPLACING` or `REPLACE` (BKUIUIWNSYS004).

### The screen of GnuCOBOL

With `--dialect GC`, `ACCEPT` and `DISPLAY` for the screen and the `SCREEN SECTION` are executed as cobc 3.2 does it with
curses and its default configuration. Nothing of this is from a manual: 360 small programs were compiled with cobc and executed
in a terminal of 25 lines and 80 columns, with keys typed into it. [tools/screens](../tools/screens/README.md) has them, the
driver and what was seen: what is on the screen and in which colours, the cursor and the bells after each group of keys,
and then the items, the `CRT STATUS` and the `CURSOR`. A test without a terminal executes the same programs and compares,
and each one either does the same or is refused: 243 do the same, 108 are refused, and 9 depend on settings of the environment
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

These are refused, each with the reason in the message:

- Things cobc does not take or crashes with: `ERASE` and `BLANK` in `ACCEPT`, `PROMPT`, `UPPER` and `LOWER` in the `SCREEN
  SECTION`, options for an item of the `SCREEN SECTION` in `DISPLAY`, `ACCEPT` with options but without a place.
- Where cobc puts things elsewhere: an `ACCEPT` at a place which is not on the screen, a field which does not end on its line,
  `CURSOR` inside a field, `ACCEPT` or `DISPLAY` after `ON EXCEPTION` of an `ACCEPT`.
- Esc, as curses waits whether more comes after it and takes it together with the next key.
- What depends on more than was measured: pictures other than alphanumeric ones or with digits only in screens which are
  accepted, Backspace and Delete in numbers, inserting into numbers, a sign which is not typed first, Backspace,
  Delete and inserting after a space was typed into a field of a screen, `ZERO-FILL`, `RIGHT-JUSTIFY`, `GRID`, `SCROLL`,
  `CONTROL`, `BEFORE TIME`, `OCCURS` and `SIZE` in the `SCREEN SECTION`, `NO UPDATE` and `NO ECHO` there, more than one `BELL` in a
  screen which is accepted, `ACCEPT OMITTED`, `ACCEPT FROM CRT`, characters which are not printable ASCII, and the bytes of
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

- For IBM: every `ENCODING` but 1208, and 1200 for national text; items with DBCS characters; `NAMESPACE` with
  attributes of the first element; characters other than ASCII which `JSON PARSE` has for items which are
  not national; `WITH DETAIL`; `VALIDATING`; `XML PARSE` as with the compiler option
  `XMLPARSE(COMPAT)`.
- A document for `XML PARSE` which is not well formed ends the program with an error, as the manual has the
  codes of only a few exceptions: of an end tag which does not match, and of prefixes which are
  not declared. These are given to the processing procedure.
- The XML syntax of Micro Focus: `ORGANIZATION IS XML`, `XD`, `IDENTIFIED BY`, `IS ATTRIBUTE`, `COUNT IN`,
  `NAMESPACE`, `PROCESSING-INSTRUCTION`, and `OPEN`, `READ`, `WRITE`, `REWRITE`, `DELETE`, `START` and `CLOSE`
  of such files. It is parsed, but its programs are refused. Its pages (HRLHLHXMLS01 to HRLHLHXMLS17, the
  guide of the XML syntax extensions with BKDIDIXMLOS002 and BKDIDIXMLES002 to 009, in Visual COBOL and
  Enterprise Developer 3.0 to 11.0) give the syntax, the status codes and examples. It needs the preprocessor:
  `$SET PREPROCESS(PREXML) ENDP` (BKDIDIXMLOS002, BKDIDIXMLEIDBC, HRLHLHXMLS16), and an `XD` has no `TYPEDEF`,
  `EXTERNAL`, `THREAD-LOCAL`, `VALUE` or `ANY LENGTH` (BKDIDIXMLES004). Both are checked: strict mode reports the syntax without `PREPROCESS(PREXML)`,
  and such a clause in an `XD` is an error. The other limits of HRLHLHXMLS16 (no level 78 in an `XD`, no
  `AT END` or `INVALID KEY`, names beginning `PREXML--` kept for the preprocessor) are not checked yet. The examples show
  `"Alpha value"` of a PIC X(80) item written without its trailing spaces, 1235 of PIC 9(18) without its leading
  zeros (BKDIDIXMLOS002) and `<my_tag>data<?somepi?>data</my_tag>` (BKDIDIXMLES006). They do not tell signs,
  decimal points, characters such as `<` and `&`, what `READ` leaves in items without an element, what is cut
  off, which declaration and new lines are written (`LINE ADVANCING`), or the encoding. The status of a `WRITE`
  is the size of what is written, so all of that would have to be exact. `CHECK VALIDITY` needs schemas, and
  the streams can be URLs, pipes and CGI. Net Express, Server Express and Object COBOL 4.1 do not have the
  syntax.
- XML Extensions (the book "XML Extensions" of Visual COBOL 11.0, GUID-94C902E2, the same as in RM/COBOL and
  ACUCOBOL-GT): `XML INITIALIZE`, `XML EXPORT FILE`, `XML IMPORT TEXT`, `XML TRANSFORM FILE` and the other
  statements are no syntax of the compiler. The copybook `lixmlall.cpy`, copied into the WORKING-STORAGE, turns
  them by `REPLACE` into calls of the library xmlif (GUID-A1EA9089, GUID-5C5BE432; "source text replacement" in
  the RM/COBOL XML Extensions User's Guide 12.20, `reference/rm-cobol/rm-cobol-12.20-xml-extensions.pdf`).
  Neither book gives the text of `lixmlall.cpy`, `lixmlrpl.cpy` and `lixmldef.cpy` or the entry points of xmlif,
  and the documents they read and write follow model files which the directive XMLGEN makes in a form which is
  not told (GUID-8813ACAB, GUID-F39B1215). So a program with them stops at the copybook, which is not found.
  Searched on 2026-12-17: the local manuals, the web ("lixmlrpl.cpy" "XML EXPORT FILE" REPLACE CALL; PREXML
  numeric data trailing spaces), the page "COPY Files Simplify Coding" of extend ACUCOBOL-GT 9.2.5 (refused to
  programs) and the RM/COBOL guide.
- For GnuCOBOL: items in `COMP` and `COMP-3` as attributes, of which cobc writes the bytes as they are,
  `COMP-1` and `COMP-2`, and numbers which are not valid. Also `SUPPRESS` with
  `WHEN` together with `TYPE` `ATTRIBUTE` or `CONTENT`: with that cobc 3.2 can go on
  writing until the disk is full.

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
implementation of IBM is used, with these differences; `XMLPARSE"COMPAT"` and `NOPRESERVECASE` are refused:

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
HRLHLHPDFC0F; `XMLPARSE`, GUID-958A71F1; the special registers, HRLHLHCLANU020), and agree on all this: the four
open points (references with `XMLSS` in native code; the case of the letters of `hex.` elements; an empty element; the
declaration for a receiver which is not national, and names which start with `xml`) are in none, and Enterprise
Developer 3.0 and 4.0 do not have the sentence on references at all. Net Express 4.0 (`lrpdfc`) and 5.0 (`lhclan`) and
Server Express 4.0 (`lrclan`) have `XML PARSE` with the events of IBM Enterprise COBOL 3, which is `COMPAT`; Net
Express 3.0 and 3.1, Server Express 1.0 to 5.0 and Object COBOL 4.1 have no XML statements. Net
Express 5.0 has `XML GENERATE` (`lhpdfc0g.htm`, fetched later) in the words of IBM Enterprise COBOL 3, without `WITH
XML-DECLARATION`, and tells none of the four points: its only example of `hex.` is pairs of zero digits, which show no
letters. Its conversion of floating-point items is that of the pages of Visual COBOL. The
default `COMPAT` of Net Express (GUID-DC36414C) is not that of Visual COBOL.

The four points were searched for on the web too (2026-12-17), and nothing settles them. `Micro Focus XMLPARSE XMLSS
native code entity reference "ATTRIBUTE-CHARACTER" OR "CONTENT-CHARACTERS" "&amp;" event` and `Visual COBOL XMLSS native
"XMLPARSE" "COMPAT" "XMLSS" difference entity reference content characters Micro Focus documentation` found only pages
of PL/I of Micro Focus, pages of IBM and GUID-958A71F1 again: in English for Visual COBOL 6.0 at microfocus.com (403
here) and for Enterprise Developer 5.0 at amc.rocketsoftware.co.jp, where references are joined with `XMLSS` and
managed COBOL; a summary of the search said `XMLSS` or the JVM, but the pages say `XMLSS` and the JVM (Visual COBOL
11.0) or managed COBOL (Enterprise Developer 5.0). `Visual COBOL "XML GENERATE" "hex." element name hexadecimal
uppercase lowercase invalid character` found HRLHLHPDFC0G of Visual COBOL 5.0 and IBM. `Micro Focus Visual COBOL "XML
GENERATE" empty element spaces "XML-DECLARATION" alphanumeric receiver encoding` found a thread of the Rocket
community (`reference/micro-focus/web/rocket-community-407.html`, KB 33370 of Micro Focus), on an item of spaces,
which gives an element with one space, not on an element with nothing in it, and "XML considerations" of Visual
COBOL 4.0 (GUID-FC9A4AF5), which is about the XML Extensions and not this syntax. `Rocket Software Visual COBOL XML
GENERATE element name beginning "xml" underscore prefix community knowledge base` and `Micro Focus "XML GENERATE" "WITH
ATTRIBUTES" all subordinate items attributes element self-closing "/>" Visual COBOL` found nothing of Micro Focus.

Searched again on 2026-12-17, also without an answer: the same pages of Enterprise Developer and Visual COBOL 2.1, 2.2, 2.2
Update 1, 2.2 Update 2 and 2.3 (ED21 to ED23 on amc.rocketsoftware.co.jp, also under `reference/micro-focus`), which
have the words of 3.0 to 11.0, with no page `GUID-958A71F1`; Net Express 5.1 WS1 and 6.0 and Server Express 5.1 and
6.0, of which only a few pages are in the Wayback Machine and none of `XML GENERATE` or `XML PARSE`; and on the web
`"XML GENERATE" Micro Focus "hex." element output example community` and `Micro Focus COBOL "XML PARSE" XMLSS "&amp;"
entity reference CONTENT-CHARACTERS native knowledge base`, which found the pages above, IBM (APAR PM71757 on `hex.` in
end tags, of IBM only) and guides which are not of Micro Focus. The page of Enterprise Developer 7.0 at microfocus.com
refuses clients like this one (444); its Japanese copy here was read. So the refusals stay, each pinned by the test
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

- `CLASS-CONTROL` in the `OBJECT SECTION`, which names the file of each class; a class is found by
  that name among the files of the run. `CLASS-ID` with `INHERITS FROM` and `DATA IS PROTECTED`,
  `PRIVATE` or `RESTRICTED`. A class without `INHERITS` is the root of a hierarchy of its own: its
  class object still has `new` of the metaclass Behavior, but its objects have no method of Base
  (11.3).
- The `WORKING-STORAGE` of a class, which all its objects share (11.5.2); `CLASS-OBJECT` with its
  `OBJECT-STORAGE`, of which the class object has one copy for each class of its hierarchy (11.4.1);
  `OBJECT` with its `OBJECT-STORAGE`, one copy for each object, also of what it inherits (11.3.2).
- `METHOD-ID` with the name as a literal or a word; `USING`, also `BY VALUE`, and `RETURNING`, which
  are as for a program which is called (11.6.1, 13.1.13 of lrpdf9); `LOCAL-STORAGE`, `EXIT METHOD`.
- `INVOKE` of a class, an object reference, `SELF`, `SELFCLASS`, `SUPER` and `NIL`, with the name of
  the method as a literal or in an item; `USING` `BY REFERENCE`, `BY CONTENT` and `BY VALUE`, with
  `SELF`, `SELFCLASS`, `NIL` and the names of classes as arguments too; `RETURNING` and `GIVING`. For Micro Focus, unlike
  ISO2002, `BY CONTENT`, `BY VALUE` and the name in an item are for any object reference (13.1.13 of
  lrpdf9, HRLHLHPDF90D). A method is found by its name, in any case, as OOCTRL(+F) folds names, in the
  class and those it inherits from, then for a class object in Behavior, then in Base. If none has
  it, Base sends "doesNotUnderstand" back to the object (11.3.1): a method of that name which a class
  has of its own is executed if it has no parameters and no `RETURNING`, and the program goes on
  after the `INVOKE`; without one the run ends. It gets the message from "whatdidntIUnderstand" of
  Base, "Return the message this object did not understand. This should only be called for a user
  defined exception handler for the doesnotunderstand message otherwise, you may get unpredictable
  results" (clbase25 of Server Express 2.0 and 4.0 SP2): a CharacterArray with the message, for
  the innermost such method which still runs, if the object is the same; otherwise the run ends.
  +F folds the name in a literal to lower case; whether it folds that in an item, no page tells,
  so a message with upper case letters is refused (test `micro_focus_what_was_not_understood`,
  and `oo-not-understood-mf` compiled and in Java).
- `NIL`, "an object reference referencing a nil object", which the Checker inserts into each program
  (11.7): it is null, as "An object handle with value x"0000" always refers to the NilObject" (14.2.1).
  It is no reserved word in Visual COBOL (HRLHLHARES01U005), so an item of that name is used instead.
- Object references are `NULL` at first, also where the other data is spaces: "A data item of class
  object is initialized to null" (lrpdf4, HRLHLHPDF40R). `INITIALIZE` sets them as pointers
  (HRLHLHPDF90B): to `NULL` with INITPTR, to identifier-2 of `REPLACING OBJECT-REFERENCE`, and
  FASTINIT copies them.
- Of the class library: `new` of Behavior; `initializeClass` of Behavior, an "Empty initialization method for classes" (clbeha0c);
  `isClass`; `finalize`, which destroys the object and gives back `NULL`, so a method invoked on it
  later ends the run; `class`, the class object; `copy` and `basicCopy`, a shallow copy; `equal`,
  whether it is the same object, as 1 or 0 (17.2.1); `hash`, "the object reference to the object"
  (17.3), here a number of Cobaltite's own.
- Of Base for an object, with the name of its class in lower case, as "checkaccount" for
  CheckAccount (17.4.1): `className`, that name in a CharacterArray (clbase06); `description`, "an
  instance of the class checkaccount" in a CharacterArray (clbase0j, 17.4.1); and `display`, which
  displays that description (clbase0m). `respondsTo` of Behavior (clbeha0m): whether the class
  object has a method of the name in a CharacterArray, of its class, one it inherits from,
  Behavior or Base, in any case and without spaces at its end, as for `INVOKE`; 1 or 0. The page says "Return true if this class responds to the message lnkMessage" (clbeha0m of Server Express 2.0 and 4.0 SP2), while the source of Behavior in Personal COBOL for Windows 1.1 sends `implements` to the class and each class it inherits from, which asks about the methods of their instances; as the two disagree, the page is followed, so a method only of the instances gives 0 (test `micro_focus_character_array`). `basicnew`, "Return an instance of the receiver", as `new` (clbeha05), and `Name`, "Return the name of this class", in a CharacterArray as `className` (clbeha0i), whose pages are in the copy of Server Express 4.0 SP2. The predicates `isBitmap`, `isColor`, `isDesktop`, `isIcon`, `isMenu`, `isMenubar`, `isMenuParent`, `isPopUp`, `isPrinter`, `isProcessItem`, `isSequenced`, `isSubMenu`, `isWindow` and `isDBCSCharacterArray` ("Answer true if the receiver is a bitmap, else answer false", clbase0z, and the like) give 0 for an object of a class written in COBOL and for its class object, and `isComp5` and `isCompX` "Return 0" (clbase12, clbase13); `isMetaClass` gives 0 of Base and 1 of Behavior (clbase1b, clbeha0e); `doIdleProcessing` does nothing and gives 1 (clbase0p); `prepareToBeSaved`, `readyForApplicationStart` and `initializeClassExtension` do nothing (clbase1o, clbase1p, clbeha0l); `species` is `class` (clbase22); `baseClass` is the class itself, which is no clone (clbeha04); `superclass` is the class object of the class it inherits from, and is refused for one which inherits from Base (clbeha0o); `isTypeOf`, `isSubclass` and `isimmediatesubclass` take the class object of a class written in COBOL (clbase1j, clbeha0f, clbeha0n) (test `micro_focus_other_methods_of_base_and_behavior`, and `oo-base-methods-mf` compiled and in Java). Where those pages fall short, the class library source of Personal COBOL for Windows 1.1 ("Copyright (c) Micro Focus Ltd 1991, 1996") settles these: `size` and `sizeInBytes` give 4, its `objectReferenceSize`, in PIC 9(9) COMP-5 (clbase20, clbase21); `containsCharacters` and `containsDBCSCharacters` give 0 (clbase0c, clbase08); `description` and `display` of a class object are "the class " and the name, from `Description` of Behavior; `displayRecursion` displays "...recursive reference to ", the description and "...", without ending the line (clbase0n); `implements` gives 1 if the class itself has an instance method of the name, in any case, not one it inherits (clbeha0b); `malloc` gives the address of new memory of the size, of one byte for 0 (clbase1m), whose contents CBL_ALLOC_MEM does not initialize (prcblr) and a program cannot count on, and raises the exception 89 if there is none; `dealloc` frees it (clbase0f); `CompatibilityError` raises the exception 10 and gives back what the exception handler gives back (clbase09) (test `micro_focus_methods_of_base_from_its_source`, and `oo-base-source-mf` compiled and in Java). The component framework, "an alternative mechanism for objects to communicate" (chapter 21 of "OO Programming with Object COBOL", opfwcm): `makeComponent` makes an object a component (clbase1l), `defineOutSignal` defines a signal which it sends, `defineInSocket` (clbase0i; `declareSocket` in the chapter) an input socket, and `defineInSignal` maps a signal of a socket to a method; `connect` with the input component and the socket (21.2.3), or with the output component too (clbase0a), and `connectTo` (clbase0b) connect them; `signal` with the name and, if it has one, an object invokes the methods of the sockets which recognize the signal "in the order that the components were connected together", passing the object, and a socket which does not recognize it ignores it (21.2.4); `isOutputSignal` and `isInputSignal` give 1 or 0 (clbase1d, clbase17), and after `duplicatesOK` a signal defined again is ignored (clbase0s). The names are null-terminated, "up to 32 characters long" (21.2.1, 21.2.2). `defineOutSignal`, `defineInSignal`, `declareSocket` and `signal` are not on the page of Base (clbase00), but the chapter and the pages of `connect` send them to components; the class library source of Personal COBOL for Windows 1.1 (1996), which was checked too, has no component framework yet (test `micro_focus_components`, and `oo-components-mf` compiled and in Java).
- `setDelegate` of Base, "Specify an object (aDelegate) that acts as the delegate for this object
  if the message is not understood" (clbase1x), and `removeDelegate`, "Remove any delegate for this
  object" (clbase1r): a message which neither the classes of the object nor Behavior and Base have
  goes to the delegate with the parameters and `RETURNING` of the `INVOKE`, as DelegateManager,
  "used internally by the class library", determines "whether a message should be forwarded on
  (delegated to) another object, when the original receiver has not understood the message"
  (cldelg00); the delegate is an object written in COBOL, whose own "doesNotUnderstand" may then
  get the message, or of the class library. Refused, as no page tells: `setDelegate` with null, a
  delegate of an object whose class has a "doesNotUnderstand" of its own, a message to `SUPER`,
  delegates which lead back to the object, and `copy` of an object which has a delegate.
- `becomes` of Base, "Change references to this object to point to lnkObject and vice versa"
  (clbase04): the two objects swap places, so that each reference to one refers to the other,
  with its data and its class. Refused, as the page tells no more than that and "It is not
  advised to send this message to a class or to send a class as a parameter": a class object, a
  null parameter, an object which has a delegate, dependents or is one, or for which the
  ExceptionManager registered a handler, and `becomes` while a method of one of the objects is executing, whose SELF and data
  would change under it. The page is the same in Server Express 2.0 and 4.0 SP2.
- Classes written in COBOL which inherit from Dependent, `Dependent is class "dependnt"`, "an
  abstract class" whose superclass is Base: "To use the dependency mechanism, subclass Dependent"
  (cldepn00). They have the methods of Base, and those of Dependent, which the pages describe
  without the parameters the dependents get, as the source of Dependent of Personal COBOL for
  Windows 1.1 (dependnt.cbl, 1996) has them: `addDependent` adds the dependent once and sends it
  "addAssociate", a method of Dependent, so that an object which does not inherit from it stops
  the run (cldepn01); `changed` and `deleted` "Send the changed message to all the Dependents of
  this object" (cldepn02, cldepn04) with their own parameter, so that a dependent without a
  method of its own of that name sends it on to its dependents; `removeDependent` removes one if
  it is there and `removeDependencies` all (cldepn07, cldepn06); and `finalize` "Cleans up the
  dependency links before finalizing this object". A class object, as "The notification scheme
  only works for instances and not classes" (cldepn00), does not understand them. Refused:
  `changed` and `deleted` to more than one dependent, which get it in the order of an
  IdentitySet, which no page tells; without their parameter, which the dependents then get as
  null; a message which comes back to an object which sent it on; `getDependents`, "a list of
  dependents" (cldepn05) of a class which no page names, which dependnt.cbl does not have;
  `copy` of an object which has dependents or is one; and the dependents of the collections,
  CharacterArray and ByteArray among them, and the callbacks, which also inherit from Dependent
  (clcoll00, clarry00, clentr00). The pages are the same in Server Express 2.0 and 4.0 SP2, and
  no other manual here tells of dependents.
- Of CharacterArray, `CharacterArray is class "chararry"` (clchar00), and ByteArray, `ByteArray is
  class "bytearry"` (clbyar00), which "stores strings as objects"; both are subclasses of Array, and
  their pages say the same of these methods. To make one: `withLengthValue` and
  `withByteLengthValue`, from as many bytes of an item (clchar1f, clchar1h, clbyar1e, clbyar1g);
  `withAll`, a copy of another of the class (clchar1d; clbyar1c of Server Express 1.0); and
  `withValue`, from a string which ends with a null (clchar1g, clbyar1f),
  `withSpaceOrNullTerminator` (clchar1i, clbyar1h) and `fromBuffer`, to the last character which is not a
  space or a null (clchar0n, clbyar0m), whose pages of ByteArray are in the copy of Server Express 4.0 SP2 (amc.rocketsoftware.co.jp/manuals/SE40SP2), not in those of 2.0 and 1.0. `ofReferences` raises an exception (clchar15, clbyar14). `new` and `withLength` make one of a
  size whose "contents are undefined" (clchar14, clchar1e, clbyar13, clbyar1d): of it, until
  `setValue`, `moveValue` or `resetValue` gives it characters, only these and its size,
  `containsCharacters`, `finalize` and `isClass` are executed. Of an
  instance: `display`, its characters (clchar0k); `getValue`, into an item at least as long
  (clchar0p); `getValueZ` and `asParameter`, with a null after them (clchar0r, clchar07);
  `getValueWithSize`, of at most its size (clchar0q); `setValue`, "the same number of bytes ... as
  the current size" (clchar19); `moveValue`, cut or filled with spaces to its size (clchar12);
  `resetValue`, which "also resets the size" (clchar18); `atPut` of a character in `PIC X` and `at`
  into one, which raise an exception outside 1 to the size (clchar0b, clarry01); `sizeInBytes` and
  `size` (clchar1a, clseqn11); `equal`, 1 or 0 (clchar0l), where strings of other lengths are not
  equal unless the longer one only has spaces after the shorter one, and `equalsIgnoreCase`
  (clchar0m), of ASCII letters; `containsCharacters` (clchar0h); `asCOMP5` of digits only
  (clchar02); `indexOfSubCollection` from a position in it (clchar13); new ones by `concat` with
  another of the class (clchar0f), `concatZ` (clchar0g), `copyFromTo` within it (clchar0i),
  `asLowercase` and `asUppercase` of ASCII (clchar06, clchar0a), `asInternalFilename`, without
  quotes or apostrophes at both ends (clchar05), `trimBlanks` (clchar1c), `reverse` (clseqn0x),
  `asCharacterArray` and `asByteArray` (clchar01, clbyar01); an Array by `asArrayOfSubStrings`,
  split at characters up to x"20" (clchar1b), and an OrderedCollection by `asSeparateLines`, split
  at x"0A" (clchar09); `growTo` to a smaller size without `RETURNING` (clchar0u); `asHEX` of one to eight hexadecimal
  digits, in PIC 9(9) COMP-5 (clchar04, clbyar04); `isCompatible` with one of the same class
  (clchar0y, clbyar0x); and `finalize` and
  `isClass` of Base. "display" of the class library does not end the line: "display" of a
  collection displays all its elements "between parentheses" by sending each one "display"
  (17.4.1), and the tutorial of collections has `display " "` after "display" of a
  CharacterArray (7.1).
- Of Filename, `Filename is class "filename"` (clflnm00 of the copy of Server Express 4.0 SP2), "an
  operating system filename": to make one, `withValue`, from a string which ends with a null
  (clflnm13), `withName`, from a CharacterArray (clflnm12), `withLengthValue`, from as many bytes of
  an item (clflnm11), and `withBufferLengthValue`, without the spaces at their end (clflnm14). Of an
  instance: `getValue`, the name into an item at least as long (clflnm0l); `getValueZ` and
  `asParameter`, with a null after it (clflnm0m, clflnm04); `size` and `sizeInBytes`, of the name, in
  PIC 9(9) COMP-5 (clflnm0y, clflnm0z); `copy` (clflnm09); `equal` and `equalsIgnoreCase` with
  another Filename, as of CharacterArray (clflnm0a, clflnm0b); `asExternalFilename`, a CharacterArray
  of the name in quotation marks (clflnm02); `containsCharacters`, 1 (clflnm08); `exists`,
  `IsDirectory` and `sizeOfFile`, of the file of that name, which is taken as it is, with 0 for one
  which is not there (clflnm0c, clflnm0n, clflnm10); `setPathZ`, `setBasenameZ` and `setExtensionZ`,
  of names such as those of their examples, c:\dos\fred.txt with a path which ends with "\" and
  one point after it (clflnm0x, clflnm0t, clflnm0v); and `finalize` (clflnm0g) and `isClass` of
  Base.
- Of event, `event is class "event"` (clevnt00 of the copy of Server Express 4.0 SP2), which
  "contains information about an event raised by an object": `withObjectEventId`, which will "Create
  a new event object for lnkObject and lnkEventId" (clevnt05), an object reference, which can be
  null, and a PIC 9(9) COMP-5 item; of an instance, `getId` (clevnt02) and `setId` (clevnt04), in
  PIC 9(9) COMP-5, `getObject`, "the object that received the event" (clevnt03), the one it was made
  for, and `finalize` and `isClass` of Base. Refused: `new` of Base, as no page tells which object
  and id such an event has; `dispatchEvent` and `setEventTo` of Base, which send events, are not
  executed.
- The names of the classes of `CLASS-CONTROL` as values, after `USING` of `INVOKE` and in `SET`: "It
  creates a data item for each class named. At run-time, these data items hold an object handle to
  the class object" (5.1.2); not into an object reference of a class.
- A Dictionary (`dictionary is class "dictinry"`, cldict00) "ofValues" with the class Association
  itself (`Association is class "associtn"`, classn00) as its template, for keys and data which
  are objects (7.3): `atPut`, `at`, `atOrNil`, `includesKey`, `removeKey`, `includes`,
  `occurrencesOf` of the data, `size` (clbagg0d), `isEmpty` (clcoll0s) and `finalize`. Keys and
  data are compared as a collection does, by "equal" (7.1): of Base, which compares the object
  references, of the NilObject and of CharacterArray. `at` and `removeKey` of a key which it does
  not have raise an exception, which ends the run as no handler is registered (20.2.6).
- A Bag (`Bag is class "bag"`, clbagg00) "ofReferences", "a collection which stores non-ordered
  elements", compared by "equal" as above: `add`, `addwithOccurrences`, `includes`,
  `occurrencesOf`, `remove` of one there, `size`, `isEmpty`, `isIndexed` (0) and `finalize`.
- An IdentityDictionary (`identitydictionary is class "idictnry"`, clidic00) "ofValues" with
  Association as its template, as a Dictionary above, but which finds a key "only if the
  dictionary contained the same object reference". Its `includes` and `occurrencesOf` are refused,
  as no page tells whether it compares the data by value too.
- A Dictionary or IdentityDictionary "ofAssociations", which "will actually store instances of
  assocTemplate" (cldict0r): "the actual dictionary only stores the object handles to the
  associations" (opfwcl), so what `setData` of one stores is what `at` gives back. `add` of an
  instance of its template, which "If the dictionary already contains this association then it
  is not added" (cldict01); `atPut`, which stores the data in the association of the key or makes
  a new association (cldict07); `associationAt` (cldict02), `includesAssociation` and
  `removeAssociation` of one which it holds (cldict0p, cldict0y); and `at`, `atOrNil`,
  `includesKey`, `removeKey`, `size`, `isEmpty` and `finalize` as of a Dictionary "ofValues".
  Refused, as no page tells: `add` and `includesAssociation` of another association with the key
  of one which it holds (whether it replaces it, and whether associations or keys are compared),
  `removeAssociation` of one which it does not hold, `setkey` of an association which it holds,
  an instance of another template, and `includes` and `occurrencesOf`, of which no page tells
  whether they look for an association or for data.
- A ValueSet (`ValueSet is class "valueset"`, clvalu00) "ofReferences", in which "Duplicates are
  not allowed", compared by "equal" as above, and an IdentitySet (`IdentitySet is class "iset"`,
  cliset00), which "compares object references instead of values": `add`, `includes`,
  `occurrencesOf` (one or zero, clvalu0b), `remove` without `RETURNING` (an exception when it is
  not there, clvalu0f), `size`, `hash` (the size, clcoll0o), `isEmpty`, `capacity` while it has not
  grown, `grow`, `copy` (shallow, clvalu05), `concat` and `minus` with a Bag, Array,
  OrderedCollection or set (clvalu04, clvalu0a) and `finalize`. "equal" is sent only to elements of
  the same hash, which here is that of Base, "based on object handles", or of CharacterArray,
  "calculated from its contents" (clchar0x), so equal elements have the same hash. An element
  equal to one there is not added, also by `concat`: "If you attempt to add a duplicate element,
  it is ignored" (clvalu01 of Server Express 1.0, as the copy of 2.0 lacks the pages `add`, `do`
  and `includes` of ValueSet); the class page settles the tutorial, which tells both that it "will
  cause an exception" and that it "will not be added a second time" (opcolu). `remove` lists no
  returning parameter but says it returns the element, so `RETURNING` with it is refused; `minus`
  with a collection which compares otherwise is refused too, as no page tells which comparison is
  used.
- An Array (`Array is class "array"`, clarry00) "ofReferences", "an indexed collection of
  objects" whose indices "range in value between 1 and the size of the array": `atPut` and `at`,
  which raise an exception outside of them (clarry01, clarry02), `first` and `last` (clseqn0g,
  clseqn0o), `size`, `includes`, `occurrencesOf` (clseqn0r), `growTo` without `RETURNING`
  (clseqn0k), `add`, which raises an exception (clarrd01), and `finalize`. An element which `atPut`
  did not store holds what no page tells, so using it is refused.
- An OrderedCollection (`OrderedCollection is class "ordrdcll"`, clordc00) "ofReferences", in the
  order of `add`, `addFirst`, `addLast`, `addAfter`, `addBefore`, `addAfterIndex` and
  `addBeforeIndex`; `at`, `atPut` of an element added before (7.1), `after`, `before`, `first`,
  `last`, `remove`, `removeAtIndex`, `removeFirst`, `removeLast`, `size`, `capacity` and `clear`
  while it has not grown, as no page tells by how much it grows, `includes`, `occurrencesOf`,
  `isEmpty` and `finalize` (cldyar, clseqn). What the pages call an exception ends the run, as no
  handler is registered (20.2.6). A collection as an element of another one is refused, as its
  "equal" compares its elements (clseqn0d).
- Of an Array and an OrderedCollection, and of a SortedCollection those which keep its order:
  `firstIndexOf`, `lastIndexOf` and `firstIndexOfIdentity` between two indices, which give back 0
  if the element is not there (clseqn0h, clseqn0p, clseqn0i), `isatIdentity` (clseqn0m),
  `indexOfSubCollection` from an index, which gives back 0 if the Array, OrderedCollection or
  SortedCollection is not there (clseqn0q), and of an OrderedCollection `isat` (cldyar0i); of an
  Array and an OrderedCollection `atAllPut` (clseqn01) and `replaceAll` between two indices
  (clseqn0w); of an OrderedCollection `addAllFirst` and `addAllLast` of the elements of an Array,
  OrderedCollection or SortedCollection (clordc03, clordc04), and `addSubCollectionFirst` and
  `addSubCollectionLast` of a part of one, which raise an exception with another object
  (clordc0a, clordc0b). Refused, as the pages do not tell: indices out of the bounds or in the
  other order, an empty subcollection, the elements of a collection which has no order, the
  comparison by identity of elements "ofValues", and `removeFirstandFinalize` and
  `removeLastandFinalize`, whose pages do not tell whether they send "finalize" to the elements,
  which a class written in COBOL can have a method of, or destroy them as "finalize" of Base does
  (cldyar0r, cldyar0s; the same in Server Express 2.0 and 4.0 SP2).
- A SortedCollection (`sortedcollection is class "srtdclln"`, clsrtd00 of Server Express 4.0 SP2)
  "ofReferences" and "ofValues": `add`, `addAll`, `addNoSort` and `reSort` put the elements in the
  order of the sort method (clsrtd01 to clsrtd03, clsrtd0a). By default it sends
  "lessThanOrEqual" to its elements of objects, a method written in COBOL, as "There is no default
  method for this in Base" (opfwcl); `setSortMethod` names a method of an object written in COBOL
  which gets two elements and gives back 1 if the first comes first, 0 if not, in PIC X COMP-5
  (clsrtd0c, opfwcl, rhclex05). Each such method is entered from the INVOKE, which goes on when it
  comes back, as after the initialization of a class. Elements "ofValues" of COBOLComp5 and
  cobolcompx are compared as binary numbers without a sign ("lessThanOrEqualByLengthValue",
  clintr0g). `atPut` and `insertAllAfter` raise an exception (clsrtd05, clsrtd08); the methods of
  OrderedCollection which keep the order are as above. Refused: an element which the sort method
  puts neither before nor after another one, as "lessThanOrEqual" does with equal objects, since no
  page tells where it goes; which elements are compared, and how often, no page tells either, and
  Cobaltite looks for each place by halves, and compares the element with those next to the place
  found; elements of cobolpicx, CharacterArrays and ByteArrays, as no page tells how characters or
  bytes are ordered; `setSortMethod` of a collection with elements (whether it sorts them again
  the page does not tell) or "ofValues" (the method gets object references); `setSortEntry`, whose
  page tells of a parameter which it does not have; `withAllandSortMethod`, whose page says both
  "the default sort method" and the method it gets; other methods after `addNoSort` before
  `reSort`, which "has undefined behavior" (clsrtd03); a message to a collection while it sorts. Where
  equal elements go was searched for on 2026-12-17 in the local manuals and on the web ("SortedCollection"
  "lessThanOrEqual" equal elements order; "SortedCollection" "setSortMethod"): opfwcl of Object COBOL 4.1,
  Server Express 2.0 and REUZE 6.0d says only "duplicates allowed".
- Collections "ofValues", which store "intrinsic data instead of object handles" (7.2): a Bag,
  an Array, an OrderedCollection and a ValueSet "ofValues" of a template (clbagg0b, clseqn0t,
  clvalu0d), and a Dictionary or IdentityDictionary of a clone of Association (7.3). A template
  is an intrinsic class of the library, COBOLComp5 (`COBOLComp5 is class "comp5"`, clcmp500),
  cobolcompx (`cobolcompx is class "compx"`, clcmpx00) or cobolpicx (`cobolpicx is class "picx"`,
  clpicx00), which "can store data" four, four and one byte long, or a clone which `newClass`
  made for another length: "only data of the same length can be stored in collections"
  (18.2.1, clintr0j); a COMP-X item is at most eight bytes long (18.3.1), and so is a COMP-5 one
  here, as no page tells its "maximumSize". `newClass` of Association takes the templates of the
  key and of the data, or null for a part which is an object (7.3). Instances of Association and
  of its clones "store key/data pairs" (classn00): `keyData` and `key` make one, whose data `key`
  sets "to low values or NULL" (classn0l, classn0k); `getkey`, `getData`, `setkey` and `setData`
  (classn0e, classn0b, classn0r, classn0q); of a part which has a template `keySize`, `dataSize`,
  `getkeySize` and `getDataSize`, its length in PIC 9(9) COMP-5, and `keyType`, `dataType`,
  `getkeyTemplate` and `getDataTemplate`, the intrinsic class or clone (classn0m, classn04,
  classn0f, classn0c, classn0n, classn05, classn0g, classn0d); `baseClass` (classn02); and
  `storingObjects`, which tells whether a part is an object (classn0t). Refused: the size and type
  of a part which is an object, which the pages do not tell, `displayKey`, `displayData` and the
  other methods of instances. The methods of the collections are those
  above, with data of the length of the template where they take or give back an element:
  "Because a data item is returned, we can show it using the display verb" (7.2). Data of one
  template are equal when their bytes are. Refused: other messages to intrinsic classes but those
  which `INVOKE ... AS` sends (below); `new` of an intrinsic class;
  an IdentitySet "ofValues", and an IdentityDictionary with intrinsic keys, which have no object
  references to compare; `atOrNil` of a key which a Dictionary of intrinsic data does not have,
  as no page tells what it puts into the data then; and objects and data in one collection, as
  "You can't mix objects and intrinsics inside a single collection" (7.2).
- `INVOKE item AS class`: "You can send a message to COBOL intrinsic data by using INVOKE...AS",
  which "uses the data item as an instance of the cloned class" (opfwin, 18.2.2). The class is
  COBOLComp5, cobolcompx or cobolpicx, or a clone of one in an object reference. Executed:
  `size` and `sizeInBytes` (clintr0l, clintr0n); `isComp5` and `isCompX`, which give true
  (clcmp50a, clcmpx09); `display` of cobolpicx (clpicx0f); and `setValue`, which sets the item
  from its parameter, reading "the current size of the Intrinsic" (clintr0k). Refused, as no
  page tells: an item whose length is not that of the class, as the manual does not tell which
  bytes the instance has then; a parameter of `setValue` shorter than that size, past whose end
  it would read; the other methods of the intrinsic classes, among them `hash`, whose value no
  page tells, `getValue` and the comparisons; and `AS OBJECT`, of which the manual of Object
  COBOL tells nothing.
- Callback (`Callback is class "callback"`, clcalb00) and entryCallback (`entryCallback is class
  "entrycll"`, clentr00). `new` of Callback takes the receiver, the name of the message and up
  to six object references, whose "addresses ... are stored" (clcalb06); that of entryCallback
  the name of an entry-point and the object references (clentr09). The name ends at a space, as
  `getMessage` gives it back with "the space terminator" in 81 characters (clentr06). `invoke`
  passes the stored parameters, as they are then, followed by its own, to the method of the
  receiver or to the program, and gives back what it gives back (clcalb05, clentr08); more than
  six parameters for `new` or nine for `invoke` raise an exception. Also executed: `getReceiver`
  (clcalb04), `getParameter` (clentr07), `equal`, by the receiver and the message, which have no
  case, or by the entry-point (clcalb02, clentr04), `active`, whether the method for the
  receiver or the program is executing (clentr01), and `finalize` (clcalb03, clentr05).
  Refused: a receiver which is null or an object of the class library, and messages which only
  Base or Behavior answers, as only methods written in COBOL are invoked; a name longer than 30
  characters, as "The maximum message length is 30 characters" and the pages do not tell what
  happens to a longer one, or with x"00" in it; parameters BY VALUE, or BY CONTENT for `new`;
  `invoke` of an entryCallback with four to nine parameters, as its page says that "The maximum
  number of parameters that can be passed with the invoke call is three" but lists nine;
  `getParameter` outside the stored parameters; `equal` of an entryCallback with a Callback or
  with a name which differs only by case; `finalize` of an entryCallback whose program is
  executing, as the page tells only that it destroys one "if it is not on the stack";
  `description`, whose value the pages do not tell, the methods for dependents and
  `prepareToBeSaved`. These pages are the same in Server Express 2.0 and 4.0 SP2, and no other
  manual here has the class library reference. ThreadedCallback (`ThreadedCallback is class
  "mcallbck"`, clmclb00) is refused when a message is sent to it, as "The ThreadedCallback
  instance starts a new thread for each "invoke" message you send it" (clmclb02) and threads are
  not executed.
- The ExceptionManager (`Exceptionmanager is class "exptnmgr"`, clexpt00): `register` stores a
  Callback as the exception handler of an object or a class object of a class written in COBOL
  (clexpt06, 20.2.3), and `cancel` removes it, giving back 1, or 0 if none was registered
  (20.2.4), as a PIC 99 COMP-5 item (clexpt01). `raiseException` (20.2.2), which the page of
  Base does not list, and
  `raiseExceptionWithTextCollection` of Base (clbase1n) call the handler registered for the
  object, or else for its class (20.2.2), with the object, the PIC X(4) COMP-5 exception
  number and, for the second, null or an OrderedCollection of CharacterArrays, which "is
  optional" (clexpt06); the INVOKE then gets what the handler gives back and the program goes
  on after it (20.2.2, 8.3). The handler gets these parameters in the order of the class page.
  The tutorial gives the number first (8.3), and the framework chapter and the class page give
  the object first (20.2.5, clexpt06). Without a registered handler the system handler gets the
  exception. `getSystemHandler` gives it back (clexpt04), and `setSystemHandler` sets another and
  gives back the one before (clexpt09); until then it is a Callback for "DefaultHandler" of the
  ExceptionManager, which is also called when the system handler is null, or when the handler
  which would be called is "active", as exptnmgr.cbl of Personal COBOL for Windows 1.1 has it. That handler "displays the error number
  and message, then terminates the application" (20.2.2), as "defaultHandler" of base.cbl of that
  version does: a line with a space, "Exception: 18 not trapped by an instance of the class
  guard." with the "description" of the object, `Description: "Cannot create instances of NIL" `
  with the message of `errorMessage` if there is one, and "Hit enter to terminate program."; it
  then reads a line and ends the run as STOP RUN does. For exception 23 it displays "23 not
  trapped instance not created". Refused: from it, exception 24, for which it displays items
  which base.cbl does not describe, numbers which `errorMessage` refuses, and exceptions of class
  objects and of objects whose class has a "description" of its own; a system handler which is no
  Callback, or is an entryCallback; once a program set a system handler of its own, an exception
  of the class library, whose number no page gives; a handler registered only for a class which
  the class of the object inherits from; a
  second `register` for one object; an entryCallback as the handler; handlers for objects of the
  class library, whose exceptions are still not handled. `errorMessage` gives back the message of
  an exception of the class library in a CharacterArray, as for a number below 10,000 "it looks in
  the file OOCOBOL.LNG" (clexpt03): the messages are word for word those of set 1 of oocobol.err
  of Personal COBOL for Windows 1.1 (1996), whose class library is older than that of Server
  Express 4.0 SP2, numbers 1 to 92, the "approximately ninety exception conditions" (8.1), such as
  18, "Cannot create instances of NIL"; for another number below 10,000 no characters, as
  exptnmgr.cbl of that version gives back. `querymessagefile` gives back 0, as "If the file has not
  been registered, zero is returned" (clexpt05), and none is. Refused: `errorMessage` of numbers
  from 10,000 on, which are in USERDF.LBR\USER.LNG or in files which were registered, and of
  numbers below zero, which the pages do not tell of; `registermessagefile` and
  `registermessagestring`, as no page tells how a message file is read, nor which offset or number
  they give back (clexpt07, clexpt08), and the class library of Personal COBOL for Windows 1.1
  does not have them; and
  MessageFileHandler (`MessageFileHandler is class "msgfh"`, clmsgf00), all ten methods: `getMessage`
  reads National Language files (clmsgf04), files .lng which mfmsg makes of a file .err (opfwex),
  whose format no page describes; without it a MessageFileHandler only holds names, which
  `getLanguageLibrary` and `getLanguageFilename` give back in objects of a class which no page tells
  (clmsgf03, clmsgf05). The class library of Personal COBOL for Windows 1.1 does not have it.
- OOCTRL (HRCDRHCDIR4U of Visual COBOL 8.0 and 11.0): +F, by which the names of methods have no
  case, -G, the defaults which all pages give; A, L and Q change nothing here. +P makes the types of parameters known to the run-time system for COM, which changes nothing here, but "the number of parameters in any method called or declared is limited to 31, plus an optional return value" (optrbl of Server Express 4.0 SP2), so a method declared or invoked with more is refused (test `micro_focus_parameter_types`). W is kept:
  with +W the WORKING-STORAGE of an object or class object is its object storage, one copy for
  each ("the Working-Storage Section is treated as the Object-Storage Section", lrooxt of Server
  Express 2.0, HRLHLHOOXT01), and with -W that of a method keeps its values between calls
  (HRLHLHOOXT07). With -W that of an object or class object is read "as a Working-Storage Section",
  whose "scope ... is restricted to the factory (class object) or instance object in which the
  section appears", beside its Object-Storage Section (opmfdi of Server Express 4.0 SP2): one
  copy, which all its objects share (tests `micro_focus_working_storage_of_objects`, and
  `oo-shared-data-mf` compiled and in Java). Which one is the default, the manuals do not agree: +W on the page of the directive of Visual COBOL and in the OO book of Server Express 4.0 SP2 ("The default is OOCTRL(+F-G-P+Q+W)", optrbl), -W in the reference of native OO COBOL of Visual COBOL (HRLHLHOOXT01), in lrooxt of
  Object COBOL 4.1, Net Express 3.0, 3.1 and 4.0 and Server Express 2.0, and in the directives of
  Server Express 1.0, 2.0 and 2.2 (cyadir). Up to level 11 (Object COBOL 4.1, Net Express 3.0 and
  3.1, Server Express 1.0 to 2.2) every page gives -W, so it is the default there (MF:11 and
  MF:SX2.0 in `micro_focus_working_storage_of_objects`); from level 12 on the pages of one version
  disagree (optrbl and cyadir of Server Express 4.0 SP2, HRCDRHCDIR4U and HRLHLHOOXT01 of Visual
  COBOL 8.0 and 11.0), so there the WORKING-STORAGE of an object or class object needs OOCTRL(+W)
  or (-W). That of a method keeps its values with -W (HRLHLHOOXT07), and with +W it is
  "Working-Storage to mean Local-Storage in methods" (cyadir of Server Express 1.0, 2.0, 2.2 SP1
  and 4.0 SP2; those of Visual COBOL do not tell of it), so each call starts from its VALUEs
  (`oo-local-data-mf` compiled and in Java); from level 12 on, without OOCTRL W it is refused. With +W "a Local-Storage
  Section or Object-Storage Section, respectively, must not be specified" (cyadir of Server
  Express 2.0; HRCDRHCDIR4U the same), so an OBJECT-STORAGE SECTION beside it is an error.
- Messages to a null object reference, and so to `NIL`, go to the NilObject, "the object invoked
  whenever you try to invoke an object with a null object reference" (clnill00, 10.6.1): its
  `equal`, "Return true if anObject is equal to NULL", as 1 or 0 (clnill06); `shallowCopy`,
  `copy`, `deepCopy` and `finalize` ("Cannot finalize this class. Return Null"), which give back
  `NULL` (clnill0a, clnill03, clnill04, clnill07); `asParameter`, "Return NULL" in PIC 9(9)
  COMP-5, which is 0 (clnill01); `getAddress`, `NULL` in a POINTER (clnill08); `display`, which
  displays "nil" without ending the line, as `display` of Base (clnill05); and `new`, which
  raises an exception "as there can be no instances of NULL" (clnill09). The pages of all but
  `equal` and `shallowCopy` are in the copy of the class library reference of Server Express 4.0
  SP2 of Rocket Software (amc.rocketsoftware.co.jp/manuals/SE40SP2), not in those of Server
  Express 2.0 on the Wayback Machine. For a name which it does not have, the run ends with
  "doesNotUnderstand" (10.6.1).
- Class extensions, `CLASS-ID. extension-name-1 EXTEND class-name-1` (17.3 of lrooxt of Object
  COBOL 4.1 and Server Express 2.0, HRLHLHOOXT03): "a COBOL call statement to extension-name-1",
  by the name of its file in `CLASS-CONTROL`, registers its methods, which then belong to
  class-name-1 and so to all classes which inherit from it, "existing and new"; `SUPER` in them is
  that of class-name-1. A method of an extension which no `CALL` registered ends the run when it is
  invoked, as the manual says the `CALL` "must be executed before". Its own WORKING-STORAGE, as "the
  only other sections that may be specified in the Data Division of a Class Extension are the
  Working-Storage Section and the Linkage Section" beside an empty Object-Storage Section (17.3),
  and with OOCTRL(-W) that of its CLASS-OBJECT and OBJECT paragraphs, as it "cannot declare new
  class or instance data of its own, although it can declare its own working storage" (opmfdi of
  Server Express 4.0 SP2): one copy of each, which its methods reach (test
  `micro_focus_class_extensions`, and `oo-extension-data-mf` compiled and in Java). With +W that of
  a paragraph would be its Object-Storage Section, which is empty, so it is an error. Refused: `CALL` of it with `USING` or `RETURNING`; messages to the
  extension itself; and a method which a class has more than once with its extensions, as the
  manual does not tell which one is executed (checked: 17.3 of lrooxt of Object COBOL 4.1, opmfdi
  of Server Express 4.0 SP2, HRLHLHOOXT03 of Visual COBOL 11.0, and the web: an extension "adds
  methods", with the effect "as if you had changed and recompiled class A", and no page tells what
  a class with two methods of one name does).
- The `PROCEDURE DIVISION` of a class, which holds "class initialization code", in sentences
  before the methods (11.4.1): "it is only ever executed once during an application run", and "a
  class is guaranteed to be loaded and initialized by the time it receives its first message"
  (11.4.2). It is executed just before the first message to the class, to an object of it or of a
  class which inherits from it; those of the classes it inherits from first, as each has a copy of
  their data. When exactly a class is loaded the manual says "you can't predict", so a program
  whose output depends on it is not one which the manual tells the outcome of. Refused for a class
  extension, as the manual does not tell when it is executed: a class "is guaranteed to be loaded
  and initialized by the time it receives its first message" (opclap of Server Express 4.0 SP2),
  and an extension gets none.
- `WITH DATA` after `INHERITS` and after `EXTEND`, by which a class uses the data of the class it
  inherits from or extends by name: "the WITH DATA clause causes the Checker to look for two files:
  a.cls and a.ins", copyfiles of the definitions of the class object data and the instance data,
  which it "inserts ... at the start of the Object-Storage Sections"; a class with `DATA IS
  PROTECTED` (or `RESTRICTED`) makes them, starting "with all the definitions for inherited data"
  (11.3.2.1 of "OO Programming with Object COBOL" of Server Express 2.0), "generated by the
  Compiler from the Object-Storage Sections", the class being compiled first (15.2.1). Its data is
  then that of the class it inherits from: "the data item that gets updated is instanceItemA held
  in instance object B1's storage" (11.3.2.2). The definitions are copied as they are written,
  `VALUE` and `REDEFINES` too, from the source of that class, which comes before in the run: what
  text the files hold, no manual tells (lrooxt of Object COBOL 4.1, Net Express 3.0, 3.1 and 4.0,
  and HRLHLHOOXT02 of Visual COBOL 11.0 have only the rules; OOCTRL L of HRCDRHCDIR4U adds comments
  on folders to them), and the layout and the values are all of them that a run can see. Refused
  as the manuals say: a class whose data is private, by `DATA IS PRIVATE` or by having no `DATA`
  phrase (HRLHLHOOXT02); a class which comes after the one which inherits from it; data in the
  Object-Storage Section of a class extension (17.3); and the WORKING-STORAGE of an object with
  OOCTRL(+W), as only the Object-Storage Section is written to the files. ISO2002, under which
  "OBJECT-STORAGE is not written to .cls/.ins" (HRCDRHCDIR3V), is itself refused.

These are refused:

- `SELFCLASS` in a class method, which is the metaclass Behavior; OOCTRL(-F), which leaves
  the names of the methods which a program invokes in their case, "for Java", whose method names
  "are case-sensitive", while no page tells of the case of those of COBOL (an INVOKE "must contain
  the method-name contained in the METHOD-ID paragraph", lrooxt of Object COBOL 4.1); OOCTRL(+G),
  class data global to instances, which every page from Object COBOL 4.1 on calls "not
  recommended" and tells no more of, not how names are found nor which copy an object of a
  subclass reaches (checked: lrooxt of Object COBOL 4.1, cyadir of Server Express 2.0, optrbl of
  4.0 SP2, lhooxt01 of Net Express 5.0, HRCDRHCDIR4U and HRLHLHOOXT01 of Visual COBOL 11.0); the WORKING-STORAGE of an object or class object without
  OOCTRL(+W) or (-W) from level 12 on, as the pages of one version disagree, and so that of a method too.
- `ON EXCEPTION` of `INVOKE`: it is in none of the formats of Micro Focus which were checked, the
  images of Server Express 2.0 (lrooxt14) and of Enterprise Developer and Visual COBOL 3.0 to 11.0
  (lrpdf922, HRLHLHPDF922), and the text of INVOKE in all of these, in Object COBOL 4.1 (lrooxt)
  and in Net Express 3.0, 3.1 and 4.0 (lrpdf9, lrooxt) tells of no exception or overflow. The
  images of Object COBOL 4.1 and Net Express 3.x and 4.0 and the books of Net Express 5.0 could not
  be had.
- Of the NilObject (clnill02): `storingObjects`, whose page (clnill0b) does not tell what it gives
  back for the NilObject: it has the words of those of intrinsic and Association, "whether this
  static structure contains objects or not" (clintr0p, classn0t), and the NilObject is no such
  structure. Server Express 2.0 has the same page; the other books here do not name the method
  outside the class pages, and a web search and the Wayback Machine (2026-12-17) found no other
  copy. And the methods of Base and Behavior, of which the reference does not
  tell what the NilObject does with them.
- A "doesNotUnderstand" of a class's own with parameters or `RETURNING`, or for an `INVOKE` with
  `RETURNING`, as the manual does not tell what it gets (the message it gets from
  "whatdidntIUnderstand", clbase25); and a message which an object of a class
  without Base has no method for.
- The other methods of Base and Behavior:
  `className` for a class object, as Base gives the name of the class of the receiver (the source
  of Base in Personal COBOL for Windows 1.1), which for a class object no page tells;
  `className`, `description`, `display` and `displayRecursion` for an object of a class whose
  CLASS-ID in lower case is not the file which CLASS-CONTROL gives it, as the manual does not tell
  which of the two names the class at run time (11.2); `implements` of a class which a registered
  class extension extends, as the source of Behavior looks in the method dictionary of the class
  and no page tells whether that has the methods of its class extensions; `dealloc` of an address
  which `malloc` did not give, as "This memory must have been allocated using malloc method"
  (clbase0f); of the component framework, a name defined again (a signal without `duplicatesOK`, a
  socket, the method of a signal on a socket), a signal which the component did not define, a
  component connected twice to one socket, a method without a parameter for a signal with an
  object or the other way round, or with RETURNING, and a component which `finalize` destroyed,
  as no page tells what happens then; those of events (`dispatchEvent`, `doEvent`, `setEvent`,
  `translateEvent`, `translateEventToSignal`), of the classes of the GUI class library; and each
  of the others with the page which does not tell enough, which its error names: the spies
  (`addSpy`, `addSpyCallback`, `removeSpy`, `removeSpyCallback`: clbase01, clbase02, clbase1s,
  clbase1t), `getSignalHandlers` (clbase0v), `disconnectSignal` (clbase0k),
  `removeSignalDependant` (clbase1v), `duplicatesNotOK` (clbase0r), `copyContents`
  (clbase0e), `deepCopy`, `deepfinalize`,
  `deepfinalizeWithDepth` and `reallydeepfinalize` (clbase0g, clbase0h, clbase0q, clbase1q),
  `getTraceLevel` and `setTraceLevel` (clbase0w, clbase1z), `isDBCSEnvironment` (clbase14; the
  source of Base asks CBL_GET_OS_INFO, which is not executed), `registerBaseMessageFile`
  (clbase1u), `allClasses`, `allInstances`,
  `allmethods` and `immediatesubclasses` (clbeha01, clbeha02, clbeha03, clbeha0g), `getFileName`
  (clbeha08), `GetNumberOfObjects` (clbeha09), `handlefromfilename` and
  `handlefromfilenameAndClassName` (clbeha0a, clbeha0h), and `newIndexedInstance` (clbeha0k).
- The other methods of CharacterArray and ByteArray: among them those which read the contents of
  one which `new` or `withLength` made, before `setValue`, `moveValue` or `resetValue` gives it
  characters, as they are undefined (clchar14, clchar1e, clbyar13, clbyar1d);
  `withSpaceTerminator`, whose name tells of a space
  at the end but whose page tells of a null-terminated string (clchar1j, clbyar1i);
  `compareTo`, `greaterThan`, `lessThan` and the other
  comparisons by order, as no page tells how characters are ordered; `hash`, "calculated from its
  contents" in a way the page does not tell (clchar0x); `description`, whose text the page does
  not tell (clchar0j); `getValueWithSizeAtPosition`, as the page does not tell whether its offset
  counts from 0 or 1 (clchar0w); `equalsIgnoreCasebyLengthValue`, whose page breaks off (clchar17);
  `isCompatible` with another class, as no page tells which collections are compatible;
  `getAddress`; `charLengthInBytes`, as which characters are double-byte depends on a code page
  (clchar0c); `asHEX` of other contents (the same in Server Express 2.0 and 4.0 SP2, and cldbar06 of
  DBCSCharacterArray); `asPicX` and `asCOMP5Object`, which give intrinsic objects; growing by `growTo`, as no page tells what is
  after the characters; `asSeparateLines` of a string which is empty or ends with x"0A"; `equal`
  of strings which differ only by spaces at their end, as the page does not tell whether they are
  equal; one of the two classes with the other, as an argument or in a collection; and reading or
  writing past the end of an item. A class which inherits from CharacterArray. Of the methods
  which only the copy of Server Express 4.0 SP2 has: `getDBCSClass` and `getSBCSClass`, "the class
  used for dbcs environments" (clchar1k to clchar1n); `asDBKatakana`, `asDoubleByte`, `asHiragana`,
  `asSBKatakana` and `asSingleByte`, whose pages tell no purpose (clchar1o to clchar1s); `AsUnicode`,
  as the page does not tell the encoding (clchar1t); `fromResource`, `ToOEM` and `ToOEMInLine`, of
  resources and the OEM character set of the system (clchar1u, clchar1w, clchar1x); and `ofValues`,
  whose page does not tell what it gives back (clchar16). The pages of these methods in Server
  Express 2.0 and 4.0 SP2 were read again on 2026-12-17 and tell no more; no other book here uses
  them.
- Of Filename (clflnmzz): `basename`, `extension`, `path` and `filenameWithOutDir`, as their pages
  do not tell the class of the object which they give back, nor those of `setBasename`,
  `setExtension` and `setPath` that of their parameter (clflnm05, clflnm0e, clflnm0r, clflnm0f,
  clflnm0s, clflnm0u, clflnm0w), and the methods with Z of other names; `fullfilename`, whose page
  tells what `basename` gives back (clflnm0j); `AppendDir`, whose example puts c:\windows\tmp where
  c:\dos was (clflnm01); `expandWildcards`, `findFirst` and `findNext`, as the pages do not tell
  which wildcards there are nor the order of the files (clflnm0d, clflnm0h, clflnm0i);
  `containsDBCSCharacters`, whose page tells what `containsCharacters` does (clflnm07); `IsHidden`,
  `IsReadOnly` and `IsSystemFile`, as the pages do not tell which files of the system these are
  (clflnm0o, clflnm0p, clflnm0q); `asInternalFilename`, "Return the internal filename" (clflnm03);
  `getAddress`, which gives back an address in an OBJECT (clflnm0k); `sizeOfFile` of a directory or
  of more than 999999999 bytes; and a Filename in a collection. Server Express 2.0 has the same
  pages but those of `withLengthValue` and `withName`; the class library is not in the books of
  Visual COBOL and Enterprise Developer here, and no book here uses Filename.
- DBCSCharacterArray: "It is illegal to create instances of DBCSCharacterArray in a single-byte
  environment" (cldbar00), and what makes a run a double-byte environment neither the class library
  reference (`isDBCSEnvironment`, clbase14) nor the chapters of DBCS of the Language Reference tell
  (lhdbcs01, lhedbc01, of the directives of the compiler).
- Of Dictionary: the methods which depend on the order of the entries, which the reference does not tell, as `keys`, `do` and
  `display`; keys or data of a class which has an "equal" or "hash" of its own, as methods
  written in COBOL are not executed from the class library; and a CharacterArray compared with
  an object of another class.
- Of Bag: `remove` of an element which it does not have, which the page does not tell; null
  elements; `copy`; and iterators. The other classes of the library are listed in
  [todo.md](todo.md).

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

For Micro Focus, directives also come from outside the source, in the order of its manual (GUID-BC811861 of Visual
COBOL 8.0): first `cobol.dir`, in the current folder or else in `etc` of `COBDIR` (not with `NOCOBOLDIR`), then what
`--directives` gives, as in `--directives 'IBMCOMP USE"proj"'`, or `directives` in `[source]` of a `cobaltite.toml`, as in
`directives = ["IBMCOMP", 'USE"proj"']`, then `$SET`. These are only for the dialect of Micro Focus; with another
one they are refused. In a project, the current folder is that of the project. `DIRECTIVES`, `DIR` and `USE` read a file
of directives where they are: one or more on a line, `&` at the start of a line for a comment, found in the current
folder or else in `COBDIR`, with `.dir` tried first if the name has no extension (HHBUCHCOMP09, 0A). The options `-C` of `$COBDIR/etc/cobopt` and of `COBOPT` come between `cobol.dir` and these, on UNIX alone; the `DIALECT` of a project of the IDE is not read. Of the options of `cob` only `-C` is taken, as these files have it, with its text as after `$SET` (HRCDRHCDIR13 of Visual COBOL 11.0): in single quotes, in double quotes or without (HRCDRHCDIR13, 4C, 50 and BT of Visual COBOL 11.0, GUID-5A026D58 of 8.0, cyadir and prprep of Server Express 2.0). `-C` joined to its text, as `-CNOMF`, is in no manual and not taken; what other options of `cob` there set is not told (also not in BKCYCYAENV of Visual COBOL and Enterprise Developer 3.0, nor in fhname of Net Express 3.0).

How a directive of Micro Focus is written (HRCDRHCDIR0X and HHBUCHCOMP08 of Visual COBOL 11.0): a parameter is in quotes or in parentheses, which are the same, and in parentheses it cannot have spaces; a `/` may come before the name of a directive, as in `/NOTRUNC`, which for other dialects is not understood; the `$` of `$SET` is in column 7 in fixed and variable format; and a line of `$SET` cannot end with a period. `CONSTANT name` takes 0 or a positive integer in parentheses, or characters in quotes. `DEFINE name` takes an integer with an optional sign, `TRUE` or `FALSE` in parentheses, or characters in quotes (GUID-57C303C9), and gives `>>DEFINE name AS PARAMETER` its value, from `$SET` or from the directives outside the source; `TRUE` and `FALSE` are then `B'1'` and `B'0'`. A name in the parentheses of `CONSTANT` or `DEFINE` itself, no name, or a value without parentheses or quotes is refused. Values which their pages list but which no rule here does are refused with the reason: `SEQUENTIAL"ADVANCING"` and `"ANSI"` (HRCDRHCDIR5X tells no more of such files than their names). Each of the 369 directives which have a syntax diagram in Visual COBOL 11.0, 376 names with their synonyms (371 of its 430 pages, HRCDRHCDIR01) was compared with the options here, by its name, its `NO` form and the values of its parameter. 103 of them had no rule then (2026-12-17) and were refused as unknown, unless their default form was accepted without effect: 62 for .NET and JVM code (`IL…`, `JVM…`, `JAVA-…`, `DOTNET`, `MANAGED-FNC-PARAM-BY`), which Cobaltite does not produce, and 41 others; those which still have none are listed in todo.md.

In strict mode, `FLAG"OSVS"`, `FLAG"DOSVS"` or `FLAG"VSC2"` with `FLAGAS"S"` or `"E"`, which `DIALECT"OSVS"`, `"DOSVS"` and `"VSC21"` to `"VSC24"` set too, report syntax which the manual boxes for other dialects, as `EVALUATE` or `BY VALUE` of `CALL` for OS/VS COBOL (HRLHLHNOTN), in all four divisions, the report writer, intrinsic functions, and `LEADING` and `TRAILING` of `COPY` and `REPLACE`, also what is left out, as the environment division. What is left out is reported at the word before it, as a missing period, or at the first word of the source. What is checked is the source with its copybooks in it, so a header left out before a `COPY` is reported unless the copybook has it; only when the copybook is not found is that not known, and then the missing copybook is reported instead. `FLAG"ANS85"`, `"COBOL370"`, `"OS390"`, `"ENTCOBOL"`, `"ISO2002"` and `"MF"` with `FLAGAS"S"` or `"E"` report by the icons on the boxes (HRLHLHNOTN): ANS85 has what has the icon `ANS85`; COBOL370 has that, `VSC2` and `COB370`, OS390 also `OS390`, ENTCOBOL also `ENT`; ISO2002 has `ANS85` and `ISO2002`; MF has all, as "developing solely for your COBOL environment you can use any feature" (lrfrnt of Net Express 4.0), so it reports nothing of the boxes. `FLAG"ANS74"` reports all that is boxed, as what has no box is of the standard of 1974. `FLAG"BS2000"`, `"MVS"` and `"SAA"`, which the page of FLAG names too (HRCDRHCDIR39 of Visual COBOL 8.0 and 11.0, the same in both), report nothing: no icon stands for them, and the manual does not say what they flag. So `UNEQUAL` is reported for all but MF, `BY VALUE` of `CALL` for ANS85 and ISO2002, and `SET ... TO FALSE` for ANS85, COBOL370 and OS390. Each mark of the grammar has the icons of its box, or of the line of icons over its page; some were found in other versions (inline `PERFORM` boxed in Object COBOL 4.1, `END-UNSTRING` in the diagram of HRLHLHPDFC0B). Four marks have none, so what they mark is not reported for these: `VOLATILE` of a data description entry and `INITIALIZE ONLY`, which no version boxes, and `END-DELETE` (two marks), of which only a rule has the icon `ANS85`; Enterprise Developer and Visual COBOL 3.0 to 11.0, Net Express 3.0 to 4.0, Server Express 1.0 to 5.0 and Object COBOL 4.1 were searched. Boxes which had no part of the grammar of their own have one now, with their icons: the literal which names a copybook or a library in `COPY` (`OSVS`, `VSC2`, `XOPEN`, `MF`) and `SUPPRESS` (`OSVS`, `VSC2`, `MF`); `ZEROS` and `ZEROES` of `BLANK WHEN` (GUID-BAE7479C, HRLHLHPDF404); `OCCURS` with `DEPENDING` and without a lower bound, and `INDEXED BY` more than once; `COMP-5` and `COMPUTATIONAL-5` (GUID-2A637728); `GOBACK` (HRLHLHPDF912IMG, the same image in 14 versions; `GIVING` has `MF` alone); sentences before the first paragraph of the procedure division or of a section (`ISO2002` too); the header `ID` of every unit (HRLHLHPDFX01); and a function name in place of a mnemonic name after `ACCEPT ... FROM` or `DISPLAY ... UPON`, that is a name which `SPECIAL-NAMES` does not define, told from the rest of the program as the grammar takes both as one name (`OSVS`, `VSC2`, `MF`). All of these have `OSVS`, `VSC2` and `MF`, so they are reported for ANS85 and ISO2002, and the sentences before the first paragraph for ANS85 alone. `COMP` and `COMPUTATIONAL` have the same box as `COMP-5`, but the standards of 1974 and 1985 have them, so the box is taken as a mistake and they have no mark. `RETURNING` in the header of the procedure division has no mark either: the icons of its box (GUID-429DB6B2, the same image in all 18 versions with it) read `RM`, `ENTCOBOL`, `VSC2`, `OSVS`, `OS390` and `MVS`, which are not the icons of the legend. Leaving out the configuration section, `SOURCE-COMPUTER` or `OBJECT-COMPUTER`, or the entry of either, is boxed `ANS85` and `OSVS` (GUID-D063F048, HRLHLHPDF203IMG, HRLHLHDEBU01IMG), and `THEN` after the condition of `IF` `OSVS` and `ANS85` (GUID-49AC93D0); all of these dialects have `ANS85`, so only `FLAG"ANS74"` reports them. It reports `GO TO` without a procedure name, which waits for an `ALTER`, too: its box has `ANS85`, `OSVS`, `VSC2`, `COB370` and `ENT` (HRLHLHPDF913IMG). The standard of 1974 has that form too, but FLAG follows the boxes, and the notation puts in a box all that is not of that standard. Of the 953 rows of `reference/micro-focus/boxes/boxes.all.tsv`, the 586 of `marked.tsv` are all the boxes; the other 367 are 13 images which are not syntax and 354 rows of 353 images without a box, all looked at again on 2026-12-17. Of the 48 boxes there without a mark, these three have one now; the rest got theirs before or are those named in this section as needing none. After `DECLARATIVES`, sentences and paragraphs outside a section have `ISO2002`, `OSVS`, `VSC2` and `MF` (HRLHLHPDF601), so they are reported for ANS85, at the period of `END DECLARATIVES`. A declarative section without its header has `OSVS` and `VSC2` (HRLHLHRWRI23); Micro Focus takes it, as it can use any feature, and it is reported for ANS85 and ISO2002 at the period before `USE`. What the rest of the program tells, below, is reported for these too, by the icons of each box: an arithmetic expression as a subscript (`ISO2002`, `MF`; without the `REPOSITORY` paragraph, which has `ISO2002` alone, a name with parentheses is a table), a data name after an index name (`MF`), a split key in `READ` (`ISO2002`, `MF`) and in `START` (`MF`), a procedure pointer in `CALL` (`MF`, `COB370`), `NOT INVALID KEY` and `END-WRITE` of a sequential file (`MF`), a line sequential file (`MF`, `XOPEN`), `RECORDING MODE` of a relative or indexed file (`MF`), `EXTERNAL`, `DYNAMIC` and `FILE STATUS` of a sort file (`MF`), and `RECORDING MODE`, `DATA RECORDS` and data names in `LABEL` of a report file (`OSVS`; `OSVS` and `MF`; `OSVS`). What syntax reported already holds is not reported again. A relative subscript of a data name has `ANS85` (GUID-651DDF89), which all of them have. `ID` for `IDENTIFICATION`, in a program or in another unit, is reported for ANS85 and ISO2002 alone: its box has `OSVS`, `VSC2` and `MF` (HRLHLHPDZ113IMG, GUID-B2F1DD02, HRLHLHPDFX01). `COMMAND-LINE`, `ARGUMENT-NUMBER` and `ARGUMENT-VALUE` after `ACCEPT ... FROM` are reported for OSVS, DOSVS and VSC2 and have `MF` and `XOPEN`: the box of a function name there has `OSVS`, `VSC2` and `MF`, but these names are not in the table of the function names of OS/VS COBOL and VS COBOL II (HRLHLHPDF205), and their rules have `MF` and `XOPEN` (HRLHLHPDF801). So are `ARGUMENT-NUMBER`, `COMMAND-LINE`, `ENVIRONMENT-NAME` and `ENVIRONMENT-VALUE` after `DISPLAY ... UPON`, whose rules have `MF`, or `MF` and `XOPEN` (HRLHLHPDF80D). `THREAD-LOCAL` of a file description has `MF`, as its own page (HRLHLHPDF40O), format 3 and its rules have, though the diagram of format 1 shows `ANS85` (the same image in all versions). `PASSWORD` is taken by Micro Focus with `OSVS`, `DOSVS` or `VSC2` also where its box, after a record key, does not put it, as it is a comment there (HRLHLHPDF209). As `FLAG"SAA"`, `"MVS"` and `"BS2000"` have no icon and no manual has `FLAG"XOPEN"`, these with `FLAGAS"S"` or `"E"` are refused. `FLAGSTD`, which flags what is not of the given levels and optional modules of the standard of 1985 and, with `O`, its obsolete elements (HRCDRHCDIR3E), changes nothing as long as its flags are not errors, as with `DIALECT"ANS85"`, which sets it with `NOFLAGAS`. With `FLAGAS"S"` or `"E"` and the high subset, `FLAGSTD"H"`, it reports by marks taken from the standard itself (ANSI X3.23-1985: the tables of the elements of each module and the list of obsolete elements in Appendix C): the Report Writer without `R`; the Debug module without `D1`, and `USE FOR DEBUGGING ON ALL REFERENCES OF`, its level 2, without `D2`; segment numbers without `S1`, and `SEGMENT-LIMIT` without `S2`; with `O` the obsolete elements (the paragraphs `AUTHOR` to `SECURITY`, `MEMORY SIZE`, `RERUN`, `MULTIPLE FILE TAPE`, `LABEL RECORDS`, `VALUE OF`, `DATA RECORDS`, `ALTER`, `ENTER`, `GO TO` without a procedure name, `REVERSED`, `STOP` with a literal, and the Segmentation and Debug modules); and what is no part of the standard, which the manual boxes without the icon of ANS85, as statements before the first paragraph or a second program in the source. Micro Focus has the Communication module up to level 12 (see [communication.md](communication.md)); its elements are reported without `C1`, and those of level 2, as `ENABLE`, `DISABLE`, `PURGE` and `RECEIVE SEGMENT`, without `C2`, and the `KEY` phrase of `ENABLE` and `DISABLE` with `O`. Obsolete elements which are no syntax of the grammars are not reported: the substitution of double characters, `ALL` literals with numeric items, debugging lines and `DEBUG-ITEM`. With the intermediate subset, `FLAGSTD"I"`, it reports the level 2 elements of the required modules too: arithmetic expressions, `AND`, `OR` and `NOT` between conditions, sign conditions, qualification, reference modification, `ALL` before figurative constants and literals, entries of level 66 and 88, `OCCURS` with `DEPENDING` or `KEY`, `ACCEPT FROM`, `COMPUTE`, `CORRESPONDING`, `DISPLAY UPON` and `WITH NO ADVANCING`, `DIVIDE REMAINDER`, `EVALUATE`, `INITIALIZE`, `INSPECT CONVERTING`, `PERFORM VARYING` and `WITH TEST`, `SEARCH`, `SET` to `TRUE`, `STRING`, `UNSTRING`; nested programs, `END PROGRAM`, `COMMON`, `INITIAL`, `EXTERNAL`, `GLOBAL`, `CALL` of an identifier, `BY REFERENCE`, `BY CONTENT`, `ON OVERFLOW`, `ON EXCEPTION`, `CANCEL`; `OPTIONAL`, `RESERVE`, `PADDING`, `RECORD DELIMITER`, dynamic access, alternate keys, `SAME RECORD AREA`, `LINAGE` and `LINAGE-COUNTER`, `BLOCK` and `RECORD VARYING` with a range, `CLOSE` and `OPEN` with `NO REWIND`, `LOCK` or `REMOVAL`, `OPEN EXTEND`, `READ NEXT`, `READ KEY`, `START`, `USE` on more than one file or on `EXTEND`, `WRITE` with a mnemonic name or `END-OF-PAGE`; and `COPY` with a library or `REPLACING`, and `REPLACE`. An element of more than one module, as `RECORD VARYING`, which is of level 2 in Sequential, Relative and Indexed I-O and of level 1 in Sort-Merge, is reported only if the string has none of them, as the grammars do not know the organization of the file. Rules of level 1 which only limit counts or meanings are not reported: three levels of subscripts, one operand in the phrases of `INSPECT`, one transfer of `ACCEPT` and `DISPLAY`, the de-editing of `MOVE`, nested `REDEFINES`, only imperative statements in `IF`, and the continuation of words. With the minimum subset, `FLAGSTD"M"`, it reports what is only in the modules which that subset lacks, besides the level 2 elements: `ORGANIZATION RELATIVE` and `INDEXED`, `RELATIVE KEY`, `RECORD KEY`, random access, `DELETE` and `INVALID KEY` of Relative and Indexed I-O; sort-merge file descriptions, `SAME SORT AREA`, `SORT`, `MERGE`, `RELEASE` and `RETURN` of Sort-Merge; and `COPY` of Source Text Manipulation; a string which is not one of `M`, `I` and `H`, with at most one level of each optional module and `O`, is refused. `FLAGMIG` gives warnings only (HRCDRHCDIR8Q). `FLAGCD`, which flags settings of directives that conflict with the dialect of `FLAG`, is in the books of directives of Object COBOL 4.1 and Server Express 1.0 to 4.0 SP2, of levels up to 12, but not in those of Reuze 6.0d or in the contents of Enterprise Developer and Visual COBOL 5.0 to 11.0; how it is taken at each level is told below. Formats 2 to 4 of `COPY`, the syntax of Hitachi and of Fujitsu, which Enterprise Developer and Visual COBOL have from 5.0 on (HRLHLHCOMP02), have no box and no icon in any version, so no dialect of `FLAG` reports them; 3.0 and 4.0, Net Express 3.0 to 4.0, Server Express 2.0 to 4.0 and Object COBOL 4.1 have format 1 alone. Searched besides the manuals here (2026-12-17): the web, for "Micro Focus COPY statement PREFIXING Hitachi format 2 dialect icon" and "Micro Focus COBOL COPY DISJOINING JOINING Fujitsu syntax directive"; the pages of microfocus.com which it found are filled in by scripts and show nothing when downloaded, and the Wayback Machine was offline.

Which directives a level of Micro Focus has is taken from its books. `LANGLEVEL` (HRCDRHCDIR4E of Visual COBOL 11.0) names the products of each level: 12 is Net Express 4.0 to 5.1 and Server Express 4.0 to 5.1, 13 to 18 Net Express 5.1 WS2 to Visual COBOL and Enterprise Developer 2.2 Update 2, 19 their 3.0 and 4.0, 20 5.0, 21 6.0 and 7.0, 22 8.0 and 9.0, 23 10.0 and 24 11.0. Up to level 12 the books are those of the directives of Object COBOL 4.1 and Server Express 1.0, 2.0, 2.2 SP1 and 4.0 SP2 (cyadir, by the heading of each directive, 317 names); for levels 20 to 24 the contents (`mf-toc.html`) of Visual COBOL and Enterprise Developer of these versions, and for 24 also the pages of its directives. A level has what one of its products has, and what the levels before and after it have. With `--dialect MF:n` below 24, a directive which is given, in `$SET` or from outside the source, and which the books of that level do not have is refused, and the reason names the books. 212 directives are not in all of them (`MF_LEVELS` in `crates/cobaltite-rules/src/options.rs`), as `DPC-IN-DATA`, from 6.0 (level 21) on, or `INITPTR`, `ACU` and `RTNCODE-TYPE`, which are in no book up to level 12. Of levels 13 to 19 no list of the directives is here: the books of Net Express 3.0 to 6.0 and Server Express 4.0 to 6.0 here have none, but for Server Express 4.0 SP2 of level 12; Visual COBOL and Enterprise Developer 3.0 and 4.0 here have no contents; in the Wayback Machine (its CDX, 2026-12-17) `sx50` and `sx40sp2` have pages `cy…` but no `cyadir.htm`, `sx40` and `sx60` only the contents (`cytocc.htm`, and `cypubb.htm` of `sx40`), `nx31`, `nx40`, `nx51`, `nx60` and `sx40sp1` none, and for `nx50` and `sx51` of supportline.microfocus.com it answered "Temporarily Offline". So there a directive is taken to be there if the books up to level 12 and those of level 20 have it, and is refused otherwise. What `DIALECT` and the like set is not checked so, as their lists are those of the pages of 11.0. At level 24 and without a level the directives are those of these pages, which tell themselves what is not supported. `MF` and `MFLEVEL` are older names of `LANGLEVEL`, which it still allows.

`FLAGCD`, which with `FLAG` flags the directives in conflict with that dialect, is such a directive of levels up to 12: the books of the directives of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1 (cyadir) have it, and so does that of Server Express 4.0 SP2 (cyadir of its Japanese manual on the mirror of Rocket). There it changes nothing, unless it makes errors of these flags with `FLAG`: the severity `S` or `E`, or none with `FLAGAS"S"` or `"E"`. That is refused, as the page does not list which settings conflict. The contents of Visual COBOL and Enterprise Developer 5.0 to 11.0 and the 430 pages of the directives of 11.0 (HRCDRHCDIR01) do not have it, so it is refused from level 20 on and without a level, and so for 13 to 19 too, as level 20 does not have it.

Directives which find sources and copybooks, which give warnings, or which are for precompilers and files not done here (the pages of Visual COBOL 11.0): `COPYSEARCH` with `"MF"`, `"RM"` or `"RM-EXPANDED"` and `OSEXT` have no effect, as copybooks are found by the paths of the project and sources are named whole; so have `INC-FORMAT` and `PANVALET-INCLUDES-IN-COMMENTS`, as `-INC` and `++INCLUDE` are not read (they need `LIBRARIAN` and `PANVALET`), and `SHOWPERFORMOVERLAP`, which only gives the warnings COBCH1663 and COBCH1664. `DB2` (EXEC SQL as calls of DB2 LUW), `PCOMP` (a program of the user as precompiler), `XMLGEN` (an XML model file for the XML Extensions), `HOSTRW` (files of the report writer with ASA characters), `EXECSQL-FLAG` (EXEC statements checked as the DB2 preprocessor or coprocessor has them) and `ACUOPT` (options of the compiler of ACUCOBOL-GT) are refused with that reason; their defaults `NODB2`, `NOXMLGEN`, `NOHOSTRW` and `NOEXECSQL-FLAG` are accepted.

With `IGNOREEXEC` the EXEC statements of the procedure division are comments (GUID-BD48A3B0 of Visual COBOL 11.0): the parser takes them out of the tree, whether the directive comes from outside the source or from `$SET`, until `NOIGNOREEXEC`. Those of the data division stay. As with the other directives which count for the whole source, it is refused after the start of the first program.

`SOURCETABSTOP"n"` (HRCDRHCDIRCE), from 1 to 255, from outside the source or in `$SET` before the first program, pads each tab with spaces to the next stop, every n columns from the first; the default is `"8"`, that of the command line (the IDE has `"4"`). This is done as the lines are read, before the directives and the areas, in place of the tab length and tab stops of the project: the stops decide the areas of fixed and variable format, and a tab in a literal becomes spaces too. With `NO-SOURCETABSTOP` a tab is not padded: it is one column, and stays x"09" in a literal, which is what the page has it for. The Japanese text of the page says that `NO-SOURCETABSTOP` inserts the spaces, which goes against that purpose; the page of Visual COBOL 8.0 says the same, and the older manuals (Net Express 3.0 to 4.0, Server Express 2.0 and 4.0 SP2, Object COBOL 4.1) do not have the directive.

`ALPHA-LIT-CONT"margin"`, the default, keeps the spaces through column 72 in a literal which goes on on the next line, as the standard has it; with `ALPHA-LIT-CONT"CR"` the literal ends at the end of the line, with the spaces which are on it and no others (GUID-134D0D5E of Visual COBOL 11.0, "an emulation of other compilers, such as Fujitsu's"). Both can be in `$SET` anywhere, and come from outside the source too. In fixed format a continued line with text after column 72 is refused with `"CR"`, as the page does not tell whether the literal then goes on to the end of the line; the English pages of Visual COBOL 8.0 and 9.0 and the Language Reference of NetCOBOL 12.2 (1.5.8) tell no more. `BINLIT"NUMERIC"` and `BINLIT"BOOLEAN"` (GUID-9B910ADC), whether `b""` literals are numbers or booleans, have no effect, as such literals are refused for Micro Focus with either.

`SOURCE-ENCODING` (GUID-8D8BB85B) and `RUNTIME-ENCODING` (GUID-12D27CD2): the source is read as the project or `--encoding` tells, but alphanumeric data is encoded as the source is by these directives: `ANSI` by default, UTF with a byte order mark (which the reader takes away; `run` and the other commands look for it in the file, the language server does not know it), and as `RUNTIME-ENCODING` says if it is given, UTF-8 for any UTF. When the two are the same, the bytes of a literal are those of the file. When they differ, or the encoding of the source is not known, characters other than ASCII in alphanumeric literals are refused, as the code pages `ANSI` and `OEM` of the system, from which or into which they are converted, are not known here; ASCII is the same in all of them. `SOURCE-ENCODING` takes `ANSI`, `OEM`, `UTF8` and `UTF16`, and is refused in `$SET`, which its page does not allow; `RUNTIME-ENCODING` takes `ANSI`, `OEM` and `UTF8`, before the first program.

The rules in the text of the manual which have icons are marked too, where they allow syntax the grammar sees (`tools/mf-manuals/texticon-candidates.sh` sorts them out of `reference/micro-focus/boxes/texticons.txt`, and `tools/mf-manuals/texticon-review.tsv` has the decisions): of 439 sentences which allow or forbid something and lack a dialect of FLAG, 34 are kept. A sentence which forbids something for ANS85 alone makes that a limit of ANS85, of VS COBOL II, for which ANS85 stands, and of all dialects of FLAG which have ANS85, so only MF has it, or the dialects of a sentence which allows it. Reported now are: `THEN` for `THAN` (`OSVS`, `MF`; in `START` `MF` alone, HRLHLHPDF60A, HRLHLHPDFC05); `= TO`, `> THAN` and `< THAN` (`OSVS`); `NEXT SENTENCE` with `END-IF` or `END-SEARCH` (`VSC2`, `MF`; HRLHLHPDF90A, HRLHLHPDFC01); the receiving item of `STRING` reference-modified (`MF`, `OS390`; HRLHLHPDFC07); reference modification in `CORRESPONDING` (not ANS85, HRLHLHPDF60U); `THEN` or `AND` between two imperative statements (`OSVS`, HRLHLHCPRO01U), which the grammar now takes as such instead of skipping it; statements after `STOP RUN` in the same sequence (`OSVS`, `VSC2`, `MF`; HRLHLHPDFC06); `VALUES` in format 1 (`OSVS`, HRLHLHPDF40R); `REDEFINES` after other clauses (`MF`) and with a qualified object (`OSVS`; HRLHLHPDF40K); `X` literals (`VSC2`, `MF`), `Z` and `H` literals (`MF`) and concatenated literals (`ISO2002`, `MF`, `XOPEN`; HRLHLHCLANU01); the period left out after the paragraph names of the identification division and the program name, and a period after each clause of `I-O-CONTROL` (`OSVS`, `VSC2`; HRLHLHPDFX01, HRLHLHPDF20A); a literal as the program name (`OSVS`, `VSC2`, `MF`; HRLHLHPDFX02); `ADVANCING PAGE` with `END-OF-PAGE` (not ANS85, HRLHLHPDFC0E); and the header of the environment division left out (`MF`, HRLHLHPDF201). The other sentences name no syntax which the grammar sees (the categories of operands, a context such as the section or the level, what is done when the program runs, explanations), are counts (subscripts, qualifiers, `AFTER` phrases, the characters of a `PICTURE`), are in the characters of a literal or a `PICTURE` string (the sign of an integer, an odd number of hexadecimal digits, the currency sign) or in listing directives (`SKIP1` without a period, which are taken out before parsing), or were marked already from their boxes (the divisions and headers left out, `ZEROS` in a sign condition, `GIVING` and `OMITTED` of `CALL`). By the icons, `FLAG"ISO2002"` reports `X` literals, although the standard of 2002 has them: the only sentence on them has `VSC2` and `MF`.

What the grammar cannot tell is found from the rest of the program: a split key (`K` of `RECORD KEY IS K = A B`) in `READ` and `START` (READ format 5, START format 2); a procedure pointer as the program of `CALL` (GUID-53ED6D97); a data name after `+` or `-` of an index name in a subscript, which a constant of level 78 is not (HRLHLHCLANU045F002); and, for `FLAG"VSC2"` with `VSC2"3"` or `"4"`, the default, `NOT INVALID KEY` and `END-WRITE` of a `WRITE` to a file which is not relative, indexed or line sequential, which only format 3 has (HRLHLHPDFC33IMG; format 4 has them for all). A procedure division without its header (HRLHLHPDF602IMG) is reported at the word before it; it is taken only after another part of the program, up to the end of the program, and in fixed and variable format only from a word in area A, the name of a paragraph or section or `DECLARATIVES`; so statements alone, as in a copybook, are no program, and what a division before it could not take is not tried as one. A comment entry after the program name, `PROGRAM-ID. P. THIS IS A COMMENT.` (HRLHLHPDFX05IMG; directive `PROGID-COMMENT`, HRCDRHCDIR94), is reported at its first word; it begins in area B with a word which is not `IS`, `AS` or one of the words of the attributes, and ends at the end of the line in free format, or before a word which starts another paragraph or division there, as free format has no area A, and before the next word in area A otherwise (Net Express 3.1, lrpdfx), so `REPLACE OFF.` in area A after it stays a statement. Function names are `C01` to `C12` (HRLHLHPDF205). An arithmetic expression as a subscript, as `T(I * 2)`, is reported: with these `FLAG`s no function can be defined (the `REPOSITORY` paragraph, prototypes and definitions are reported), so a name with parentheses after it and without `FUNCTION` is a table (HRLHLHCLANU045F004). `NUMVAL-F`, `TEST-NUMVAL`, `TEST-NUMVAL-C` and `TEST-NUMVAL-F` are reported as `ABS` is: their diagrams have no box, but their pages begin with the icons `ISO2002`, `ENT` and `MF` (GUID-5166B535, BDDC067E, 3BEA678D, 65449310 of Visual COBOL and Enterprise Developer 6.0 to 11.0). Data names in the `LABEL` clause of the file description of a report are reported for `VSC2`, as their box has the icon `OSVS` alone (HRLHLHRWRI01IMG, the same in all 18 versions here).
With `FLAG"VSC2"`, the level of `VSC2` counts (HRCDRHCDIR76; cyadir of Object COBOL 4.1): at level 1 a scope terminator is reported in a statement which has no conditional phrase, as `END-ADD` without `ON SIZE ERROR`; at levels 1 and 2 also `NOT` phrases, `CLASS` and `SYMBOLIC CHARACTERS`, and `ALSO` of `EVALUATE` at level 1. `END-IF`, `END-EVALUATE`, `END-PERFORM` and `END-SEARCH` stay at every level: what these statements have are conditional expressions (lrglos of Net Express 3.1), not conditional phrases, whose examples are `AT END` and `ON SIZE ERROR`, and the diagram of `IF` has `END-IF` with the icon `VSC2`. Level 4 is the same as level 3: the page of Object COBOL 4.1 and Server Express 1.0 says so, and the table of reserved words has the same words for both. The page in English (Reuze 6.0d, and the help of a COBOL for DOS, found by a web search for the levels of `VSC2`) says the same of the levels.

| | Change what programs do |
| --- | --- |
| IBM | `ADV`, `APOST`, `ARITH`, `CURRENCY`, `DEFINE`, `DISPSIGN`, `DYNAM`, `INITIAL`, `INTDATE`, `LP`, `NSYMBOL`, `PGMNAME`, `QUALIFY`, `QUOTE`, `SSRANGE`, `TRUNC`, `VLR`, `ZWB` |
| Micro Focus | `ACU-UNDERSCORE`, `ACUCOMMENT`, `ADV`, `ALPHA-LIT-CONT`, `ALPHASTART`, `ALTCOMMENT`, `APOST`, `AREACHECK`, `ARITHMETIC`, `ASSIGN`, `BYTE-MODE-MOVE`, `CASE`, `CHARSET`, `CHECKDIV`, `CHECKREFMOD`, `COBOL370`, `COMMAND-LINE-LINKAGE`, `COMP-1`, `COMP-2`, `COMP-5`, `CURRENCY-SIGN`, `DBCS`, `DBCSSOSI`, `DECLARE`, `DEFAULTBYTE`, `DIALECT`, `DISPLAY`, `DISPLAY-AT`, `DISPLAY-PICU`, `DOSVS`, `DPC-IN-DATA`, `DPC-IN-SUBSCRIPT`, `DYNAM`, `EBC-COL-SEQ`, `ENTCOBOL`, `EOF-1A`, `EXITPROGRAM`, `EXTINDEX` (up to level 12), `FASTINIT`, `FCDCAT`, `FDCLEAR`, `FCDALIGN`, `FILESHARE`, `FOLD-CALL-NAME`, `FP-ROUNDING`, `GNTLITLINKSTD`, `HOST-NUMCOMPARE`, `HOST-NUMMOVE`, `HOSTCONTZERO`, `IBMCOMP`, `IDENTIFIERLEN`, `IGNOREEXEC`, `INIT-BY-TYPE`, `INITPTR`, `INTDATE`, `LANGLEVEL`, `LOCALSOURCEFORMAT`, `MAINFRAME-FLOATING-POINT`, `MAPNAME`, `METHODDEFAULT`, `MF`, `MFCOMMENT`, `MFSYNC`, `MS`, `MVS`, `NATIVE`, `NORM`, `NSYMBOL`, `NULL-ESCAPE`, `ODOSLIDE`, `OLDBLANKLINE`, `OLDINDEX`, `OLDNEXTSENTENCE`, `OOCTRL`, `OPTIONAL-FILE`, `OS390`, `OSVS`, `P64`, `PERFORM-TYPE`, `PROTOTYPE`, `QUOTE`, `RDW`, `RECMODE`, `REMAINDER`, `REPORT-LINE`, `RESTRICT-GOTO`, `RETRYLOCK`, `RM`, `RM-FILE-ERRORS`, `RTNCODE-SIZE`, `RTNCODE-TYPE`, `RUNTIME-ENCODING`, `SAA`, `SEG`, `SEQUENTIAL`, `SIGN`, `SIGNDISCARD`, `SORTTYPE`, `SOURCE-ENCODING`, `SOURCETABSTOP`, `STICKY-LINKAGE`, `STICKY-PERFORM`, `SYNC`, `SYSPUNCH`, `TRACE`, `TRUNC`, `TRUNCALLNAME` (up to level 12), `TRUNCCALLNAME`, `TRUNCCOPY`, `VSC2`, `WRITELOCK`, `WRITETHROUGH`, `XOPEN`, `ZEROLENGTHFALSE`, `ZWB`, and their forms with `NO` |
| GnuCOBOL | `ASSIGN` with `DYNAMIC` or `EXTERNAL`, `ODOSLIDE` |

- **No effect** have those which are for the listing, the messages, the speed or the way programs are linked, such as
  `LIST`, `MAP` and `OPT`. They are in lists in [options.rs](../crates/cobaltite-rules/src/options.rs). So are those of which
  only the default does what we do, as `NATIVE"ASCII"` for Micro Focus. For Micro Focus these are the settings of
  `DIALECT"MF"` (HRCDRHCDIRB7), and the default on the page of each other directive in the manual of Visual COBOL
  11.0, as `TERMPAGE` or `LITVAL-SIZE"4"`, where it does not depend on another setting.
- **All others are refused** by `run` and `java`, with their place, whether they are not supported or not known. `check` has an
  uncertain message for them.
- `DIALECT"x"` of Micro Focus sets the directives which the page of the dialect lists (HRCDRHCDIR2P), each as if it
  were given by itself. `DIALECT"MF"` and `DIALECT"ANS85"` are taken; another dialect is refused, with the first
  directive of its page which is not supported. `DIALECT"MF"` sets the directives to their defaults, but its page
  has neither `NOTRUNCCALLNAME` nor `NODPC-IN-SUBSCRIPT`, which then stay as they are. `DIALECT"SAA1"` and `"SAA2"`
  have no page in Visual COBOL and Enterprise Developer; they set the directives of their lists in cyadir of Server
  Express 1.0, 2.0 and 2.2 SP1, the same in all three, among them `ODOOSVS`, and so are refused.
- `SIGN` of Micro Focus (HRCDRHCDIR61): with `SIGN"EBCDIC"` or `SIGN"IBM"` the sign of a zoned item which is not
  separate is in its digit as in the table of the DISPLAY format (HRLHLHCLANU933): `{` and `A` to `I` for positive
  numbers, `}` and `J` to `R` for negative ones (the rule `storage.embedded-sign`). The test `NUMERIC` takes only
  these there, as it needs a valid sign (HRLHLHPDF60H), so a digit without a sign is not numeric then. A digit with
  the sign of `SIGN"ASCII"` is read as well, as the page says the runtime does. `SIGN"LEADING"`, `"TRAILING"` or
  `"INCLUDED"`, `"LEADING-SEPARATE"`, and `"TRAILING-SEPARATE"` or `"SEPARATE"` place the sign of items without a
  `SIGN` clause, unless there is `NUMERIC SIGN` (the rule `storage.default-sign`). `CHARSET"ASCII"` sets
  `SIGN"ASCII"` and `DEFAULTBYTE"32"` (HRCDRHCDIR1T). The page tells `ncr` and `vax` in full: the signs of
  `EBCDIC`, but positive `COMP-3` items have `x"B"` (`ncr`), and those without a sign `x"C"` (`vax`). For `acu`,
  `mbp` and `realia` it gives no characters, but its words are those of the options `-Dca`, `-Dcb` and `-Dcr` of
  ACUCOBOL-GT, whose Reference Manual (8.1.3, 5-69 and 5-70) has them: positive numbers have the digit itself,
  negative ones `}` and `J` to `R` (`acu`), the digit in `x"40"`, `@` and `A` to `I` (`mbp`), or the digit in `x"20"`,
  space and `!` to `)` (`realia`); positive `COMP-3` items have `x"F"` with `acu`. These are taken. The page also says
  that the runtime reads the signs of other conventions, but those of `mbp`: with all but `ASCII` and `mbp` the signs of
  `ASCII` are read as well, and `x"B"` is a negative `COMP-3` sign but with `ncr`, as the page says of `ASCII`.
  Java refuses all signs but those of `ASCII`.
- `CHARSET"EBCDIC"` of Micro Focus (HRCDRHCDIR1T; 8.11 of the Programmer's Guide to Writing Programs of Server
  Express 2.0, prnals): data and literals are EBCDIC, "exactly the same as it would when compiling with a mainframe
  compiler", and are converted to ASCII only where they leave the program. It sets `DEFAULTBYTE"0"` at once, so data
  without `VALUE` is low values, and `SIGN"EBCDIC"` and `NATIVE"EBCDIC"` at the end, so that nothing after it changes
  them. The code pages are those of the default `MFCODESET"0437"`: EBCDIC CCSID 37 and the PC code page 437
  (HHDATHCONF03 of Visual COBOL 8.0). The table is that of IBM CDRA for them, package `002501B5`, the files
  `01B50025.S-RC-D` and `002501B5.S-RC-D`, variant `S-RC-D` (round trip, the default of CDRA), from `cdctables.zip`
  of IBM, downloaded 2026-12-17 (the SHA-256 are in [reference](../reference/README.md) and in
  [charset.rs](../crates/cobaltite-runtime/src/charset.rs)). The two tables are inverse to each other, so all 256 bytes are
  converted and come back as they were; "ASCII" beyond 0x7F is the code page 437, which the manual names (8.11). A
  literal with characters beyond ASCII is refused, as the manual takes the source in that code page, and which of its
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
  - Refused for now, with the reason: national and DBCS items (also `NATIONAL-OF` and `DISPLAY-OF`),
    the extensions of Micro Focus to `ACCEPT` and `DISPLAY` (8.11.2 says that they are not supported with EBCDIC
    data), the screen, the communication module, `EXEC SQL`, `EXEC CICS`, `EXEC DLI`, XML and JSON, objects and
    debugging. Java refuses `CHARSET"EBCDIC"`. `NATIVE"EBCDIC"` without it is refused, as it would
    compare ASCII characters in the order of EBCDIC; `CHARSET"ASCII"` sets `NATIVE"ASCII"` at once (HRCDRHCDIR4I).
  - The dialects which set it (`DIALECT"OSVS"`, `"DOSVS"`, `"VSC21"` to `"VSC24"`, `"COBOL370"` to `"COBOL372"`,
    `"ENTCOBOL"`, `"MVS"`, `"OS390"` and `"BS2000"`) set the directives of their pages, and are refused with the
    first of them which is not supported, as any `DIALECT`: `NOANS85` for `DIALECT"OSVS"`, `COBFSTATCONV` for `DIALECT"MVS"`.
    A dialect is taken only when every directive of its page is (HRCDRHCDIR2P). Checked one by one (2026-12-17; the
    test `micro_focus_dialects_and_what_keeps_them_refused` in options.rs pins the lists): `ACU`, `ANS85` and `MF`
    are taken. The cheapest of the others, `"VSC23"`, `"VSC24"`, `"COBOL370"` to `"COBOL372"`, `"ENTCOBOL"` and
    `"OS390"`, are kept refused by `COBFSTATCONV`, `HOSTFD`, `INDD` and `OUTDD` alone (see below for why each is refused and
    what was searched); `"VSC21"` and `"VSC22"` also by `NOANS85`; `"OSVS"` and `"DOSVS"` also by `NOANS85`,
    `ARITHMETIC"OSVS"` and `ODOOSVS`; `"MVS"` also by `PERFORM-TYPE"MVS"` and by `FLAGAS"S"` with `FLAG"MVS"`;
    `"ISO2002"` by `NOANS85` and `ISO2002`; `"BS2000"` and `"BS2000-OFFLOAD"` by `NOANS85`, `BS2000`, `ISO2002`,
    `FLAGAS"S"` with `FLAG"BS2000"` and `SWITCH-TYPE"3"` or `"2"`; `"SAA1"` and `"SAA2"` by `COMS85`,
    `FLAGCD"W"`, `NESTCALL`, `NOCOBOLDIR` and `ODOOSVS` (and `"SAA1"` by `NOANS85`). `NESTCALL`, `NOCOBOLDIR` and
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
  (HRCDRHCDIR8L, 97). Whether or not their `DIALECT` is refused, the words follow its page (HRCDRHCDIRB0 to BC):
  `DIALECT"MF"` leaves `MVS`, `ISO2002` and `BS2000` as they are, as its page does not have them. `XOPEN` has the
  levels 3 and 4 (HRCDRHCDIR7E) and the column `XO` the levels 1 and 2, but each word of the column has both, and the
  column of Net Express 4.0 (lrares) has no levels, so the level does not change the words. `MS` reserves
  the column `MS`. `MS` has the levels 1 and 2, as has its column, where 33 words are of level 2 alone;
  `MS` without a level is `MS"2"`, and `IBM-MS` and `PC1` are `MS"1"` (HRCDRHCDIR4H of Visual COBOL 8.0, the only
  manual here with the page; 3L and 52 of 11.0). `DG` has no levels (HRCDRHCDIR2O). These columns are the same in Visual
  COBOL and Enterprise Developer 6.0 to 11.0; 3.0 to 5.0 have the names of SQL types and some words of the screen
  more, and Net Express 3.0 to 4.0, Server Express 2.0 and Object COBOL 4.1 give all words of `MS` as `MS2`,
  without `DG`. The pages of `DIALECT` all have `NOMS`, `NOIBM-MS`, `NOPC1` and `NODG`.
  `XOPEN`, in strict mode or not, also sets `RTNCODE-SIZE"4"` at once (HRCDRHCDIR7E); other levels than 3 and 4 are
  refused. `DG` is refused when a program is executed, as what it changes for Data General Interactive COBOL 1.3,
  such as the switches A to Z and the locks of files, is not done here (HRLHLHDDGI01). Nor does `DG` reserve words, in strict mode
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
    has the rules of HRLHLHDMSO01, with two differences. It makes `COMP-0` `PIC S9(4) COMP` up to `S9(5)`, as does
    its message 1213 (`emsynt.htm`), while the English pages of the same level, lhdmso01 of Net Express 5.0 and Server
    Express 4.0 SP2, and HRLHLHDMSO01U906 of Visual COBOL 3.0 to 11.0 say `S9(4)`. So five digits are `DISPLAY` from
    level 19 (Visual COBOL 3.0) on and without a level, and refused below it: level 12 has both, and of levels 13 to
    18 and below 12 no such page is here. And with `LOCKING IS MANUAL` it has `UNLOCK` free all locks, which is done
    (above). It tells nothing of a numeric field without `UPDATE`, of `FROM`
    and `TO` together, or of `BACK` and `FORE`. Searched on the web (2026-12-17): `Micro Focus "MS" directive ACCEPT
    numeric field without UPDATE spaces initial display "Microsoft COBOL"` (HRLHLHDMSO01U909 of Visual COBOL 2.3 to 6.0,
    lhdmso01 of Reuze 6.0 and atamso of Mainframe Express 2.5, all with the same words), `Micro Focus ACCEPTREFRESH
    screen section field FROM and TO "USING" ACCEPT directive` (HRCDRHCDIR10 of 2.3 to 4.0 and rhcdir10 of Reuze, with
    `USING` and `TO` only), `COBOL "DISPLAY" "WITH BACK" "FORE" color Microsoft COBOL OR "Micro Focus" screen BACK FORE
    phrase` (only `BACKGROUND-COLOR` and `FOREGROUND-COLOR`, of Micro Focus, ACUCOBOL-GT and isCOBOL) and `Micro Focus
    "COMP-0" "S9(5)" OR "S9(4)" "Microsoft COBOL" USAGE two-byte signed binary MS directive` (HRLHLHDMSO01U906 of 3.0 to
    9.0, `S9(4)`). Nothing changed.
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
- `CHECKDIV"ILZERO"`, which 12.0 added, is refused: it is only in the release notes of 12.0, for managed COBOL (a
  division by zero without `ON SIZE ERROR` gives 0). The pages of `CHECKDIV` (HRCDRHCDIR1U) and `TRUNC` (HRCDRHCDIR73)
  of 8.0 and 11.0 have neither it nor `TRUNC"ACU"`; there are no pages of 12.0 here or at amc.rocketsoftware.co.jp.
- `TRUNC"ACU"` is only in what `DIALECT"ACU"` and `ACU` set (GUID-338E190E of 8.0, GUID-04C1CFF2 of 11.0) and in
  the notes of 12.0, which tell that from then on a `MOVE` to a `COMP-5` item cuts the number in decimal (page 23 of
  the Cumulative Changes). It sets `run.comp-5-moves = "picture"`: a `MOVE`, also `MOVE CORRESPONDING` and the `MOVE`
  of a function, cuts the number to the digits of the picture of a `COMP-5` item; arithmetic does not. For `COMP`,
  `BINARY` and `COMP-4` no page of Micro Focus tells what it does. ACUCOBOL-GT without truncation options has "full
  ANSI COBOL rules", each item holding numbers up to its picture (Truncation Options, BKUSUSCOMPUS2.2.10.1 of extend
  9.2.5, 10.0.1 and 10.5.1; Visual COBOL 3.0 and 6.0 give the options there, GUID-FEFEB219, but not the default), so it sets `run.binary = "picture"`, as `TRUNC"ANSI"`. Both rules are open: the
  first is not so before 12.0, which has the level of 11.0, and the second is only taken from ACUCOBOL-GT. A `MOVE`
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
  field with the digits, the point and the sign or none of identifier-3, truncated (VI-81). So with `"1"`,
  `DIVIDE -7 BY 2 GIVING Q REMAINDER R` with `Q PIC 9` gives `Q` 3 and `R` -13, and `DIVIDE 100 BY 3` with it 3 and 91;
  with `"2"`, -1 and 1. This is the rule `run.remainder` (`"stored-quotient"` or `"whole-quotient"`), which
  `ISO1985` has as `"stored-quotient"`. A quotient in `COMP-5`, `COMP-X`, or `COMP` without `TRUNC`, can have more
  digits than its picture, and with `"1"` and without `ROUNDED` such a `DIVIDE` is refused. cobc 3.2 takes the whole
  quotient with `-std=default`, `ibm`, `mf` and `cobol85` (-7 / 2 into `PIC 9` gives `R` -1), as before; for IBM
  its manual says "the quotient" (DIVIDE, page 338 of the Language Reference of Enterprise COBOL 6.4), so the whole
  one is open there.
- `SYNCHRONIZED` of Micro Focus is documentary only with `NOIBMCOMP`, the default: "When NOIBMCOMP is specified,
  the SYNCHRONIZED clause is treated as documentary only" (HRLHLHPDF40N; lrpdf4 of Object COBOL 4.1, Net Express 3.0
  and Server Express 2.0, and lhpdf40n of Server Express 4.0 SP2 and Net Express 5.0 say the same), and in byte-storage
  mode it has no effect (lhclan of Server Express 4.0 SP2). The Japanese HRLHLHPDF40N of Visual COBOL and Enterprise
  Developer 3.0 and 4.0 says the reverse, and the Japanese HRLHLHCLANU936 that the clause "enables" word-storage mode
  where the English one aligns "if word-storage mode is enabled": both are mistranslations. So no item gets slack
  bytes. `IBMCOMP` turns word-storage mode on: `COMP` and `COMP-5` items take 2, 4 or 8 bytes by their digits (table 5
  of lhclan, HRLHLHCLANU935), `COMP-X` ones are not changed (HRLHLHCLANU943), and those with `SYNC` go on a boundary
  of their size, counted from the start of the record ("S9(5) ... would be aligned to the next nearest 4-byte
  boundary", HRLHLHCLANU936); a table with such items has its occurrences padded, as in the figure of HRLHLHCLANU938,
  where occurrences of 16 bytes begin at 2 and 18 and the record has 50. `POINTER`, `PROCEDURE-POINTER`,
  `PROGRAM-POINTER`, `INDEX`, `COMP-1`, `COMP-2` and `OBJECT REFERENCE` items with `SYNC` are uncertain under
  `IBMCOMP` and have no offset: "padding bytes can be generated" before pointers (HRLHLHCLANU944, 945, GUID-1DBCBAE5),
  and no page tells how many, nor anything for the others. `ALIGN"n"` only puts level-01 and level-77 items on
  boundaries in memory (HRCDRHCDIR14), and so changes no offset in a record. `MFSYNC`, `SYNC` since Visual COBOL 11.0,
  puts `COMP`, `COMP-X` and `COMP-5` items with `SYNC` of 2, 4 and 8 bytes on a boundary of their size, up to its
  value: 2, 4 (also without one) or 8 (HRCDRHCDIR83, which only Visual COBOL 11.0 has; `NOMFSYNC` is the default). It
  does not tell the other sizes, nor how it goes with `NOIBMCOMP`, under which the clause is documentary only, so with
  it such items are uncertain (the rules `storage.sync.binary` and `storage.sync.comp-x` are unknown), up to
  `NOMFSYNC` for `COMP-X` and `IBMCOMP` or `NOIBMCOMP` for the others. `ACUSYNC`, which `DIALECT"ACU"` sets, "changes
  SYNC to match ACU programs": a group is aligned on its most restrictive item with `SYNC` and padded to a multiple of
  it, so that one with a `DOUBLE SYNC` item is always on 8 bytes (GUID-363C40C7 of Visual COBOL 11.0, its only page).
  It tells neither the boundary of each usage nor how it goes with `IBMCOMP` or `REDEFINES`, so with it all items with
  `SYNC` but `DISPLAY`, national and packed ones are uncertain (the rule `storage.sync.groups` is unknown). The tests
  `micro_focus_sync_is_documentary_by_default`, `micro_focus_sync_with_ibmcomp`, `micro_focus_mfsync_is_uncertain`
  and `micro_focus_acusync_is_uncertain` in `crates/cobaltite-semantics/tests/model.rs` give the offset and length of
  each usage with `SYNC`, and `synchronized_items` in `crates/cobaltite-interp/tests/micro_focus.rs` runs them.
- Addresses of Micro Focus have 4 bytes, as in its 32-bit environment: `POINTER`, `PROCEDURE-POINTER` ("at least 4
  bytes", HRLHLHCLANU945) and `PROGRAM-POINTER`, which is a procedure-pointer (HRLHLHPDF40Q). `OBJECT REFERENCE` has 4
  in any case (HRLHLHPDF40Q of Visual COBOL and Enterprise Developer 4.0 to 11.0, lhpdf40q of Server Express 4.0 SP2
  and Net Express 5.0), and `INDEX` 4, 8 only with `AMODE"64"` (HRLHLHPDF40Q), which is refused. `P64`, reserved for
  the COBOL system and set for the 64-bit environment (HRCDRHCDIR92), gives `POINTER` 8 bytes, and `PROCEDURE-POINTER`
  and `PROGRAM-POINTER` too ("with a mainframe dialect or the P64 directive, 8 bytes", HRLHLHCLANU945 of Visual COBOL
  and Enterprise Developer 8.0 to 11.0); it also sets `RTNCODE-SIZE"8"`, which `cobaltite run` does not have, so such
  programs get layouts but are not run. `NOP64`, the default, gives back 4 bytes and `RTNCODE-SIZE"4"`. `COBOL370`
  gives `PROCEDURE-POINTER` and `PROGRAM-POINTER` 8 bytes ("controls whether 4 or 8 bytes are allocated",
  HRLHLHPDF40Q; lhclan of Server Express 4.0 SP2 and Net Express 5.0, HRLHLHCLANU945 of Enterprise Developer 2.1), and
  `NOCOBOL370` takes them back. HRLHLHCLANU945 of 8.0 to 11.0 does not name its "mainframe dialect", where 2.1 to
  7.0 have "the COBOL370 directive"; it is taken as the dialects of IBM from COBOL/370 on, as "the only distinction
  Micro Focus COBOL makes between COBOL/370 and IBM VS COBOL II is that for the procedure-pointer format, the default
  length is eight bytes rather than four bytes" (HRLHLHNOTN of 2.1 to 11.0; lrfrnt of Object COBOL 4.1, Net Express
  3.0 to 4.0 and Server Express 2.0 to 4.0). So `DIALECT"ENTCOBOL"`, `"MVS"` and `"OS390"`, which set `NOCOBOL370`,
  give 8 bytes from 8.0 (level 22) on and 4 before; `"COBOL370"` to `"COBOL372"` give 8 by the `COBOL370` which they
  set; `"OSVS"`, `"DOSVS"` and `"VSC21"` to `"VSC24"` keep 4. `"BS2000"`, for a mainframe of Siemens, is not
  decided. All of these are refused for other directives which they set (see `DIALECT` below). `THREAD-POINTER` is as long as an address (note ¹⁹). No manual here tells the sizes of
  `FUNCTION-POINTER`, `EVENT-POINTER`, `MONITOR-POINTER`, `MUTEX-POINTER` and `SEMAPHORE-POINTER` (searched: the Language Reference of
  Object COBOL 4.1, Server Express 2.0 and 4.0 SP2, Net Express 3.0 and 5.0, Visual COBOL and Enterprise Developer 3.0
  to 11.0; on the web on 2026-12-17 for those names with "Micro Focus" and "bytes", and for "P64" with "pointer"; a
  newer HRLHLHCLANU945 there gives 4 bytes in 32-bit and 8 in 64-bit for pointers and procedure-pointers, and nothing
  on those), so items with them are refused. The tests `micro_focus_64_bits` and
  `micro_focus_cobol370_procedure_pointers` in `crates/cobaltite-semantics/tests/model.rs` and
  `micro_focus_run_time_directives` in `crates/cobaltite-rules/src/options.rs` pin these.
- With `COMP2"DECIMAL"` of Micro Focus, which `DIALECT"ACU"` and `DIALECT"RM"` set, a `COMP-2` item has a digit in each
  byte, the behaviour of ACUCOBOL-GT, and signed ones a byte for the sign after them (GUID-01D331BD, Visual COBOL 8.0;
  the rule `storage.comp-2 = "decimal"`); with `COMP2"FLOAT"`, the default, it is a floating-point item of eight bytes.
  The page does not tell which byte the sign is. In ACUCOBOL-GT it is x'0D' if negative, and if positive x'0B' with
  `-Dca`, its default, and x'0C' with `-Dcb`, `-Dci`, `-Dcm`, `-Dcn` and `-Dcr` (5-70 of the Reference Manual of 8.1.3;
  GUID-B64330E4, Visual COBOL 8.0, for the default). These options are the values of `SIGN` of Micro Focus: its page
  (HRCDRHCDIR61) has the same words for `acu`, `mbp`, `ncr`, `realia` and `vax` as GUID-B64330E4 has for the options,
  and with `mbp` it says that MBP COBOL has no COMP-2, so `SIGN` counts for these items. So it is x'0B' with
  `SIGN"ACU"`, which `DIALECT"ACU"` sets, and x'0C' with the others; with `SIGN"VAX"` the items are refused, as the
  table leaves out `-Dcv`. Only x'0D' is negative when it is read. As ACUCOBOL-GT aligns only binary items with
  `SYNC` (5.7.1.11), these are aligned on single bytes.
- With `LOCALSOURCEFORMAT` of Micro Focus, which `ACU` and `DIALECT"ACU"` set (GUID-338E190E), a `SOURCEFORMAT` set in a
  copybook ends with it, and the format of the source which copies it is in effect again (GUID-7E443122, Visual COBOL
  8.0, in Japanese, which the first download of the books here left out). Its default is `NOLOCALSOURCEFORMAT`, so
  without it the format set in a copybook stays after it. `$SET` can turn it on and off anywhere. Other dialects keep
  the rule of the standard, where the format ends with the copybook.
- `ACU` of Micro Focus, which `DIALECT"ACU"` and `ACUOPT` set, sets `ACUSYNC`, `ACUCOMMENT`, `ACU-UNDERSCORE`,
  `LOCALSOURCEFORMAT`, `MFSYNC"8"`, `ALIGN"8 OPT"`, `COMP-5"1"`, `COMP-6"3"`, `DISPLAY"CRT"`, `IDENTIFIERLEN"62"`,
  `NOMFCOMMENT`, `NORESEQ`, `SIGN"ACU"` and `TRUNC"ACU"` (GUID-338E190E, Visual COBOL 8.0), and allows the extensions of
  ACUCOBOL-GT in its chapter (GUID-E09B1605). Of those: `LENGTH OF` an item of a table needs no subscripts, and that
  of a table without its own subscript is the whole table, 240 for 20 occurrences of 12 bytes, in the procedure
  division and in level 78 constants; `H"..."` is the same as `X"..."`; `B#`, `O#`, `X#` and `H#` write a number in
  binary, octal or hexadecimal, up to 4294967295, as it becomes "an unsigned long", which has 32 bits "in most cases"
  (larger ones are refused), and `DISPLAY` shows it in decimal digits. Floating-point literals of the procedure
  division are refused with it, as it keeps them as `USAGE DOUBLE` (also 2.1.2.1, page 2-5, of the ACUCOBOL-GT 8.1.3 manual),
  whose value can differ from the decimal one, such as that of `0.3E0`. `ACCEPT FROM CENTURY-DATE`, `ACCEPT FROM
  ENVIRONMENT`, `SET ENVIRONMENT`, `INSPECT ... TRAILING` and the other extensions there are refused, as before.
  `NOACU` after `ACU` is refused, as its page does not tell which directives it sets back.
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
  `PIC S9(9) COMP` (HRCDRHCDIR5S); `"8"`, for 64 bits on UNIX, is refused. With `RTNCODE-SIZE"2"` and `TRUNC` it holds
  4 digits, without `TRUNC` what 2 bytes do. A program without `RETURNING` gives the one which called it what it
  leaves in the system area, so a `CALL` between two programs whose `RETURN-CODE` differ in size is refused, as some
  of the bytes are then undefined or lost.
- `RTNCODE-TYPE"COMP5"` of Micro Focus (GUID-A34A0AD2 of Visual COBOL 11.0) makes `RETURN-CODE` `COMP-5` in the size
  which `RTNCODE-SIZE` gives, so that with `RTNCODE-SIZE"2"` it holds what 2 bytes do with `TRUNC` too; `"COMP"` is
  the default. The page says it is for native COBOL only, so Java refuses `"COMP5"`.
- `TRUNCCOPY` cuts the names of copybooks in `COPY` to its length, from 8 to 255 (HRCDRHCDIR9A of Visual COBOL 11.0,
  cyadir of Object COBOL 4.1); the dialects of IBM set `TRUNCCOPY"8"`, the others `NOTRUNCCOPY`, the default. The
  pages do not tell whether a literal, which can have a folder and an extension, is cut, so `COPY` with a longer
  literal is refused. Object COBOL 4.1 also cuts the names of `++INCLUDE`, which is for `LIBRARIAN` and not supported.
- `SAA` of Micro Focus (HRCDRHCDIR97) reserves the words which the table of reserved words gives to its level
  (HRLHLHARES01U005), such as `FORMAT` and `TRANSACTION`; without a level it is `SAA"2"`. What else it sets,
  `DBSPACE` and `DBCS"2"`, only counts for DBCS items, which are refused. `NORM` sets `COMP-6"2"`,
  `SEQUENTIAL"RECORD"`, `TRUNC"ANSI"`, `NOOLDINDEX`, `OPTIONAL-FILE`, `NORETRYLOCK` and `ALIGN"8 OPT"` (HRCDRHCDIR5R),
  but not within the page of a dialect, which gives what is set in the end: that of `ANS85` has `NOOPTIONAL-FILE`
  before `NORM`. `NOANS85` and `ANS85"SYNTAX"`
  are refused, as they give the file statuses of ANSI'74 (HRCDRHCDIR18; fhmisc of Server Express 2.0), which the
  manuals give for few of the conditions with other statuses in ANSI'85: 9/013 for a missing file (fhmisc), and 00
  for 04, 05 and 07 (emfsta of Server Express 2.0), but not those for 14 and 35 to 49. So is `DIALECT"ISO2002"`,
  which sets `NOANS85`. `NOANS85` changes three things more which no page describes: the
  `ALPHABETIC` test does not take lower case, `PERFORM` sets its control variables in the order of ANSI'74, and a
  move to a group of variable length does not take its largest length (HRCDRHCDIR18; cyadir of Object COBOL 4.1 and
  Server Express 1.0 to 4.0 SP2 the same). The directive `ISO2002`, which `DIALECT"BS2000"` sets, is refused as well:
  its page (HRCDRHCDIR3V of Visual COBOL 8.0 and 11.0; cyadir of Server Express 4.0 SP2 has only its name) names the
  values which ISO2002 adds to the file statuses and the behaviour of `RETURNING` of `PROCEDURE DIVISION` and `CALL`
  without describing them, and the Language Reference only marks the syntax of ISO2002. Checked again on 2026-12-17,
  with nothing more found: the status tables of Server Express 4.0 SP2 (fhscod, emfsta, fhfsta), 1.0 and 2.0 and of
  Object COBOL 4.1, whose column for ANSI'74 is empty for 14 and from 30 on; the chapter on VS COBOL II of Net Express
  5.0 (lhdvsc01), which only names the codes; and the web (microfocus.com, the Rocket community), searched for
  `NOANS85` with "ANSI'74" and "file status", and for `ISO2002` with `RETURNING` and "file status".
- `RM` of Micro Focus (HRCDRHCDIR5R) sets `COMP-6"1"`, `DISPLAY"CRT"`, `SEQUENTIAL"LINE"`, `NOTRUNC`, `OLDINDEX`,
  `NOOPTIONAL-FILE`, `RETRYLOCK` and `ALIGN"2 FIXED"`, and signed numeric items have their sign trailing and
  separate. `RM"ANSI"` sets the same, but `SEQUENTIAL"RECORD"` and not `DISPLAY"CRT"`, and the sign is trailing and
  not separate. `NORM` gives back the sign there was before. `SEQUENTIAL"LINE"` makes files whose organization is
  sequential, told or not, line sequential (HRCDRHCDIR5X). With `OLDINDEX` an index and a `USAGE INDEX` item have
  2 bytes, a binary subscript without a sign up to 65535, and an index of a longer table is refused (HRCDRHCDIR4P).
  `RETRYLOCK`, and the `LOCK MODE IS AUTOMATIC` which `RM` takes for each file, are about the locks of other
  programs, which `cobaltite run` does not see (see the locks above). The chapter on RM/COBOL (lhdrmf01 of Net
  Express 5.0, HRLHLHDRMF01 of Visual COBOL 11.0) tells more of `RM`: `MOVE` of characters to a numeric item of
  `USAGE DISPLAY` puts them there justified right, with spaces on the left (HRLHLHDRMF01U917, BKCGCGRMCIS002F002 of
  Visual COBOL 8.0); to other numeric items it is refused, as the pages show only `DISPLAY`. With `RM`, not
  `RM"ANSI"`, `EXIT PROGRAM` closes the files which the program has open when it goes back to the one which called
  it (HRLHLHDRMF01U912); in a program with `EXTERNAL` files it is refused, as the page does not tell whether it
  closes them. Subscripts are not checked (HRLHLHDRMF01U913), which changes nothing, as here subscripts out of range
  end the program in any case, and nonnumeric literals in the data division can have 2047 characters, which are
  taken without `RM` too. `FILE STATUS` with both keeps the statuses there are from level 19 (3.0) on, and is refused
  up to level 18: Net Express 5.0 and Enterprise Developer 2.1 map the statuses onto those of RM/COBOL with `RM`
  (lhdrmf01, HRLHLHDRMF01U923 of 2.1), but the table of them (fhscod of Server Express 1.0 and 2.0) is for
  `CONVERTSTATUS` with `rmstat`, which needs `NOANS85` (fhcnfg). From 3.0 to 11.0 the same page gives them with
  `FILETYPE"21"`, which `DIALECT"RM"` sets, and with another dialect only through `COBFSTATCONV` or `CONVERTSTATUS`
  (HRLHLHDRMF01U923, BKCGCGRMSCS003), so `RM` alone does not change them; a missing file gives 35. The pages of 2.2
  and 2.3 (levels 17 and 18) are not here, and the site refused to give them (2026-12-17). `RM"BEEP"` is refused, as its page does not tell whether it sets
  `RM"ANSI"` as well. `DIALECT"RM"` (GUID-FFB75D4D) sets `RM"ANSI"`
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
    call the program. Those which only count for what is refused in any case: `TRUNCINC` (`++INCLUDE`), `PRINT-EXT`
    (`ASSIGN TO PRINTER` without a file name), `SHARE-OUTDD` (threads on `OUTDD`), `DISPSIGN` (the dialects of the
    mainframe), `NLS-CURRENCY-LENGTH` (`NLS`), `OLDSTRMIX` (national items) and `DATA` (`AMODE`).
  - Refused, each with why: `WB`, `WB2`, `WB3` and `LNKALIGN`, which their pages do not allow in the source; `USE`,
    which reads directives from a file; `CALLSORT` other than `"EXTSM"`; `DATACOMPRESS`, `KEYCOMPRESS` and
    `IDXFORMAT` other than `"0"`, `IXNLSKEY`, `IXNUMKEY`, `LOCKTYPE"1"` and `"2"`, and `FCDREG`, as files are not kept in
    those forms or with those blocks here; `ACTUAL-PARAMS`, `DIRECTIVES-IN-COMMENTS`, `JAPANESE`, `NCHAR`,
    `LIBRARIAN`, `PANVALET` and `OLDCOPY`, for source which is not read so here; `SYMBSTART"0"` and
    `CURRENT-DATE"DDMMYY"`, as `SYMBOLIC CHARACTERS` and the special register `CURRENT-DATE` are not supported;
    `CALL-RECOVERY` and `DATA-CONTEXT`, for CICS; and those whose pages do not tell enough or whose behaviour is not
    done here: `CMPR2`, `DE-EDIT"1"`, `DEFAULTCALLS`, `FASTCALL`, `HOSTARITHMETIC`, `INITCALL`, `INITIAL"2"`,
    `LINKALIAS` other than `"ALL"`, `LITVAL-SIZE` other than `"4"`, `NATIVE-FLOATING-POINT`, `NLS`, `NUMPROC`,
    `OLDREADINTO`, `PROTECT-LINKAGE`, `RWHARDPAGE` and `SIGN-FIXUP`.
- The 72 directives which only the books up to level 12 have (cyadir of Object COBOL 4.1 and Server Express 1.0 to
  4.0 SP2; see `MF_LEVELS` in options.rs), each from its entry there (2026-12-17; the test
  `micro_focus_directives_up_to_level_12` in options.rs pins each). From level 13 on all of them are refused as the
  lists of that level do not have them: for levels 13 to 19, whose lists are not here, and 20 to 23 by the contents of
  their products, and at the last level as none of the 430 pages of the directives of Visual COBOL 11.0
  (HRCDRHCDIR01) has them; `COMS85` by COBCH1895 (see [communication.md](communication.md)). Up to level 12:
  - Done: with `EXTINDEX` (0107 of Object COBOL 4.1) the index names of the tables of an `EXTERNAL` record are
    `EXTERNAL` as well, the same in all programs which have them (Java refuses them, as an index there is a field of
    its program); `TRUNCALLNAME` (0172a of Server Express 4.0 SP2) cuts the names which `CALL` calls, as
    `TRUNCCALLNAME` does later. `FLAGCD` is described above.
  - Taken without effect: those for the listing, for files to build and debug with, and for the code generated for
    16-bit machines (`64KPARA`, `64KSECT`, `ASMLIST`, `ASSUME`, `BROWSE`, `CHECKSTACK`, `CHIP`, `DATALIT`, `DEFFILE`,
    `DEFFILETYPE`, `DLL`, `FAULTFIND`, `FIXING`, `FLAG-CHIP`, `GNTANLZ`, `GNTLEVEL`, `INCLUDE-FILLER`, `KEEP-INT`,
    `LINKCOUNT`, `LINKLIB`, `MASM`, `MFSCCS`, `MODEL`, `OPTSIZE`, `OPTSPEED`, `PARAS`, `PROTMODE`, `PUBLICENTRY`,
    `REALOVL`, `REGPARM`, `SEGCROSS`, `SEGSIZE`, `SHOWSHUFFLE`, `SMALLDD`, `SOURCE-EXT`, `TABLESEGCROSS`, `TARGET`,
    `TRICKLECHECK`, and `SIGNCOMPARE`, as intermediate code compares as with it); `NESTCALL`, `NESTLOCALSTORAGE` and
    `MF-OO`, which allow what is allowed here anyway; and the defaults of those which follow.
  - Refused, each with why: `ANALYZE`, `CICS-CPY`, `CICSOPTIMIZE`, `EANIM`, `EDITOR`, `GANIM`, `LOGICOPT`, `RNIM`,
    `STRUCT` and `XNIM`, which their entries do not allow in `$SET`; `BADSIGNS` and `HOSTSIGNS`, as they do not tell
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
  parameters of the entry point which is called, and the others keep their address; as `ENTRY` is not supported, those
  are the parameters of the header. `STICKY-LINKAGE"2"`, with which a call does not unlink the parameters which it does
  not pass either, is refused, as those are not kept from one call to the next here. Java refuses records which are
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
  nothing, and two outermost programs to which it gives the same name. `ENTRY` is not supported in any case.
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
  the example there: the length in two bytes, as `PIC 9(4) COMP`, and then the text, which is the arguments after
  the name of the program with a space between them, as `ACCEPT ... FROM COMMAND-LINE` has it. There are no more
  bytes: the `PIC X(256)` of the example is not said to be filled, so an item past the text is refused, as with
  `parm` of a description of the input. A first program without parameters gets nothing; one with more, or with
  it `BY VALUE`, ends the run with a message, and so do `parm` or `parameters` in the description, and CICS or
  IMS. A program which another calls is as without it, as the directive page says it is only for the top program
  of the run unit. In Java a program with parameters is not run first, so the translation refuses it there. The page shows the parameter only by its example: it does not say whether the name of the program is in the text, nor how the arguments are separated, which are taken from `ACCEPT ... FROM COMMAND-LINE`. The page of `command_line_linkage` (HRRTRHRTCF05) is not among the manuals here and could not be fetched (2026-12-17).
- The directives of Micro Focus for .NET and JVM code (HRCDRHCDIR01 of Visual COBOL 11.0) are left out, as Cobaltite does not produce such code. All the others have a rule here, or are accepted, refused or without effect by the lists of [options.rs](../crates/cobaltite-rules/src/options.rs).
- `DECLARE"1"` of Micro Focus (GUID-7A717371; GUID-E7356F19 for the `DECLARE` statement): the items of `DECLARE`
  are in the LOCAL-STORAGE SECTION and keep what they have from one entry into their section or paragraph to the
  next, so a `PERFORM` does not give them back what they had before it. With `DECLARE"2"`, the default, they are
  allocated anew at each entry, and an item without a value is undefined then. The page says `DECLARE"1"` is not
  supported in a program with parameterized sections, so it is refused there; another value than 1 or 2 is
  refused too.
- `EOF-1A` of Micro Focus (GUID-F58A04C3): a character x"1A" ends the source file, and the rest of it, but for the
  end of that line, is left out; in a copybook the source goes on after the `COPY`. `NOEOF-1A`, which is the
  default here as it is on UNIX (on Windows `EOF-1A` is), takes it as a character as others. Either way a file
  which ends in x"1A", perhaps on lines of their own, is read without them.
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
- Taken without effect for Micro Focus: `GNTLITLINKSTD` (calling convention 8 in `.gnt` files on 32-bit x86,
  GUID-941DC9BB, HRCDRHCDIR0H), `FCDALIGN` (how the FCDs of `SYSIN`, `SYSOUT` and `SYSPUNCH` are aligned,
  GUID-333747C2), `EBC-COL-SEQ"1"` and `SORTTYPE"DFSORT"`, the defaults (GUID-AFB39961, GUID-F509BF2B), `PROTOTYPE`
  with `RELAXED` and `OPTIONAL`, whatever the severity (HRCDRHCDIR7K), `DISPLAY-PICU` (GUID-D7ABC936), as `PIC U`
  items are not supported, and the defaults `METHODDEFAULT"reference"`, `NOCHECKREFMOD`, `NOMAINFRAME-FLOATING-POINT`
  and `NOFCDCAT`. `AUTOLOCK`, `WRITELOCK` and `FILESHARE`, which is the two together (HRCDRHCDIR1F, HRCDRHCDIR7C,
  HRCDRHCDIR36), change the locks which other programs see, which `cobaltite run` does not (see the locks above);
  `WRITETHROUGH` (HRCDRHCDIR7D) writes past the buffers of the system, which only a crash shows. `P64` and `NOP64` are taken (see the addresses of Micro Focus above). Refused: `EBC-COL-SEQ"2"`, the order of the code set
  table which `MFCODESET` sets; `SORTTYPE"SYNCSORT"`, as the page tells no more than its name; `METHODDEFAULT"value"`,
  `CHECKREFMOD` and `MAINFRAME-FLOATING-POINT`, which their pages tell are for JVM COBOL only; `FCDCAT` (GUID-9803B53C),
  which uses the catalog of Enterprise Server; the
  other values of `PROTOTYPE`, as calls are not checked against call prototypes here.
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
- `ARITHMETIC"VSC2"`, `"ENTCOBOL"` and `"OS390"` of Micro Focus (HRCDRHCDIR1A of Visual COBOL 8.0, HRLHLPDF603S005):
  the intermediate results of the mainframe, with `"VSC2"` those of `ARITH(COMPAT)` of Enterprise COBOL, "the same
  results as COBOL/370 1.1, thru COBOL for OS/390 & VM 2.1" (table 24 of its Migration Guide of 6.4), with the other
  two those of 31 digits, as `ARITH(EXTEND)`. Micro Focus stops cutting them as the mainframe does where they have
  more than 18 digits before or after the point, and in floating point, so such expressions are refused with these.
  `ARITHMETIC"OSVS"` is refused, as "the rules differ slightly for each version of COBOL", and those of OS/VS COBOL are not in the manuals here: cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1 only says "truncate according to the rules of OS/VS COBOL", and the Migration Guide of Enterprise COBOL 6.4 tells only that `ON SIZE ERROR` of `MULTIPLY` and `DIVIDE` counted for intermediate results too.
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
  compiler, not which; `SWITCH-TYPE"3"` (HRCDRHCDIR6V), for the switches `TSW-n` and `USW-n` of BS2000 COBOL, which
  need an add-on of BS2000 for the run-time system, which no manual describes.
- Searched on the web on 2026-12-17 for the directives of Micro Focus which are refused here because the books here do
  not tell enough (`COBFSTATCONV`, `HOSTFD`, `INDD`, `OUTDD`, `BS2000`, `SWITCH-TYPE"3"`, `ARITHMETIC"OSVS"`,
  `PERFORM-TYPE"MVS"`, `RTNCODE-TYPE`, `DPC-IN-DATA`): the Japanese manuals of Rocket at amc.rocketsoftware.co.jp
  (Visual COBOL and Enterprise Developer 11.0, also the books on file handling and the messages), the old manuals at
  microfocus.com (REUZE Developer 6.0d; the pages of Visual COBOL 2.3 to 9.0 which the searches found, whose server
  refuses programs; Object COBOL 4.2 and 4.1.30, which answer 404 now and which the Wayback Machine does not have), the Rocket community (community.rocketsoftware.com, where the old
  knowledge base of Micro Focus is), and the community of Micro Focus. The words searched: each directive with
  "Micro Focus" and "directive", and `hoststat`, `CONVERTSTATUS`, "record area allocated at OPEN", `INDD` with
  `ACCEPT`, `SYSIN` and "end of file", `SWITCH-TYPE` with `BS2000`, `TSW` and `USW`, `ARITHMETIC"OSVS"` with
  "intermediate results". What was found: the pages of `RTNCODE-TYPE` and `DPC-IN-DATA` (GUID-A34A0AD2,
  GUID-CBAA6E54 of Visual COBOL 11.0), which are now supported; for `COBFSTATCONV`, that the statuses are converted
  only by a program which the environment variable `COBFSTATCONV` names (on 16 bits, Object COBOL 4.1 §4.6.1) or the
  option `CONVERTSTATUS` of the file handler (BKFHFHFSTAS007, HRFLRHEXFH0V of Enterprise Developer 11.0;
  REUZE Developer 6.0d), which give the statuses of IBM with `hoststat` without listing them anywhere, so it stays
  refused, as neither is read here; for `HOSTFD`, that COBRT114 and COBRT203 (HRERRHRERR2B, 4D) name a record
  area which is not there as only one of their possible causes, so it stays refused. Two articles of the old
  knowledge base (KB 3780 among them) on `INDD` tell only what its page does. Nothing else was found on the others.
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
- `MFCOMMENT` and `NOMFCOMMENT` of Micro Focus (HRCDRHCDIR4F) can be given anywhere: a line with `*` in its first
  column is a comment line, or not, from there on. `SOURCEFORMAT"FREE"` sets `NOMFCOMMENT`. So is a line with a
  control character below the space in its first column (the sequence number in HRLHLHINTR01U905 and
  HRLHLHCPRO01U979 of Visual COBOL 8.0, and in `lrintr` and `lrcpro` of Net Express 3.0 to 4.0 and Server Express
  2.0), but for a tab: the compiler puts tabs to their stops (`SOURCETABSTOP`, HRCDRHCDIRCE), and no page tells
  whether it does so before it looks at the first column. A program with a tab there is not executed; `check` warns.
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
- `TRUNC(OPT)` is as `TRUNC(STD)`, but marked as `open`: the result is only certain if numbers fit their pictures.
- `ARITH(EXTEND)` computes with 31 digits. Floating point, and powers which are not exact, are refused with it. So is
  `COMBINED-DATETIME` with `INTDATE(LILIAN)`.
- `cobaltite java` refuses `ARITH(EXTEND)` and `DISPSIGN(SEP)`, and reference modification with `SSRANGE(ZLEN)`.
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
  rules for the types of data: a number which is not valid does not stop the program here. `NUMCHECK` with `MSG` has no
  effect, as it only adds a message.
- Refused is floating point with `ARITH(EXTEND)`, which is computed in hexadecimal floating point of 128 bits
  ("Intermediate results and arithmetic precision" and "Floating-point data and intermediate results" in the
  Programming Guide of 6.4). For that the manuals do not tell: how many hexadecimal digits the result of each operation has,
  and how it is rounded to them; how many digits a fixed-point item gets from such a number ("Conversions and precision" has 9
  for `COMP-1` and 18 for `COMP-2`, nothing for extended precision); and the results of the functions in floating
  point, such as `SQRT` and `LOG`, in extended precision. With `ARITH(COMPAT)` the results of operations are taken
  as the nearest number there is, as above; the functions in extended precision would need more than that.

Found out with cobc 3.2: it takes any name after `$SET` and `>>SET`, and those which it does not know, such as
`TRUNC`, `APOST` and `IBMCOMP`, have no effect. It ignores `CBL`, `PROCESS` and `>>PROPAGATE`, with a warning. We do the same.
What we do not support and it does is refused: other values of `ASSIGN`, `CALLFH`, and `REMOVE`, with which cobc 3.2
does not compile anything. `ADDRSV`, `ADDSYN`, `MAKESYN` and `OVERRIDE` change the reserved words from where they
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
x"0A" elsewhere. Such files can be opened `I-O`, and `REWRITE` replaces the line which was read last
with one which is as long on disk, or gives 44 if it is longer. What the manual does not tell ends the program
as not supported: `REWRITE` with a line which is shorter on disk, a line which is longer than the record,
whose rest the next `READ` gets, and a control character without a NUL before it. Java does the same.

### Files which are not there, for Micro Focus

With the directive `OPTIONAL-FILE`, the default (HRCDRHCDIR4W), `OPEN I-O` and `OPEN EXTEND` take a file as `OPTIONAL`
unless it is `NOT OPTIONAL` (`OPEN` in HRLHLHPDFA07): one which is not there is made, and the status is 05, which is for
an `OPTIONAL` file that was not there. This is so for sequential, line sequential, relative and indexed files. Before,
only a file with `OPTIONAL` was made, and the others gave 35, as for IBM and GnuCOBOL. With `NOOPTIONAL-FILE`, `I-O` gives
35. `EXTEND` of such a file is refused then, as `OPEN` tells that it is made and the directive that it is an error.

### What can be executed

| | State |
| --- | --- |
| `MOVE`, `INITIALIZE`, `SET` | ✔ `INITIALIZE REPLACING` with an item after `BY` not for a group with `OCCURS DEPENDING ON` |
| `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE`, `COMPUTE` with `ROUNDED`, `ON SIZE ERROR` | ✔ |
| `IF`, `EVALUATE`, `PERFORM`, `GO TO`, `EXIT`, `CONTINUE`, `STOP RUN`, `STOP` with a literal, `GOBACK` | ✔ |
| `CORRESPONDING` for `MOVE`, `ADD` and `SUBTRACT` | ✔ not if one of the items has a name which is there more than once, nor if one of the moves is not permitted |
| `ALTER` | ✔ not of a `GO TO` with `DEPENDING ON`, which cobc 3.2 allows. For IBM and the standard, sections from 50 are as at first each time control comes from a section with another number, except when it comes back from a `PERFORM` in them. For GnuCOBOL they stay as they were |
| `STRING`, `UNSTRING`, `INSPECT` | ✔ |
| `SEARCH`, `SEARCH ALL` | ✔ not with a `WHEN` without statements, nor `VARYING` the item with the number of occurrences |
| `DISPLAY` | ✔ for Micro Focus not of `COMP-3` with a sign, `SIGN LEADING` which is not separate, nor `COMP-X` |
| `CALL`, `CANCEL`, nested programs, `LOCAL-STORAGE` | ✔ between the given sources, others as described by `--input` |
| Parameters of the first program | ✔ as described by `--input`, also as `PARM` |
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
| The communication module: `CD`, `RECEIVE`, `SEND`, `ENABLE`, `DISABLE`, `PURGE`, `ACCEPT MESSAGE COUNT` | ✔ for the COBOL 85 standard, and in the same way for GnuCOBOL, as cobc 3.2 does nothing for them; ✔ for Micro Focus up to level 12, the parts of 1985 with `COMS85`; ✘ for IBM, which does not have it. See [communication.md](communication.md) |
| All intrinsic functions of COBOL 85 | ✔ |
| `ABS`, `BIT-OF`, `BIT-TO-CHAR`, `BYTE-LENGTH`, `COMBINED-DATETIME`, `CONCATENATE`, `DATE-TO-YYYYMMDD`, `DAY-TO-YYYYDDD`, `DISPLAY-OF`, `E`, `EXP`, `EXP10`, `FORMATTED-CURRENT-DATE`, `FORMATTED-DATE`, `FORMATTED-DATETIME`, `FORMATTED-TIME`, `FRACTION-PART`, `HEX-OF`, `HEX-TO-CHAR`, `HIGHEST-ALGEBRAIC`, `INTEGER-OF-FORMATTED-DATE`, `LOWEST-ALGEBRAIC`, `NATIONAL-OF`, `NUMVAL-F`, `PI`, `SECONDS-FROM-FORMATTED-TIME`, `SECONDS-PAST-MIDNIGHT`, `SIGN`, `STORED-CHAR-LENGTH`, `SUBSTITUTE`, `SUBSTITUTE-CASE`, `TEST-DATE-YYYYMMDD`, `TEST-DAY-YYYYDDD`, `TEST-FORMATTED-DATETIME`, `TEST-NUMVAL`, `TEST-NUMVAL-C`, `TEST-NUMVAL-F`, `TRIM`, `YEAR-TO-YYYY` | ✔ for dates, times and digits which are not valid the program ends with an error, where GnuCOBOL gives spaces or 0 |
| The subscript `ALL` for functions with any number of arguments, such as `SUM(T(ALL))` | ✔ also with `--dialect GC`, though cobc 3.2 does not have it |
| `DISPLAY` of a function which gives a number | ✔ for GnuCOBOL; the manual of IBM does not have it |
| Other intrinsic functions | ✘ |
| `DISPLAY`, `COMP`, `COMP-3`, `COMP-5` and edited items | ✔ |
| `BINARY (n)`, `COMP-5 (n)` and the like of Micro Focus, with n bytes | ◐ where the bytes hold every value of the picture, as any other binary item; with fewer bytes no page tells what happens to a number which does not fit (HRLHLHPDF40Q) |
| Level 78 constants of Micro Focus with expressions | ◐ integers, `LENGTH OF` and `SIZE OF` an item without `OCCURS` or a literal, and `NEXT` and `START OF` an item in the `LINKAGE SECTION` or in an `EXTERNAL` record, where they count from its level 01 item (HRLHLHPDF40R, HRLHLHEXAM0B). Elsewhere they count from the start of the `DATA DIVISION`, and where its records lie is not told; nor whether `LENGTH OF` an item with `OCCURS` is that of one occurrence. These, and `DATE-COMPILED`, are refused |
| `COMP-1`, `COMP-2` | ✔, but not where a function needs an integer, nor with `REMAINDER`, nor with `ROUNDED` for GnuCOBOL |
| National items, `PIC N` | ◐ only for IBM, see [above](#executing-programs); for Micro Focus refused with the reason, see [there](#national-and-dbcs-items-of-micro-focus) |
| DBCS items, `PIC G` | ◐ only for IBM, and only what does not depend on their code page |
| `PIC U` | ✘ |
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
| `EXEC CICS` | ◐ only with `--input`; the [common commands](cics.md#commands). Tasks which `START` starts are executed one after the other, in an order which is Cobaltite's own, as the API reference leaves it to CICS |
| `EXEC DLI`, `CALL 'CBLTDLI'`, `CALL 'AIBTDLI'` | ◐ only with `--input`, which has the PCBs, the databases and the messages; the [common calls and commands](dli.md#calls-and-commands) |
| `JSON GENERATE`, `XML GENERATE` | ◐ for IBM, Micro Focus and GnuCOBOL, see [XML and JSON](#xml-and-json) |
| `JSON PARSE`, `XML PARSE` | ◐ for IBM and Micro Focus; cobc 3.2 does not have them |
| Object-oriented COBOL: classes, methods, `INVOKE`, object references | ◐ for IBM, of classes written in COBOL, see [above](#object-oriented-cobol-of-ibm); for Micro Focus, of classes written in COBOL and their class extensions, with Base, Behavior and some of CharacterArray, ByteArray, Dictionary, IdentityDictionary, Bag, Array, OrderedCollection, SortedCollection, ValueSet, IdentitySet, COBOLComp5, cobolcompx, cobolpicx, Callback, entryCallback, ExceptionManager, Filename and event of the class library, by Server Express 2.0, see [above](#object-oriented-cobol-of-micro-focus) |
| `RECURSIVE` | ✔ for IBM, but not with pointers. For Micro Focus a program with a `LOCAL-STORAGE SECTION` is recursive, and so are the programs in it; one with `RECURSIVE` and without that section is refused, as the manual tells both that it is recursive and that only a program with a `LOCAL-STORAGE SECTION` can be called again (HRLHLHPDFX02, HRLHLHPDF306) |

## Translating to Java

`cobaltite java` makes a class of each program, for Java 17 or later, and refuses a
program with anything which is not supported. It follows the rules of
`--dialect IBM`, and nearly all of those of `--dialect GC`, `--dialect ISO:1985` and `--dialect MF`. For Micro
Focus these are also data without a `VALUE`, which has spaces, arithmetic with 40 digits, its `DISPLAY` of numbers, and
`COMP-5` and `COMP-X`, also `BINARY(n)` and `COMP-5(n)`, which keep the last bytes of a number with its sign, and its files: records of different lengths
with their headers, and `LINE SEQUENTIAL`. Constants of level 78, `TYPEDEF`, `FDCLEAR`, `DECLARE`, parameterized sections and pointers are translated too; a parameter `BY REFERENCE` of a section
is the storage of its argument, also when the section uses that by its own name or gets the same record twice. Recursive programs are translated as well. `COMP-1` and `COMP-2` of Micro Focus are
translated as far as `cobaltite run` executes them: moved, shown with an exponent and in groups, while computing and
comparing with them is refused by both. Items in `USAGE NCHAR` or `JAPANESE` in a group used as a whole are its bytes, as
`cobaltite run` refuses all else with them. A program which needs another one
is refused with the name of the rule, such as `run.arithmetic = "limited-31"`: see
[todo.md](todo.md#translating-to-java).

| | State |
| --- | --- |
| `MOVE`, `INITIALIZE`, `SET`, arithmetic with `ROUNDED` and `ON SIZE ERROR` | ◐ not `MOVE` to a number of an edited item with `P` in its picture, nor `INITIALIZE REPLACING` of a group with `OCCURS` or `REDEFINES` with a literal after `BY` unless its record is kept in bytes, as for `FASTINIT` of Micro Focus, and exponents only as integer literals from 1 to 100, for IBM also from -100 to -1, and any in floating point. For GnuCOBOL any exponent, for Micro Focus any integer |
| `IF`, `EVALUATE`, `PERFORM`, `GO TO`, `EXIT`, `STOP RUN`, `DISPLAY`, `SEARCH` | ✔ |
| `PROGRAM COLLATING SEQUENCE`, `COLLATING SEQUENCE` of `SORT` and `MERGE` | ✔ for comparisons of characters, keys, `MAX`, `MIN`, `ORD-MAX`, `ORD-MIN`, and `ORD` and `CHAR` where the rules of the dialect say so |
| `DISPLAY`, `COMP`, `COMP-3`, `COMP-5` and edited items, tables, pictures with `P` | ✔ not `ROUNDED` into an edited item with `P` |
| `COMP-1`, `COMP-2` | ◐ for IBM, also with floating-point literals, no division in fixed point together with a function in floating point and `ON SIZE ERROR` |
| `REDEFINES`, `RENAMES`, `IS NUMERIC` | ✔ |
| Data without a `VALUE` | ✔ starts with the bytes it has with `cobaltite run`, such as `LOW-VALUES` for IBM. A `DISPLAY` or `COMP-3` number whose bytes are not a number is in a `Cobol.Area` only where it may be used before it is set |
| Groups used as a whole | ✔ numbers keep the characters which are put into their group, as with `cobaltite run`. Not yet for a record which a nested program reads, and for groups which `CALL` sets: there spaces in a number become zeros, and anything else which is not a number ends the program |
| `CALL`, `CANCEL`, `LINKAGE SECTION`, `LOCAL-STORAGE SECTION` | ◐ for the programs given together. A program which is recursive (`RECURSIVE`, for Micro Focus also a `LOCAL-STORAGE SECTION`) can be called again before it came back, also through others, also with programs in it, parameterized sections and `DECLARE`, but not one which uses pointers or has parameters `BY REFERENCE` of sections, as the interpreter refuses that; others are refused if they can be |
| Pointers, `ADDRESS OF`, `SET ADDRESS OF` | ◐ a pointer is a number, the address which `cobaltite run` gives, so the same addresses are shown: `SET`, `SET UP BY` and `DOWN BY` (for Micro Focus within the record), all comparisons, `DISPLAY`, `MOVE` of a pointer, groups with pointers used as a whole, `INITIALIZE`, also `REPLACING DATA-POINTER`, `CALL` with pointers, records of the `LINKAGE SECTION` and of files, parameters whose address the program uses, which are then where the argument is, also when the program which calls only passes on its own parameter, copies `BY CONTENT` and `BY VALUE` for them, which have storage of their own until the call ends, parameters of parameterized sections, `BY REFERENCE` where the argument is and `BY CONTENT` a copy with storage of its own for each argument, `GIVING ADDRESS OF` of Micro Focus, `ALLOCATE` and `FREE`, and `SET ... TO ENTRY` with `CALL` through the pointer. Storage which is gone after `CANCEL`, or for `LOCAL-STORAGE` after the call, ends the program where its address is used, as in the interpreter. Refused: a record where a pointer says passed on to a parameter whose address is used, as Java does not know which storage it is in, and the address of a program in another one |
| `BY VALUE`, `RETURNING` | ◐ items need the same description as the parameters. For GnuCOBOL not `RETURNING` with an item. `OMITTED` ✘ |
| Nested programs, with `COMMON` and `GLOBAL` | ✔ |
| Classes, methods, `INVOKE`, object references | ◐ for Micro Focus, of classes written in COBOL, with Base and Behavior of the class library, the NilObject, CharacterArray, ByteArray, Dictionary, IdentityDictionary, Association, Bag, Array, OrderedCollection, SortedCollection, ValueSet, IdentitySet, COBOLComp5, cobolcompx and cobolpicx, Callback, entryCallback, Filename and the ExceptionManager with "raiseException" of Base, whose sort method, method, program and exception handler the runtime has the code call, as `run` has them; a method can invoke itself; the WORKING-STORAGE of a method, which all its invocations share; the `PROCEDURE DIVISION` of a class; `WITH DATA`; class extensions, which a `CALL` registers. Refused: a group or an area in the WORKING-STORAGE of a method, a group, table or redefinition which a class inherits `WITH DATA`, the class WORKING-STORAGE or `PROCEDURE DIVISION` of a class extension, "copy" of an object whose data has groups or tables, and two methods of one paragraph whose names differ only in case. `ON EXCEPTION` of `INVOKE` is not in the format of Micro Focus, and the IR refuses it. For IBM ✘: its classes are Java classes on z/OS, and Java code for them would have to fit those, see [Translating to Java](java.md) |
| `SEQUENTIAL` and `LINE SEQUENTIAL` files, also with several record layouts | ✔ |
| `OPTIONAL` files | ✔ with the statuses of the interpreter, also for missing directories |
| Debugging lines of programs `WITH DEBUGGING MODE` | ✔ |
| `USE FOR DEBUGGING` | ◐ left out, as by `cobaltite run` without `--debugging`: there is no switch for debugging in Java |
| `INDEXED` and `RELATIVE` files | ✔ the same files as with `cobaltite run`; `READ PREVIOUS` and `UNLOCK` for GnuCOBOL |
| `SORT` and `MERGE` for files, `RELEASE`, `RETURN` | ✔ |
| `RECORD VARYING ... DEPENDING ON` | ✔ |
| Declaratives for errors of files: `USE AFTER ERROR` | ◐ the same as with `cobaltite run`, also `USE GLOBAL` ones of a program around the one of the file. That one is needed again before it has come to its end is only found while it was performed after an error, not while a `PERFORM` executes it |
| `ALTER` | ✔ as with `cobaltite run`, also in independent segments, which it renews where the rules say so |
| Reports: `INITIATE`, `GENERATE`, `TERMINATE`, `SUPPRESS`, `USE BEFORE REPORTING` | ✔ as with `cobaltite run`, for GnuCOBOL, IBM by COBOL 85, and Micro Focus |
| `CLASS`, `SORT` for tables, `SORT-RETURN`, `RECORD CONTAINS` with another length than the records have, the communication module, `SIGN"EBCDIC"` and `CHARSET"EBCDIC"` of Micro Focus | ✘ |
| Switches | ✔ at first as `cobaltite java --switches` tells, which all programs have together in the class `CobolSwitches` |
| `LINAGE`, `LINAGE-COUNTER`, `WRITE` with `END-OF-PAGE` | ✔ the same pages as with `cobaltite run`, but not `LINAGE-COUNTER` of a file of a program around this one |
| `EXTERNAL` data and files | ✔ all programs share them, as with `cobaltite run`. An `EXTERNAL` file has to have the same description, `FILE STATUS` or not, and `ADVANCING` or not in all programs which are translated together |
| `JSON` and `XML` statements | ✘ |
| `STRING`, `UNSTRING`, `INSPECT`, `ACCEPT` | ✔ `INSPECT` not `REPLACING` or `CONVERTING` in a number which has a sign; for IBM `ACCEPT` not with more than 80 characters, except `FROM CONSOLE` |
| `ABS`, `BIT-OF`, `BIT-TO-CHAR`, `BYTE-LENGTH`, `CHAR`, `CONCATENATE`, `CURRENT-DATE`, `DATE-OF-INTEGER`, `DATE-TO-YYYYMMDD`, `DAY-OF-INTEGER`, `DAY-TO-YYYYDDD`, `FACTORIAL`, `FRACTION-PART`, `HEX-OF`, `HEX-TO-CHAR`, `INTEGER`, `INTEGER-OF-DATE`, `INTEGER-OF-DAY`, `INTEGER-PART`, `LENGTH`, `LOWER-CASE`, `MAX`, `MIN`, `MOD`, `NUMVAL`, `NUMVAL-C`, `ORD`, `ORD-MAX`, `ORD-MIN`, `RANGE`, `REM`, `REVERSE`, `SECONDS-PAST-MIDNIGHT`, `SIGN`, `SUBSTITUTE`, `SUBSTITUTE-CASE`, `SUM`, `TEST-DATE-YYYYMMDD`, `TEST-DAY-YYYYDDD`, `TRIM`, `UPPER-CASE`, `YEAR-TO-YYYY` | ◐ `ORD` only of a single character, no reference modification of the result of `TRIM` and `SUBSTITUTE`, and not with national characters or the subscript `ALL` for those of characters |
| `ACOS`, `ANNUITY`, `ASIN`, `ATAN`, `COS`, `EXP`, `EXP10`, `LOG`, `LOG10`, `MEAN`, `MEDIAN`, `MIDRANGE`, `PI`, `PRESENT-VALUE`, `SIN`, `SQRT`, `STANDARD-DEVIATION`, `TAN`, `VARIANCE`, `RANDOM`, `NUMVAL-F` | ◐ only for IBM and GnuCOBOL |
| The subscript `ALL` | ✔ in `SUM`, `MAX`, `MIN`, `RANGE`, `ORD-MAX`, `ORD-MIN`, `MEAN`, `MEDIAN`, `MIDRANGE`, `VARIANCE` and `STANDARD-DEVIATION`, and for GnuCOBOL also in `PRESENT-VALUE`, for IBM also in floating point and with arguments which are computed |
| `DISPLAY` of a function which gives a number | ◐ for GnuCOBOL, also with the subscript `ALL`; not of `MEDIAN` of `RANDOM` |
| Other intrinsic functions | ✘ |
| `OCCURS DEPENDING ON` for a group used as a whole | ◐ only if the item has no sign |
| Items after a table with `OCCURS DEPENDING ON`, and tables with one in them | ✘ |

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
| `EXEC CICS` | ◐ with a description of the input, as `run --input`; `LINK` ends the run as not supported where a program at the new link level has storage which still has a `COMMAREA` or whose address was given (see [native.md](native.md)); the tasks which `START` starts come after the first one, as with `run` |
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
