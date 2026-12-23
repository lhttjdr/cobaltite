# Notes on the versions table

English · [简体中文](zh/compatibility-notes.md) · [日本語](ja/compatibility-notes.md)

The reasoning and sources behind single cells of the versions tables, note by note, each reachable by its note number.

Related: [compatibility](compatibility.md) · [evidence](evidence.md) · [dialect-versions](dialect-versions.md) · [all docs](README.md)

The details behind the notes of the tables in [compatibility.md](compatibility.md#dialects-and-versions), moved here to keep those notes short.

<a id="note-2"></a>

## Note 2: levels and versions of Micro Focus

The numbers are the levels of the directive `MFLEVEL` (`LANGLEVEL` since 11.0): 10 is COBOL 3.2, 11 Net
Express 3.0, 12 Net Express 4.0 to 5.1 and Server Express 4.0 to 5.1, 13 to 18 Net Express 5.1 WrapPack 2
to Visual COBOL and Enterprise Developer 2.2 Update 2, 19 their 3.0 and 4.0, 20 5.0, 21 6.0 and 7.0, 22 8.0
and 9.0, 23 10.0 and 24 11.0 (HRCDRHCDIR4E of 2.2 Update 2 and 11.0). Server Express 2.0 and 2.2 SP1 and Net
Express 3.1 are of level 11, the highest of their tables of reserved words. Each product with a table of
its own is a version (`MF:NE4.0`), and a level with products stands for the latest of them (`MF:12` is
`MF:NE5.1`); a level without one, as `MF:5`, takes the table of the nearest product. All are in
[dialect-versions.md](dialect-versions.md). 12.0 adds no level (Cumulative Changes 12.0).

<a id="micro-focus-diagrams"></a>

## Micro Focus: Language References and diagrams

For Micro Focus, the grammar follows the Language References which are here (see the last column) where they were read: the 586 boxes of dialects, with their icons, and the rules which the grammar cites. For 3.0 to 11.0 every diagram is compared with the grammar (below), so their syntax is after the manual; before 3.0 it stays "in part". Why the cells of these rows are ◐, the notes ⁴ to ⁶ tell.

For 3.0 to 11.0 no book is missing: the whole Language Reference in Japanese is here. 12.0 has its Language Reference in English (`visual-cobol-12.0-en`, 935 topics).

The Language References before 3.0, checked on 2026-12-19. In all of them the syntax diagrams are GIF images or scans, not text as in 3.0 on; none is transcribed into specifications yet:

- `MF:1`: LEVEL II COBOL, the Language Reference in two scans (`level-ii-cobol/`: February 1984, May 1985). The OCR text of the diagrams is garbled.
- `MF:2` to `MF:9`: no Language Reference here, nor found in the archives searched (see the README of `reference/`). Only the reserved words of levels 1 to 10, from the HP MPE/iX 5.0 reprint of COBOL for UNIX (`cobol-for-unix-hp-mpeix-5.0/`, a few pages).
- `MF:OC4.1` (level 10): `object-cobol-4.1/` has the chapters of the Language Reference (37 pages), with 210 of the 520 diagram images; `object-cobol-developer-suite-4.1.40/` 27 pages and 134 of 521 images; `object-cobol-4.1.20-unix/` 18 pages and 1 of 315; `object-cobol-developer-suite-4.2/` 7 pages.
- `MF:NE3.0`, `MF:NE3.1`, `MF:SX2.0`, `MF:SX2.2` (level 11): `net-express-3.0/` 27 pages and none of the 525 images; `net-express-3.1/` 28 pages and 50 of 389; `server-express-2.0/` 28 pages and 68 of 390; `server-express-2.2-sp1/` 27 pages and none of the 389; `server-express-2.2-ja/` the whole Language Reference (118 pages, 544 pictures).
- `MF:NE4.0`, `MF:NE5.0`, `MF:NE5.1`, `MF:SX4.0SP1`, `MF:SX4.0SP2`, `MF:SX5.0` (level 12): `net-express-4.0/` 26 pages and 3 of 378 images; `net-express-5.0/` 418 pages, the images not here; `net-express-5.0-ja/lrpubb.pdf` (Japanese, 222 pages); `net-express-5.1-wp1/` the whole Language Reference (832 pages, the images as links to Rocket's site); `server-express-4.0-sp1/` the whole Language Reference (395 pages) with the diagram images its pages refer to; `server-express-4.0-sp1-ja/` the whole one in Japanese (119 pages, 432 pictures, 9 missing); `server-express-4.0-sp2/` in English and in Japanese (`classic/lr…`); `server-express-5.0/` 406 pages and 3 of 454 images; `server-express-5.0-ja/` and `server-express-5.1-ja/` the whole ones in Japanese (287 pages and 512 pictures each); `server-express-5.1-wp2/` the whole Language Reference (832 pages, the images as links).
- `MF:SX1.0` (its level no manual here names): `server-express-1.0/` 22 pages of the Language Reference and none of its 340 images. Server Express 2.0.11 SP1: 27 pages and 112 of 389 images.
- `MF:13` to `MF:15`: no Language Reference here, nor found in the archives searched.
- `MF:2.1`, `MF:2.2`, `MF:2.2U1`, `MF:2.2U2`, `MF:2.3` (levels 16 to 18): the whole Language Reference in Japanese (436, 436, 428, 425 and 425 pages), and Enterprise Developer 2.1 in English (886 files). Of the 592 specifications of diagrams of 3.0, 267 have in all five the same image bytes as 3.0, 16 another image, and the rest are on pages which 2.x does not have or images which it names but are not here.

So the Syntax cells before 3.0 stay ◐ "in part", and strict mode stays ◐ for them: the diagrams of `diagrams_of_micro_focus` begin at 3.0. Adding a version before 3.0 needs each of its diagrams in a specification, with `before:` for the diagrams which it does not have; none is transcribed yet.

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
- 12.0: 654 of 654 with the images of `lists/b12.tsv` (2026-12-20); every syntax image of its pages has a specification with 12.0 ([note 4](#micro-focus-12)).
- The diagrams which only Visual COBOL and Enterprise Developer 3.0 to 10.0 have (their list is `lists/old.tsv`, 338 which are syntax) are transcribed too, with the versions of each, so that the specifications give the syntax of each level: 338 of 338 (100%, 2026-12-17), as the test prints it. Five of them are `run-time`, as the same diagrams of 11.0: the arguments of `NUMVAL` and `NUMVAL-C` of 3.0 and 4.0 (lrpdf735, lrpdf736, lrpdf738, lrpdf739), the same as those of 11.0, and the item of the `CONTROL` clause (lrpdf510), which has fewer words than that of 5.0 on and the colours as integers.
- The 442 diagrams of the first count are compared.

### What each part of 11.0 changed

**The data division**, the screen section included, 77 diagrams, transcribed in full (2026-12-17; the specs are in [mf/](../crates/cobaltite-parser/tests/diagrams/mf/), and the test `diagrams_of_micro_focus` passes them all). Changed by it:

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
- `FLAG` tells the formats of `SET` which only the usages of the names tell apart by the usages of the data division: a pointer, format 3 VSC2 with `TO` and format 5 ISO2002 MF with `UP` or `DOWN`; a procedure pointer, format 8 MF; an object reference, format 9 ISO2002 MF; the pointers of events, monitors, mutexes and semaphores, formats 10 to 17 MF; a condition value, format 20 NET JVM; and `START` with one name which is a data item and no file is format 3, of a thread, MF (HRLHLHPDFC45IMG). Format 21, of a data item of .NET, no usage tells from format 6 (todo.md). Pages without icons which draw the same syntax (GUID-EB68BB01 of the JVM COBOL reference, HRLHLHCLAN35IMG and HRLHLHCLAN36IMG of identifiers) have known lines where FLAG follows the boxes of HRLHLHPDFC03.
- `FLAG` now reports `GIVING` and `RETURNING` of `STOP RUN`, format 2, boxed MF (HRLHLHPDFC20IMG), and `STOP ITERATOR`, NET JVM (GUID-BA83AAC3).
- In `STRING`, a last group without `DELIMITED` is refused before level 20, as lrpdfc21 of 3.0 and 4.0 draws `DELIMITED` in every group (HRLHLHPDFC07 of 5.0 on boxes the group ANS85 ISO2002 MF).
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
- HRLHLHCOMP0D to HRLHLHCOMP0I: `BASIS`, `DELETE`, `INSERT`, `-INC` and `++INCLUDE` need `PREPROCESS(BASIS)`, `LIBRARIAN` or `PANVALET` (HRLHLHCOMP0C, HRCDRHCDIRB7), with which they are taken (`(with …)`); `-INC` and `++INCLUDE` include their files, the BASIS mechanism is refused (compatibility.md, `LIBRARIAN` and `PANVALET`).

**The concepts of the language (part 1) and the additional topics of part 3** (the report writer, debugging, segmentation, the double-byte characters, the extensions of object-oriented COBOL and of XML, and the other dialects), 77 diagrams, done and transcribed as specs, all 77 (2026-12-17). Changed by them:

- an arithmetic expression as a subscript after a qualifier, which only a name without one could have, reported as that one is for ANS85, COBOL370, OS390 and ENTCOBOL (HRLHLHCLANU045F002, HRLHLHCLAN26IMG);
- `OMITTED` as an argument of an inline method invocation (HRLHLHCLAN33IMG);
- `ADDRESS OF PROGRAM` for Micro Focus, without `PROCEDURE` and `FUNCTION`, which that page does not have (HRLHLHCLAN36IMG);
- a segment number in the header of a declarative section, and at least one operand of `USE FOR DEBUGGING` (HRLHLHDEBU04IMG, HRLHLHPDF601IMG);
- the division header before `CLASS-OBJECT` (HRLHLHOOXT05IMG);
- `INVOKED` needed and `AS` not, also after `OR` (HRLHLHOOXT08IMG; the grammar had it the other way round), where a signature with `FUNCTION` defines no statement;
- `USAGE` left out before `DISPLAY` in a report group, and `SEPARATE` needed by `SIGN` there (HRLHLHRWRI21IMG, HRLHLHRWRI0Y);
- FLAG reports the object-oriented syntax of Micro Focus for the dialects without `MF` (the class control paragraph, `OBJECT SECTION` in a class, `WITH DATA`, `EXTERNAL` and `EXTEND` of `CLASS-ID`, `CLASS-OBJECT`, methods inside the class body, a literal as a method name, the inline invocation; HRLHLHOOXT01IMG to 09IMG), and `IDENTIFIED BY`, `MF` (HRLHLHXMLS04IMG);
- the literals `N` and `NX`, `ISO2002` `MF`, `U` and `UX`, `ENTCOBOL` `MF`, and `N` of the double-byte characters, `VSC2` `MF` (HRLHLHCLAN31IMG, HRLHLHCLAN32IMG, GUID-384CA591, GUID-9CE96DF9, HRLHLHDBCS01IMG);
- `DISPLAY-1`, `VSC2` `MF`, and `NCHAR` and `JAPANESE`, `MF` (HRLHLHDBCS02IMG, HRLHLHEDBC01IMG);
- a relative subscript of a data name, `ANS85`, now reported for ANS74, while that of an index name is of the standard of 1974 and is not; `(DN2 + DN3)` is an arithmetic expression, not a relative subscript (GUID-651DDF89);
- `READY TRACE` and `RESET TRACE`, which the directives read before the program, are reported by FLAG of the dialects without the icons `OSVS` and `VSC2` of their pages (HRLHLHDEBU08, HRLHLHDEBU09), as the other compiler-directing statements are.

The boxes of the file description of the report writer and of `CODE` (HRLHLHRWRI01IMG, HRLHLHRWRI05IMG) can be read when enlarged three times, and match the grammar. The 12 formats of RM/COBOL and BS2000 set the refused dialect, and known lines pin what happens now: the sentences which no level of Micro Focus takes are refused, and FLAG reports the others, as their pages have no icons and the syntax is for the dialect alone (HRLHLHDRMF01, HRLHLHDSNI01). A text name qualified by a library name (HRLHLHCLAN22IMG) has the icons `MF` and `XOPEN` under its format, but the page of `COPY` draws it outside any box (HRLHLHCOMP02IMG), which FLAG follows; known lines pin the disagreement.

Not changed:

- `ZEROS` of `BLANK WHEN` in a report group has `OSVS` and `MF` but not `VSC2`, and no dialect of FLAG with `VSC2` has the report writer.
- The formats of RM/COBOL and BS2000 are those of `DIALECT"RM"` and `DIALECT"BS2000"`, which are refused.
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
- `SHARING WITH READ ONLY` (`lrpdf206` to `209` of 3.0; at level 19 only, as 4.0 does not have it).
- The header of the working-storage section left out where it comes first after `DATA DIVISION`, at levels 20 and 21 (GUID-CDE1F36E of 5.0 to 7.0 boxes its brackets MF, as those of `DATA DIVISION` and `FILE SECTION`). Without the header of the division a wrong entry would start another data division, so not there.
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
- no literal after `FROM` in `RELEASE` and `REWRITE` (lrpdfb11, lrpdfc40, lrpdfc02, lrpdfc03);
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

From Enterprise Developer 9.0, which 10.0 left out: `PERFORM VARYING AUTO`, `THROUGH` a literal, `VARYING ... UNTIL EXIT`, `USING` with more declarations or `AUTO` (GUID-0A827FF0), `BY REFERENCE`, `VALUE` or `CONTENT` in a section called as a function (GUID-507DB86F), and parameterized sections as a whole (GUID-5F718DAC, GUID-7241BE36 and GUID-B798A606 of 9.0, which have no page in 10.0). The English pages of 11.0 and 12.0 draw them again (GUID-4FAFD785, GUID-1C3D56C7, GUID-B01D26E1, GUID-BDFEB990), level 24, so only level 23, 10.0, reports them (the marks `MF<23 MF>=24` and `MF=23`); tests: `micro_focus_by_the_jvm_cobol_reference`, `by_value_is_no_subscript`.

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
- the constants `__unix`, `__windows`, `__dotnet`, `__jvm` and `__native` of 9.0, which are names in `$IF` (that the preprocessor does not define them is in todo.md).

Intrinsic functions by the same lists:

- from level 18 (2.2 Update 2, p. 84): `ULENGTH`, `UPOS`, `USUBSTR`, `USUPPLEMENTARY`, `UVALID` and `UWIDTH`;
- from level 21 (6.0, p. 50): `BIT-OF`, `BIT-TO-CHAR`, `BYTE-LENGTH`, `HEX-OF`, `HEX-TO-CHAR`, `NUMVAL-F`, `TEST-NUMVAL`, `TEST-NUMVAL-C`, `TEST-NUMVAL-F` and `TRIM`, and so `TEST-DATE-YYYYMMDD` and `TEST-DAY-YYYYDDD` (7.0, p. 45);
- from level 22 (8.0, p. 41): `COMBINED-DATETIME`, `FORMATTED-CURRENT-DATE`, `FORMATTED-DATE`, `FORMATTED-DATETIME`, `FORMATTED-TIME`, `INTEGER-OF-FORMATTED-DATE`, `SECONDS-PAST-MIDNIGHT`, `SECONDS-FROM-FORMATTED-TIME`, `TEST-FORMATTED-DATETIME` and `UUID4`.

Test: `micro_focus_by_the_list_of_changes`.

Managed COBOL by level:

- From level 12: `ENUM-ID`, `DELEGATE-ID`, `VALUETYPE-ID`, `PROPERTY-ID`, the modifier `STATIC` and `TRY`, as the reserved words table of Net Express 5.0 and Server Express 5.0 (lhares01) has these words with the directive `NET` and no earlier table has them. That is a table of words, not a diagram, and the products of level 12 before 5.0 (Net Express 4.0) cannot be told apart. The lists of changes date these to 2010 R4 only for JVM COBOL (p. 103).
- From level 16: `SHARING PARENT`, `EXTENSION`, also with `STATIC` in the header of a method (GUID-77E5950C of 3.0 and 4.0, whose `lrpdf109` is the native header), the `SYNC` statement (the `SYNC` of the tables of words before it is the clause) and `CALL ... GIVING` before `USING` (2010 R4, pp. 103 and 104); `DECLARE`, `GETTER`, `SETTER` and `INDEXER-ID` (2.0, p. 101); `ATTACH`, `DETACH`, `RUN` of a delegate and delegates combined with `+` and `-` (2.2, p. 92; the list says that some of its features of delegates and events were in earlier versions without naming them, and no earlier page here has them).
- From level 18: `ATTRIBUTE-ID` (2.3, p. 81) and `VOLATILE` (2.3 Update 1, p. 75).

Test: `micro_focus_managed_by_level`.

From level 22: `::` qualification (9.0, p. 37; Cumulative Changes 10.0, p. 22), format 5 of HRLHLHCLANU045F001 of 9.0, `data-name-2 :: data-name-1`, the outermost name first, read as `data-name-1 OF data-name-2`. The Japanese pages of 10.0 and 11.0 no longer draw this format, but it stays from 22 on, as no list of changes removes it and the release notes of 10.0 still name `::` (test `qualification_with_colons`).

From level 23: `::` qualification with subscripts, each name with its own, given from the highest name down, so `x0(2)::x1(2)` is `x1(2, 2)` (format 5 of Qualification, MINrWe_o30Xc_kMAiR6GUg of the English pages of 10.0, and of Uniqueness of Reference, rdKjEpNx2UUJISRjn3bDAA of 12.0; format 5 of 9.0, GUID-CC7AE3C9, has none).

- The parser reads these words as the access of members of managed COBOL; the analysis resolves them when the first name is an item which is no object reference and no pointer, and the last an item in it.
- A subscript needs an OCCURS on its name or on an item it is in (General Rules for Format 5).
- The analysis reports them before level 23, and with `FLAG` of any dialect but MF, as the page boxes format 5 ROCKET only.
- Tests: `qualification_with_colons_and_subscripts`, of the interpreter and of Java.

From level 23: pointer dereferencing (10.0, p. 32), executed by the interpreter and by Java. It is the storage of the TYPEDEF of the pointer at its address (Pointer Dereferencing, la9sNSuv1cVrJ577_SFSKA of the English pages of 10.0, WoWFAJ7zUmUivFsBpzWUHQ of 11.0, 6fVuN8Enwj7ZJXsKAYELdw of 12.0; Pointer Examples, SxqxYvQ3NfNo9YB4zwNvCw of 10.0, qqNOPpe~Z704NBM_GMmKGw of 12.0). The 10.0 pages turned up on docs.rocketsoftware.com under new IDs ([evidence.md](evidence.md#mf-pointer-dereferencing)).

- A typed pointer: `USAGE POINTER [TO] typedef-name-1`, `TO` not underlined (USAGE, orn0QZ4XgkL2ETAB_kfGIw of 10.0); 11.0 and 12.0 box `TO` ROCKET (GUID-2A637728).
- Format 1, `pointer-1 [AS typedef-name-1] :: {typedef-name-1 | typedef-component-1 | DATA}`, with subscripts and a reference modification after the component, as `p1::array1(2)(2:1)`. `pointer-1 :: name` has the words of qualification format 5 or of managed COBOL; the analysis tells the pointer.
- Format 2, `{DATA | typedef-name-2 | typedef-component-2} AT pointer-2 [AS typedef-name-3]`. In DISPLAY and ACCEPT a name before `AT` is parsed as a position on the screen; the analysis takes it as dereferencing when the name after `AT` is a pointer (`display array1(2) at p1` of the examples).
- Coercion with `AS` after a pointer or `ADDRESS OF`, as in SET. Without it the TYPEDEFs in SET must match, unless one is of PIC X.
- An untyped pointer takes only `DATA` with a reference modification. Its bytes have no TYPEDEF, so the analysis refuses it.
- The analysis reports what the parser cannot tell before level 23, and with `FLAG` of any dialect but MF (boxed MF).
- A dereference in the condition of PERFORM is refused: the condition is tested again after the pointer may have changed. Java has one area for each TYPEDEF, so it refuses one statement with two pointers to the same TYPEDEF.
- The first program of Pointer Examples moves `"abcde"` to `n1::array1(2)(2:5)`, past the 5 characters of ARRAY1. That is refused here, so the test moves to `(2:4)`.
- Tests: `pointer_dereferencing`, of the interpreter and of Java.


<a id="ibm-diagrams"></a>

## IBM Enterprise COBOL: Language References and diagrams

The syntax diagrams of the Language References of IBM Enterprise COBOL for z/OS (4.2, 5.2 and 6.1 to 6.4, `reference/ibm/`) are transcribed the same way, into `tests/diagrams/ibm/`, and checked by the test `diagrams_of_ibm`: the versions whose book has a diagram take each of its sentences, and where a syntax is new, the versions before it report it (`before: flagged`).

Transcribed: 298 of 300 (99.3%, 2026-12-18), as the test prints it.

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

Versions: we have one version of the manual, and the dialect `ACU` has no versions, so nothing is reported by version.

- The release notes of extend 9.0 to 10.2 change none of its formats, so each row is of 8.1.3 to 10.2.
- They add syntax which the manual has no format of: `DISPLAY ... UPON ENVIRONMENT-VALUE` (9.0, ECN-3984), `$` in place of `FUNCTION` (10.2, ECN-4489), and the functions `TRIM`, `COUNT-LEADING` and `COUNT-TRAILING` (10.2, ECN-4490). The grammar has the first for `ACU`, not yet the second (todo.md).
- There are no release notes of 11.0 here, only its Appendix F.

### What the specs take

210 specs pass in full. Of the 4250 sentences, 2777 are taken (65.3%); each of the other 1473 is a `known:` line which names what the grammar lacks, with its page. Most of them are the graphical statements and phrases (`MODIFY`, `INQUIRE`, `DESTROY`, `CREATE`, the windows and controls of `DISPLAY` and `ACCEPT`, the controls of the screen section, `USAGE HANDLE OF`); the smaller gaps are listed in todo.md.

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

<a id="note-4"></a>

## Note 4: strict mode by level of Micro Focus

Strict mode goes by each level of 3.0 to 11.0 (levels 19 to 24). A level changes the reserved words, and syntax which needs a word is only there where the word is reserved (HRLHLHNOTN); the marks of the grammar with a level (`MF<20`, `MF>=21` and the like) do the rest.

The tests of the diagrams check it (`diagrams_of_micro_focus` in `crates/cobaltite-parser/tests/diagrams.rs`):

- Each specification gives the versions whose image has the diagram, and their levels must take each sentence; the levels of the other versions of the diagram must report what those cannot make.
- A diagram which 3.0 does not have says with `before:` whether the levels before its first version report its syntax, which came with that version by the lists of changes (Cumulative Changes 12.0, and that of Visual COBOL for Visual Studio 10.0), or take it, as another page or an older image has it. The test fails on one without `before:` (67 of 67 have it).
- A level does not tell its versions apart (3.0 and 4.0 are 19, 8.0 and 9.0 are 22), nor managed from native code: where their pages differ, the level takes what either has, and the `known:` lines of the specifications name each such sentence with its pages.

Other cases:

- Qualification with `::` (9.0) is reported by the analysis, not by the parser (`qualification_with_colons` in `crates/cobaltite-interp/tests/micro_focus.rs`).
- What 10.0 left out of 9.0 (`PERFORM VARYING AUTO` and the others named [above](#micro-focus-diagrams), and parameterized sections) is reported at level 23 alone (`MF:10.0`), by the marks `MF<23 MF>=24` and `MF=23` of the grammar (`=` marks one level): the English pages of 11.0 and 12.0, level 24, draw it again.
- Before 3.0 the Language References are here in part, and their diagrams are images only ([above](#micro-focus-diagrams)): the levels before 19 go by the reserved words, the lists of changes (below) and the marks of the grammar, and strict mode stays ◐ for them. From 3.0 on each level is measured, and none is ✔ yet: note 4 of the [version table](compatibility.md) gives what each level reports, its sourced exceptions and its gaps.
- Enterprise Developer 2.1 to 2.3 (levels 16 to 18) are partial versions of the book of diagrams, checked in part (below).
- For all levels: `FLAG"BS2000"`, `"MVS"` and `"SAA"` with `FLAGAS"S"` or `"E"` are refused, as no icon stands for them, and `FLAGCD` is refused.

<a id="micro-focus-2x"></a>

### Enterprise Developer 2.1 to 2.3, in part

Enterprise Developer 2.1, 2.2, 2.2 Update 1, 2.2 Update 2 and 2.3 (levels 16, 16, 17, 18 and 18) are in the book of diagrams as partial versions (`partial` of `MICRO_FOCUS` in `crates/cobaltite-parser/tests/diagrams.rs`). Their Strict and Syntax cells stay ◐.

- A spec names one of them where the picture of that version (`reference/micro-focus/enterprise-developer-<v>-ja`) draws the syntax of the image of 3.0 which it transcribes. That is so for 547 of the 677 families in 2.1 and 2.2, 558 in 2.2 Update 1, 564 in 2.2 Update 2 and 571 in 2.3, specs `@2.1-…` included (2026-12-22); the test prints these counts.
  - Most of these pictures have the same bytes as the image of 3.0, also where the page of 2.x has another name (`lrpdfb13.gif` of `PERFORM` is on `HRLHLHPDFB01` in 2.x, on GUID-FF194F09 in 3.0).
  - The others are drawn again in Japanese (`atrwri01.gif` of the report writer for `HRLHLHRWRI01IMG`, `lrpdf216.gif` of the repository paragraph for its nine specs). They were read one by one against the spec; a `#` line of the spec names the picture.
  - The pages of 2.1 and 2.2 link to `Lrpdf616.gif` to `Lrpdf623.gif`, the table of relational operators, which the first download lacked; the site serves them as `lrpdf…`, with the bytes of the images of 3.0 (reference/README.md).
- Their levels must take each sentence of those specs, and report what a later version draws beyond them.
- A `known:` line at level 19, the level of 3.0, holds for these levels too, as the syntax is the same (1306 checks).
- `by_level` and `before:` start at 2.1 (2026-12-22, T0102): each family which 2.x lacks says `before:`, and its value is checked at the levels of 2.1 to 2.3 as well. `before: accepted from <version>` names the version with which the syntax came: `NAME`, `TYPE` and `SUPPRESS` of XML GENERATE from 2.2 Update 2 (GUID-117DEEB2, GUID-846684AB), `CONSTANT` on a field from 2.2 Update 1 (GUID-E062B05B), by the Cumulative Changes of 12.0, pp. 84 and 88.
- `PARTIAL_OPEN` is empty: the checks at 16 to 18 run for all 47 families, which T0103 took out (evidence: [evidence.md](evidence.md), "the English pictures of 2.1 to 2.3 left on amc").
  - Marks by level (`Cobol.kg`, `Directives.kg`; the test `micro_focus_2x_later_syntax_by_level`). From 19: `ACCEPT FROM DATE-AND-TIME` and `DAY-AND-TIME`, `ACCEPT FROM ENVIRONMENT` (format 6), `ON EXCEPTION` and `ON OVERFLOW` of `CHAIN`, the class tests DBCS, KANJI and JAPANESE, `$REGION`, the managed contains-expression, `[x:y]` and property initializers, `COMPUTATIONAL(n)`, `ADDRESS OF` before `UP` and `DOWN` in `SET`, `ADDRESS`, `LENGTH` without `OF` and `SIZE` without `IS` in `INVOKE` (lrpdf922 of 2.1 to 3.0 underlines them, 4.0 does not), and identifiers among the values of `SET CONTENT`. From 18: statements of a constructor without the header of the procedure division (GUID-123C80FB of 2.1 to 2.2 Update 2 draws the whole procedure division), `NOT AT END` or `NOT INVALID KEY` before the phrase without `NOT` in `READ` (in order they stay unflagged; the English 2.1 page HRLHLHPDFB02 names pictures with the fixed order, the sites of 2.2 Update 2 and 2.3 hold only pictures in any order and no page of theirs shows the fixed order), `INVALID KEY`, `NOT INVALID KEY` and the end marker after a literal key or a value in `READ` and `DELETE` of a collection, a constant field without a type and without a value, `=` for `TO` in `SET`, `SERIALIZABLE`, `NUMERIC SIGN TRAILING` without `SEPARATE`, and `BINARY(n)`, `COMP-4(n)`, `COMP-5(n)`.
  - `known:` lines with their pages, where the grammar takes the same words from another page of that version, or a list of changes dates the syntax: `RECORD DELIMITER` (format 1 of the file control entry of 2.1), `CALL BY CONTENT` and `BY VALUE` with an arithmetic expression (format 2 of `CALL` of 2.1), `USAGE BIT`, and `BINARY`, `COMP-3`, `COMP-4`, `COMP-5` in the RM chapter (GUID-BA7A2ACD of 2.1), `=` in the native `SET` formats and `(n)` at 18 (pages of 2.3), several receiving items of `SET` (format 1 of 2.1), `ENTRY` with a literal and the repeated groups of `SET ... TO TRUE` (English pictures of 2.1), `KEY` and `VALUE` of `PERFORM VARYING` and of `READ`, `WRITE`, `REWRITE` and `DELETE` of a collection (Cumulative Changes 12.0, p. 101), `WRITE` of a list (formats 1 and 3 of `WRITE` of 2.1), a constant field with `VALUE` alone (format 4 of 2.1), the declaration of the iterator (Cumulative Changes for VS 10.0, p. 90), the access modifier and the attribute clause of `ITERATOR-ID` (the method header of the managed COBOL reference of 2.1, GUID-CCCCC604, with bytes of its own), `AS`, the access modifiers, `OVERRIDE`, `REDEFINE`, `FINAL` and `ABSTRACT` alone in `METHOD-ID` (`HRLHLHPDFX06` of 2.1),, the method signature from 17 (Cumulative Changes 12.0, pp. 87 and 88), and in the RM chapter `AT` identifier, `MODE IS BLOCK`, `WITH` with a screen phrase and `ON EXCEPTION` of `ACCEPT` and `DISPLAY` (formats 5 of `ACCEPT` and 3 of `DISPLAY` of 2.1).
  - Gaps, as `known:` lines without a source and open in [todo.md](todo.md): `POSITION` after `AT` (no page of 2.1 to 2.3 has it; the RM chapter draws `POSITION` without `AT` and `NUMBER`), `NOT` before `>=`, `<=`, `EQUALS` and `EXCEEDS` (not in `HRLHLHPDF605IMG` of the English 2.1 nor in `lhpdf605.gif` of the Japanese 2.1, which HRLHLHPDF60C draws; the grammar shares the operator with `START`, and other specs take `NOT EQUALS` before 3.0 by the pages of 3.0), `USING` of `PERFORM` at 16 and 17 (other specs take it before 3.0 by the pages of 3.0), `SET CONTENT ... TO (identifier)` with one value (taken as an arithmetic expression), and `EQUAL`, `EQUALS` and a boolean function in the boolean `COMPUTE` (the text of 2.1 gives only `=`; the grammar cannot tell format 2 from format 1), and the order and the combinations of the modifiers of `METHOD-ID` and `FOR TYPE` (the pictures of 2.1 to 2.3 draw a fixed order and `FOR interface-name`; the grammar takes any order), and in the RM chapter the screen phrases of `ACCEPT` and `DISPLAY` without `WITH`, `AT` or `COLUMN` with an alphanumeric literal, `COLUMN` without `AT`, `PROMPT CHARACTER` with an identifier and `NEXT SENTENCE` after `ON EXCEPTION` (formats 5 of `ACCEPT` and 3 of `DISPLAY` of 2.1 underline `WITH`).
  - A picture which only the amc site of a version holds, with no readable page of that version naming it, does not move a level earlier: `DATE-AND-TIME` stays at 19 although the site of 2.2 Update 1 has a picture with it.
- Pictures of 2.x which draw other syntax than 3.0 get specs of their own, with the marks of the grammar for 16 to 18 which they need: the qualification by the name of a communication description (`lrclan20.gif`, `lrclan26.gif`, `atdebu04.gif`), `CLASS-ID` without `AS`, `FINAL`, more than one class after `INHERITS` and `USING` (`lrooxt01.gif`), the relation condition without `NOT` before `>=` and `<=` and without `NOT EQUALS` and `NOT EXCEEDS` (`lrpdf605.gif`), subscripts without arithmetic expressions (`lrclan24.gif`), and others.
- Every family names 2.1, has a spec of its own for 2.x, or says `before:` (2026-12-22). Pictures dated only by a file name which the English pages of 2.1 reference, with the bytes which amc serves, are not used: amc serves files of 3.0 in its bundles of 2.x. `STOP ITERATOR`, format 5 of `INSPECT`, `ITERATOR-ID` and `XML PARSE` are transcribed from the text of 2.1 instead (`@2.1-2.3`, `@2.1-2.2U1`); where the text does not settle the order of the phrases, the spec says so in a note.
- The 15 pictures which a page of 2.x names and which have the bytes of 3.0 (stored in `reference/micro-focus/enterprise-developer-3.0-ja`) are checked against the text of that page: it agrees with 11; for four (DISPLAY, EXIT, the method and MOVE of the managed COBOL reference) a part rests on the picture alone, which their specs say. The specs of 2.x write their operands with the names of 3.0 where the text of 2.1 means the same items (the relation conditions of HRLHLHPDF60B and 60C), and read the brace of ACCEPT and DISPLAY of the chapter for RM/COBOL version 2.0 as 3.0 does, so that no check differs by naming or by drawing alone.
- The managed COBOL reference of 2.x (www.amc.rocketsoftware.co.jp/manuals/ED21 to ED23) is checked the same way: each of its families names the 2.x versions whose page draws it, has a spec `@2.1-2.2U2` or the like, or says `before:` (docs/evidence.md).

<a id="micro-focus-12"></a>

### Visual COBOL 12.0

12.0 has the level of 11.0 (24), so strict mode cannot tell the two apart: at that level it takes what either draws. Every syntax image of its Language Reference and its JVM COBOL reference was compared with the specifications by 2026-12-20, and 653 specification files have 12.0. Its strict mode is ◐, as that of its level is (note 4 of the [version table](compatibility.md)).

How its English Language Reference was compared with that of 11.0, by the `data-hash` of each of its 571 images:

- 556 have the same bytes as in 11.0; 6 are new, 5 changed and 2 gone.
- 467 specifications have 12.0 in their versions: 432 whose image of 12.0 is that of 11.0 and has the size of the Japanese image which the specification transcribes, and 35 of the 82 images of another size which have the syntax of their specification (below).
- The 11 new and changed diagrams have specifications of 12.0 (`@12.0`, and `lists/b12.tsv` for the 7 images with new names).

What the grammar takes from them at level 24, and reports before it:

- SET formats 24 and 25: `SET LENGTH OF` and `SET SIZE OF` with `UP BY` and `DOWN BY`;
- control literals, `C"..."` or `c'...'` with escape sequences;
- `CONSTANT` after an operand of format 2 of `ENTRY`;
- `AS FIXED LENGTH` after an operand of `CALL`;
- `ULENGTH` with argument-2 and argument-3;
- `COUNT BYTES IN` and `COUNT CHARACTERS IN` of JSON GENERATE.

What else changed:

- `INDICATING`, `IGNORING` and JSON `NULL` of JSON GENERATE and JSON PARSE, before refused for Micro Focus, are taken from level 24: they came with 11.0 ("They now also have NULL support", the release notes of 11.0), and the English pages of 11.0 and 12.0 draw them.
- Qualification format 6 of 12.0 is format 5 of 9.0, `::`; it is marked ENT as well.
- GROUP-USAGE is drawn as in the Japanese pages of 6.0 to 11.0.
- Where 12.0 marks syntax ENT which 11.0 does not (`OPTIONAL` of the procedure division header, `OMITTED` of `CALL`, `::`, `TYPE TO`, `VOLATILE`), `FLAG"ENTCOBOL"` follows 12.0 at level 24; the specifications of 11.0 which draw them name those sentences in `known:` lines.
- A literal after `LENGTH OF`, which 12.0 boxes ROCKET in `CALL`, is of the dialect MF at every level (HRLHLHCLANU020), and `FLAG` reports it.

The 18 diagrams which the English pages of 11.0 and 12.0 have and the Japanese pages of 11.0 do not have specifications of 11.0 and 12.0 too (`lists/b12.tsv`). What the grammar takes from them:

- JSON PARSE (ENCODING, IGNORING, INDICATING, `NAME OF ... IS OMITTED`, CONVERTING), dated by the release notes (8.0, 10.0, 11.0); `literal AND literal` of the indicating phrase without `IN identifier` from level 24;
- `OCCURS ... COUNT IN data-name` (OCCURS format 4) from level 22: the English pages of 9.0 draw it first, those of 7.0 and 8.0 do not (The OCCURS Clause, GyHFf_dA_o7BdlHw5wlU5w; HRLHLHPDF40F), and no list of changes names it; 8.0 shares level 22;
- `SET SIZE OF` of PIC N DYNAMIC (11.0), `OF` optional;
- `ENTRY-NAME` and `ENTRY-INTERFACE` of FUNCTION-ID from level 23 (10.0, CC p. 32), marked ENT as the English pages box them;
- format 2 of the concatenation expression, `&`, marked NET and JVM;
- pointer dereferencing from level 23, executed (above, "From level 23: pointer dereferencing").

MOVE format 3, method definition format 2, qualification format 5 and the comparison of procedure pointers have the words of syntax which the grammar already takes; their `known:` lines name what `FLAG` does not report. Qualification format 5 with subscripts is reported under `FLAG` by the analysis ("From level 23", above).

The images of another size:

- 82 images of 12.0 whose size is not that of the Japanese image of 11.0, compared with their specs on 2026-12-19: 2 are examples of HRLHLHNOTN; 4 are the changed diagrams above; 35 have the syntax of their spec and have 12.0 now (in 4 specs a word which the images do not underline was required since 3.0, corrected); 41 differ (32 in syntax, 9 in boxes only; `crates/cobaltite-parser/tests/diagrams/mf-12.0-differs.tsv`), transcribed on 2026-12-20: 9 have 12.0, as their box moved into the line of icons over the format or a period is gone; 32 have a spec `<id>@12.0` with the versions 11.0 and 12.0. What they need was added at level 24: VALUE with an arithmetic expression, ** and B-AND, B-OR, B-XOR, B-NOT in constant expressions, POINTER TO typedef-name, ASYNC of METHOD-ID, a conditional expression in SET format 20, and the PERFORM phrases which 9.0 had and 10.0 left out. Where 12.0 draws what is no syntax (an F before the literal of EXTERNAL, TRUE | 1 among the operators, a second period in the class and interface headers), the spec says so and the sentences are refused or written as in 11.0.

The rest, compared on 2026-12-20: the diagrams of the lists of the newest version which no 12.0 image was paired with by its name (113) and the 12.0 images no specification had (the JVM COBOL reference of 12.0 was fetched for it, `reference/README.md`):

- 89 have the size of the Japanese image and the same syntax, or other names only; they have 12.0. RECORDING MODE format 2 is drawn with the image of format 3, the same syntax.
- 13 differ, with specifications `<id>@12.0`: of the JVM COBOL reference (12.0 only, as its English pages of 11.0 are not here) NULLABLE, `AS IF`, the parameter list with `= default-value`, ITERATOR-ID of `self`, the constant fields, the enum, the fields with PROPERTY or EVENT, METHOD-ID with NEW and ASYNC, TABLE OF with an expression, `[IS] [NOT] CONTAINS`, `NOT INSTANCE OF`; of the Language Reference (11.0 and 12.0) the generic suppress phrase with CONTENT and the general format of the data division. Format 2 of MOVE of the JVM COBOL reference is new (`lists/b12.tsv`).
- 9 Japanese diagrams of 11.0 are replaced in 12.0 by ones which have specifications: FUNCTION-ID formats 1 and 2, JSON PARSE, qualification format 1, identifier format 2, the procedure division with sections, the comparison of procedure pointers, the PERFORM of JVM COBOL; the declaration of local data items has one image less.
- 11 diagrams of 9.0 which 10.0 left out are drawn again by the English pages of 11.0 and 12.0 (the PERFORM of JVM COBOL by 12.0): parameterized sections, CONTENT-OF, CALL format 2 (with ON EXCEPTION, `@12.0`), the ENTCOBOL compilation group, qualification and identifier format 1. The grammar takes them from level 24 again and reports them at 23 alone, as the PERFORM phrases.

The grammar takes at level 24: VALUE with an arithmetic expression, `**` and the bitwise operators in constant expressions, POINTER TO typedef-name, ASYNC of METHOD-ID, a conditional expression in SET format 20, `[IS] [NOT] CONTAINS`, `NOT INSTANCE OF`.

### By the lists of changes

The lists of changes are Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0, CC, and from Net Express to Visual COBOL for Visual Studio 10.0, VS, which agree; 2010 R4 is taken as level 16, the first with a product known to be of it, 2.1. What they list is reported at the level before in strict mode.

From level 16:

- the `SYNC` modifier of a method (2010 R4, CC p. 104, VS p. 95; lrpdf109 of Enterprise Developer 2.1 to 4.0, the same image in all, is the page of the native method header and has none of the managed syntax of those versions);
- `CREATE`, `RESET` and the `KEY` and `VALUE` phrases of `READ`, `WRITE`, `REWRITE`, `DELETE` and `PERFORM VARYING`, which came with `LIST` and `DICTIONARY` (2.0, CC p. 101; these two are names of types, not reserved words);
- subscripts in square brackets (2.0, CC p. 102);
- `METHOD` before a method group (2.1, VS p. 88; on JVM with 2.1 Update 1, CC p. 95, which is the target, not syntax);
- `PARAM` and `PARAMETER` before a named argument, while a name and `=` alone stay, as custom attributes had them before, and optional parameters (2.2, CC p. 92).

From level 17: parameters and `RETURNING` in the header of a method, an indexer, an iterator, a constructor and a delegate, and `CONSTANT` on a field (2.2 Update 1, CC pp. 87 and 88).

From level 18:

- `ANY` as a type argument, as in `TYPE OF type-name[ANY ...]` (2.3, CC p. 81);
- `USING` in `ITERATOR-ID`, a generic iterator, which the grammar did not have before (2.3 Update 1, CC p. 75; GUID-EE7AAA74 names the iterator among the contexts of the generic `USING` phrase);
- the class conditions `DBCS`, `KANJI` and `JAPANESE` (CC p. 76; HRLHLHDBCS0ZU903 of Enterprise Developer 2.1 and lhdbcs0z of Net Express and Server Express 5.0 say that the `DBCS` and `KANJI` tests "are not supported", and the page of 3.0 tells what all three do);
- the directive `NATIONAL`, by which numbers and edited items have `USAGE NATIONAL` (2.3 Update 2, CC p. 72; national items are refused at every level).

Nothing to mark:

- the RM/Panels syntax (2.3 Update 1, CC p. 76), which is the program runpan2.cob, its copybooks and an ADISCTRL configuration under `DIALECT"RM"` (GUID-30E5A736, GUID-3623E30C of Visual COBOL 8.0);
- the "portable syntax for SET - set[string]" of 5.0 (CC p. 57), whose form no page tells: the `SET` pages of 4.0 and 5.0 (HRLHLHPDFC03, GUID-F54BF74D) are the same, text and images, no page here has `>>SET`, and two web searches found nothing (2026-12-17).

A type-of-expression (`TYPE OF type-name`), a primary-expression (GUID-CF8F85BD), was skipped, alone and before a member, and is taken now.

Tests: `micro_focus_managed_by_the_lists_of_changes` in `crates/cobaltite-parser/tests/dialects.rs` and `micro_focus_levels` in `crates/cobaltite-rules/src/options.rs`.

Each language item of these lists, from 2010 R4 to 10.0 (CC pp. 32 to 104), was gone through on 2026-12-17, 52 in all: `docs/mf-item7.tsv` gives for each its version, level, page, kind and what was done with it. None is left open.

### Constants of conditional compilation

From 9.0 on the compiler defines constants of conditional compilation itself, each without a value, for `$IF ... DEFINED`:

- `__unix` or `__windows` for the platform which compiles;
- `__dotnet`, `__jvm` or `__native` for the code it compiles to.

Sources: the pages of `$IF` and `$DISPLAY` of Visual COBOL and Enterprise Developer 9.0, HRLHLHCOMP0N and HRLHLHCOMP0K; CC p. 37 and VS among what 9.0 added.

Which versions define them:

- They are defined for `MF:9.0` and later, `MF:22` and `MF`, not for `MF:8.0`, also of level 22, whose pages do not have them.
- The pages of 10.0 and 11.0 no longer tell of them, but neither list of changes takes them away (what 10.0 does not support or deprecates in VS is SafeNet and `HOSTSIGNS`), so they stay.

How their values are set:

- The platform is that of the rules (`platform = "windows"` or `"unix"`), not the computer Cobaltite runs on. When it is not known, neither is defined, and `$IF`, `$ELIF` or `$WHEN` with one of them is refused, telling how to give it, unless `-D __windows` or `-D __unix` does (then the other is not defined).
- `run`, `compile` and the other commands count as native code, `cobaltite java` as `__jvm`; nothing is `__dotnet`, as there is no .NET code here.
- Names given with `-D` are defined with them.
- A name of a condition may start with underscores, for Micro Focus alone; before, `$IF __native DEFINED` was an unknown condition and both branches were compiled.

Checked too, without more: the same two pages of 8.0, 10.0 and 11.0 (amc, VC80, VC100, VC110, and Enterprise Developer 11.0); the English pages of microfocus.com refuse automated requests.

Tests: `constants_which_micro_focus_defines` in `crates/cobaltite-parser/tests/dialects.rs` and `crates/cobaltite-backend/tests/backend.rs`, `compiled_as_native_code` and `platform_constants_not_known` in `crates/cobaltite-interp/tests/micro_focus.rs`, `compiled_for_the_jvm_or_natively` in `apps/cobaltite-cli/tests/input.rs`.

<a id="note-5"></a>

## Note 5: reserved words of each Micro Focus version

Each version takes the table of reserved words of its own product (`words/mf`), and `MF"n"` in the source chooses its words up to that level (HRCDRHCDIR4E). A level above that of the version is refused, as no manual says what it does.

The tables:

- Appendix D of the Language Reference of COBOL 3.2 (HP's reprint for MPE/iX 5.0) as its release notes (`changes.1`) correct it, for COBOL 3.2 ([dialect-versions.md](dialect-versions.md#mf-3-2-version));
- `lrares` of Object COBOL 4.1, Net Express 3.0, 3.1 and 4.0 and Server Express 2.0 and 2.2 SP1;
- `lhares01` of Net Express 5.0 and 5.1 WrapPack 1 and Server Express 4.0 SP1, SP2 and 5.0;
- HRLHLHARES01U005 and HRLHLHARES04 of 2.1 to 9.0, checked 2026-12-17;
- the Reserved Words Tables of 10.0 to 12.0 on docs.rocketsoftware.com, checked 2026-12-18.

Products of one level whose tables differ are versions apart:

- At 10, COBOL 3.2 does not reserve `MODIFIED`, `COMP-6` and `COMPUTATIONAL-6`, nor `AS` and `CLASS-OBJECT` with `MF-OO`, which Object COBOL 4.1 does.
- At 11, Net Express 3.0 reserves `FORMAT`; 3.1 and Server Express 2.0 and 2.2 SP1 do not.
- At 12: Net Express 4.0 (words of object orientation only with `MF-OO`, no names of SQL types, `FORMAT`), Server Express 4.0 SP1 (that of Net Express 4.0 with `NESTED`, and the words of object orientation at level 11), Server Express 4.0 SP2 and Net Express 5.0 and 5.1, which differ in `INTRINSIC`.
- At 22, 9.0 has `FIXED` only as context-sensitive, unlike 8.0.

Tables which are the same are one:

- 2.1, 2.2 and 2.2 Update 1;
- 2.2 Update 2 and 2.3;
- 3.0, 4.0 and 5.0, but for the table of Enterprise Developer 3.0, which lacks `JSON`, `END-JSON`, `ALLOCATE` and `FREE` though its pages have these statements, so it is taken as incomplete;
- 6.0 and 7.0;
- 11.0 and 12.0.

Left out:

- what the tables of 2.1 to 5.0 call context-sensitive;
- `CHAR-VARYING` from 6.0 on, which their tables still give to every dialect, the standards of 1974 and 1985 too, but which is an SQL type as the others are (GUID-4F4D6B22 of 11.0) and the only one their context tables leave out.

Tests: `micro_focus_versions_of_reserved_words`, `micro_focus_levels_within_a_version`, `micro_focus_object_orientation_directive` and `levels_of_micro_focus` in `crates/cobaltite-parser/tests/dialects.rs`.

### Levels 1 to 9

Levels 1 to 9 take the table of Appendix D (pp. 81 to 83) of the Language Reference of Micro Focus COBOL for UNIX, as HP printed it for MPE/iX 5.0 (`reference/micro-focus/cobol-for-unix-hp-mpeix-5.0/`), whose column MF gives for each word the level of the directive, MF(1) to MF(10) (COBOL 3.2), which reserves it. On these levels it agrees with the table of Object COBOL 4.1 but for three things:

- It has no `MODIFIED` (Object COBOL 4.1: level 7).
- It marks `RIGHT-JUSTIFY` `MF` with no number, taken here as 3, the level of `LEFT-JUSTIFY` in it and of both in Object COBOL 4.1.
- With MFOO it reserves only `SELFCLASS` (p. 83), not `SELF`, `METHOD`, `INVOKE` and the other words of object orientation.

### Levels 13 to 16

Levels 13 to 15 take the table of Net Express 5.0 with the words which the guides "Upgrading to Visual COBOL" of 2.0 and 10.0 (pp. 5 and 6, "MFLEVEL of some Micro Focus product releases and reserved words added for them") list as added:

- at 13: none;
- at 14 (Net Express and Server Express 6.0): `BIT`, `BOOLEAN`, `GROUP-USAGE`;
- at 15 (6.0 WrapPack 2 and 5.1 WrapPack 5): `DATA-POINTER`, `OBJECT-REFERENCE`.

The table of REUZE Developer 6.0d (`lhares01` on microfocus.com, 2026-12-17), whose levels go up to MF14, "Net Express 6.0 and Server Express 6.0", is that of Net Express 5.0 but for a second row of `BINARY`, and has none of the three at 14; the tables of 3.0 on date them at 14 as the guides do.

The words which the guides list as added at 16 (Visual COBOL R4: `ATTRIBUTES`, `ENCODING`, `NAMESPACE`, `NAMESPACE-PREFIX`, `VALIDATING`, `XML-DECLARATION`, `XML-SCHEMA`) are reserved at 16 by the tables of 2.1 to 2.3 too, which have no column above MF15 and list five of them with no mark. The guides print `NAMESPACE-` and `XML-`, cut short, and the tables of 3.0 have the two at 16.

◐: 13 to 15 rest on these lists, as no table of Net Express 6.0 SP1, 5.1 WrapPack 5, Studio Enterprise Edition 6.0 or Visual COBOL R1 was found, neither a `lhares01.htm` nor a `HRLHLHARES01.html` (2026-12-17, checked again 2026-12-18; search record in [evidence.md](evidence.md#mf-reserved-words-13-15)).

### Server Express 4.0, 5.0 and 5.1

- Server Express 5.0 has the table of Net Express 5.0 (`lhares01.htm` of `supportline.microfocus.com/Documentation/books/sx50/` in the Wayback Machine, seven captures of 2006 to 2012 with one digest), not the Japanese `lhares01.htm` of `SE50` and `SE51` on the amc mirror (2006), which is the table of Net Express 4.0 without the `NESTED` of 4.0 SP1, so not brought up to date.
- Server Express 4.0 without a service pack and 5.1 have no table here. These are left as they are: no table of these products is to be had (2026-12-17; search record in [evidence.md](evidence.md#mf-reserved-words-server-express)).

### 10.0 to 12.0

12.0 takes the Reserved Words Table of its Language Reference on docs.rocketsoftware.com (`jutqn6Ry1JwIvl3NwdEOsg` of Visual COBOL 12.0 for Eclipse (Windows), edition of 2026-12-02, in English; the same in Enterprise Developer 12.0 for Eclipse and Visual COBOL 12.0 for Visual Studio; `reference/micro-focus/visual-cobol-12.0-en/`).

- Its levels end at 24, as the page of `LANGLEVEL` of 12.0 says ("24: Visual COBOL and Enterprise Developer 11.0 or later"), so `MF:24` and `MF` are 12.0.
- Unlike the tables of 6.0 to 9.0 it has `CONSTANT`, `LOC` and `UTF-8` at 21, `BOOL` and `BYTE-LENGTH` at 22, `CODEPAGE` at 23, `CONDITION-VALUE` and `IGNORING` at 24 and `VALIDATING` at 16, and no `FIXED`; `CHAR-VARYING` is left out as from 6.0 on.
- It has `DISJOINING`, `JOINING`, `PREFIXING` and `SUFFIXING` at 13, as the tables of 3.0 on do, and no `DATA-POINTER`.

10.0 and 11.0 take the English tables of docs.rocketsoftware.com too (`ts_AAzlpNLhEtIU66aNXAg` of Visual COBOL 10.0 for Eclipse (Windows), edition of 2026-11-10; `FS3BfOSjm3z70o3SWTOicQ` of 11.0, 2026-11-25, the same as that of 12.0; `reference/micro-focus/visual-cobol-10.0-en/`, `visual-cobol-11.0-en/`), not the Japanese ones of amc:

- For 10.0 and 11.0 the Japanese tables of amc are the file of 8.0 byte for byte (`HRLHLHARES01U005` of VC80, VC100 and VC110 alike, uploaded 2024-10-28 and 2025-12-17), with no word at 23 or 24, though the page of the directive in the same folders gives `MF"23"` (VC100) and `LANGLEVEL"24"` (VC110) as the default (HRCDRHCDIR4E).
- The release notes of 10.0 (2024-06-26) tell of "a new default level (MF"23") of reserved words" and that "a number of reserved and context-sensitive words have been added" (666134); those of 11.0 (2025-09-05) of the `IGNORING` phrase of `JSON PARSE` and of `CONDITION-VALUE` in native code, and those for Visual Studio of "a new LANGLEVEL (LANGLEVEL"24")".
- The English table of 9.0 as microfocus.com had it in 2025 (Wayback Machine, `vc90/EclUNIX`, 2025-03-20) is word for word that of docs.rocketsoftware.com, so the tables there were not changed when they were published again.
- Against it, 10.0 adds `VALIDATING` at 16, `CONSTANT`, `LOC` and `UTF-8` at 21, `BOOL` and `BYTE-LENGTH` at 22 and `CODEPAGE` at 23, and has `FIXED` only as context-sensitive; 11.0 adds `CONDITION-VALUE` and `IGNORING` at 24.

No English table of 10.0 or 11.0 from their own year was found (search record in [evidence.md](evidence.md#mf-reserved-words-10-11)), so the single words are not dated by a table of that year, but all that is dated agrees with these tables and not with those of amc (2026-12-18).

<a id="note-6"></a>

## Note 6: layouts of Micro Focus

`SYNCHRONIZED` and 64 bits are done (see [more on record layouts](compatibility.md#more-on-record-layouts), notes ²¹ and ²⁰). For the sizes of the pointer usages:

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

Searched for the sizes of the five on 2026-12-18 too, with nothing found:

- the pages of the synchronization primitives (`BKMTMTSYNCS007` to `S011`), of their library routines (`HRCLRHCALL36`, `38`, `46`, `48`, whose handles are `USAGE POINTER`, with no word of the usages), `HHMXCHMIXL16` and GUID-8A3FBCAA of 5.0, 8.0 and 11.0 on amc, which give the size of POINTER and PROCEDURE-POINTER only;
- the phrases "mutex-pointer", "event-pointer", "semaphore-pointer", "monitor-pointer" and "function-pointer" in all books of docs.rocketsoftware.com, which are in the Language Reference (MOVE, HRLHLHPDFA02; SET, HRLHLHPDFC03, which says that one of them references the item another one references), the tables of reserved words, JSON and XML GENERATE and the Messages Reference Guides of 9.0 to 13.0, with no size;
- `mtsync`, `mtcblr` and `mtwrit` of Server Express 2.0 and `mtsync` of Net Express 3.1 in the Wayback Machine;
- the web.

◐: levels 1 to 9 and 13 to 15, which have no Language Reference of their own, take the layouts of the nearest version which has one.

<a id="note-17"></a>

## Note 17: what is executed of Pro\*COBOL

The same for each version. Without a database, the answers of the description stand for it; with `[database]` an Oracle Database executes the statements (below).

Executed:

- queries, cursors (also scrollable ones, and `WITH HOLD`);
- `INSERT`, `UPDATE`, `DELETE` and `RETURNING`, host tables and `FOR`, `VARCHAR` and `EXEC SQL VAR`, indicators;
- dynamic SQL of methods 1 to 4 and ANSI dynamic SQL;
- `COMMIT`, `ROLLBACK` and savepoints, `WHENEVER`, `CONNECT` and `AT`;
- the pseudotypes as host variables, `ALLOCATE` and `FREE` (also of tables), runtime contexts, `ENABLE THREADS`;
- the statements of LOBs with BFILEs from the description, and cursor variables which a block of PL/SQL opens with the rows of its answer;
- the flags of `SQLWARN` (also from an answer) and a text cut in characters for `PIC N`;
- a NUMBER as characters in a character host variable (4-8 of 12.2);
- the SQLCA which MODE=ORACLE needs in the scope of each statement (GLOBAL with NESTED=YES, EXTERNAL from `SQLCA.ANX`);
- the types of bytes VARCHAR, VARRAW, RAW, LONG RAW, LONG VARCHAR and LONG VARRAW for a `PIC X` in ANSI dynamic SQL;
- the options in [Options of Pro\*COBOL](input.md#options-of-procobol), with ASSUME_SQLCODE, DBMS, PICX, SELECT_ERROR, COMMON_PARSER, DEFINE, NESTED and ORACA. With ORACA=YES the ORACA is filled after each statement: the text, the file and the line of the statement; the statistics of the cursor cache are not known after COMMIT and ROLLBACK, as there is no database;
- the routines of SQLLIB `SQLGLM`, `SQLGLS`, `SQLADR`, `SQLPRC`, `SQLPR2`, `SQLNUL` and `SQLROWIDGET` (with a runtime context, or the default one as a null address or 0 `BY VALUE`, [input.md](input.md#sqlrowidget)); and method 4 with its SQLDA works in compiled programs too.

Refused, with the reason:

- what the manual calls an error of LOBs and cursor variables without saying which;
- cursor variables in dynamic SQL, which the manual does not support;
- those in [Statements of Pro\*COBOL which are refused](input.md#statements-of-procobol-which-are-refused). Of those, the first two were looked for again on docs.oracle.com on 2026-12-21 (Pro\*COBOL 26ai to 9.2, Pro\*C/C++ 26ai, Pro\*FORTRAN Supplement 21c, SQL Language Reference 26ai, Administrator's Guide 19c, Oracle Call Interface Programmer's Guide), with nothing found (pages in [evidence.md](evidence.md#procobol-the-refused-statements-in-the-manuals-on-docsoraclecom)). A subquery over more than one table as the table of DML is not refused: the answer or the database decides.

### Blocks of PL/SQL

A block of PL/SQL is executed as a `CALL` is, by its answer; the PL/SQL in it is not. Its structure is parsed, by the syntax diagrams of chapter 14 of the PL/SQL Language Reference 26 (text which does not fit them is reported as unknown), to find its tables and what it does with its host variables (see [Finding dynamic SQL](input.md#finding-dynamic-sql)).

Not even its assignments and control flow are executed here, as the guides put the block in the database:

- The program sends "an entire block" to the server (Programmer's Guide 10.2, 6-2, C-2).
- Oracle checks the length fields of VARCHAR host variables "when entering a PL/SQL block" (6-1).
- Precompiling it needs SQLCHECK=SEMANTICS with USERID, so that Pro\*COBOL checks it against a database (6-2).

What PL/SQL does is left to the PL/SQL User's Guide and Reference, which the guides refer to; reference/oracle has its releases and those of the PL/SQL Language Reference after it, but running PL/SQL by them is still open. So the answer, which stands for the database, tells what a block does.

### With a database

With `[database]` an Oracle Database executes the statements instead, and the block with them, in the interpreter and compiled programs; what is executed there, and what is still refused, is in [A database for Pro\*COBOL](input.md#a-database-for-procobol). Tests: `apps/cobaltite-cli/tests/oracle`, with `tools/oracle-test.sh`.

### SQLERRD(3)

SQLERRD(3) is the same with answers and with a database:

- 0 after `OPEN` ("zeroed after an OPEN statement", Programmer's Guide 10.2, 8-9; 23, 8-9).
- 1 after a block of PL/SQL ("set to 1, not the actual number of rows fetched", 10.2, 8-9; 23, 8-11, told for a block which fetches several rows).
- 0 after `CONNECT`, `COMMIT`, `ROLLBACK`, `SAVEPOINT`, `PREPARE` and `CLOSE`, a reading which the manuals do not tell: they process no rows, and SQLERRD(3) has "the number of rows processed by the most recently executed SQL statement" (checked: Pro\*COBOL 8.0.5, 9.2, 10.2, 12.2 and 23, Pro\*C/C++ 11.2, Precompilers 1.8).

Known differences: after a statement which failed it is "undefined" (8-9), and after a definition statement the manuals do not tell it; it keeps its value then.

What else is open is in todo.md.

<a id="note-18"></a>

## Note 18: what each version of Pro\*COBOL has

The manuals differ in what each version has: 8.0.5 has cursor variables, but no LOBs, `SQL-CONTEXT`,
`SQL-ROWID` or ANSI dynamic SQL; 8.1.5 has them, and runtime contexts, but says "Multithreaded
applications are not supported in Pro\*COBOL"; 8.1.6 adds `ENABLE THREADS` and THREADS=YES. From 11.1
on, `COMMON_PARSER=YES` does not take a host variable without a colon in `INTO`; its default, `NO`, is
taken here unless `--precompiler-option COMMON_PARSER=YES` is given, which refuses it. With DBMS=V7 or V8
a host table without indicators which gets a text too long is refused, as the guide of 8.0.5 has ORA-01406
for it (10-6).

What strict mode reports with `--sql oracle:V` for a version before the one which brought it (each guide's
appendix of embedded SQL statements, and its "What's New"):

- 1.8 (Precompilers 1.8, appendix F) and 8.0.5 (Table F-1, F-2 and F-3) have the same 23 statements;
  `ALLOCATE` of a cursor variable came with 1.7 (Pro\*COBOL 1.8 Supplement).
- 8.0.5: `WITH HOLD` of `DECLARE CURSOR` ("Starting with Pro\*COBOL 8.0", 8-5 of the 8.0.5 guide; the
  Precompilers 1.8 have no `HOLD`).
- 8.1.5: `CALL`, `CONTEXT ALLOCATE`, `FREE` and `USE`, the descriptors of ANSI dynamic SQL (`ALLOCATE`,
  `DEALLOCATE`, `GET` and `SET DESCRIPTOR`, and a descriptor named by a literal, a host variable or after
  `SQL`), `FREE` and the LOB statements (appendix F of the 8.1.5 guide, F-1 to F-4); with 8.1.3, which has no
  guide of its own, the LOB pseudotypes, `SQL-ROWID`, `RETURNING` and `IN SYSDBA MODE` (9.2 guide,
  pp. xl and xli); `WHENEVER ... DO CALL` (p. xxxix); `SQL-CONTEXT` (4-35 of the 8.1.5 guide). An Oracle
  descriptor, a COBOL item as in `USING DESCRIPTOR BIND-DSC`, is in 8.0.5 too (11-29 of its guide).
- 8.1.6: `ENABLE THREADS` (9.2 guide, p. xxxviii).
- 11.1: scrollable cursors, `SCROLL` and the orientations of `FETCH` (5-14 of the 11.2 guide), and the
  array syntax of Db2, `FOR :n ROWS` of `INSERT` and `ROWSET` of `FETCH` (Table 7-3, 7-19); the syntax of
  SQL99 in `SELECT`, `INSERT`, `DELETE`, `UPDATE` and `DECLARE CURSOR` with COMMON_PARSER=YES (2-8 and
  14-13 of the 11.1 guide), of which the guide names only the joins: a `JOIN` outside PL/SQL. The other
  forms of SQL99 are reported by the SQL Reference of each release, and from 11.1 without
  COMMON_PARSER=YES those new in SQL99 ([input.md](input.md#sql99-in-the-sql-of-procobol)).
- Oracle's own SQL in these statements, by the SQL Reference of each release: `SAMPLE` (8.1.5),
  `ORDER SIBLINGS BY` and `INSERT ALL` (9.0), `AS OF` (9.2), `VERSIONS BETWEEN`, `MODEL`, `NOCYCLE` and
  `CONNECT_BY_ROOT` (10.1), `LOG ERRORS` (10.2), `PIVOT`, `UNPIVOT` and `SKIP LOCKED` (11.1), the recursive
  `WITH` (11.2), `LATERAL`, `APPLY`, `FETCH FIRST`, `MATCH_RECOGNIZE`, `IS JSON` and `JSON_TABLE` (12.1),
  `WINDOW` (20), `GRAPH_TABLE`, `SELECT` without `FROM`, the joins of `UPDATE` and `DELETE`, `OLD` and `NEW`
  in `RETURNING` and `GROUP BY ALL` (23), `QUALIFY` (26) ([input.md](input.md#oracles-own-sql-in-procobol)).
- 12.2: names of database objects of up to 128 bytes, before it 30 ("Changes in This Release" of the
  12.2 guide, p. xxviii; Release Notes 12.2, p. 1). Host variables and the names of cursors and
  statements "can be any length", of which the first 30 (31 for cursors) count (2-5, 6-22 of 10.2).
- 23: `BOOLEAN` of `EXEC SQL VAR` ("New Features in Pro\*COBOL Release 23c", 1-2, and 5.4 of the 23
  guide).
- 23.6: `REQUEST BEGIN` and `REQUEST END` ("Changes in Pro\*COBOL" and 5.10 of the 26 guide).
- 26 (23.26.1): `SQL-VECTOR` (4.1.4 and 4.1.4.11 of the 26 guide).

The columns of `DECLARE TABLE` have the built-in data types of Oracle (E.17 of the 26 guide), which
came with the database, by the SQL Reference of each release:

- 1.8: `CHAR`, `DATE`, `LONG`, `LONG RAW`, `MLSLABEL`, `NUMBER`, `RAW`, `ROWID` and `VARCHAR2` ("Internal
  Datatypes", chapter 3 of the Precompilers 1.8 Programmer's Guide). `FLOAT`, which the Oracle8 SQL
  Reference 8.0 calls an ANSI datatype (2-12), and the other ANSI and Db2 types are not reported.
- 8.0.5: `NCHAR` and `NVARCHAR2` (2-8, 2-9 of the Oracle8 SQL Reference 8.0), `BLOB`, `CLOB`, `NCLOB`
  and `BFILE` (2-17, 2-18). It is the last with `MLSLABEL` (2-20), which the SQL Reference 8.1.5 has only
  as a reserved word: from 8.1.5 on it is reported.
- 8.1.5: `UROWID` (2-23 of the Oracle8i SQL Reference 8.1.5).
- 9.0: `BYTE` or `CHAR` after the size (character_datatypes::=, 2-3 of the Oracle9i SQL Reference
  9.0.1), `TIMESTAMP` with or without `[LOCAL] TIME ZONE` (2-20), `INTERVAL YEAR TO MONTH` and `INTERVAL
  DAY TO SECOND` (2-22).
- 10.1: `BINARY_FLOAT` and `BINARY_DOUBLE` ("Floating-Point Numbers", 2-14 of the SQL Reference 10g
  Release 1).
- 20: `JSON` ("JSON Data Type", 2-31 of the SQL Language Reference 20c); its modifiers `OBJECT`, `ARRAY`
  and `SCALAR` are taken as in 23 (p. 30 of chapter 2).
- 23: `BOOLEAN` or `BOOL` ("Boolean Data Type", p. 34 of chapter 2 of the SQL Language Reference 23ai)
  and `VECTOR` ("Vector Data Type", p. 39).

The pseudocolumn `ROWLABEL` of Trusted Oracle (Table 3-2 of the Precompilers 1.8 Programmer's Guide;
expr_form_I, 3-79 of the Oracle8 SQL Reference 8.0) is reported from 8.1.5 on, whose SQL Reference does
not have it. `BULK COLLECT` before `INTO` is reported in any version outside PL/SQL: it is of PL/SQL
("BULK COLLECT Clause" of the PL/SQL Language Reference 26), and the embedded `SELECT`, `FETCH` and
`RETURNING` have `INTO` alone (E.54, E.26, E.18, E.30 and E.56 of the 26 guide).

The statements of 9.0 to 23 are the same as those before (appendix E of each guide). Where the
precompiler is not that of Oracle, its pseudotypes are reported, whatever the dialect.

### The clauses of JSON_VALUE, JSON_QUERY and JSON_EXISTS

The three functions have rules of the grammar, so each clause is reported by the SQL Language
Reference of the release that first has it. The functions themselves came with 12.1 (7-162, 7-147,
6-24 of its SQL Language Reference). `JSON_VALUE` and `JSON_QUERY` are reported only with a clause, as a
plain call may be a function of the user (test `oracle_sql_of_pro_cobol`).

- 12.2: `ON EMPTY` of `JSON_VALUE` and `JSON_QUERY`, `EMPTY ARRAY` and `EMPTY OBJECT`, `PASSING` of
  `JSON_EXISTS`, the `DATE`, `TIMESTAMP` and `SDO_GEOMETRY` return types (7-176, 7-161, 6-33).
- 18: the `CLOB` return type of `JSON_VALUE`, `CLOB` and `BLOB` of `JSON_QUERY`, `TRUNCATE` in the size
  of `VARCHAR2` (7-173, 7-158).
- 19: an object type as return type and `ON MISMATCH` of `JSON_VALUE`, `ON EMPTY` of `JSON_EXISTS`
  (pages 180 and 26 of the 19c book).
- 20: `ALLOW` and `DISALLOW SCALARS`, `TRUNCATE TIME` and `PRESERVE TIME` (7-170, 7-193 of 20c).
- 21: `ALLOW` and `DISALLOW BOOLEAN TO NUMBER`, `TRUNCATE` after the size, `ON MISMATCH` of
  `JSON_QUERY` (7-190, 7-167).
- 23: `TYPE (STRICT | LAX)`, `KEEP` and `OMIT QUOTES`, the `BOOLEAN` return type of `JSON_VALUE`, the
  `JSON` and `VECTOR` return types and `PASSING` of `JSON_QUERY` (pages 229 and 195 of 23ai).

### The other SQL/JSON functions

Each of the other SQL/JSON functions and conditions has a rule of the grammar, shared by SQL and by
blocks of PL/SQL. Each function and each of its clauses is reported by the SQL Language Reference of
the release whose diagram first has it (reference/oracle/sql-img-text-12.1 to 26; test
`versions_of_pro_cobol`). A function that is reported is reported once, at its name, and its clauses
are not reported again.

The functions themselves:

- 12.1: `JSON_TABLE` (7-154), `IS JSON` (6-21) and `JSON_TEXTCONTAINS` (6-27).
- 12.2: `JSON_ARRAY`, `JSON_ARRAYAGG`, `JSON_DATAGUIDE`, `JSON_OBJECT` and `JSON_OBJECTAGG` (7-153 to 7-159).
- 18: `JSON_EQUAL` (6-27 of 18c).
- 19: `JSON_MERGEPATCH`, `JSON_SERIALIZE` and `JSON_TRANSFORM` (pages 151, 165 and 177 of chapter 7, E96310-34).
- 20: `JSON_SCALAR` (7-176).

A call with only expressions in its parentheses may be a function of the user, so it is reported only
with a clause, as for `JSON_VALUE` ([input.md](input.md#oracles-own-sql-in-procobol)). `JSON_TABLE`,
`JSON_OBJECTAGG`, `IS JSON`, `JSON_EQUAL` and `JSON_TEXTCONTAINS` always are, as no call of a user's function has
their form.

Their clauses:

- 18:
  - `STRICT` and `WITH UNIQUE KEYS` of `JSON_ARRAY`, `JSON_ARRAYAGG`, `JSON_OBJECT` and `JSON_OBJECTAGG`
    (7-147 to 7-156 of 18c).
  - The `CLOB` return type of `JSON_ARRAY` and `JSON_OBJECT`, and the `BLOB` return type.
  - In `JSON_TABLE`: a column without a type, `TRUNCATE`, a path of dots, `ON EMPTY` of a column other than
    `EXISTS`, and `NESTED` without `PATH` (7-164, 7-165).
- 19:
  - In `JSON_OBJECT`: `*`, the columns of a table (`T.*`) and `key : value`. Also `JSON { ... }`
    (json_object::=, page 152 of 19c).
  - `JSON_TABLE` without a path, its `ON EMPTY`, and `ON EMPTY` of an `EXISTS` column (page 166).
  - The format and flag of `JSON_DATAGUIDE` (page 149).
- 20:
  - The `JSON` return type and `WITH TYPENAME`.
  - `JSON [ ... ]` (7-154 of 20c).
  - `PASSING` of `JSON_TRANSFORM` (7-190).
  - `ALLOW` and `DISALLOW SCALARS` of a column of `JSON_TABLE` (7-179).
- 21:
  - `ALLOW` and `DISALLOW SCALARS` of `IS JSON` (6-26 of 21c).
  - `ON MISMATCH` of a column of `JSON_TABLE` (7-176).
- 23:
  - `FILTER (WHERE ...)` of `JSON_ARRAYAGG` and `JSON_OBJECTAGG` (pages 182 and 193 of 23ai).
  - A query in `JSON_ARRAY` (page 179). It is not taken for a scalar subquery of SQL99.
  - `ORDERED` of `JSON_SERIALIZE` (page 203).
  - `ON ERROR` and `EMPTY STRING ON NULL` of `JSON_SCALAR` (page 202).
  - The `BOOLEAN` and `VECTOR` return types of `JSON_TRANSFORM` (page 216).
  - Its operations other than `REMOVE`, `INSERT`, `REPLACE`, `APPEND`, `SET`, `RENAME` and `KEEP`, which are
    those of 19 to 21 (operation::=, page 217).
  - The modifiers of `IS JSON`, its arguments in parentheses and `VALIDATE` (page 30).

In a block of PL/SQL, an SQL/JSON function with a clause is reported as those of PL/SQL: from 12.2 on,
or from the release of its first clause if that is later.

The PL/SQL Language Reference does not allow some of these functions in an expression of PL/SQL, only in
its statements of SQL ("SQL Functions in PL/SQL Expressions"). The lists of the versions:

- 12.2 (2-46): `JSON_ARRAYAGG`, `JSON_OBJAGG` (`JSON_OBJECTAGG`), `JSON_TABLE` and `JSON_TEXTCONTAINS`.
- 18 and 19 (2-47 of 18c): the same and `JSON_EQUAL`.
- 20 (3-47), 21 (3-46), 23 and 26: `JSON_ARRAYAGG`, `JSON_DATAGUIDE`, `JSON_MERGEPATCH`, `JSON_OBJECTAGG`,
  `JSON_TABLE`, `JSON_TRANSFORM` and `JSON_TEXTCONTAINS`. `JSON_EQUAL` is no longer in the list.

Strict mode reports such a function in an expression of PL/SQL, outside its statements of SQL, with the
page of the version:

- `JSON_OBJECTAGG` and `JSON_TABLE` from 12.2.
- `JSON_ARRAYAGG` from 12.2, with a clause.
- `JSON_MERGEPATCH` and `JSON_TRANSFORM` from 20, with a clause.

Not reported:

- `JSON_TEXTCONTAINS`, `JSON_EQUAL` and `JSON_DATAGUIDE` in an expression of PL/SQL. Their calls have only
  expressions, so they may be functions of the user, which in PL/SQL may also give a `BOOLEAN`.
- A plain call of `JSON_ARRAYAGG`, `JSON_MERGEPATCH` or `JSON_TRANSFORM` there, for the same reason.
- `JSON(expr)` and `JSON_ID`, whose calls are those of any function.

<a id="blocks-of-plsql-by-version"></a>

### Blocks of PL/SQL by version

In a block of `EXEC SQL EXECUTE`, strict mode reports what came with a later release of PL/SQL, and in
every version what an anonymous block cannot have (test `versions_of_pro_cobol`). The pages are those of
the "What's New" or the chapter of each book: the PL/SQL User's Guide and Reference to 10.2, the PL/SQL
Language Reference from 11.1.

Not in an anonymous block, in any version (PL/SQL Language Reference 26, chapter 14 unless another is
named; the subprograms of the block of `EXECUTE` are all nested):

- `PIPELINED` (page 137), `PARALLEL_ENABLE` (134), `RESULT_CACHE` (153).
- `ACCESSIBLE BY`, `DEFAULT COLLATION` and `AUTHID` (page 3 of chapter 9; 141).
- A call specification, `LANGUAGE`, `MLE` or `EXTERNAL` (page 26).
- `PRAGMA DEPRECATE` (58), `RESTRICT_REFERENCES` (151), `SERIALLY_REUSABLE` (164),
  `SUPPRESSES_WARNING_6009` (180).
- `PRAGMA AUTONOMOUS_TRANSACTION` in a nested block (Example 7-45, page 56 of chapter 7); in the block
  itself or a nested subprogram it is allowed (page 11).

What came with each release, reported in the versions before it:

- 8.0: nested tables and `VARRAY` (4-5), the LOB types (2-19), `NCHAR` and `NVARCHAR2` (2-17). PL/SQL 2.3,
  of Pro\*COBOL 1.8, has only the tables `INDEX BY BINARY_INTEGER`.
- 8.1.5: `EXECUTE IMMEDIATE` (11-58), `OPEN FOR` a string (10-5), `FORALL` (4-32), `BULK COLLECT` (4-34),
  `SQL%BULK_ROWCOUNT` (4-36), `NOCOPY` (5-63), `PRAGMA AUTONOMOUS_TRANSACTION` (5-53).
- 8.1.6: `RETURNING INTO` of `EXECUTE IMMEDIATE` (11-61), `LIMIT` of `FETCH` (4-39), `DETERMINISTIC`
  (7-6).
- 9.0: `CASE` statements and expressions (4-5, 2-31), `TIMESTAMP` and `INTERVAL` (3-15), the datetime
  literals (2-9), `EXTRACT` (3-21), `CHAR` and `BYTE` after the size (3-5), `PIPE ROW` (8-35),
  `SAVE EXCEPTIONS` and `SQL%BULK_EXCEPTIONS` (5-38), `BULK COLLECT` of `EXECUTE IMMEDIATE` (11-12),
  `MERGE` (13-117).
- 9.2: `INDEX BY PLS_INTEGER` and `VARCHAR2` (5-4, 5-8), `TREAT` (p. xxxi), records in `INSERT` and
  `UPDATE` (5-61, 5-62).
- 10.1: `INDICES OF` and `VALUES OF` (11-8), `BINARY_FLOAT` and `BINARY_DOUBLE` and their literals (3-3),
  the comparisons of collections (5-16), `MULTISET UNION`, `INTERSECT` and `EXCEPT` (5-13).
- 10.2: conditional compilation, `$IF`, `$ERROR` and `$$name` (2-31).
- 11.1: `CONTINUE` (13-31), `PRAGMA INLINE` (13-73), `SIMPLE_INTEGER`, `SIMPLE_FLOAT` and
  `SIMPLE_DOUBLE` (3-3).
- 12.1: `PRAGMA UDF` (13-115).
- 12.2: `PRAGMA COVERAGE` (13-46), static expressions as sizes (2-49), and `JSON_VALUE`, `JSON_QUERY` and
  `JSON_EXISTS` with a clause, which are SQL operators in PL/SQL from 12.2 (p. xxxix, 2-46).
- 18: indexed choices of qualified expressions (5-18).
- 20: iterator choices of qualified expressions and the extended iterators of `FOR` (1.1.2, 1.1.1).
- 21: `OTHERS =>` of qualified expressions (6-18).
- 23: lists of values and dangling predicates after `WHEN` (1-4, 3-44), `VECTOR` (4-15).

Not reported, as the text cannot tell them from what came before:

- The methods `EXTEND`, `TRIM` and `LIMIT` (8.0): they may be fields of a record. The tables of 2.3 have
  `EXISTS`, `COUNT`, `FIRST`, `LAST`, `PRIOR`, `NEXT` and `DELETE`, and a nested table or `VARRAY` of a
  block is declared, and so reported, in it.
- `typemark(expr)` and `typemark()` (21): they are calls.
- A single expression after `IN` (20): it is a cursor or an expression.

<a id="note-19"></a>

## Note 19: OpenESQL

Each statement of 埋め込み SQL 文 (HRDBRHESQLOE01) is parsed, with the formats of its syntax and the examples of its pages (the test `openesql` of the parser). What OpenESQL shares with Pro\*COBOL and Db2 is one grammar. Without `sql = "openesql"`, `cobaltite run` refuses what is only of OpenESQL.

The statements and forms parsed:

- `EXECSP`, `QUERY ODBC`, `BEGIN TRAN`, `SAVE TRANSACTION`, `GET NEXT RESULT SET`, `RESET CONNECTION`, `SYNCPOINT`, `GET HDBC`, `GET HENV`, `BIND`, `GET` and `UNBIND CONNECTION`;
- `INTO` before an `INSERT`, `UPDATE` or `DELETE` with the `OUTPUT` of SQL Server, and `FOR` before `AT`;
- the options of `DECLARE CURSOR`, its cursors of stored procedures, of `QUERY ODBC` and of `OUTPUT`;
- `:R = CALL` and named and directed parameters;
- the six formats of `CONNECT` with `WITH PROMPT` and `RETURNING`;
- `SET AUTOCOMMIT`, `CONCURRENCY`, `OPTION`, `SCROLLOPTION`, `TRANSACTION ISOLATION`, `TRACELEVEL` and `ERRORMAP`, and `SET :H = CURRENT CONNECTION`, `CURRENT DATABASE` and `OPTION`;
- `GET CURRENT DIAGNOSTICS`, `DESCRIBE CURSOR`, `FETCH PREVIOUS`;
- `WHENEVER ... PERFORM` without `DO`, `ROLLBACK TO` without `SAVEPOINT`, `TRAN` of `COMMIT` and `ROLLBACK`;
- `INSERT` without `INTO`, and `INTO` after `FROM`, as in the example of `SET OPTION`.

The example of `QUERY ODBC` has `TABLETYPE` where its syntax has `TYPE`; both are taken. The semantics know which host variables these statements set (`GET HDBC`, the result of `CALL`, `RETURNING` of `CONNECT`), and `WHENEVER ... PERFORM` performs the paragraph, as `DO PERFORM` does.

The directive `SQL` of Micro Focus in the source chooses OpenESQL too, as `DBMAN=ODBC` is its default for native code (HRDBRHSQLO0H); what its options do is in [input.md](input.md#openesql).

### What is executed

With it, these statements are executed with the answers of the description, as the others are ([input.md](input.md#openesql)), and the built-in `SQLCA` is that of the page SQLCA データ構造体 (HRDBRHESQL15):

- `BEGIN TRAN`, `SYNCPOINT`, `RESET CONNECTION`, `BIND` and `UNBIND CONNECTION`, `SAVE TRANSACTION`, `TRAN` of `COMMIT` and `ROLLBACK`, and the settings of `SET` get `sqlcode`, or what `other-sql` says.
- `SET :H = CURRENT CONNECTION`, `GET HDBC`, `RETURNING` of `CONNECT`, `INTO` before an `INSERT`, `UPDATE` or `DELETE` with `OUTPUT`, and `:R = CALL` get a row; `EXECSP` and named and directed parameters are those of a `CALL`.
- A cursor can be of a stored procedure, of `QUERY ODBC` or of `OUTPUT`; `KEYSET`, `DYNAMIC` and `STATIC` scroll, and `FORWARD` does not (SET SCROLLOPTION).
- `AT` after `FOR` is that of the statement, and `FOR` before `SELECT ... INTO` is as with Pro\*COBOL: as many rows as the smallest of the tables, of `FOR` and of the rows (SELECT INTO).
- `WHENEVER SQLWARNING` is the SQLCODE +1, and another positive one than 100 is none of the conditions (WHENEVER).
- A `SELECT ... INTO` which finds more rows keeps the first, with +1, `21000` and `SQLWARN4`, as without `CHECKSINGLETON`, `NOCHECKSINGLETON` and `ANSI92ENTRY` (SELECT INTO, CHECKSINGLETON).
- `FETCH` puts the rows which it got into `SQLERRD(3)` (FETCH).
- `SQLERRD(1)` and `SQLERRD(2)` are the number and the severity of an error of the server, which the description does not give: a program which looks at them is refused.
- `CALL` with tables calls the procedure as if once for each row, of all of them or as many as `FOR` says, and one argument which is a table makes all others tables (ストアド プロシージャおよび結果セットの操作). `CALL` with only some arguments tables, or with tables and a return value, is refused.
- `GET NEXT RESULT SET` gives 0 while there is another result set and 100 and `02000` after the last (GUID-B5756FC8; the answer of `OPEN` has them in `result-sets`, [input.md](input.md#openesql)); `AT` before it is refused.
- `SET AUTOCOMMIT ON` and `OFF`, and the directives `AUTOCOMMIT`, `TRANSACTION=AUTO` and `ESQLVERSION=2.0`: in autocommit mode each statement is committed after it, until `BEGIN TRANSACTION`; whether that closes the cursors which are open no page tells, so a `FETCH` of one then needs an answer of its own (HRDBRHSQLO06, GUID-89019343, [input.md](input.md#openesql)).

Still refused, as the pages leave it open:

- `FOR` before `EXECUTE IMMEDIATE`, which has no host variables;
- `QUERY ODBC` and `OUTPUT` without a cursor or `INTO`;
- `FETCH PREVIOUS`, which the page of FETCH has beside `PRIOR` as 一つ前の行 and 前の行.

Refused as they cannot be done here:

- `WITH PROMPT`, which asks in a dialog;
- `DATASET`, only for the OpenESQL Managed Runtime;
- `DESCRIBE CURSOR`, as the SQLDA of OpenESQL is not executed.

Searched on the web (2026-12-17) for these:

- "OpenESQL FETCH PREVIOUS PRIOR difference Micro Focus embedded SQL": the English pages have the same words; Informix has them as synonyms, which is not the manual of OpenESQL.
- "OpenESQL "SET AUTOCOMMIT ON" cursor closed commit Micro Focus": CLOSE_ON_COMMIT and the AUTOCOMMIT directive of Visual COBOL; Ingres, another product, commits at CLOSE.
- "Micro Focus OpenESQL CALL "FOR :host_integer" stored procedure host arrays": the page of stored procedures, which is now in reference.

Searched on the web (2026-12-17) for what the manual leaves open, with "OpenESQL "QUERY ODBC" TABLETYPE Micro Focus" and "Micro Focus OpenESQL "SET :host_variable" "OPTION" DATEDELIM embedded SQL":

- The results show the same example with `TABLETYPE` in the English pages of Visual COBOL 3.0 and 6.0 on microfocus.com.
- Nothing was found on what `SET :H = OPTION` with a value means, nor on the character of `DATEDELIM` without quotes, which is not taken.

### Strict mode

With `--strict` and `sql = "openesql"` the statements are checked against their syntax diagrams: the 50 of the HRDBRHESQL pages and the 12 of the other pages under 埋め込み SQL 文 (`SAVEPOINT`, `SAVE TRANSACTION`, `RELEASE SAVEPOINT`, `RESET CONNECTION`, `GET DIAGNOSTICS`, `DECLARE STATEMENT`, `INTO`, `SET host_variable`, `GET NEXT RESULT SET`, `SYNCPOINT`, `PERSIST` and `SET ERRORMAP`), each transcribed once in `crates/cobaltite-parser/tests/diagrams/openesql` (the test `diagrams_of_open_esql`).

Each sentence which a diagram makes is taken; for this `PERSIST` and `SET :H OPTION` without `=` (the example of SET host_variable) were added to the grammar.

What the grammar takes beyond the diagrams, where no other of these pages has it either, is reported:

- `FOR` where the page does not draw it (`OPEN`, the positioned `DELETE`, a statement in `DECLARE CURSOR`, which "FOR 句を使用しないでください" of HRDBRHESQL04), and `FOR` with a number;
- `AT` where the page does not draw it, `AT` with a host variable (HRDBRHESQL09) or before `FOR`;
- in the statements which OpenESQL processes itself, what other precompilers have: the options of Db2 in `DECLARE CURSOR` and `FETCH`, cursor variables, `INTO` of `OPEN`, `CALL` and `EXECUTE`, ANSI dynamic SQL, `WHENEVER ... STOP`, `DO` and `GO TO`, `COMMIT HOLD`, `COMMENT` and `FORCE`, the options of `CONNECT` of Pro\*COBOL, a `SET` of a register (HRDBRHESQL0H: the `SET` of a database goes through `EXECUTE IMMEDIATE`), and options of `SET OPTION` and items of `GET DIAGNOSTICS` which the pages do not have.

The `flagged:` lines of the specs are the samples, with the pages. SQL which goes to the driver is not checked: the query, a condition, the values of `INSERT`, and a statement which no page has, as `CREATE TABLE`.

Where a diagram is drawn otherwise than its page means, the spec says so in its `note`:

- `:result_hvar` of `CALL` and `EXECSP` without `=`;
- `OPTIMIZE FOR n ROWS` of `DECLARE CURSOR` drawn as a fourth query;
- the value of `SET OPTION`;
- `select_list` of SELECT INTO, drawn as optional, is required (`known:` of HRDBRHESQL0Ta).

The keywords of OpenESQL (HRDBRHESQL14: 130 of its own, 239 of ODBC; BKDBDBESQLS010) are reported as names of cursors, of prepared statements (of `PREPARE`, `EXECUTE` and `DESCRIBE`) and of database objects (the test `reserved_words_of_open_esql`).

### The other versions

The pages of the other versions are compared with those of 11.0: Visual COBOL 3.0 to 12.0 and Enterprise Developer 2.1 to 12.0 in `reference/micro-focus`, in Japanese and English, by the page of each statement; a version is both products of its number. Each diagram has the versions in which it is drawn the same way, and one which differs has its own spec, `<id>@<versions>.ebnf` (22 of them; 87 specs in all, with the 3 statements which only Enterprise Developer has: `ALLOCATE CURSOR`, `ASSOCIATE LOCATORS`, and format 2 of `CALL`).

Checked on 2026-12-19:

- Enterprise Developer 2.2 update 1 and update 2 draw every diagram as 2.2 (their pages differ in the HTML header, the language of the text and the quotes of examples).
- `PERSIST` (BKDBDBESQLS027): Enterprise Developer 2.1 to 2.3 give it as a line after "The syntax is:", `PERSIST cursor_name TO xml_destination`, the statement of 3.0 without `AT`; its spec is now `BKDBDBESQLS027a@2.1-3.0`.
- Where pages name a host variable `:row_count` and others `:host_integer` (HRDBRHESQL0F, 0G, 0H, 10), or draw a line one character longer (HRDBRHESQL11), the syntax is the same and the spec is one.

How the versions differ:

- Before 4.0 most statements have no `AT`.
- 2.1 to 2.3 have only `QUERYTIME`, `LOGINTIME`, `APPLICATION` and `HOST` in `SET OPTION`, `FETCH` without indicator variables and `ROLLBACK` without `TO SAVEPOINT`.
- `SET TRACELEVEL` goes up to 4 until 6.0.
- `GET DIAGNOSTICS` of 2.2 and 2.3 has fewer items.
- 2.1 to 2.3 name `:host_integer` `:row_count`, the same syntax.
- The English pages of Visual COBOL 3.0 and 11.0 have no `DATASET`, which the Japanese ones have.

All versions are one level, as nothing tells strict mode the version of OpenESQL: it takes what any of them draws, and reports what needs what native code does not have:

- `EXEC ADO` of 2.1 to 2.3 and of the English pages of Enterprise Developer 7.0 and 8.0 (`BIND`, `GET` and `UNBIND CONNECTION`), which is ADO.NET (GUID-85E9CEC5 of Enterprise Developer 7.0);
- `WITH RETURN` of `DECLARE CURSOR` and `CLOSE`, only in SQL CLR stored procedures, .NET programs (HRDBRHESQL08 and HRDBRHESQL05 of the English pages of Enterprise Developer 7.0 to 10.0 and Visual COBOL 12.0).

Several queries in one `DECLARE CURSOR`, each followed by `;`, are taken, with a result set for each (the tests
`cursor_of_several_queries_of_open_esql` and `other_precompilers_in_open_esql`).

- They are native OpenESQL, not SQL CLR only. Visual COBOL 11.0 has them for standard OpenESQL programs too:
  - the text of HRDBRHESQL08 (DECLARE CURSOR);
  - the example of GUID-F76DC9CA (OpenESQL カーソルおよび結果セットの操作).
- The diagram draws them only in the English pages of Enterprise Developer 7.0 to 10.0 and Visual COBOL 12.0.
- The `;` after the last query may be left out. The example of GUID-F76DC9CA has it.
- `FETCH` reads the first result set; `GET NEXT RESULT SET` makes the next one available.
- The queries are one statement of the description. The answer of its `OPEN` has the later result sets in
  `result-sets`.
- Without `sql = "openesql"` they are refused, as being of OpenESQL.

### Statements of other precompilers

The statements of other precompilers are reported as well (the test `other_precompilers_in_open_esql`).

- Taken only with the directive PROCOB: `VAR`, blocks of PL/SQL, `RETURNING` in `INSERT`, `UPDATE` and `DELETE`, host variables without a colon in `FETCH` and `SELECT INTO`, and `CALL function_name (...) INTO :result_hvar` (format 2 of CALL in Enterprise Developer 7.0 to 10.0 and Visual COBOL 12.0, "the Pro*COBOL syntax for calling database functions"). PROCOB needs `DBMAN=ADO` and applies to .NET applications only (GUID-3492935C of Enterprise Developer 7.0, the same in 8.0 to 10.0 and Visual COBOL 12.0); the directives of Visual COBOL 11.0 (HRDBRHSQLO03) have no PROCOB.
- `ALLOCATE CURSOR` and `ASSOCIATE LOCATORS` (GUID-9AF327F1 and GUID-CD58633C of Enterprise Developer 11.0) are for clients of SQL CLR stored procedures compiled with `DBMAN=ODBC` and `DIALECT=MAINFRAME`, an option which Visual COBOL 11.0 does not have.
- `DECLARE TABLE` is taken in working-storage, where MDCLGEN writes it, and reported in the procedure division (COBES0115, HRDBRHSQLE0O).
- `SELECT` outside the procedure division is reported (COBES0114, HRDBRHSQLE0N).
- No page has `TYPE`, `ARRAYLEN`, `CONTEXT`, `ENABLE THREADS`, `ALLOCATE` and `FREE` of a host variable, `ALLOCATE`, `DEALLOCATE`, `GET` and `SET DESCRIPTOR`, or the LOB statements, and they are reported so.

Searched for them: every page of Visual COBOL 3.0 to 12.0 and Enterprise Developer 2.3 to 12.0 in `reference/micro-focus`, in Japanese and English, and of Net Express and Server Express; among them 埋め込み SQL 文 (HRDBRHESQL25), EXEC SQL 文 (GUID-442862E5), the keywords (HRDBRHESQL14), the directives (HRDBRHSQLO03 and the pages after it) and the messages of the preprocessor (COBES). The result:

- Only the pages of PROCOB name `EXEC SQL VAR`.
- `SQL-CURSOR` is only a reserved word (HRLHLHARES04).
- `LOCK TABLE` is in the SQL reference of XDB (HRQRRHSQLX3N), not in OpenESQL.

<a id="note-21"></a>

## Note 21: `SYNCHRONIZED` with Micro Focus

By default (`NOIBMCOMP`) the clause is documentary only (HRLHLHPDF40N); with `IBMCOMP`, `COMP` and `COMP-5`
are aligned on their size (HRLHLHCLANU936, 938). Uncertain, with no offset: `POINTER`, `PROCEDURE-POINTER`,
`PROGRAM-POINTER`, `INDEX`, `COMP-1`, `COMP-2` and `OBJECT REFERENCE` with `SYNC` under `IBMCOMP` (HRLHLHCLANU944
and 945 give no count of padding bytes); binary items with `SYNC` under `MFSYNC` (HRCDRHCDIR83); every alignable
item under `ACUSYNC` or `DIALECT"ACU"` (GUID-363C40C7). Tests: `micro_focus_sync_is_documentary_by_default`,
`micro_focus_sync_with_ibmcomp`, `micro_focus_mfsync_is_uncertain` and `micro_focus_acusync_is_uncertain` in
`crates/cobaltite-semantics/tests/model.rs`, and `synchronized_items` in `crates/cobaltite-interp/tests/micro_focus.rs`.

<a id="note-22"></a>

## Note 22: `STRING` into a numeric item, and items in parentheses in a relation (B4)

Both stay refused. All 86 folders under `reference/micro-focus` were checked on 2026-12-19, English and Japanese, by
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

The same rule holds for a level-number and after an exponent (T0307), in every dialect:

- `05E`, `05-E` and `05_E` are one character-string, so no level-number; so are `01E`, `1E`, `66E`, `78E` and `88E`, where the grammar writes the level-number as a literal. cobc 3.2 takes each of them for a word and reports the entry (measured 2026-12-23: `05-E`, `05_E`, `01E`, `1E`, `66E`, `78E`, `88E` give "syntax error, unexpected Identifier"; `05 E`, `66 E`, `78 E`, `88 E` are taken).
- A period and digits right after the exponent go on with the literal: `1.5E+3.5` is refused, as cobc 3.2 does ("invalid floating-point literal"). `1.5E3_X` is refused as well; the exponent already took every letter, digit, hyphen and underscore after it.
- Test: the same `a_numeric_literal_ends_at_a_separator`.

GnuCOBOL has its own exceptions. The first: after a literal with a decimal point, a minus sign and digits start another literal, and so do a minus sign, a point and digits after any literal (T0321). cobc 3.2 (measured on 2026-12-23):

| Text | cobc 3.2 |
| --- | --- |
| `ADD 1.5-2 TO A` | taken: adds 1.5 and -2, A is -0.5 |
| `ADD 1.5-.5 TO A`, `ADD 1-.5 TO A` | taken: A is 1.0 and 0.5 |
| `MOVE 1.5-2 TO A` | refused: "unexpected Literal, expecting TO", two literals |
| `ADD 1-2 TO A` | refused: `1-2` is a word |
| `78 A VALUE 1.5-A.`, `1.5E.`, `-1_2.` | refused |

- So `GC` takes them, and strict mode of the other dialects reports them (same test).
- `78 ... VALUE`, measured first (T0307), proves nothing: cobc takes a list of literals there (`78 A VALUE 1 2.`).

An operator, a relation character or a quote right after a literal is refused too (T0316), in every dialect but GnuCOBOL. This covers `+`, `*`, `/`, `**`, `=`, `<`, `>` and an opening quote right after a numeric literal, and a word, a number, an operator, a relation character or an opening quote right after a closing quote.

- None of them is a separator. An opening quote has a space or a left parenthesis before it; a closing quote has a space, a comma, a semicolon, a period, a right parenthesis or a pseudo-text delimiter after it (Micro Focus Separators, HRLHLHCLANU904).
- Arithmetic operators and relational operators have a space before and after them (Micro Focus HRLHLPDF603S001 and HRLHLHPDF60A).
- So `1*2`, `1=A`, `1'A'`, `1.5E3*2`, `'AB'TO` and `'A'"B"` are each one character-string, no literal and what follows (HRLHLHCLANU905, HRLHLHCLANU014F002).
- The other vendors say the same (T0321): ACUCOBOL-GT 8.1.3 Reference Manual 2.1.4 (p. 2-8, 2-9) and Arithmetic Expressions (p. 6-6); RM/COBOL 12 Language Reference Manual, Separators (p. 6, 7) and Arithmetic Operators (p. 205); NetCOBOL V11.1 Language Reference 1.2.1 (p. 2, 3) and rule 4 of arithmetic expressions (p. 242); ILE COBOL Language Reference 7.3, p. 40 and p. 228; NonStop COBOL Manual 862332-003, p. 58 and p. 274.
- Hitachi is reported too: COBOL2002 "supports the main functions of ISO/IEC 1989:2002" (COBOL2002 言語 拡張仕様編, 3021-3-605-60, はじめに), so ISO 2002 8.3.2 and 8.7 decide. Its 標準仕様編, which would say more, is not published online ([evidence](evidence.md#separators-of-literals-spaces-around--the-other-vendors-t0321-2026-12-23)).
- cobc 3.2 takes them all (table below), so `GC` takes them and strict mode of the other dialects reports them.
- Test: `an_operator_or_a_quote_is_no_separator` in `crates/cobaltite-parser/tests/dialects.rs`.

A string right after a closing quote is another literal (T0321). The parser took `'A'"B"` for one literal, as it takes the parts of a continued literal.

- The parts of a continued literal still make one literal: the quote which starts the continuation line is skipped text, which comes before each part.
- `MOVE 'A'"B" TO B` is refused in every dialect, as cobc 3.2 refuses it ("unexpected Literal, expecting TO"); `DISPLAY 'A'"B"` is taken by `GC`, as by cobc, and reported by the others.
- A closing pseudo-text delimiter may follow a closing quote (HRLHLHCLANU904), but pseudo-text is never parsed as literals, so `=` is refused after a closing quote whatever follows it; `REPLACE =='A'== BY =='B'==` is taken in each dialect.
- Each operator after a closing quote has a case of its own: `H'0A'*2`, `H'0A'/2`, `H'0A'**2`, `H'0A'-C`, `IF H'0A'>C`, and literals with a prefix, `X'41'TO` and `N'A'TO`. Strict mode of Micro Focus reports them and takes them with spaces.
- Test: `a_closing_quote_ends_at_a_separator`.

A sign with digits right after it is no binary operator (T0321): `+2` in `C +2` is a literal, as a binary operator has a space after it, and two operands are no expression.

- Sources: Micro Focus Arithmetic Operators (HRLHLPDF603S001); ISO/IEC 1989:2002 8.7.1 (p. 120); IBM Enterprise COBOL 6.4 Language Reference, chapter 27, Arithmetic operators (p. 267); ACUCOBOL-GT p. 6-6; RM/COBOL p. 205; NetCOBOL p. 242; ILE COBOL p. 228; NonStop COBOL p. 274.
- cobc 3.2 reads a sign and digits as a literal anywhere, so `GC` refuses `COMPUTE A = 1+2`, `1 +2`, `C+2`, `C +2`, `(C)+2`, `C+.5` and `MOVE B(C+1:2) TO B` as cobc does.
- Every dialect takes `C + 2`, `C + +2`, `C - -2` and `C * -2`; in a list of operands `+2` is the next one, so `ADD 1 +2 TO A` adds 1 and +2.
- Hitachi is reported, by ISO 2002, as above. No dialect has it, so strict mode reports it in each; without a dialect it is still taken, as Koopa took it (`signs_in_lists` of `cobaltite-interp`).
- Test: `a_sign_with_digits_after_it_is_no_operator`.

The concatenation operator `&` has a space before and after it (T0321). The page of Concatenation Expressions (HRLHLHCLANU014F006) says nothing of spaces, so other pages decide.

- Micro Focus: "&", which must be immediately preceded and followed by the separator space (Language Reference of COBOL for UNIX as reprinted for MPE/iX 5.0, issue of April 1994, page 6); Separators (HRLHLHCLANU904) has no `&` among what may follow a closing delimiter or come before an opening one.
- ISO/IEC 1989:2002 8.7.3 (p. 120); NetCOBOL V11.1 Language Reference 1.2.1 (p. 3); RM/COBOL 12: `&` is no separator (p. 6, 7), Concatenation Expressions (p. 27).
- cobc 3.2 takes `'A'&'B'`, `'A' &'B'` and `'A'& 'B'`, so `GC` takes them; Hitachi is reported, by ISO 2002 8.7.3.
- Test: `a_concatenation_operator_has_spaces_around_it`, for `MF`, `FUJITSU`, `RM`, `HITACHI`, `ISO` and `GC`.

With DECIMAL-POINT IS COMMA, a comma and digits after the exponent go on with a floating-point literal, as a period and digits do after `1.5E+3` (from the review of T0307).

- `1,5E+3,5` is refused in every dialect: cobc 3.2 reports it as an invalid floating-point literal.
- `1,5E+3.5` is taken by `GC`, as cobc 3.2 takes it, and refused by the others: the period has no space after it (HRLHLHCLANU904).
- Test: `a_floating_point_literal_with_a_decimal_comma_ends_at_a_separator`, for `MF`, `IBM`, `FUJITSU` and `GC`.

DECIMAL-POINT IS COMMA decides the decimal point of the numeric literals of each program (T0341). The parser reads the clause of every program before it parses: with the clause `1,5` and `,5` are literals and `1.5` is none; without it `1,2` is two literals.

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

Not checked yet:

- Literals in COPY, REPLACE and compiler directives take either point, while the clause does not apply to them (ISO/IEC 1989:2002 12.2.6, the note to general rule 14) ([todo](todo.md#separators-of-literals)).
- cobc 3.2 reads a minus sign right after a closing quote as a concatenation operator (`'A'-'B'` is `AB`), which the grammar does not have; `GC` takes `DISPLAY 'A'-1` as two literals, which cobc refuses.
- cobc 3.2 reads `E(C+1)` as two subscripts (it reports "'E' requires one subscript"), where the grammar takes a relative subscript.
- A binary operator right after a name, as `C+C` or `C+ 2`, is not reported, although Micro Focus and the others want a space before it too.

## Note 24: what follows GIVING and RETURNING of GOBACK

`GIVING` and `RETURNING` of `GOBACK` take one operand, not an arithmetic expression, in every dialect whose manual or compiler says what they take. Strict mode reports `GOBACK GIVING 1 + 2` for `MF`, `GC` and `ACU`, and the phrase itself for `RM` and `FUJITSU`.

| Dialect | What it takes | Source |
| --- | --- | --- |
| `MF` | an integer, an identifier, `ADDRESS OF` | GOBACK, HRLHLHPDF908 |
| `ACU` | a numeric literal or a data item, with or without `RETURNING` or `GIVING`; no `RAISING` | ACUCOBOL-GT 8.1.3 Reference Manual, p. 6-229, syntax rule 2 |
| `GC` | a literal of any class, a figurative constant, an identifier; `RAISING` | cobc 3.2, measured 2026-12-23 |
| `RM` | no phrase, and no `RAISING` | RM/COBOL 12 Language Reference Manual, p. 328 |
| `FUJITSU` | no `GOBACK` statement at all | NetCOBOL V11.1 Language Reference (B1WD-3304-05ENZ0), 6.4 |
| `HITACHI` | not known: only the extensions volume of the language manual is here (3021-3-605), without `GOBACK` | – |

What cobc 3.2 does with `GOBACK RETURNING` (the same with `GIVING`):

| Operand | cobc 3.2 |
| --- | --- |
| `1`, `1.5`, `-1`, `+1`, `"1"`, `X"01"`, `ZERO`, `A`, `A(1:1)`, `FUNCTION LENGTH(A)`, `LENGTH OF A` | taken |
| `1 + 2`, `A + 1`, `A * 2`, `-A`, `(1)` | refused: "syntax error" |
| `ADDRESS OF A`, a pointer | parsed, then refused as a `MOVE` to `RETURN-CODE` |
| `GOBACK 1` (no keyword) | refused, under `-std=acu` too |

Without a dialect the parser still takes an expression there, as Koopa did, and now also an alphanumeric literal or a figurative constant (`GOBACK GIVING "foo"`), as GnuCOBOL does; Hitachi has no mark, so no literal is reported for it. That NetCOBOL has no `GOBACK` at all is not reported yet. Test: `goback_gives_one_operand` in `crates/cobaltite-parser/tests/dialects.rs`.
