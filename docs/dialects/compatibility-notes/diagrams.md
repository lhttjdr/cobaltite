# Language References and diagrams

English · [简体中文](../../zh/dialects/compatibility-notes/diagrams.md) · [日本語](../../ja/dialects/compatibility-notes/diagrams.md)

Part of [Notes on the versions table](README.md). Related: [all docs](../../README.md)

<a id="micro-focus-diagrams"></a>

## Micro Focus: Language References and diagrams

For Micro Focus, the grammar follows the Language References which are here (see the last column) where they were read: the 586 boxes of dialects, with their icons, and the rules which the grammar cites. For 3.0 to 11.0 every diagram is compared with the grammar (below), so their syntax is after the manual; for 2.1 to 2.3 Update 2 every picture is read against the specs too; before 2.1 it stays "in part". Why the cells of these rows are ◐, the notes ⁴ to ⁶ tell.

For 3.0 to 11.0 no book is missing: the whole Language Reference in Japanese is here. 12.0 has its Language Reference in English (`visual-cobol-12.0-en`, 935 topics).

The Language References before 3.0. In all of them the syntax diagrams are GIF images, scans or drawings in a PDF, not text as in 3.0 on; those of 2.1 to 2.3 Update 2 are transcribed (each family names them, has a spec of its own for them, or says `before:`; below); of the others only nine pictures of level 12 are ([below](#pictures-of-level-12)):

- `MF:LEVEL-1`: LEVEL II COBOL, the Language Reference in two scans (`level-ii-cobol/`: February 1984, May 1985). The OCR text of the diagrams is garbled.
- `MF:LEVEL-2` to `MF:LEVEL-9`: no Language Reference here, nor found in the archives searched (see the README of `reference/`), also not by a search with a browser ([evidence](../../evidence/README.md#browser-search-t0435)). Only the reserved words of levels 1 to 10, from the HP MPE/iX 5.0 reprint of COBOL for UNIX (`cobol-for-unix-hp-mpeix-5.0/`, a few pages).
- `MF:OC-4.1` (level 10): `object-cobol-4.1/` has the chapters of the Language Reference (37 pages), with 210 of the 520 diagram images; `object-cobol-developer-suite-4.1.40/` 27 pages and 134 of 521 images; `object-cobol-4.1.20-unix/` 18 pages and 1 of 315; `object-cobol-developer-suite-4.2/` 7 pages.
- `MF:NE-3.0`, `MF:NE-3.1`, `MF:SX-2.0`, `MF:SX-2.2` (level 11): `net-express-3.0/` 27 pages and none of the 525 images; `net-express-3.1/` 28 pages and 50 of 389; `server-express-2.0/` 28 pages and 68 of 390; `server-express-2.2-sp1/` 27 pages and none of the 389; `server-express-2.2-ja/` the whole Language Reference (118 pages, 544 pictures); `net-express-3.0-ja/` the whole Language Reference of Net Express 3.0 J in Japanese and its Additional Topics (PDFs of 678 and 171 pages with the diagrams drawn in them; their text has no Unicode map, so they are read as pages), not yet transcribed. The Language Reference of Server Express 2.0 J on amc has the same bytes as `server-express-2.2-ja/`, so it adds no pictures ([evidence](../../evidence/README.md#browser-search-t0435)).
- `MF:NE-4.0`, `MF:NE-5.0`, `MF:NE-5.1`, `MF:SX-4.0-SP1`, `MF:SX-4.0-SP2`, `MF:SX-5.0` (level 12): `net-express-4.0/` 26 pages and 3 of 378 images; `net-express-4.0-ja/bklr.pdf` the whole Language Reference of Net Express 4.0 J in Japanese (741 pages, May 2003, with the diagrams; text as in 3.0 J), not yet transcribed; `net-express-5.0/` 418 pages, the images not here; `net-express-5.0-ja/lrpubb.pdf` (Japanese, 222 pages); `net-express-5.1-wp1/` the whole Language Reference (832 pages, the images as links to Rocket's site); `server-express-4.0-sp1/` the whole Language Reference (395 pages) with the diagram images its pages refer to; `server-express-4.0-sp1-ja/` the whole one in Japanese (119 pages, 432 pictures, 9 missing); `server-express-4.0-sp2/` in English and in Japanese (`classic/lr…`); `server-express-5.0/` 406 pages and 3 of 454 images; `server-express-5.0-ja/` and `server-express-5.1-ja/` the whole ones in Japanese (287 pages and 512 pictures each); `server-express-5.1-wp2/` the whole Language Reference (832 pages, the images as links).
- `MF:SX-1.0` (its level no manual here names): `server-express-1.0/` 22 pages of the Language Reference and none of its 340 images. Server Express 2.0.11 SP1: 27 pages and 112 of 389 images.
- `MF:LEVEL-13` to `MF:LEVEL-15`: no Language Reference here, nor found in the archives searched, also not by a search with a browser ([evidence](../../evidence/README.md#browser-search-t0435)).
- `MF:VC-2.1`, `MF:VC-2.2`, `MF:VC-2.2-U1`, `MF:VC-2.2-U2`, `MF:VC-2.3` (levels 16 to 18): the whole Language Reference in Japanese (436, 436, 428, 425 and 425 pages), and Enterprise Developer 2.1 in English (886 files). Of the 592 specifications of diagrams of 3.0, 267 have in all five the same image bytes as 3.0, 16 another image, and the rest are on pages which 2.x does not have or images which it names but are not here.
- `MF:VC-2.3-U1`, `MF:VC-2.3-U2` (level 18; `MF:LEVEL-18` stands for VC-2.3-U2): the Language Reference in Japanese of Enterprise Developer 2.3 Update 1 and 2 and of Visual COBOL 2.3 Update 2 (456, 457 and 464 pages; `enterprise-developer-2.3-u1-ja`, `enterprise-developer-2.3-u2-ja`, `visual-cobol-2.3-u2-ja`, [evidence](../../evidence/micro-focus.md)). Most pages show the pictures of 2.3, some those of 3.0, which the specs of 3.0 name; where the grammar needs it, its marks name the product, as `MF<VC-2.3-U1` ([strict-mode.md](strict-mode.md#micro-focus-2x)).

So the Syntax cells before 2.1 stay ◐ "in part", and strict mode stays ◐ for every level. For 2.1 to 2.3 Update 2 every picture was read against the specs, and their sentences count in the coverage as those of the later versions do; 2.3 has one picture which the site does not serve (GUID-F6C97724).

- Each family names the version where its page draws the picture. The test `diagrams_of_micro_focus` fails if a family names versions before and after one of these seven but not that version, and prints how many families each of them names (549 of 678 in 2.1 and 2.2, 560 in 2.2 Update 1, 566 in 2.2 Update 2, 574 in 2.3, 576 in 2.3 Update 1, 578 in 2.3 Update 2), how many begin later and how many ended before.
- The other families (103, 101 and 99 of 2.3, 2.3 Update 1 and 2) begin with a later version and say `before:`. Their pages in ED23U2 and VC23U2 are missing (65, of which the site has one, GUID-A20DC585), show the pictures of 3.0 with the same bytes (20), or are the managed page of expressions of 2.x (GUID-CF8F85BD, 17), which their `before:` names.
- In 2.1, 2.2, 2.2 Update 1 and 2.2 Update 2 the other families (129, 129, 118 and 112) begin later too. The site has no page of theirs in that version (every page asked, 2026-12-25), or the page shows what the same page of 3.0 shows and the family begins after 3.0, or it shows pictures of other families which name the version, or none (the managed page of expressions, the pages for RM/COBOL, XML GENERATE, the glossary). No picture of these four books has the bytes of a spec which does not name the version, but for the redraws below.
- Asking the site page by page (2.1 to 2.3 Update 2) found three pages which the folders lacked: the JVM page of PERFORM, GUID-A20DC585, draws GUID-F6C97724 with the bytes of 4.0 in 2.1 to 3.0 (ED23 serves no picture), so that spec names 2.1 to 4.0; the ATTACH and DETACH pages of 2.3 draw GUID-75666983 and GUID-DB8D444E with the bytes of 3.0, so those specs name 2.3; HRLHLHPDF60F has no picture in 2.1 to 2.2 Update 1 and the gif of 3.0 from 2.2 Update 2 on, as the `before:` of HRLHLHPDF607IMG says.
- The VALUE OF LABEL clause of the chapter for RM/COBOL version 2.0 (`HRLHLHDRMF03IMG` on HRLHLHDRMF01U906, fetched on 2026-12-25) is a family of its own which ends with 2.2 Update 2: 2.3 has no such page. It is in `lists/old.tsv`.
- Pictures with other bytes are drawn again in Japanese, mostly on pages which give a whole chapter at once: `atamso01.gif` to `atamso12.gif` (HRLHLHDMSO01), `atadgi01.gif` to `atadgi03.gif` (HRLHLHDDGI01), `lrpdf605.gif` and `lrpdf607.gif` (HRLHLHDPF608), and in 2.1 to 2.3 Update 1 `lrpdf307.gif`, `lrpdf308.gif` (HRLHLHPDF402) and `lhxmls01.gif`, `lhxmls02.gif`, `lhxmls09.gif` and `lhxmls13.gif` (HRLHLHXMLS01 and the like). A `#` line of each spec says what its picture draws.
- In 2.1 to 2.2 Update 2 also: formats 1 and 3 of the procedure division header, `HRLHLHPDF603IMG` and `HRLHLHPDF625IMG` (HRLHLHDPF602), with the syntax of GUID-429DB6B2 and GUID-A39F9673; and `atarmf01.gif` to `atarmf08.gif` of the one-page chapter for RM/COBOL version 2.0 (HRLHLHDRMF01; the pictures of Server Express 4.0 SP2 to 5.1, fetched on 2026-12-25), with the syntax of the pages of each format.
- The English PERFORM page GUID-FF194F09 of 2.2 Update 2 draws GUID-C3B69CFA and GUID-D82F2E72 with other bytes than 4.0: the PERFORM of 3.0 (no inline declaration, EXIT among the alternatives of UNTIL), which lrpdfb14 to lrpdfb16 transcribe.
- In 2.2 Update 2, `atarmf06.gif` and `atarmf07.gif` still have POS, which the redrawn pages HRLHLHDRMF01U915 and U916 drop, as 3.0 does; the specs of 2.2 Update 2 follow those pages.
- Two of them differ from the page of the format, and the specs follow that page: `atamso04.gif` writes an integer where HRLHLHDMSO04IMG has an identifier, and `atadgi03.gif` has no ellipsis after `USING`.
- ED23 and ED23U1 also serve an English page GUID-FF194F09 which draws the `PERFORM` pictures of 4.0 (GUID-C3B69CFA, GUID-D82F2E72, GUID-4FAFD785). Their Japanese HRLHLHPDFB01 draws the pictures of 3.0, which the specs follow, as for the English page of 2.2 Update 2.
- Figures (`lrclan02.gif` and the like, the flowchart `lrpdfc01.gif`), a check mark (`lhglos01.gif`), a screenshot, the navigation arrows of 2.1 and 2.2 (`a_left.gif`, `a_right.gif`) and the pictures of pages outside the Language Reference (DB2, the OpenESQL Assistant, the features added in 2.1) are no syntax.

### How the diagrams are checked

The diagrams of Enterprise Developer 11.0 (544, and 84 of the JVM COBOL reference which were found in the fifth batch, 628; Visual COBOL 11.0 has the same) are compared with the grammar chapter by chapter. Each is also transcribed once into a spec, which the test `diagrams_of_micro_focus` checks against the grammar (`crates/cobaltite-parser/tests/diagrams/`, with the format in its README):

- The levels of its versions take each alternative, optional part and repetition.
- `FLAG` reports what goes through a box with none of its icons.
- A sentence is taken only when the parser skipped none of it. The text which a recovery `-->` of the grammar steps over is tagged water and reported by no message, so the test counts it as a failure (2026-12-18).

This found sentences which had passed unparsed:

- In Micro Focus, now in the grammar: the XML forms of `SELECT` (`LINE` without `ADVANCING`, `ADDRESS` without `OF`, `CHECK` without `VALIDITY`, HRLHLHXMLS01); `CONSTRAINTS`, `REPOSITORY` and `I-O-CONTROL` with no entry before their period and a period after each constraint (HRLHLHPDF202IMG, HRLHLHPDF211IMG, GUID-C9A2889E); `DATA SIZE` and `INDEX SIZE` of `DG` (HRLHLHDDGI01U905, U906).
- In Micro Focus, now refused and written `known: ... | refused`: `VALUE OF` with a lone data name or literal and `TOP` or `BOTTOM` without `LINAGE`, which HRLHLHPDF301IMG to 303IMG draw but the pages of the clauses do not (HRLHLHPDF417IMG, HRLHLHPDF321IMG); `CODE-SET` in `SELECT`, of `DIALECT"RM"` alone (GUID-B364669E).
- In IBM: `UPSI-0` to `UPSI-7` without `IS`, and `VALUE OF`, `LINAGE` and `CODE-SET` in an `SD` (pp. 125 and 183 of SC27-8713-03).

### Diagrams of strings given at run time

Six are of strings which the program gives at run time, the kind `run-time`: the arguments of `NUMVAL` and `NUMVAL-C` (HRLHLHPDF735IMG to HRLHLHPDF739IMG) and the item of the `CONTROL` clause (GUID-895E0A58, and GUID-EE1CD0E2 of `DIALECT"RM"`). Their specs have `check:` instead of a place in the program: each sentence goes to the run time, which has to take it, and each `wrong:` string, which the diagram does not make, has to be refused. Such a diagram counts as transcribed: its spec pins what the run time does with each sentence, taken or refused for a reason.

- `NUMVAL` and `NUMVAL-C`: checked by `TEST-NUMVAL` and the value of `NUMVAL` in the run time of the interpreter and the native code; the test `arguments_of_numval` of `cobaltite-java` gives Java the same strings. They found that two commas together were taken, as in `1,,234`, though each comma comes between digits; now refused.
- `CONTROL`: checked by the reading of the words of the item, which ACCEPT and DISPLAY use. The words of the clauses which the page names are taken. These are refused, each written as `known: ... | refused` with the reason:
  - `ECHO`, `GRID`, `LEFTLINE`, `OVERLINE`, `PROTECT` and `TAB`, whose clauses the screen section does not do;
  - `BLANK` and `ERASE` alone, as their clauses have `LINE` or `SCREEN` and `EOL` or `EOS` (HRLHLHPDF505, HRLHLHPDF50A) and no page tells what the word alone does;
  - `WINDOW-CREATE`, `WINDOW-REMOVE` and `CONVERT` of `DIALECT"RM"`, as GUID-728852C4 does not tell what the windows are, and the input conversion of `CONVERT` is that of `ACCEPT` of RM/COBOL (its Language Reference 12, p. 259), which the screen section does not do.

The picture string of an external floating-point item (HRLHLHPDF401IMG) is transcribed as the parts of one picture string. The parser takes any picture string, and the analysis checks its form with the rules of Micro Focus and IBM: a sign before the significand and before the exponent, 1 to 16 digits with one decimal point, and the exponent `99` (rule 12 of HRLHLHPDF40G; p. 214 of the Language Reference of Enterprise COBOL 6.4). GnuCOBOL takes other forms, as `9(3)E+99`. `FLAG` does not report the form, as it does not look inside picture strings.

### Skipped text is an error

The recovery itself is an error now, in every dialect (2026-12-18). What the `-->` at the end of the paragraphs of the ENVIRONMENT DIVISION (`SPECIAL-NAMES`, `I-O-CONTROL`, `CONSTRAINTS`, `CLASS-ATTRIBUTES`, `ASSEMBLY-ATTRIBUTES`, `SOURCE-COMPUTER`, `OBJECT-COMPUTER`, and the bodies of its sections) and of the `FD` and `SD` entries skips is reported by the analysis as "... is not known in ...: the grammar skips it", which refuses the program (`skipped` in `crates/cobaltite-semantics/src/water.rs`, test `water` of cobaltite-semantics).

Before that, the text skipped was listed (`COBALTITE_WATER=report`):

- In the programs of the COBOL 85 test suite as they are compiled for GnuCOBOL, IBM and the standard of 1985: none (test `water_of_the_recovery` of the NIST tests, which with `COBALTITE_GOLDEN=full` checks that there is none).
- In the golden programs: only in IX302M, NC174A, NC254A, RL302M and SQ302M, whose raw sources have the placeholders `XXXXX053` and `XXXXX090`, which have to be replaced before any compiler takes them.

So no program which its compiler takes had text skipped, and no gap of the grammar was left to close.

### Progress

- 11.0: transcribed 628 of 628 (100%, 2026-12-17), as the test prints it.
- 12.0: 654 of 654 with the images of `lists/b12.tsv` (2026-12-20); every syntax image of its pages has a specification with 12.0 ([note 4](strict-mode.md#micro-focus-12)).
- The diagrams which only Visual COBOL and Enterprise Developer 3.0 to 10.0 have (their list is `lists/old.tsv`, 338 which are syntax) are transcribed too, with the versions of each, so that the specifications give the syntax of each level: 338 of 338 (100%, 2026-12-17), as the test prints it. Five of them are `run-time`, as the same diagrams of 11.0: the arguments of `NUMVAL` and `NUMVAL-C` of 3.0 and 4.0 (lrpdf735, lrpdf736, lrpdf738, lrpdf739), the same as those of 11.0, and the item of the `CONTROL` clause (lrpdf510), which has fewer words than that of 5.0 on and the colours as integers.
- The 442 diagrams of the first count are compared.

### What each part of 11.0 changed

**The data division**, the screen section included, 77 diagrams, transcribed in full (2026-12-17; the specs are in [mf/](../../../crates/cobaltite-parser/tests/diagrams/mf/), and the test `diagrams_of_micro_focus` passes them all). Changed by it:

- `AS` of `EXTERNAL`, which the grammar did not take (HRLHLHPDF316IMG, the one diagram of the clause, for files and data: `AS` has `ISO2002` and `MF`, `BY` `MF`);
- `OCCURS` repeated, an array of arrays (HRLHLHPDF333IMG);
- a qualified or subscripted name in `LINE`, `COLUMN`, `FOREGROUND-COLOR` and `BACKGROUND-COLOR` of a screen item, and `LINE` with a name and no sign (HRLHLHPDF519IMG, HRLHLHPDF508IMG, HRLHLHPDF512IMG, HRLHLHPDF503IMG);
- `PROMPT` without `CHARACTER` before its value, and `BLOCK CONTAINS` without `RECORDS` or `CHARACTERS`, now reported (HRLHLHPDF524IMG, HRLHLHPDF312IMG);
- the icons `NET` and `JVM` of `CUSTOM-ATTRIBUTE` and `NET` of `EVENT` (GUID-BAE7479C, GUID-2A637728).

The boxes with `MF` inside the screen section need no marks of their own: the section is boxed `XOPEN` and `MF`, and no dialect of FLAG has `XOPEN` without `MF`.

**The first part of the procedure division** (its header, the conditions, the functions, `ACCEPT`, `ADD` and the managed statements), 108 diagrams, done (2026-12-17). Changed by it:

- `SYNC` without `ON` and without `END-SYNC` (`END-SYNC` optional), and `VALUE` before `KEY` in `PERFORM VARYING` over a collection (GUID-B920BABB, GUID-4FAFD785);
- `ACCEPT ... FROM ENVIRONMENT` for Micro Focus, format 6 of Enterprise Developer 4.0 to 11.0 (GUID-8DFE6307), which the grammar had for `DIALECT"ACU"` alone;
- `ESCAPE` without `KEY`, and the exception phrases with the other operands of format 3, now reported for Micro Focus (HRLHLHPDF803IMG);
- `RANDOM` with empty parentheses (HRLHLHPDF745IMG) and `PERFORM ... FOREVER` now only for GnuCOBOL, as no manual of Micro Focus has them (checked for `FOREVER`: `PERFORM` of Enterprise Developer and Visual COBOL 3.0 to 11.0, Net Express 3.0 to 4.0 and Server Express 2.0, where the word is only one of the `RETRY` phrase of ISO2002);
- the icon `MF` of `FRACTION-PART`, `LENGTH-AN`, `DECLARE` and `INSTANCE OF`, and `NET` and `JVM` of `CREATE` and `RESET` of a collection, of the collection and resource forms of `PERFORM`, and of `GIVING` in place of `USING`, `AS` after a parameter and after the returned item, and `YIELDING` in the header of the procedure division (GUID-A39F9673);
- `COL` of `ACCEPT` format 4, boxed `MF` (HRLHLHPDF804IMG).

Not changed: an in-line `PERFORM` of one statement without `END-PERFORM`, which the diagram of 11.0 does not show, stays for Micro Focus, as Enterprise Developer and Visual COBOL 3.0 and Net Express 3.0 to 4.0 have a syntax rule with the icon `MF` that `END-PERFORM` can be left out after a statement.

**The statements from `ALTER` to `XML`**, 108 diagrams, done (2026-12-17). Changed by them:

- `EXECUTE` as well as `EXEC` (HRLHLHPDF924IMG, HRLHLHPDF906IMG);
- `DELIMITED SIZE` without `BY` in `ENTRY` of a call prototype (HRLHLHPDF902IMG);
- `MODE IS BLOCK` of `DISPLAY` and `ENTRY` are now reported where their boxes say (HRLHLHPDF822IMG, HRLHLHPDF902);
- in `INVOKE`, `LENGTH` without `OF`, the operands after one `BY CONTENT` or `BY VALUE` all passed so, and `AS OBJECT` reported for the standard of 2002 (HRLHLHPDF922IMG);
- `OPEN` of synchronization items reported where the dialect is not Micro Focus (HRLHLHPDFA12IMG);
- `CHAIN ... USING` without `BY REFERENCE` before `OMITTED`, and with at least one operand (GUID-0A73140E);
- `SET SIZE OF` with a value for each dimension (GUID-C49355E8) and sub-arrays in parentheses in `SET CONTENT OF` (HRLHLHPDFC03);
- `BY`, `INTO` and `BY` optional in `START` of a thread (HRLHLHPDFC45IMG);
- `XML PARSE` without a procedure before any statement (HRLHLHPDFC48IMG);
- `COMMIT` alone (HRLHLHPDF815IMG);
- `NAMED` and `CHANGED` once for all operands of `EXHIBIT`, which GnuCOBOL takes before each (HRLHLHPDF12907IMG);
- `GIVING` only after `EXIT PROGRAM` (HRLHLHPDF911IMG);
- more procedure names in `GO TO` only with `DEPENDING` (HRLHLHPDF913IMG, HRLHLHPDF914IMG);
- the icons: no statement after `WHEN`, `MF` in `SEARCH` and `VSC2` `MF` in `SEARCH ALL` (HRLHLHPDFC05IMG, HRLHLHPDFC06IMG, read enlarged three times); the parts of `INVOKE` boxed `MF` (HRLHLHPDF922IMG); more groups of `SET ... TO TRUE` or `FALSE`, `MF` `JVM` `NET` (GUID-5A2A8882); `UNSTRING` without `OR`, `OSVS` `MF`; a literal, an expression and `LENGTH OF` after `BY CONTENT` of `CALL`, `VSC2` `MF`, while an identifier is `ANS85` (GUID-53ED6D97); `END-IF` after `NEXT SENTENCE`, `VSC2` `MF` (GUID-49AC93D0); and `ADDRESS OF` and `NULL` in a comparison of pointers, `VSC2` `MF` (HRLHLHPDF60E).

The second alternative of `GO TO` format 1 is boxed `MF`, and `END-STRING` `ANS85`, which the grammar has.

**The second part, from `READ` on:**

- `INVALID` and `NOT INVALID` without `KEY`: Micro Focus now reports them in `WRITE` at every level and in `REWRITE` from level 20 on, which draw `KEY` underlined (lrpdfc34 of Net Express 3.1, lrpdfc33 and lrpdfc34 of Server Express 4.0 SP2 and of 3.0 to 5.0, HRLHLHPDFC33IMG and HRLHLHPDFC34IMG; HRLHLHPDFC03IMG of 5.0 on, while lrpdfc03 of Object COBOL 4.1 to 4.0 does not underline it). `DELETE`, `READ` and `START` draw it not underlined in every version, as the standard of 1985 has it (HRLHLHPDF818IMG, HRLHLHPDFB09IMG, HRLHLHPDFC17IMG).
- A bare `END-READ` or `END-REWRITE` is reported by `FLAG"ANS74"`, as 3.0 and 4.0 box it `ANS85` (lrpdfb06 to b10, lrpdfc03), although HRLHLHPDFB06IMG to B10IMG and HRLHLHPDFC02IMG draw it without a box.
- `FLAG` now reports a `WHEN` of `SEARCH ALL` which has the key on the right, `value = key`, boxed `OSVS` (HRLHLHPDFC06IMG); the keys are those of the `KEY` phrases of `OCCURS`, as the grammar takes any condition after `WHEN`.
- In `SET` (HRLHLHPDFC03), `SIZE` and `CONTENT` without `OF` are now parsed, and the words which one format alone has carry its icons for `FLAG`: `ADDRESS OF`, `NULL` and `NULLS` VSC2 (format 3), `ENTRY` MF (format 8), the monitor values MF, `=`, `SIZE`, `CONTENT`, literals and arithmetic expressions NET JVM (formats 18 to 21), `ON`, `OFF` and `TRUE` ANS85.
- `FLAG` tells the formats of `SET` which only the usages of the names tell apart by the usages of the data division: a pointer, format 3 VSC2 with `TO` and format 5 ISO2002 MF with `UP` or `DOWN`; a procedure pointer, format 8 MF; an object reference, format 9 ISO2002 MF; the pointers of events, monitors, mutexes and semaphores, formats 10 to 17 MF; a condition value, format 20 NET JVM; and `START` with one name which is a data item and no file is format 3, of a thread, MF (HRLHLHPDFC45IMG). Format 21, of a data item of .NET, no usage tells from format 6, so it is not told apart (no .NET code is made here). Pages without icons which draw the same syntax (GUID-EB68BB01 of the JVM COBOL reference, HRLHLHCLAN35IMG and HRLHLHCLAN36IMG of identifiers) have known lines where FLAG follows the boxes of HRLHLHPDFC03.
- `FLAG` now reports `GIVING` and `RETURNING` of `STOP RUN`, format 2, boxed MF (HRLHLHPDFC20IMG), and `STOP ITERATOR`, NET JVM (GUID-BA83AAC3).
- In `STRING`, a group without `DELIMITED` is refused before the product 2.3 (2.2 Update 2 is level 18 too, and refuses it). lrpdfc21 of 2.1 to 4.0 draws `DELIMITED` in every group, but the JVM COBOL reference of 2.3 to 4.0 draws it optional (GUID-F9CE37EA, named by the page GUID-0BD5F787 of ED23), and a level takes what either page has; HRLHLHPDFC07 of 5.0 on boxes the last group without it ANS85 ISO2002 MF.
- `IN` and `ORDER` after `DUPLICATES` of `SORT` are each optional (HRLHLHPDFC15IMG, HRLHLHPDFC16IMG; they were one bracket).
- `RECORD` or `RECORDS` after `UNLOCK`, and `OR` between the delimiters of `UNSTRING` (boxed OSVS MF), may be left out from level 20 on, as lrpdfc26 and lrpdfc27 of 3.0 and 4.0 draw them required (HRLHLHPDFC26IMG, GUID-A38A015F of 5.0 on).
- The narrower `XML PARSE` of Enterprise Developer 3.0 and 4.0 (lrpdfc48, with `PROCESSING PROCEDURE` required) has a spec of its own, as Visual COBOL 3.0 and 4.0 draw HRLHLHPDFC48IMG of 5.0 on.

**The identification and environment divisions, the compilation group and the compiler-directing statements**, 72 diagrams, transcribed and done (2026-12-17). Changed by them:

- `TO` and `ON` of `APPLY REORG-CRITERIA` optional, as they are not underlined (HRLHLHPDF211IMG);
- `SEQUENCE` ends the computer name of `OBJECT-COMPUTER` (HRLHLHPDF203IMG, HRLHLHPDF204);
- the operators, iterators, enumerations, delegates, value types and attributes in a class `NET` and `JVM` for FLAG, as at the top level;
- the header of the identification division before `FUNCTION-ID` is that of the function, not a program without `PROGRAM-ID` (HRLHLHPDZ118IMG);
- leaving out the whole identification division `MF`, now reported for ISO2002 (HRLHLHPDZ113IMG);
- a list of `CONSTRAINTS ... IMPLEMENTS` without its period no longer takes the `END` of `END CLASS` (HRLHLHPDF212IMG);
- FLAG reaches the compiler-directing statements, which are read before the program, by the icons of their pages, as it flags all syntax which the dialect does not have (HRCDRHCDIR39): `EJECT` and `SKIP1` to `SKIP3` `OSVS` `VSC2` `MF` (HRLHLHCOMP0P, HRLHLHCOMP0Q), `TITLE` `VSC2` `MF` (HRLHLHCOMP0R), `$DISPLAY`, `$IF`, `$ELSE`, `$END` and `$REGION` `MF` (HRLHLHCOMP0K to HRLHLHCOMP0N, GUID-9D3EA245), `>>DEFINE`, `>>IF` and `>>EVALUATE` `ISO2002` `ENT` `MF` (GUID-1A4F8633, GUID-FA468BC8, GUID-6AF0F900), `JAVA-CALLABLE` and `JAVA-SHAREABLE` `ENT` `MF` (GUID-A5EBE446 of 9.0), `REPLACE` `ANS85` (HRLHLHCOMP03);
- an empty compilation group, or one of directives alone, reported without a word for the dialects of FLAG without `ISO2002` and `MF` (GUID-2E962680) and for GnuCOBOL, as cobc 3.2 refuses both ("PROGRAM-ID header missing");
- text after the condition of `>>IF` on its line, which Micro Focus now objects to, as the directive fits on its line and text-1 starts on a new one (GUID-FA468BC8);
- a boolean literal as a condition, `>>IF B"1"` (GUID-0A232387), which was taken as an unknown condition and is now parsed and worked out;
- a qualified or subscripted identifier as an operand of `COPY ... REPLACING`, for all dialects, as the standard has it too (HRLHLHCOMP02IMG);
- the icons `ISO2002` and `MF` of `LEADING` and `TRAILING`;
- a second source unit in a compilation group, now reported for ANS85, COBOL370, OS390 and ENTCOBOL, and a compilation group without one, taken for Micro Focus and the standard of 2002 (HRLHLHPDF101);
- the operator after `END OPERATOR` (HRLHLHPDF102; the format of HRLHLHPDF101 leaves it out, so it is optional);
- the icons `NET` and `JVM` of `END STATIC`, of `STATIC`, the attribute clause and `USING` of `CLASS-ID`, of `SYNC`, `EXTENSION`, the access modifiers, `REDEFINE`, `ABSTRACT`, `FOR`, the attribute clause and `USING` of `METHOD-ID`, of the attribute clause and `USING` of `INTERFACE-ID`, and of `CONSTRAINTS`, `CLASS-ATTRIBUTES` and `ASSEMBLY-ATTRIBUTES`;
- the icons of the specifiers of `REPOSITORY`;
- `EXCLUSIVE` and `ROLLBACK` (`MF`) and `MULTIPLE` (`ISO2002`) of `LOCK MODE`, and `=` (`MF`) and `SOURCE IS` (`ISO2002`) of a split key (GUID-7691A938);
- the header of the configuration section left out, `MF` (GUID-D063F048).

Not changed:

- A program of `END PROGRAM name.` alone, which the drawing allows (HRLHLHPDZ113IMG), stays refused, as program-name-1 is the name which a Program-ID paragraph before it declares (HRLHLHPDF102; End Markers in `lrpdf1` of Net Express 4.0).
- `BASIS`, `DELETE`, `INSERT`, `-INC` and `++INCLUDE` stay for the directives which give them (`PREPROCESS(BASIS)`, `LIBRARIAN`, `PANVALET`).
- `OFF OVERRIDE` of `>>DEFINE`, which the diagram does not have, goes to the unknown directives anyway.
- The delegate has `NET` and `JVM` in one diagram and `NET` in the others, which no dialect of FLAG tells apart.

The other differences between these drawings and the grammar are written in the specs as `known:`, each with the page which explains it. By page:

- HRLHLHPDF101: `END FACTORY` and `END STATIC` each close their own part (HRLHLHPDF102); `USING` of `CLASS-ID` and `INTERFACE-ID` is `NET` `JVM` (CLASSIDID2010IMG, INTERFACEID2010IMG); and a source of nothing is the empty compilation group, not a program of nothing.
- HRLHLHPDF102: no `END PROGRAM` under FLAG"ANS74", whose standard has no end markers.
- HRLHLHPDF209: `ASSIGN` and `FILE STATUS` are one clause for all files, as format 1 (HRLHLHPDF206IMG) has them without a box; `PASSWORD` needs OSVS, DOSVS or VSC2, which reserve it; and `LOCK MODE` and `SHARING` are not told apart by organization.
- HRLHLHPDF20A and HRLHLHPDFX01: `APPLY` and `REMARKS` need the directives which reserve their words (HRLHLHARES01U005).
- HRLHLHPDFX04: `STATIC` is reserved only for managed COBOL.
- HRLHLHCOMP0D to HRLHLHCOMP0I: `BASIS`, `DELETE`, `INSERT`, `-INC` and `++INCLUDE` need `PREPROCESS(BASIS)`, `LIBRARIAN` or `PANVALET` (HRLHLHCOMP0C, HRCDRHCDIRB7), with which they are taken (`(with …)`); `-INC` and `++INCLUDE` include their files, and with `PREPROCESS(BASIS)` from outside the source the BASIS mechanism edits the program; before 5.0 it is the point `UDI069` ([the BASIS mechanism](../../using/input/README.md#the-basis-mechanism)).

**The concepts of the language (part 1) and the additional topics of part 3** (the report writer, debugging, segmentation, the double-byte characters, the extensions of object-oriented COBOL and of XML, and the other dialects), 77 diagrams, done and transcribed as specs, all 77 (2026-12-17). Changed by them:

- an arithmetic expression as a subscript after a qualifier, which only a name without one could have, reported as that one is for ANS85, COBOL370, OS390 and ENTCOBOL (HRLHLHCLANU045F002, HRLHLHCLAN26IMG);
- `OMITTED` as an argument of an inline method invocation (HRLHLHCLAN33IMG);
- `ADDRESS OF PROGRAM` for Micro Focus, also in `EVALUATE` and after `BY` of `INITIALIZE`, without `PROCEDURE` and `FUNCTION`, which that page does not have (HRLHLHCLAN36IMG);
- a segment number in the header of a declarative section, and at least one operand of `USE FOR DEBUGGING` (HRLHLHDEBU04IMG, HRLHLHPDF601IMG);
- the division header before `CLASS-OBJECT` (HRLHLHOOXT05IMG);
- `INVOKED` needed and `AS` not, also after `OR` (HRLHLHOOXT08IMG; the grammar had it the other way round), where a signature with `FUNCTION` defines no statement;
- `USAGE` left out before `DISPLAY` in a report group, and `SEPARATE` needed by `SIGN` there (HRLHLHRWRI21IMG, HRLHLHRWRI0Y);
- FLAG reports the object-oriented syntax of Micro Focus for the dialects without `MF` (the class control paragraph, `OBJECT SECTION` in a class, `WITH DATA`, `EXTERNAL` and `EXTEND` of `CLASS-ID`, `CLASS-OBJECT`, methods inside the class body, a literal as a method name, the inline invocation; HRLHLHOOXT01IMG to 09IMG), and `IDENTIFIED BY`, `MF` (HRLHLHXMLS04IMG);
- the literals `N` and `NX`, `ISO2002` `MF`, `U` and `UX`, `ENTCOBOL` `MF`, and `N` of the double-byte characters, `VSC2` `MF` (HRLHLHCLAN31IMG, HRLHLHCLAN32IMG, GUID-384CA591, GUID-9CE96DF9, HRLHLHDBCS01IMG);
- `DISPLAY-1`, `VSC2` `MF`, and `NCHAR` and `JAPANESE`, `MF` (HRLHLHDBCS02IMG, HRLHLHEDBC01IMG);
- a relative subscript of a data name, `ANS85`, now reported for ANS74, while that of an index name is of the standard of 1974 and is not; `(DN2 + DN3)` is an arithmetic expression, not a relative subscript (GUID-651DDF89);
- `READY TRACE` and `RESET TRACE` are reported by FLAG of the dialects without the icons `OSVS` and `VSC2` of their pages (HRLHLHDEBU08, HRLHLHDEBU09), as the other compiler-directing statements are.

The boxes of the file description of the report writer and of `CODE` (HRLHLHRWRI01IMG, HRLHLHRWRI05IMG) can be read when enlarged three times, and match the grammar. The 12 formats of RM/COBOL and BS2000 set the refused dialect, and known lines pin what happens now: the sentences which no level of Micro Focus takes are refused, and FLAG reports the others, as their pages have no icons and the syntax is for the dialect alone (HRLHLHDRMF01, HRLHLHDSNI01). A text name qualified by a library name (HRLHLHCLAN22IMG) has the icons `MF` and `XOPEN` under its format, but the page of `COPY` draws it outside any box (HRLHLHCOMP02IMG), which FLAG follows; known lines pin the disagreement.

Not changed:

- `ZEROS` of `BLANK WHEN` in a report group has `OSVS` and `MF` but not `VSC2`, and no dialect of FLAG with `VSC2` has the report writer.
- The formats of RM/COBOL and BS2000 are those of `DIALECT"RM"` and `DIALECT"BS2000"`, which are refused. What the two set and enable, by version, and what keeps them refused: [evidence](../../evidence/micro-focus.md#mf-dialect-rm-bs2000).
- A name without `FUNCTION` is a function only after the `REPOSITORY` paragraph names it, so without one it stays a data name (HRLHLHCLAN30IMG).

### Images under other headings

A second count found 121 more images on the pages of 11.0, under headings other than the general format. That makes 544 diagrams in 11.0:

- 95 syntax diagrams which can be compared with the grammar; they are compared too (2026-12-17);
- 7 which no rule parses (the contents of the control item of `CONTROL` for RM/COBOL, the argument formats of `NUMVAL` and `NUMVAL-C`, the PICTURE string of external floating-point data);
- 19 that are not syntax (flowcharts, figures, the notation legend, two that are not images).

Changed by the 95:

- `SERIALIZABLE` in `CLASS-ID` (GUID-FCE41781);
- an array type, `OCCURS` with sizes or `ANY`, after the type of a parameter, of the returned item and of the parameters of the procedure division header (GUID-C37C8AC1);
- the method signature anywhere in the list of `METHOD-ID` (GUID-E8D2C1D1);
- `AND` optional between the two values of a JSON boolean (GUID-003D2E80);
- `AS` optional, and one `DISJOINING` only, in `COPY ... JOINING` for Micro Focus (HRLHLHCOMP02, formats 3 and 4);
- `DATE-COMPILED` in a constant (HRLHLHPDF40R);
- declaratives in the procedure division of an interface, object or factory (HRLHLHPDF615IMG);
- `>>EVALUATE FALSE`, whose `>>WHEN` is taken when its condition is false (GUID-6AF0F900), which was compared with `FALSE` as a value;
- the periods after `DECLARATIVES` and `END DECLARATIVES` required, which the grammar let Micro Focus leave out although no diagram shows that (HRLHLHPDF601IMG of 5.0 to 11.0 and `lrpdf601.gif` of 3.0 and 4.0 draw them outside any box);
- `EQUALS` without `TO` (HRLHLHPDF621IMG);
- at least one file in `USE` (HRLHLHPDFC28IMG to C30IMG);
- only zeros, spaces, low and high values after `WHEN` of `JSON GENERATE` and `XML GENERATE` (GUID-27D6C615, GUID-846684AB);
- the icons: a declarative section header without its period, `OSVS` `MF` like that of any other section (HRLHLHPDF601IMG), and the XML syntax, `MF` (HRLHLHXMLS01 to 13), which FLAG now reports;
- `POSITIONING` of `WRITE` is now only `AFTER POSITIONING` with an identifier or an integer and `LINES` (HRLHLHPDFC32IMG; "AFTER POSITIONING" in the rules of Object COBOL 4.1 and Net Express 3.0 to 4.0);
- a declarative section without its `USE` sentence follows the rule of HRLHLHPDF601, `VSC2` `MF` in every manual which has it (Object COBOL 4.1, Net Express 3.0 to 4.0, Server Express 2.0 and 4.0, Enterprise Developer 11.0), rather than the box of the diagram, `MF` alone; FLAG"VSC2" no longer reports it;
- paragraphs before the first section are reported like those after `DECLARATIVES`, as the box of HRLHLHPDF601IMG (and of `lrpdf601.gif` of 3.0) with `ISO2002` `OSVS` `VSC2` `MF` is outside the brackets of `DECLARATIVES`; the diagram of segmentation (HRLHLHSEGM01IMG) boxes a left-out section header `OSVS` `MF`, but the general format is followed.

Not changed:

- The box of `THREAD-LOCAL` in the skeleton of the file description has `ANS85` in format 1 (HRLHLHPDF301IMG) but `MF` in format 3 and on the page of the clause (HRLHLHPDF303IMG, HRLHLHPDF40O); the grammar keeps `MF`.
- `RETURNING` in format 1 of the procedure division header gets no `FLAG` term. Its box reads `RM`, `ENTCOBOL`, `VSC2*`, `OSVS`, `OS390` and `MVS` (the same image in Enterprise Developer and Visual COBOL 3.0 to 11.0), two of which are no icons of the notation, while the rules give `RETURNING` in a program `MF` (Net Express 3.1 and 4.0, Server Express 4.0) or `ISO2002` `MF` `NET` `JVM` (11.0). The diagram of the older books, `lrpdf603.gif`, is not in the Wayback Machine for Object COBOL 4.1, Net Express 3.0, 3.1 and 4.0 or Server Express 2.0 and 4.0 (checked 2026-12-17).

Of these images, these changed the grammar too (2026-12-17):

- `EXCLUSIVE` without `OR` in a constant expression, as `OR` is not underlined (GUID-B76959B4);
- the position specification, `ERASE`, and the operands and `UPON` of `EXHIBIT` of Microsoft COBOL only with `MS` (HRLHLHDMSO01U908, U910, U911), and `LOCKING` and `START ... LOCK WAIT` reported by FLAG of every dialect, as that chapter has no icons (U913, U914, U916);
- `CALL PROGRAM` of Data General Interactive COBOL with `DG` (HRLHLHDDGI01U914, HRCDRHCDIR2O);
- format 4 of `VALUE` of Siemens BS2000 COBOL with `BS2000`, which `DIALECT"BS2000"` sets (HRLHLHDSNI01U936);
- `>>EVALUATE FALSE` with the icon `MF` alone (GUID-6AF0F900);
- the label declaratives with `OSVS` and `VSC2` (HRLHLHPDFC0C);
- `INVALID KEY` of a `WRITE` to a sequential file (`OSVS`, `VSC2`, `MF`) and `TYPE` type-name (GUID-40C97453) reported by FLAG.

### Boxes read enlarged

Read again enlarged three times, the boxes which could not be read before:

- `ROUNDED` of `COMPUTE` is boxed `MF` in the diagram of 5.0 to 11.0 (HRLHLHPDF816IMG) but not in `lrpdf816.gif` of 3.0 and 4.0, and it is of the standard of 1974, so it keeps no `FLAG` term.
- These agree with the grammar: the configuration section (GUID-D063F048: the header `MF`, the section and the computer paragraphs left out `ANS85` `OSVS`, `REPOSITORY` `ISO2002`), the file description of line sequential files (HRLHLHPDF302IMG: the whole format `MF`, `ANS85` where format 1 has it) and an entry without a name (GUID-BAE7479C: `ANS85`).
- The parentheses around `LENGTH OF identifier-4` in `SET ... UP BY` (HRLHLHPDFC11IMG of 4.0 to 11.0) are not taken: the rule of the same page and the diagrams of 3.0 (`lrpdfc11.gif`), Net Express 3.1 and Object COBOL 4.1 have none.
- `LINE` and `COLUMN` of a screen item without a value (the next line or column) are now reported for the dialects without them, GnuCOBOL among them: a mark followed only by a negative lookahead recorded nothing, so these take the `%at` form.

### The periods of the procedure division

The procedure division (HRLHLHPDF601IMG, HRLHLHPDF602IMG) boxes the period after a paragraph name and after a section header `OSVS` with a dashed line. No notation explains a dashed box:

- HRLHLHNOTN of 11.0, and lrfrnt of Net Express 4.0 and Object COBOL 4.1, explain boxes, their icons and double-ruled boxes only.
- lrpdf602.gif of Server Express 4.0 SP2 draws the same dashed box, and lrpdf6 of Net Express 3.0 and 4.0, Object COBOL 4.1 and Server Express 2.0 says nothing about leaving the period out.
- Two web searches found nothing (2026-12-17).

So the grammar is left as it was:

- The period after a paragraph name may be left out only before a statement, and the one after a section header before what follows it.
- FLAG"VSC2" and FLAG of the dialects without the icon `OSVS` report both.

The header of the procedure division, boxed `MF` in format 2, can be left out only if no division comes before it and the division begins with a sentence (HRLHLHPDF601 of 11.0 and Visual COBOL 8.0; lrpdf6 of Net Express 3.0 and 4.0, Object COBOL 4.1, Server Express 2.0). Such a program is taken at the start of the source or after `END PROGRAM`, and a procedure division without its header after another division is refused, which the grammar took before (2026-12-17).

A segment number is an integer literal (HRLHLHSEGM01S008F001), so a paragraph name after a section header without its period is no longer taken as one.

### Diagrams of 3.0 to 10.0 only

The diagrams which only Enterprise Developer and Visual COBOL 3.0 to 10.0 have (the fifth batch, 2026-12-17): 464 images.

- 10 are the same as in 11.0.
- 10 are not to be had: 3 are no images, 6 are not on the site for Enterprise Developer 5.0 (see reference/README.md), and one of Visual COBOL 8.0.
- 444 were compared, 21 of them no syntax.
- 84 of them, of the JVM COBOL reference of Visual COBOL 8.0, are the same bytes as those of 11.0, whose pages were missing here; they are diagrams of 11.0, and its total is 628 (544 and these 84).

Taken from the older diagrams for Micro Focus:

- `ADD` without `TO` before `GIVING`: `lrpdf807` of 3.0 and 4.0 boxes "... TO" ANS85 OSVS, so leaving it out is of the standard of 1974, and the rules of all versions add up the operands before `GIVING`.
- `CALL [... AS] NESTED` and `CALL ... AS` a prototype (`lrpdf829` of 3.0, ISO2002 MF).
- `SHARING WITH READ ONLY` (`lrpdf206` to `209` of 3.0; not in 4.0 and later).
- The header of the working-storage section left out where it comes first after `DATA DIVISION`, at levels 20 and 21 (GUID-CDE1F36E of 5.0 to 7.0 boxes its brackets MF, as those of `DATA DIVISION` and `FILE SECTION`). Without the header of the division too, only after the identification or the environment division (2026-12-25): a program with no header at all before its entries would start at any wrong entry.
- In a method, both headers left out, the entries right after `METHOD-ID` and `LOCAL-STORAGE SECTION` after them, at levels 10 (Object COBOL 4.1), 20 and 21. The evidence for level 10 is the class library of Personal COBOL 1.1 (guibase.cbl, method "ConvertErrorCode"); lrcpro03 of Object COBOL 4.1 does not box the header. Without `LOCAL-STORAGE SECTION` after them, such entries are the local data items of managed COBOL. A constant (78) can be the first entry where the header is left out.

Not taken:

- `COMMUNICATION SECTION`, which the outline of 3.0 names but no manual of Micro Focus gives syntax for.
- What looks drawn wrong: `literal SIZE identifier` in `CHAIN` (3.0; 11.0 has `integer SIZE integer`), `END PROGRAM` without a period (`lrpdf113`), `TO` not underlined in `SET` of an object reference, the ellipsis on the sources in `SET` of .NET data.

The rest is the same as in 11.0, a part of it, or differs only in icons.

### Syntax by level, from the older diagrams

Where the diagrams of 3.0 to 5.0 differ from those of 6.0 to 11.0, the grammar tells the levels apart (19 is 3.0 and 4.0, 20 is 5.0, 21 is 6.0 and 7.0, 22 is 8.0 and 9.0), and the known lines of the older specs became assertions.

Before level 21:

- `RELATIVE KEY` only right after `ACCESS MODE`, and required with `RANDOM` and `DYNAMIC` of a relative file (`lrpdf208`, HRLHLHPDF208IMG of 4.0 and 5.0);
- `WITH` before `LOCK ON` and `ROLLBACK`;
- `SUPPRESS` with a literal without `ALL`, which 6.0 to 11.0 draw as required (GUID-7691A938);
- none of `DUPLICATES` and `SUPPRESS` on the prime key, `NO DUPLICATES` and `GROUP-USAGE UTF-8`, which came with 6.0 (HRLHLHPDF206IMG, GUID-7691A938, HRLHLHPDF422IMG).

Before level 20:

- `SYMBOLIC CHARACTERS` only, `NUMERIC SIGN` without `LEADING` and without `CHARACTER`, no `XML-SCHEMA` (`lrpdf204`, HRLHLHPDF205 of 3.0);
- no literal after `FROM` in `RELEASE` and in `REWRITE` of a record (lrpdfb11, lrpdfc40, lrpdfc02, lrpdfc03); `REWRITE` of a collection takes one from level 16, as its `KEY` literal: the example of GUID-54161CCB has it from 2.1 on, COBCH1644 of 2.2 to 2.2 Update 2 (GUID-CE0C473B) names it the correct form, and the JVM COBOL reference of 2.3 on draws it (GUID-7FC564F6), though the picture of 2.1 to 2.2 Update 2 does not;
- in `METHOD-ID` no `SYNC`, `STATIC`, `EXTENSION`, attribute clause or `USING`, and the access modifiers, `FINAL` and `ABSTRACT` only after `IS` (lrpdf109).

Kept at level 19, although lrpdfx03 of 3.0 and 4.0 does not draw them:

- `STATIC`, `PUBLIC`, `INTERNAL`, `IMPLEMENTS`, the attribute clause and the modifiers without `IS` in `CLASS-ID`, which the class header of the managed COBOL reference of 3.0 has (GUID-44DDA603);
- `THREAD-LOCAL` in the file description, which lrpdf301 to lrpdf303 do not draw but syntax rule 1 of the `THREAD-LOCAL` clause of 3.0 and 4.0 allows (HRLHLHPDF40O).

Refused from level 20:

- `IS` before each of `PARTIAL`, `FINAL` and `ABSTRACT` in `CLASS-ID`, which 3.0 and 4.0 write (lrpdfx03; 5.0 to 11.0 write one `IS` before them all, CLASSIDID2010IMG), but for `IS FINAL IS ABSTRACT` of object COBOL (HRLHLHOOXT02);
- `CUSTOM-ATTRIBUTE IS` in `METHOD-ID` (lrpdf109), whose place the attribute clause takes, `ATTRIBUTE` alone (GUID-AFDE1C5D, GUID-88EDFF44).

A program without its header and divisions is taken at every level, 19 too (lrpdf113 of 3.0).

Kept at every level, as the rules allow what a drawing leaves out:

- a device name without a file name (HRLHLHPDF209 of 11.0: `DISK` alone names the file of `VALUE OF FILE-ID`, or else file-name-1, and the keyword is ignored only when a name follows);
- `BINARY SEQUENTIAL` (GUID-C343BC7C and HRLHLHDRMF01U904 of 3.0);
- `FILE STATUS` without `IS` (the example of HRLHLHXMLS01 of 11.0);
- `PICTURE SYMBOL` (the rules of HRLHLHPDF205 of 3.0);
- `NUMERIC SIGN TRAILING` without `SEPARATE` (GUID-120E9C49 of 3.0 to 11.0);
- `CONSTRAINTS`, `CLASS-ATTRIBUTES` and `ASSEMBLY-ATTRIBUTES` (GUID-5D2A7FDC of 3.0 to 11.0);
- the end markers of .NET (pages of 3.0: HRLHLHCPRO01U944, HRLHLHPDFX11, HRLHLHCPRO01U992, HRLHLHPDFX13, HRLHLHPDFX12);
- `END METHOD` without a name (GUID-123C80FB).

`FLAG` takes the boxes of the level: an icon in a mark may name levels (`ICONISO2002>=21`), and the diagram test checks `FLAG` at the last level of the versions of a spec. So:

- `LOCK MODE` is boxed MF and XOPEN before level 21, ISO2002 too from 21 on;
- before 21, `OPTIONAL` of relative and indexed files and `INDEXED` without `ORGANIZATION` are boxed ANS85 (XOPEN from 21 on), and `ALTERNATE` without `RECORD` OSVS, VSC2 and MF;
- `WHEN SET TO FALSE` is boxed MF at 19, ISO2002 from 20, ENT from 21 (HRLHLHPDF415IMG, GUID-EF1A710F);
- a split key in `READ` MF at 19, ISO2002 and MF from 20 (`lrpdfb10`, HRLHLHPDFB10IMG);
- in `SET`, `ADDRESS` without `OF` ISO2002 and MF below level 22, as 4.0 to 6.0 have format 4 beside format 3, with `OF` not underlined (HRLHLHPDFC55IMG, HRLHLHPDFC10IMG), and `FALSE` of format 2 under the icon ANS85 of the format at 19 and 20, boxed MF, ENT and ISO2002 from 21 (HRLHLHPDFC09IMG, GUID-5A2A8882);
- `USING` of `CLASS-ID` and `REDEFINE` of `METHOD-ID` under the icons ISO2002 and MF of their pages at 19, without a box (lrpdfx03, lrpdf109), boxed NET and JVM from 20.

`FLAG` does not report format 21 of `SET` (NET JVM, GUID-CAD90412), which sets a data item of .NET: only the types of the .NET assemblies, which Cobaltite does not read, tell it from format 6 (identifier-5 TO identifier-6, HRLHLHPDFC12IMG); known lines in the specs of GUID-CAD90412 pin this.

Where 3.0 alone differs from 4.0 (the line sequential format boxed ISO2002 too, `lrpdf207`; COMP-5 boxed MF, XOPEN and OS390), level 19 stands for 4.0 as well, and `FLAG` follows 4.0.

### Pictures of level 12

Nine pictures of level 12 draw less than those of the later versions. They are transcribed as a book of their own (`crates/cobaltite-parser/tests/diagrams/mf12`, test `diagrams_of_micro_focus_level_12`), and strict mode reports at level 12 what they lack (test `micro_focus_level_12_reports_what_its_pictures_do_not_draw`). NE 5.1 is Net Express 5.1 WrapPack 1, whose pictures have the bytes of Server Express 5.1 WrapPack 2.

| Page | Pictures | Level 12 has | Reported there |
| --- | --- | --- | --- |
| `lhpdf804`, `CALL` | `lhpdf810` (NE 5.1) | `BY VALUE integer-1 [SIZE IS integer-2]`, no arithmetic expression | nothing: format 2 of the same page (`lhpdf829`) has the arithmetic expressions |
| `lhpdf40q`, `USAGE` | `lhpdf413` (NE 5.1) | the format of 2.1 to 3.0 | `POINTER TO`, `POINTER-32`, `UTF-8` and the number of bytes, as the other levels before those which brought them |
| `lhpdfb01`, `PERFORM` | `lhpdfb18` (NE 5.1) | `VARYING identifier-8 THROUGH identifier-9` | `KEY`, `VALUE`, `AS`, `AUTO`, a literal after `THROUGH`, `PERFORM USING`; `AS` of `VARYING ... FROM` too |
| `lhpdfc03`, `SET` | `lhpdfc50` to `lhpdfc53` (NE 5.1) | `TO`, and literals alone in `SET CONTENT` | `=`, and identifiers and expressions in `SET CONTENT`; not several receiving items, which formats 6 and 9 have (`lhpdfc12`, `lhpdfc35`) |
| `lhpdfx03`, `CLASS-ID` | `lhpdfx03` (NE 5.1) | `AS`, `PARTIAL`, `FINAL`, `ABSTRACT`, `INHERITS`, `USING`, and `CUSTOM-ATTRIBUTE` after the period | `STATIC`, the access modifiers, `IMPLEMENTS` and `ATTRIBUTE`; at the other levels `CUSTOM-ATTRIBUTE` after the period |
| `lhxmls01`, `SELECT` of the XML syntax | `lhxmls01` (Server Express 4.0 SP2 and 5.0, NE 5.1) | `CHECK VALIDITY` from 5.0, `[NOT] LINE ADVANCING` from 5.1 | each before its version; not `LINE ADVANCING` before a name or a literal, which the `ASSIGN` of any file has (`lhpdf206`) |

- Levels 13 to 15 have no picture here, so what level 12 lacks in `CLASS-ID`, and `AS` in `PERFORM VARYING`, is not reported there. What has a level of its own is: `KEY` and `VALUE` of `PERFORM VARYING` (from 16), its `AUTO` (from 7.0), a literal after its `THROUGH` (from 9.0), `PERFORM USING` (from 2.2) and `=` of `SET` (from 2.3). The levels before 12 are as level 12.
- `DISPLAY SUBWINDOW` and `DISPLAY WINDOW`, format 4 of `lhpdf80d` (`lhpdf830`), are not taken: Net Express 5.1 WrapPack 1 alone draws the format, its page has no rule for it, and its braces do not close, so which phrases may be left out is not known. `DISPLAY WINDOW` with `PREPROCESS"window1"` is another syntax (BKUIUIWNSYS003F003), which is taken (test `display_subwindow_of_lhpdf830_is_not_taken`).

### Books of levels 11 and 12

Where a picture of these books is that of a later version, the level takes its whole syntax. The pictures were read one by one against the specs, and the test `diagrams_of_micro_focus_levels_11_and_12_by_the_readings` parses each sentence of those specs at the level of the book:

| Book | Version | Specs with the same picture | Sentences |
| --- | --- | --- | --- |
| Net Express 3.0 J | `MF:NE-3.0` | 298 | 2170 |
| Net Express 4.0 J | `MF:NE-4.0` | 329 | 1924 |
| Server Express 4.0 SP1 | `MF:SX-4.0-SP1` | 402 | 2993 |

- Left out: what a rule of the page refuses, and what needs a directive such as `OSVS`.
- The results of the reading are the tables `mf-ne30-ja-reading.tsv`, `mf-ne40-ja-reading.tsv` and `mf-sx40sp1-reading.tsv` in `crates/cobaltite-parser/tests/diagrams`.

Strict mode reports these forms before the first product whose book has them (test `micro_focus_syntax_by_the_books_of_levels_11_and_12`, which names the pages):

| First product | Syntax |
| --- | --- |
| Net Express 3.0 | `REPOSITORY`, `FLOAT-SHORT`, `FLOAT-LONG` |
| Net Express 3.1, Server Express 2.0 | `FUNCTION-ID`, `FUNCTION` in `REPOSITORY`, `OPTIONAL` in the procedure division header, `WAIT`, `START` of a thread, `THREAD-LOCAL` of an item, the pointers of threads (`EVENT-POINTER`, `MONITOR-POINTER`, `MUTEX-POINTER`, `SEMAPHORE-POINTER`, `THREAD-POINTER`) |
| Server Express 2.0.11 SP1, Net Express 4.0 | `RECURSIVE`, `LEADING` and `TRAILING` in `COPY` and `REPLACE` |
| Net Express 4.0 | `USAGE NATIONAL`, `ANY LENGTH`, `FILLER`, `VALUE` and `DEFAULT` of `INITIALIZE`, object views (`AS`), `FINAL`, `OVERRIDE`, `IMPLEMENTS` of `FACTORY` and `OBJECT`, `PROGRAM` in `REPOSITORY`, several classes after `INHERITS`, `VALUE ... FROM` a table element, `CALL` with `AS NESTED` or a prototype, `OMITTED` in `INVOKE`, arithmetic expressions as arguments of `CALL` and `INVOKE` |
| Server Express 4.0 SP1 | what the pages box `NET`: `STRING`, `CHARACTER`, `OBJECT` and `CONDITION-VALUE` of `USAGE`, `STATIC`, `DELEGATE-ID`, `PROPERTY-ID`, `ITERATOR-ID`, the clauses `ATTRIBUTE` and `CUSTOM-ATTRIBUTE`, `TRY`, `PERFORM VARYING ... THROUGH` a collection, `DELEGATE` and `ENUM` of `REPOSITORY`; and arithmetic expressions as subscripts |
| Server Express 4.0 SP2 | `XML GENERATE`, `ENUM-ID`, `VALUETYPE-ID`, `CLASS-ATTRIBUTES`, `INTERNAL` |
| Net Express 5.0, Server Express 5.0 | `PARTIAL`, `REDEFINE`, `PUBLIC`, `PRIVATE`, `PROTECTED`, `OPERATOR-ID`, `CONSTRAINTS`, `ASSEMBLY-ATTRIBUTES`, `DECIMAL` and `EVENT` of `USAGE` |
| Studio Enterprise Edition 6.0 (level 14) | `RETURNING NATIONAL` of `XML PARSE` (test `micro_focus_xml_parse_phrases_by_level_hrlhlhclanu020`) |
| Visual COBOL R4 (level 16) | `ENCODING` and `VALIDATING` of `XML PARSE` (the same test) |
| 5.0 (level 20) | in a level 78, `SIZE OF`, `LENGTH OF` a number, parentheses, `EXCLUSIVE OR` and `NOT` (test `micro_focus_level_78_expressions_from_5_0_hrlhlhpdf40r`) |

- `MF:SX-2.0` stands for Server Express 2.0 with its service packs, so it takes what came with 2.0.11 SP1.
- The managed syntax is dated by the first table of reserved words that has the word with the directive `NET` (lhares01). `PROPERTY-ID`, `ITERATOR-ID` and the clause `ATTRIBUTE` are not in that column of level 12: they are taken from the first product that has the column, the earliest one possible.

- Level 11 reserves `FLOAT-SHORT`, `FLOAT-LONG` and `REPOSITORY` with the directive `ISO2000` alone (`lrares`), so a program which defines an item of such a name keeps it as a name.
- An arithmetic expression is a subscript other than a name with `+` or `-` and an integer, as `E(J * 2)` or `E(J + K)` with a data item `K`. In a source which names functions in `REPOSITORY`, a name with arguments may be a function and is not reported.
- No book settles these, so they stay accepted ([what was searched](../../evidence/micro-focus.md#mf-later-syntax-levels-11-12)):
  - `XML PARSE` without `PROCESSING PROCEDURE` at level 12;
  - an arithmetic expression in a `CALL` without `AS` at level 12, which only the format of a prototype has.
- What a program can have instead of a form which is reported: [the user guide](../../using/strict.md).
- No book of level 13 was found: it is taken as level 12 for these phrases.
- `LENGTH OF` an alphanumeric literal is taken at every level: the special register may be followed by one and sets the value of a level 78 (lrclan of Object COBOL 4.1, HRLHLHCLANU020 of 2.1).
- The books of 2.1 to 4.0 (HRLHLHPDF40R) say of the value of a level 78 that no parentheses can be used, and name `AND` and `OR` as its only logical operators.

### The JVM COBOL reference

The 84 diagrams of the JVM COBOL reference of 11.0 brought, for Micro Focus:

- an indexer, `INDEXER-ID` with the header of a procedure division and `END INDEXER` (GUID-3148BD21);
- a type of attributes, `ATTRIBUTE-ID` ... `END ATTRIBUTE` (GUID-61E69698), and `NAME` before a property in an attribute (GUID-88EDFF44);
- the words `PROCEDURE DIVISION` before the accessors of a property (GUID-DC9A6B61);
- `YIELDING` in a signature (GUID-6B8BB4BF);
- `PARAMS` in the header of a procedure division (GUID-ED0FD1A6);
- `CONSTRAINTS` with `IS` left out, as it is not underlined in HRLHLHPDF212IMG either, and with type specifiers (GUID-C9A2889E);
- level 78 with a type, `STATIC`, an access modifier and attributes (GUID-AD6B1202, GUID-F371F594);
- the expressions `TABLE OF` without a type or with `SIZE`, `PARAM`/`PARAMETER` before a named argument and `PROP`/`PROPERTY` before the initializer of a property, `NAME OF TYPE ...` (`NAME OF` a member alone stays a qualified data name), `CONTAINS`, `AWAIT` and `INVOKE AWAIT` (NET), `RUN` and `METHOD` (GUID-CF8F85BD).

From Enterprise Developer 9.0, which 10.0 left out: in `PERFORM`, `THROUGH` a literal, `VARYING ... UNTIL EXIT`, `USING` with more declarations or `AUTO` (GUID-0A827FF0), `BY REFERENCE`, `VALUE` or `CONTENT` in a section called as a function (GUID-507DB86F), and parameterized sections as a whole (GUID-5F718DAC, GUID-7241BE36 and GUID-B798A606 of 9.0, which have no page in 10.0). The English pages of 11.0 and 12.0 draw them again (GUID-4FAFD785, GUID-1C3D56C7, GUID-B01D26E1, GUID-BDFEB990), level 24, so level 23, 10.0, reports them (the marks `MF<23 MF>=24` and `MF=23`), and so do the levels before 9.0; tests: `micro_focus_by_the_jvm_cobol_reference`, `by_value_is_no_subscript`. `PERFORM VARYING AUTO`, which GUID-0A827FF0 draws too, is in examples from 7.0 on, 10.0 included (GUID-F371F594).

- `OTHERWISE` in `IF` (GUID-59F456BD) is not taken without `OSVS`, `DOSVS` or `VSC2"1"` or `"2"`: only these reserve it (HRLHLHARES01U005, not managed COBOL), and syntax which needs a word is only there where it is reserved (HRLHLHNOTN).
- `COMPUTE` of boolean items (format 2 of HRLHLHPDF809) was already taken through the boolean operators of an arithmetic expression.

Transcribed too: the 84 diagrams of the JVM COBOL reference (2026-12-17). Its pages draw no boxes nor icons, so their specs only check that Micro Focus takes each sentence (`flag: none`); `FLAG` is checked by the diagrams of the Language Reference. Changed by them:

- `ADD ... TO` with more than one operand before `GIVING`, which `FLAG` reports for the dialects without `JVM` (GUID-44434CA3);
- the arguments of `RUN` of a delegate, named ones too (GUID-23BEDA32);
- `AWAIT` and `RUN` before an operand start an expression, not a name;
- `OF` of `SIZE OF` optional, except before `ERROR`, and a literal after it (GUID-59636E7F);
- any number of clauses and a period after them in `CLASS-ATTRIBUTES` and `ASSEMBLY-ATTRIBUTES`, where an empty paragraph was left to water (GUID-7F66976D, GUID-D063F048);
- local data items without a header in a property and an indexer, as in a method (GUID-CECE5B23, GUID-C995F192);
- `INDEXER-ID` without a name, its type first, as every example of the manuals writes it (GUID-DE841EF9);
- `ATTRIBUTE` and an access modifier after the name of a level-78 field, which were taken for its type (GUID-DFCD0020);
- signs repeated before an operand, as `- - ID1` (from level 16), and any expression before `INSTANCE OF` (from level 19) (GUID-CF8F85BD).

Taken as slips of the drawing, and pinned by `known` lines of the specs:

- `BY` not underlined in `INSPECT ... REPLACING TRAILING` (GUID-33597538; underlined everywhere else);
- the ellipsis after the type of `RETURNING` in a method signature (GUID-39FA2022; a method returns one item);
- names after a data name without `OF` or `IN` (GUID-A564417D; a qualifier takes one, HRLHLHCLANU045).

Words in capitals which this reference never underlines (`NEW`, `AS` of a cast, `TYPE OF`, `METHOD`) are taken as required. The period of `ATTRIBUTE-ID`, drawn after the name, is written after the phrases, as the example of GUID-88EDFF44 has it; and the periods of `CONSTRAINTS`, not drawn, as the example of the page and HRLHLHPDF212IMG have them.

The pages of this reference are older than 8.0, which renamed the managed COBOL reference (GUID-8C5F2B20 of 3.0 links them; 2026-12-18):

- 81 of the 89 images whose specs said 8.0-11.0 have the same bytes in the pages of Visual COBOL 3.0 to 7.0 (the RAISE statement not in 4.0, whose page draws another image), so their specs say 3.0-11.0 and every level of the book takes them.
- The recursive unary-expression is in the page of Enterprise Developer 2.1 too (level 16), instance-of-expression of any expression from 3.0 (level 19; not in 2.3).
- `AWAIT` and `INVOKE AWAIT` came with 5.0 (level 20; Cumulative Changes of Visual COBOL for Visual Studio 10.0, p. 45), `NAME OF` and the `CONVERTING` and `SUPPRESS` phrases of JSON with 8.0 (level 22; Cumulative Changes 12.0, p. 41): their specs say `before: flagged`.

Tests: `micro_focus_managed_expressions_by_level` in `crates/cobaltite-parser/tests/dialects.rs` and `diagrams_of_micro_focus`.

### Syntax by the release which brought it

Syntax by the release which brought it, from the lists of changes (Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0), is reported at the level before it in strict mode:

- From level 18 (2.2 Update 2, p. 84): `NAME`, `TYPE` and `SUPPRESS` of `XML GENERATE`.
- From level 19 (3.0, p. 68): `AS IF`, a cast which gives null when it fails, which the text of the cast-expression of GUID-CF8F85BD tells of and its drawing does not have.
- From level 20 (5.0, p. 57): the conditional compilation of ISO 2002, `>>DEFINE`, `>>IF`, `>>ELSE`, `>>END-IF`, `>>EVALUATE`, `>>WHEN` and `>>END-EVALUATE` (GUID-2C559AC9 is not in 3.0 and 4.0).
  - Levels 11 and 12 take all of them but `>>DEFINE`, and `>>REPOSITORY UPDATE`, as their older books have them: `lrcomp` of Net Express 3.0 to 4.0 and Server Express 1.0 to 4.0, lhcomp04, lhcomp09 and lhcomp0b of Server Express 4.0 SP1, and the Japanese 4.0 SP2.
  - `MF:NE-5.0` and `MF:SX-5.0` report them, as their books do not have them. Net Express 5.1 does not have them either, but `MF:NE-5.1` is the same version as `MF:LEVEL-12`, so it takes them.
- From level 22, by 8.0 (p. 41): `OMITTED` in `NAME` of `JSON GENERATE` and `JSON PARSE`; the `WHEN` phrases of `SUPPRESS` and `CONVERTING`, which GUID-EA039140 and GUID-B0078DBA of 8.0 are the first to draw; and the `NAME OF` expression of JVM COBOL, which from that level is tried before a name qualified by another (`NAME OF TYPE ...`, `NAME OF` a member).
- From level 22, by 9.0 (p. 37): parameterized sections, `PERFORM` of them and a section called as a function, and the directives `>>JAVA-CALLABLE` and `>>JAVA-SHAREABLE`.
- From level 23 (10.0, p. 32):
  - `FREE ADDRESS OF`, although GUID-AA225442 of 10.0 and 11.0 still draws only `FREE` data-name-1;
  - `ENCODING` in `JSON GENERATE` and `JSON PARSE`, although GUID-EA039140 and GUID-B0078DBA of 10.0 and 11.0 do not draw it, as IBM Enterprise COBOL 6.4 writes it;
  - `ENTRY-NAME` and `ENTRY-INTERFACE` of `FUNCTION-ID`, which 10.0 takes as documentary and no page of Micro Focus draws, as IBM Enterprise COBOL 6.4 writes them (pp. 95, 97 and 114 of its Language Reference: `ENTRY-INTERFACE [IS] {STATIC | DYNAMIC | DLL}`, `ENTRY-NAME [IS] {COMPAT | LONGUPPER | LONGMIXED}`, in either order), also from IBM 6.4.

Nothing to mark:

- `CONSTANT` on data items and `DECLARE` in native COBOL, of 6.0 (p. 51), as managed COBOL had the same syntax before (2.0, p. 101; 2.2 Update 1, p. 88) and the directives `ILGEN` and `JVMGEN`, not the source, make a program managed;
- `PIC U` of 6.0 (p. 51), which is refused at every level, as items of `USAGE UTF-8` are not supported;
- the user-defined functions of the dialect ENTCOBOL of 9.0 (p. 37), as `FUNCTION-ID` is drawn from 3.0 on (HRLHLHPDFX08);
- the call of a Java static method of 9.0, which is a `CALL` of a literal;
- the constants `__unix`, `__windows`, `__dotnet`, `__jvm` and `__native` of 9.0, which are names in `$IF` (from 9.0 on, `__native` is always defined, as a program which runs here is native code, test `compiled_as_native_code`; `__unix` and `__windows` follow the platform of the rules, and without one a condition with them whose result differs by it is refused with a message which tells how to give it, test `platform_constants_not_known`, both in `crates/cobaltite-interp/tests/micro_focus.rs`; `__dotnet` is never defined).

Intrinsic functions by the same lists:

- from level 18 (2.2 Update 2, p. 84): `ULENGTH`, `UPOS`, `USUBSTR`, `USUPPLEMENTARY`, `UVALID` and `UWIDTH`;
- from level 21 (6.0, p. 50): `BIT-OF`, `BIT-TO-CHAR`, `BYTE-LENGTH`, `HEX-OF`, `HEX-TO-CHAR`, `NUMVAL-F`, `TEST-NUMVAL`, `TEST-NUMVAL-C`, `TEST-NUMVAL-F` and `TRIM`, and so `TEST-DATE-YYYYMMDD` and `TEST-DAY-YYYYDDD` (7.0, p. 45);
- from level 22 (8.0, p. 41): `COMBINED-DATETIME`, `FORMATTED-CURRENT-DATE`, `FORMATTED-DATE`, `FORMATTED-DATETIME`, `FORMATTED-TIME`, `INTEGER-OF-FORMATTED-DATE`, `SECONDS-PAST-MIDNIGHT`, `SECONDS-FROM-FORMATTED-TIME`, `TEST-FORMATTED-DATETIME` and `UUID4`.

Test: `micro_focus_by_the_list_of_changes`.

Managed COBOL by level:

- From level 12: `ENUM-ID`, `DELEGATE-ID`, `VALUETYPE-ID`, `PROPERTY-ID`, the modifier `STATIC` (in `CLASS-ID` from 13, see [above](#pictures-of-level-12)) and `TRY`, as the reserved words tables from Server Express 4.0 SP1 on (lhares01) have a column `NET`; Net Express 4.0 has none, so they are reported there, and `ENUM-ID` and `VALUETYPE-ID` in Server Express 4.0 SP1 too ([books of levels 11 and 12](#books-of-levels-11-and-12)). That is a table of words, not a diagram. The lists of changes date these to 2010 R4 only for JVM COBOL (p. 103).
- From level 16: `SHARING PARENT`, `EXTENSION`, also with `STATIC` in the header of a method (GUID-77E5950C of 3.0 and 4.0, whose `lrpdf109` is the native header), the `SYNC` statement (the `SYNC` of the tables of words before it is the clause) and `CALL ... GIVING` before `USING` (2010 R4, pp. 103 and 104); `DECLARE`, `GETTER`, `SETTER` and `INDEXER-ID` (2.0, p. 101); `ATTACH`, `DETACH`, `RUN` of a delegate and delegates combined with `+` and `-` (2.2, p. 92; the list says that some of its features of delegates and events were in earlier versions without naming them, and no earlier page here has them).
- From level 18: `ATTRIBUTE-ID` (2.3, p. 81) and `VOLATILE` (2.3 Update 1, p. 75).

Test: `micro_focus_managed_by_level`.

From level 22: `::` qualification (9.0, p. 37; Cumulative Changes 10.0, p. 22), format 5 of HRLHLHCLANU045F001 of 9.0, `data-name-2 :: data-name-1`, the outermost name first, read as `data-name-1 OF data-name-2`. The Japanese pages of 10.0 and 11.0 no longer draw this format, but it stays from 22 on, as no list of changes removes it and the release notes of 10.0 still name `::` (test `qualification_with_colons`).

From level 23: `::` qualification with subscripts, each name with its own, given from the highest name down, so `x0(2)::x1(2)` is `x1(2, 2)` (format 5 of Qualification, MINrWe_o30Xc_kMAiR6GUg of the English pages of 10.0, and of Uniqueness of Reference, rdKjEpNx2UUJISRjn3bDAA of 12.0; format 5 of 9.0, GUID-CC7AE3C9, has none).

- The parser reads these words as the access of members of managed COBOL; the analysis resolves them when the first name is an item which is no object reference and no pointer, and the last an item in it.
- They stand in every statement which takes the item by its name, as `MULTIPLY 2 BY x0(2)::x1(2)`, `READ F INTO x0(2)::x1(2)` or `INSPECT A TALLYING x0(2)::x1(2) FOR ALL "X"`. The `KEY` of `READ` and `SORT` names a key and has no subscripts.
- A subscript needs an OCCURS on its name or on an item it is in (General Rules for Format 5).
- The analysis reports them before level 23, and with `FLAG` of any dialect but MF, as the page boxes format 5 ROCKET only.
- Tests: `qualification_with_colons_and_subscripts`, of the interpreter and of Java.

From level 23: pointer dereferencing (10.0, p. 32), executed by the interpreter and by Java. It is the storage of the TYPEDEF of the pointer at its address (Pointer Dereferencing, la9sNSuv1cVrJ577_SFSKA of the English pages of 10.0, WoWFAJ7zUmUivFsBpzWUHQ of 11.0, 6fVuN8Enwj7ZJXsKAYELdw of 12.0; Pointer Examples, SxqxYvQ3NfNo9YB4zwNvCw of 10.0, qqNOPpe~Z704NBM_GMmKGw of 12.0). The 10.0 pages turned up on docs.rocketsoftware.com under new IDs ([evidence.md](../../evidence/micro-focus.md#mf-pointer-dereferencing)).

- Below level 23, `::` on a pointer, `name AT pointer` and a pointer with subscripts are refused with a message that cites What's New 9.0 (`GUID-66AAEFB6`): it names `::` as a qualifier for data names and when dereferencing pointers, but no page of 9.0 gives its form. `DATA ... AT` runs at 9.0.

- A typed pointer: `USAGE POINTER [TO] typedef-name-1`, `TO` not underlined (USAGE, orn0QZ4XgkL2ETAB_kfGIw of 10.0); 11.0 and 12.0 box `TO` ROCKET (GUID-2A637728).
- Format 1, `pointer-1 [AS typedef-name-1] :: {typedef-name-1 | typedef-component-1 | DATA}`, with subscripts and a reference modification after the component, as `p1::array1(2)(2:1)`. `pointer-1 :: name` has the words of qualification format 5 or of managed COBOL; the analysis tells the pointer.
- Format 2, `{DATA | typedef-name-2 | typedef-component-2} AT pointer-2 [AS typedef-name-3]`. In DISPLAY and ACCEPT a name before `AT` is parsed as a position on the screen; the analysis takes it as dereferencing when the name after `AT` is a pointer (`display array1(2) at p1` of the examples).
- Coercion with `AS` after a pointer or `ADDRESS OF`, as in SET and MOVE. Without it the TYPEDEFs in these must match, unless one is of PIC X.
- An untyped pointer takes only `DATA` with a reference modification. Its bytes have no TYPEDEF, so the analysis refuses it.
- The analysis reports what the parser cannot tell before level 23, and with `FLAG` of any dialect but MF (boxed MF).
- A dereference in the condition of PERFORM is refused: the condition is tested again after the pointer may have changed. Java has one area for each TYPEDEF, so it refuses one statement with two pointers to the same TYPEDEF.
- The first program of Pointer Examples moves `"abcde"` to `n1::array1(2)(2:5)`, past the 5 characters of ARRAY1. That is refused here, so the test moves to `(2:4)`.
- Tests: `pointer_dereferencing`, of the interpreter and of Java.


<a id="ibm-diagrams"></a>

## IBM Enterprise COBOL: Language References and diagrams

The syntax diagrams of the Language References of IBM Enterprise COBOL for z/OS (4.2, 5.2 and 6.1 to 6.4, `reference/ibm/`) are transcribed the same way, into `tests/diagrams/ibm/`, and checked by the test `diagrams_of_ibm`: the versions whose book has a diagram take each of its sentences, and where a syntax is new, the versions before it report it (`before: flagged`).

Transcribed: 298 of 300 (99.3%, 2026-12-18), as the test prints it.

The Language References of 3.1 to 3.4, 4.1 and 5.1.1 are in `reference/ibm/` too, but their diagrams are not transcribed, so the rows of 3.x, 4.1 and 5.1 of the versions table do not rest on them.

### How the diagrams were found

- In these PDFs the diagrams are vector graphics, whose text has the words but not the lines, so they are transcribed from the pages as images.
- The lists (`lists/ibm/`, one per part of the book) name the framed diagrams of 6.4, 300 of them syntax. They were found from the frames in the PDF and are checked against the pages as each part is transcribed.
- The frames first counted 327; 27 of them turned out, against the pages, to be tables in frames (Table 75 of the predefined compilation variables, pp. 720-721; Table 79 of the IBM extensions in Appendix A, pp. 729-743; Table 85 of Appendix I, p. 788), so they are `not-syntax` and the count is 300.
- Each row which is not `syntax` gives its reason, page and table, in the column `why` of its list.

### What is transcribed, by part

- Part 1, the language structure (literals, qualification, subscripts, reference modification and function references).
- Part 2, the structure of source units.
- Part 3, the IDENTIFICATION DIVISION.
- Part 4, the ENVIRONMENT DIVISION. The forms of an assignment-name on p. 142 and the contents of the environment variable of a file on pp. 144-145 are `run-time`, checked against what the run time takes from them, the rule `run.files.variable-contents`. Those of the XML schema of `XML PARSE ... VALIDATING` on p. 132 are `no-rule`, as `VALIDATING` is refused when programs are lowered.
- Part 5, the DATA DIVISION. The tables of PICTURE symbols on p. 208-210 and of p. 250 are `not-syntax`, and the form of an external floating-point picture string on p. 214 is transcribed as its parts.
- Part 6, the PROCEDURE DIVISION. A table on p. 303 which looked like a frame is `not-syntax`.
- Part 7, the intrinsic functions, with the three formats of the arguments of `NUMVAL` and `NUMVAL-F` (pp. 605 and 609): strings at run time, which are checked against the run time as those of Micro Focus (`check:`, kind `run-time`; the sign of `NUMVAL-F` only before the number, the rule `run.numval-f-sign`).
- Part 8, the compiler-directing statements and the compiler directives. The tables of the predefined compilation variables on pp. 720-721 and those of Appendix A, IBM extensions, on pp. 729-743 are `not-syntax`.
- The appendixes: `SOURCE-COMPUTER` with `DEBUGGING MODE` in Appendix D (p. 760). The form of an assignment-name for QSAM files in Appendix G (p. 782) is `run-time`, as on p. 142, and a table of Appendix I (p. 788) is `not-syntax`.

### What changed, by version

The older versions were compared page by page with 6.4 for Parts 2 to 8: what they draw the same is checked from 4.2, what is new is reported by the versions before it, and what they draw otherwise has a spec of its own (`lr318a@4.2-6.2.ebnf` and the like).

- `CONTENT-OF` is taken at 6.4 (Chapter 41, p. 537 of SC27-8713-03), and the versions before each function was added report it.
- `CALL` takes `AS FIXED LENGTH` from 6.3 (p. 318).
- `JSON GENERATE` and `JSON PARSE` take `INDICATING`, `ENCODING` (with an integer or `FROM CODEPAGE`), `IGNORING` and `JSON NULL` at 6.4 only (p. 370-371 and 383-384), and `IGNORING` is `[JSON] NULL FOR {ALL | identifier}`.
- `RETURN` can leave out `AT END` in every version (p. 431, the same in 4.2 and 5.2), so the Koopa stage test which refused `RETURN MY-FILE` now accepts it.
- `THEN` before `REPLACING` of `INITIALIZE` is taken from 6.1, as are `FILLER`, `VALUE` and `DEFAULT` (4.2 and 5.2 draw `REPLACING` alone).
- `CONVERTING` and the WHEN phrases of `SUPPRESS` of `JSON GENERATE` are taken from 6.2 (APARs PH28546 and PH32356, Summary of changes of 6.2), as 6.1 draws neither.
- `SET LENGTH OF` (format 8) is taken from 6.3.
- `LEADING` and `TRAILING` of `COPY` and `REPLACE` are taken from 5.2 (4.2 replaces operands and pseudo-text alone).
- The compiler directives, by the Summaries of changes: `CALLINTERFACE` from 5.2, `INLINE` from 6.1, `DEFINE`, `EVALUATE`, `IF` and their conditions from 6.2, `DATA` from 6.3, `JAVA-CALLABLE` and `JAVA-SHAREABLE` at 6.4; 4.2 has no compiler directives.

Not taken or not reported:

- The drawing of `XML GENERATE` in 6.2 has `CONVERTING phrase-1`, which is not taken: phrase-1 is defined only under `JSON GENERATE` (p. 333 of 6.2), the text of `XML GENERATE` has no `CONVERTING`, and 6.1, 6.3 and 6.4 do not draw it.
- `ENTRY identifier-9` of `SET` (format 6), a user-defined function of 6.4 (p. 445), looks like `identifier-8` to the parser, so the versions before do not report it (`known` lines of lr445a).

### What changed, by part

From Part 5:

- `GROUP-USAGE UTF-8` (p. 198) is taken from 6.3, and `NATIVE` after a usage (p. 237) in every version (4.2 draws it too, p. 242 of SC23-8528-01).
- `DATE FORMAT [IS] date-pattern`, of the millennium language extensions, is taken at 4.2 only (pp. 193 and 196 of SC23-8528-01; 5.2 draws no date-format-clause, p. 187).
- The symbol U of a picture string came with 6.3 (p. 207) but is not reported before it, as the parser does not check the symbols of a picture string (`known` lines of lr207a).
- `RECORD VARYING` takes `TO integer` without `FROM`, or `CHARACTERS` alone, in every version (p. 187).

From Part 4, in every version:

- `IS` can be left out between an environment-name and its mnemonic-name (p. 125).
- `PASSWORD` is in the sequential and relative entries of `FILE-CONTROL` too (pp. 139, 141).
- `ON` can be left out in `RERUN` (p. 154).

From Part 3: p. 114 draws `ENTRY-INTERFACE` and `ENTRY-NAME` of a function definition with comment-entries, as `AUTHOR`, but p. 115 gives them a meaning ("ENTRY-INTERFACE controls the type of generated code for an invocation to this user-defined function or function prototype"). So the grammar takes the values of the prototype there too (`STATIC`, `DYNAMIC`, `DLL`; `COMPAT`, `LONGUPPER`, `LONGMIXED`), and the sentences with comment-entries are `known` lines of lr114a.

From Part 2: p. 84 draws the nested source programs after the four divisions, each optional, so for IBM a nested program can follow a program without a procedure division. Micro Focus draws them inside the procedure division (HRLHLHPDF101), where they stay for the other dialects.

From Part 8: the sequence number before `BASIS`, `DELETE` and `INSERT` is in columns 1 to 6 (pp. 685, 697, 699), the sequence area of fixed format, where it is taken. The test writes free format, which has no sequence area, so those sentences are `known` lines.

From Part 1: the drawings of reference modification and function-identifiers (pp. 75, 77) take any number of arguments, but the grammar checks those of each function, so the sentences with two arguments of `RANDOM`, which takes none or one (p. 621), are `known` lines.

<a id="rm-diagrams"></a>

## RM/COBOL: Language Reference and diagrams

The general formats of the RM/COBOL Language Reference Manual, version 12, second edition (`reference/rm-cobol/rm-cobol-12-language-reference.pdf`), are transcribed into `tests/diagrams/rm/` and checked by the test `diagrams_of_rm` with the dialect `RM`. Transcribed: chapters 1 to 6, the whole book, 335 of 335 rows (100%, 2026-12-18), as the test prints it.

The RM dialect has one version, and the XML statements are not counted, as the other two books of version 12 have no syntax diagram:

- The 12.14 supplement changes no general format. Its one rule fix, RPI 608784, lets ORGANIZATION LINE or BINARY follow RECORD DELIMITER in the file control entry.
- The XML Extensions guide of 12.20 gives its statements as tables of parameters, not as diagrams.

How the diagrams were transcribed:

- The words of the diagrams are text in this PDF, so the blocks were extracted with the underlines of the required words and then checked against the pages as images.
- The lists (`lists/rm/`, one per chapter) have one row per diagram; where a diagram goes on to the next page, the continuation has its own row.
- The figures (source format, LINAGE page layouts, flowcharts of PERFORM VARYING and SEARCH, outlines of performed ranges) have a row of kind not-syntax with the reason, and are not counted.

Grammar fixes from these pages:

- `END-COPY` and `END-REPLACE` in place of the period (pp. 44, 48);
- the directive `>>IMP MARGIN-R` (p. 50);
- the special registers `COUNT`, `COUNT-MAX`, `COUNT-MIN`, `HIGHEST-VALUE`, `INITIAL-VALUE`, `LENGTH`, `LOWEST-VALUE`, `MAX-VALUE`, `MIN-VALUE`, `PROCEDURE-NAME` and `PROGRAM-ID`, with `IN` or `OF` (pp. 14-22, and `ADDRESS IN`, p. 14; `LENGTH IN` also of a literal, p. 17);
- the mnemonic-name clause without `IS` (p. 71);
- the alphabet clause without the word `ALPHABET`, which p. 64 does not underline.

That last form is taken only in the SPECIAL-NAMES paragraph itself, not in a copybook, where a name followed by `IS` and a literal could as well be a statement or a clause of another division. Its type is never a name other than EBCDIC, the one code-name of RM/COBOL (Table 2, p. 11; p. 66), so that a switch-name followed by a mnemonic-name without `IS` (p. 71) is not taken for it.

Further fixes, where the parser had skipped the text:

- in the file control entry `CODE-SET` (p. 80), `SEQUENCE` without `COLLATING` (p. 81) and the devices `SORT`, `SORT-MERGE` and `MERGE` of a sort-merge file (p. 87);
- `VALUE OF LABEL` (p. 107).

The alphabet clause without `ALPHABET` is ACUCOBOL-GT's too (p. 4-6 of its Reference Manual, with the same types).

Grammar fixes from chapters 4 and 5:

- `RECORD VARYING` with `TO` and no `FROM` (p. 105);
- the condition-name value of a relational operator and a literal (pp. 115, 146);
- `SAME AS` with `AS` optional (p. 136), which the grammar had refused for RM without a source;
- `BINARY`, `COMPUTATIONAL-4` and `COMPUTATIONAL-5` with the number of bytes, but not `COMPUTATIONAL` (p. 140);
- the level 78 constant-expression with `NOT` before any operand, `**`, `EXCLUSIVE [OR]`, `SIZE`, `LENGTH` of a literal, `DATE-COMPILED` and parentheses (p. 149);
- the screen clauses `BACKGROUND` and `FOREGROUND` with a color name (pp. 168, 172; the words are context-sensitive keywords there, Table 37, p. 450, so not a screen name), `BLANK REMAINDER` (p. 169), `COLUMN` and `LINE` without a number (pp. 170, 173) and `NO HIGHLIGHT` (p. 173);
- `JUSTIFIED [RIGHT]` in a reference modification (p. 182);
- `GIVING` or `RETURNING` before `USING` in the Procedure Division header (p. 189);
- the USE statement with one or more of the file names, `INPUT`, `OUTPUT`, `I-O` and `EXTEND` (p. 198).

Grammar fixes from chapter 6:

- `THEN` between imperative statements (p. 251);
- `ACCEPT ... FROM EXCEPTION` without `STATUS` (p. 252);
- in ACCEPT and DISPLAY of terminal I-O, `WITH` before the position phrases and `MODE IS BLOCK`, the phrases in any order, and in ACCEPT more than one item each with its phrases (pp. 255, 264, 265, 303, 308, 309);
- CALL with `GIVING` or `RETURNING` before `USING` (p. 279);
- DISABLE and ENABLE with the KEY phrase and the mode optional, and `TERMINAL` alone (pp. 298, 318);
- `ENTER` with any language name (p. 321);
- INITIALIZE with more than one category before `TO VALUE` (p. 333);
- `FIRST` in INSPECT TALLYING (p. 337);
- `OPEN EXCLUSIVE` (p. 358);
- READ with `INTO` after the LOCK phrase (p. 379);
- RECEIVE with `DATA` without `WITH` (p. 387);
- RETURN without `AT END` (p. 391);
- SEND with a literal after `FROM` (p. 401);
- SET of index-names and pointers with more than one group (pp. 405, 406);
- `START ... KEY IS FIRST` or `LAST` (p. 416);
- `STOP` with an identifier (p. 424);
- WRITE `BEFORE` or `AFTER` `TO LINE` with `ON NEXT PAGE` (pp. 436, 439).

A PERFORM with neither a procedure-name nor an imperative statement is refused, as p. 365 requires one of them; the specs say so with `known:`.

<a id="hitachi-diagrams"></a>

## Hitachi COBOL2002: 拡張仕様編 and diagrams

The formats of "COBOL2002 言語 拡張仕様編" 04-70 (`reference/hitachi/3021-3-605-60.pdf`) are transcribed into `tests/diagrams/hitachi/` and checked by the test `diagrams_of_hitachi` with the dialect `HITACHI`. Transcribed: chapters 1 to 25, 348 of 348 (100%, 2026-12-18), as the test prints it.

- The earlier editions (3021-3-605-50, 605-40 and 3020-3-D45-Q0) were read where a page was in doubt.
- The book gives the extensions only. The standard formats are in "COBOL2002 言語 標準仕様編", which is issued on CD-ROM alone and which we do not have; the lists mark them as missing and they are not counted.
- The ids follow the images of each page as `pdfimages` gives them. The formats set as boxed text, not as images (chapters 9 and 22), were found by comparing the headings 形式 and 一般形式 with the images, page by page.
- A word drawn without an underline is optional, as the notation of the book says, except where that cannot be meant: `TO` of SET, `FROM` of ACCEPT, `SELECT`, `SYSCSV` and `OR` of a relational operator.
- 99 rows are examples, figures and tables (not-syntax), 5 are formats of 標準仕様編 (missing), and chapters 21 and 23 have no format of their own.

Grammar fixes from these pages, all for `HITACHI` alone:

- the function names without `IS` (`ARGUMENT-NUMBER`, `ARGUMENT-VALUE`, `ENVIRONMENT-NAME` and `ENVIRONMENT-VALUE`, p. 190; `COMMAND-LINE`, p. 193; `SYSCSV`, p. 334; `CDECL`, `STDCALL` and `PASCAL`, p. 487);
- `literal [IS] mnemonic-name`, the character of a report's CODE clause (p. 122);
- `DYNAMIC LENGTH STRUCTURE` (p. 433);
- in the file control entry `FOR` in ALTERNATE RECORD KEY (p. 71) and `PASSWORD` (p. 490);
- START with `FIRST` or `LAST` (p. 80);
- `RECORD VARYING` with `TO` and no `FROM` (p. 56);
- `VALUE` without `OF` in the file description (p. 382);
- `NATIVE AREA` as a clause of the communication description (p. 141);
- `COLUMN` and `LINE` alone and `PROMPT` in a screen (pp. 215, 219, 222);
- more than one category in one phrase of INITIALIZE (p. 48);
- `USING` with an editing string and `WITH` optional in CANCEL MESSAGE (pp. 282, 286);
- the words of the CHARACTER TYPE clause without the clause name, `FREE`, `SHORT` and `SHORT-1` taken as comments (pp. 301-302);
- the data name left out before `ADDRESSED [BY]` (p. 309);
- `NULLIFY CURRENT OWNER` or `MEMBER` with `OF` optional (p. 369);
- the database conditions `CURRENT ... [IS] [NOT] ALSO CURRENT ...`, `CURRENT ... [IS] [NOT] NULL` and `set-view CONTAINS CURRENT ...` (pp. 372-373).

What the grammar keeps on purpose, with `known:` in the specs:

- START with `OR` of a relational operator required, though p. 80 does not underline it, as the relational operators are those of 標準仕様編 and ISO underlines `OR`;
- the list of the SQL `IN` predicate in parentheses (p. 165);
- a PERFORM with neither a procedure name nor an imperative statement is refused (p. 460, remark (a)).

<a id="acucobol-diagrams"></a>

## ACUCOBOL-GT: Reference Manual and diagrams

The formats of the ACUCOBOL-GT 8.1.3 Reference Manual (`reference/acucobol/acucobol-gt-8.1.3-reference-manual.pdf`) are transcribed the same way, into `tests/diagrams/acucobol/`, and checked by the test `diagrams_of_acucobol`, with the dialect `ACU` in strict mode. Transcribed: 275 of 275 (100%, 2026-12-18).

The denominator is 275:

- each "General Format" and "Format N" heading of chapters 2 to 6;
- the formats which the text draws without a heading (floating-point and hexadecimal literals, pp. 2-5 and 2-6; `$END` and `$ELSE`, pp. 2-30 and 2-31; the program, p. 2-34; the conditions, pp. 6-8 to 6-15; the object expression, p. 6-49; `SORT` of a table, p. 6-344);
- the phrases of 6.4.9.

The lists in `lists/acucobol/` have one file a chapter (chapter 6 in three), and all 275 rows are `syntax`. Underlined words are required and other upper-case words optional; this is read from the page images, as the text of the PDF does not have the lines.

Versions: the formats are transcribed from one version of the manual, and the dialect `ACU` has no versions, so nothing is reported by version. The Reference Manuals of 9.2.5, 10.0, 10.0.1 and 10.2 are in `reference/acucobol/` too, but are not yet compared with these formats; until then each row stands for 8.1.3 to 10.2 by the release notes:

- The release notes of extend 9.0 to 10.2 change none of its formats, so each row is of 8.1.3 to 10.2.
- They add syntax which the manual has no format of: `DISPLAY ... UPON ENVIRONMENT-VALUE` (9.0, ECN-3984), `$` in place of `FUNCTION` (10.2, ECN-4489), and the functions `TRIM`, `COUNT-LEADING` and `COUNT-TRAILING` (10.2, ECN-4490). The grammar has the first for `ACU`, not yet the second.
- There are no release notes of 11.0 here, only its Appendix F.

### What the specs take

210 specs pass in full. Of the 4250 sentences, 2777 are taken (65.3%); each of the other 1473 is a `known:` line which names what the grammar lacks, with its page. Most of them are the graphical statements and phrases (`MODIFY`, `INQUIRE`, `DESTROY`, `CREATE`, the windows and controls of `DISPLAY` and `ACCEPT`, the controls of the screen section, `USAGE HANDLE OF`); the smaller gaps are these:

- `RECORD-POSITION OF` (p. 5-19) and `IS SPECIAL-NAMES` (p. 5-45);
- the `PROCEDURE` phrase and `POSITION` of a screen entry (pp. 5-115, 5-117);
- `DEFAULT`, `SAME`, `NUMERIC-FILL`, `CONTROL KEY`, `ALLOWING MESSAGES`, `UNTIL`, `FROM CONFIGURATION` and `FREE` of `ACCEPT` (pp. 6-32, 6-64 to 6-71);
- `NO` without `ADVANCING`, `OUTPUT LEFT` without `JUSTIFIED`, `SCROLL` without `UP` (pp. 6-44, 6-45, 6-51);
- `ADD TABLE` and `SUBTRACT TABLE` (pp. 6-105, 6-361), the HP COBOL parameters of `CALL` (p. 6-110) and `CLOSE WINDOW` (p. 6-121);
- the phrases of `READ` and of `WAIT` in any order (pp. 6-300, 6-382);
- `$` in place of `FUNCTION` (ECN-4489 of 10.2), which has no diagram.

Two sentences pass only because a word is taken for a data name: `SET H1 TO HANDLE OF PB1` and `SUBTRACT TABLE E1 FROM E2`. They are to be checked again when the grammar has these rules.

Two drawings disagree with their rules, and the specs follow the rules:

- `ALSO` of `EVALUATE` is not underlined (p. 6-221), but the subjects and objects are counted by it (syntax rules 5, 6 and 8, p. 6-222).
- `TALLYING` of `INSPECT` repeats in the drawing (p. 6-246), but is one phrase in syntax rule 6 (p. 6-246) and general rule 8 (p. 6-248).

Changed by it:

- `COPY RESOURCE` (format 2, p. 2-15), which adds nothing to the program text;
- `INDEXED` after `COPY`, which is ignored (general rule 3, p. 2-17);
- the paragraphs of the identification division without `PROGRAM-ID` (p. 3-2);
- `ACTUAL KEY` (format 2, p. 4-24), parsed but not run.

Added for `ACU`, each with its page in the grammar:

- `RECORD VARYING ... TO` without `FROM`;
- `CANCEL ALL` and `CANCEL SORT`;
- `CHAIN ... ON EXCEPTION`;
- `CALL` and `PERFORM` `IN THREAD` and with `HANDLE`;
- `LOCK THREAD`, `STOP THREAD` and `WAIT` for a thread;
- `UNLOCK ... ALL`;
- `ROLLBACK TRANSACTION`;
- `USE` formats 2, 3 and 6;
- `READ BACKWARD` and `ALLOWING UPDATERS`;
- `WRITE ... NO CONTROL`;
- `UPON COMMAND-LINE`, `ENVIRONMENT-NAME` and `ENVIRONMENT-VALUE`;
- `SET` formats 5, 6, 10 and 13;
- `EXIT PROGRAM` and `GOBACK` with a value alone;
- `KEY AREA` of `MERGE` and `SORT`, and `MERGE` of one file;
- `= cond-obj` of `EVALUATE`;
- `ASSIGN TO SORT`, `WITH COMPRESSION`, `COMPRESSION CONTROL`, `SEQUENCE` without `COLLATING`, `RECORD DELIMITER` without a name, `ACCESS RANDOM KEY` without `RELATIVE`, `LOCK ON RECORD WITH ROLLBACK` and `APPLY LOCK-HOLDING` and `PRINT-CONTROL` (pp. 4-24 to 4-34);
- `VALUE OF LABEL`, which is ignored, as the manual says (p. 5-30).

What of these the interpreter does not run it refuses (`statements_of_acucobol_which_are_not_run` in crates/cobaltite-interp/tests/programs.rs).

With `USE ... OBJECT` (p. 6-374) the parser repeated a declarative section of nothing without end, in every dialect: a declarative section without its header now needs its whole `USE` sentence, and a repetition which takes nothing stops (`declaratives_with_a_use_which_does_not_parse` in tests/issues.rs).
