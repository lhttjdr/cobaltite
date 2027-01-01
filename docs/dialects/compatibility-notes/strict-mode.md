# Strict mode and reserved words of Micro Focus

English · [简体中文](../../zh/dialects/compatibility-notes/strict-mode.md) · [日本語](../../ja/dialects/compatibility-notes/strict-mode.md)

Part of [Notes on the versions table](README.md). Related: [all docs](../../README.md)

<a id="note-4"></a>

## Note 4: strict mode by level of Micro Focus

Strict mode goes by each level of 2.1 to 12.0 (levels 16 to 24). A level changes the reserved words, and syntax which needs a word is only there where the word is reserved (HRLHLHNOTN); the marks of the grammar with a level (`MF<20`, `MF>=21` and the like) do the rest.

The tests of the diagrams check it (`diagrams_of_micro_focus` in `crates/cobaltite-parser/tests/diagrams.rs`):

- Each specification gives the versions whose image has the diagram, and their levels must take each sentence; the levels of the other versions of the diagram must report what those cannot make.
- A diagram which 2.1 does not have says with `before:` whether the levels before its first version report its syntax, which came with that version by the lists of changes (Cumulative Changes 12.0, and that of Visual COBOL for Visual Studio 10.0), or take it, as another page or an older image has it. The test fails on one without `before:`.
- Each version from 2.1 on is measured as its own dialect: marks of the product tell the versions of one level apart (3.0 and 4.0 are 19, 8.0 and 9.0 are 22), and a bare level stands for its latest product. Managed code is not told from native: where the pages of one version differ, it takes what either has, and the `known:` lines of the specifications name each such sentence with its pages.

Other cases:

- Qualification with `::` (9.0) is reported by the analysis, not by the parser (`qualification_with_colons` in `crates/cobaltite-interp/tests/micro_focus.rs`).
- What 10.0 left out of 9.0 (a literal after `THROUGH` in `PERFORM VARYING` and the others named [above](diagrams.md#micro-focus-diagrams), and parameterized sections) is reported at level 23 (`MF:VC-10.0`), by the marks `MF<23 MF>=24` and `MF=23` of the grammar (`=` marks one level): the English pages of 11.0 and 12.0, level 24, draw it again. The levels before 9.0 report it too, as none of their pages has it.
- Before 3.0 the Language References are here in part, and their diagrams are images only ([above](diagrams.md#micro-focus-diagrams)): the levels before 19 go by the reserved words, the lists of changes (below) and the marks of the grammar, and strict mode stays ◐ for those before 2.1. From 2.1 on each version is measured: note 4 of the [version table](../compatibility/README.md) gives what each reports and its sourced exceptions.
- Enterprise Developer 2.1 to 2.3 Update 2 (levels 16 to 18) are checked as the later levels are ([below](#micro-focus-2x)).
- For all levels: `FLAG"BS2000"`, `"MVS"` and `"SAA"` with `FLAGAS"S"` or `"E"` are refused, as no icon stands for them, and `FLAGCD` is refused.

<a id="micro-focus-2x"></a>

### Enterprise Developer 2.1 to 2.3

Levels 16 to 18 are measured as the later ones: Enterprise Developer 2.1, 2.2, 2.2 Update 1, 2.2 Update 2 and 2.3, and Visual COBOL and Enterprise Developer 2.3 Update 1 and 2 (levels 16, 16, 17, 18, 18, 18 and 18). Every picture of these versions is settled (`settled` of `MICRO_FOCUS` in `crates/cobaltite-parser/tests/diagrams.rs`): each family names the version, begins with a later one or ended before it. Strict mode is ✔ ([note 4](../compatibility/README.md)).

- A spec names one of them where the picture of that version (`reference/micro-focus/enterprise-developer-<v>-ja`) draws the syntax of the image of 3.0 which it transcribes. That is so for 549 of the 678 families in 2.1 and 2.2, 560 in 2.2 Update 1, 566 in 2.2 Update 2, 574 in 2.3, 576 in 2.3 Update 1 and 578 in 2.3 Update 2, specs `@2.1-…` included; the test prints these counts.
  - Most of these pictures have the same bytes as the image of 3.0, also where the page of 2.x has another name (`lrpdfb13.gif` of `PERFORM` is on `HRLHLHPDFB01` in 2.x, on GUID-FF194F09 in 3.0).
  - The others are drawn again in Japanese (`atrwri01.gif` of the report writer for `HRLHLHRWRI01IMG`, `lrpdf216.gif` of the repository paragraph for its nine specs). They were read one by one against the spec; a `#` line of the spec names the picture.
  - The pages of 2.1 and 2.2 link to `Lrpdf616.gif` to `Lrpdf623.gif`, the table of relational operators, which the first download lacked; the site serves them as `lrpdf…`, with the bytes of the images of 3.0 (reference/README.md).
- Their levels must take each sentence of those specs, and report what a later version draws beyond them.
- Each version has its own `known:` lines, with the page of 2.1 to 2.3 Update 2 or the entry of the lists of changes on which an exception rests; no line of level 19 covers another level.
- `by_level` and `before:` start at 2.1: each family which 2.x lacks says `before:`, and its value is checked at the levels of 2.1 to 2.3 Update 2 as well. `before: accepted from <version>` names the version with which the syntax came: `NAME`, `TYPE` and `SUPPRESS` of XML GENERATE from 2.2 Update 2 (GUID-117DEEB2, GUID-846684AB), `CONSTANT` on a field from 2.2 Update 1 (GUID-E062B05B), by the Cumulative Changes of 12.0, pp. 84 and 88.
- Syntax which came after 2.1 has marks of the grammar (evidence: [evidence.md](../../evidence/README.md), "the English pictures of 2.1 to 2.3 left on amc").
  - Marks by level (`Cobol.kg`, `Directives.kg`; the test `micro_focus_2x_later_syntax_by_level`):
    - From 19: the managed contains-expression, `[x:y]` and property initializers, and `NOT AT END` or `NOT INVALID KEY` before the phrase without `NOT` in `READ` (in order they stay unflagged; HRLHLHPDFB03 of 2.1 to 2.3 Update 2 and HRLHLHPDFB02 of the English 2.1 draw the fixed order).
  - Marks of level 20 and 21 (the test `micro_focus_syntax_of_levels_20_and_21`):
    - From 20, as 5.0 to 11.0 draw and 2.1 to 4.0 do not: `NOT ON SIZE ERROR` before `ON SIZE ERROR` in `COMPUTE` (HRLHLHPDF816IMG), `GOBACK GIVING ADDRESS` without `OF` (HRLHLHPDF912IMG), `STATIC` and `VOLATILE` in a file description (HRLHLHPDF301IMG), and identifier-8 without `WHEN` in the `SUPPRESS` phrase of `XML GENERATE` (HRLHLHPDFC0G).
    - From 20: more than one operand joined by `OR` after `BEFORE` and `AFTER` in `INSPECT` (HRLHLHPDF90C of 7.0 on). HRLHLHPDF917IMG to 920IMG of 3.0 to 6.0 have one operand, but 5.0 and 6.0 have the message COBCH0753, "OR phrase in INSPECT BEFORE/AFTER" (HRERRHSERRJG), and no page says that it is an error, so it is not reported there.
  - Marks of managed syntax and of the product (the test `micro_focus_syntax_by_product`):
    - From 2.2: `PARAM` and `PARAMETER`, default values of parameters (Cumulative Changes 12.0, p. 92), and `PERFORM USING` (COBCH1660, GUID-2AE60433 of 2.2; no page of 2.1 has it).
    - From 2.3: `INVALID KEY`, `NOT INVALID KEY` and the end marker after a literal key or a value in `DELETE` of a collection (GUID-D45B9275), a constant field without a type and without a value (GUID-AD6B1202), `=` for `TO` in `SET` (GUID-EB68BB01), `SERIALIZABLE` (GUID-FCE41781), `NUMERIC SIGN TRAILING` without `SEPARATE` (GUID-120E9C49), `BINARY(n)`, `COMP-4(n)` and `COMP-5(n)` (GUID-19C46888), and `ATTRIBUTE-ID` and `[ANY]` (Cumulative Changes 12.0, p. 81).
    - From 2.3 Update 1: `VOLATILE` and generic iterators (Cumulative Changes 12.0, p. 75), and `ACCEPT FROM DATE-AND-TIME` and `DAY-AND-TIME`: the reserved words from 2.3 Update 1 on have both (HRLHLHARES01U005), though lrpdf802 of 2.1 to 3.0 does not draw them; HRLHLHPDF801 of 4.0 does.
    - From 2.3 Update 2: `FINAL`, `OVERRIDE`, `REDEFINE` and `FOR` of a property or an event (GUID-AD6B1202).
    - Up to 3.0: `SHARING WITH READ ONLY` (lrpdf206 to 209 of 3.0; the test `micro_focus_by_the_diagrams_of_3_0`).
    - From 4.0: `ACCEPT FROM ENVIRONMENT` (format 6), `ON EXCEPTION` and `ON OVERFLOW` of `CHAIN`, `COMPUTATIONAL(n)`, `ADDRESS OF` before `UP` and `DOWN` in `SET`, `ADDRESS`, `LENGTH` without `OF` and `SIZE` without `IS` in `INVOKE` (lrpdf922 of 2.1 to 3.0 underlines them, 4.0 does not), identifiers and expressions among the values of `SET CONTENT`, one value alone too, and `AT` with `POSITION NUMBER` or `POSITION IS` in `ACCEPT` and `DISPLAY` (HRLHLHPDF804IMG, 805, 821 and 822 of 2.1 have `COLUMN` and `COL` there).
    - From 7.0: `DYNAMIC LENGTH` and `SET LENGTH OF` (HRLHLHPDFC03), `TEST-DATE-YYYYMMDD` and `TEST-DAY-YYYYDDD` (Cumulative Changes 12.0, p. 45).
    - From 9.0: `OCCURS ... COUNT IN` (HRLHLHPDF40F); with `PREPROCESS(PREXML)` it is of the XML syntax and at every version (BKDIDIXMLES007). In 9.0, 11.0 and 12.0, not in 10.0: `CONTENT-OF` (GUID-1DA1E20E) and parameterized sections with their arguments (GUID-B01D26E1, GUID-BDFEB990).
    - At every version from 2.1: `ATTACH`, `DETACH`, `RUN` of a delegate and delegates combined with `+` and `-` (HRLHLHCPRO01U944 of the English 2.1), `INVALID KEY` and `END-READ` after a literal key in `READ` of a collection (the example of GUID-07B98262), and statements of a constructor without the header of the procedure division (the example of GUID-AD6B1202).
    - From 4.0: `ITERATOR-ID SELF` (GUID-A1AEE158).
    - From 6.0: `NULLABLE` (GUID-40C97453).
    - From 7.0: `PERFORM VARYING AUTO` (the examples of GUID-F371F594 of 7.0 to 11.0 and GUID-6F526207 of Visual COBOL 8.0) and `AS FIXED LENGTH` in `CALL` (the rules of HRLHLHPDF804 of 7.0 to 11.0; the drawing of 12.0).
    - In 9.0 and 12.0: an arithmetic expression after `SIZE` of `TABLE OF` (GUID-CF0C407E; the others draw GUID-0B8BD1F7).
    - In 12.0 alone: `TYPE TO` (GUID-BAE7479C), `EXTENSION` of an iterator (GUID-CCCCC604), `ABSTRACT` after the phrases of a property (GUID-718D1097), `NOT INSTANCE OF` and `NOT CONTAINS` (GUID-8A3CA9A1), argument-2 and argument-3 of `ULENGTH`, `CONSTANT` in `ENTRY`, `SET LENGTH OF … UP BY`, `COUNT BYTES` and `COUNT CHARACTERS` in `JSON GENERATE`, and control literals.
  - Marks by product, where 2.3 Update 1 or 2 draws what 2.3 does not, all three of level 18 (the test `micro_focus_2_3_updates_by_product`). `MF:LEVEL-18` stands for 2.3 Update 2, the latest product of the level; `MF:VC-2.3` and `MF:VC-2.2-U2` report these.
    - From 2.3: in `ACCEPT` and `DISPLAY` an alphanumeric literal after `AT`, `COLUMN` and `COL`, `AT` before `POSITION`, and `NEXT SENTENCE` after `ON EXCEPTION` of `ACCEPT` (the chapter for RM/COBOL, GUID-279929B9 and HRLHLHDRMF07IMG; HRLHLHPDF805IMG and 822 of 2.1 have none of them). `POSITION` without `AT`, also with a literal, is in the chapter of 2.1 too.
    - From 2.3 Update 1: `NOT` before `>=`, `<=`, `GREATER THAN OR EQUAL TO`, `LESS THAN OR EQUAL TO`, `EQUALS` and `EXCEEDS` right after the subject of a relation condition (GUID-5654E958; not in HRLHLHPDF605IMG of 2.1 to 2.3). After `AND` and `OR` the `NOT` is the logical operator, which 2.1 has (HRLHLHPDF60Q), and `START` has pictures of its own with it (HRLHLHPDFC17IMG).
    - From 2.3 Update 2: in `METHOD-ID`, `FINAL` together with `STATIC` or `EXTENSION`, also with other phrases between them, and `FOR TYPE` (GUID-E8D2C1D1; GUID-8A2449BE of 2.1 to 2.3 Update 1 draws alternatives and `FOR interface-name`); `EQUALS` in `COMPUTE` (the notation page HRLHLHNOTN of 2.3 Update 2 draws the boolean `COMPUTE` with it as its example, GUID-DAF10DD2, and that of 2.3 Update 1 does not; HRLHLHPDF816IMG and GUID-AC747432 of 2.1 to 2.3 have `=` and `EQUAL`). Before an arithmetic expression `EQUALS` is from 5.0 (HRLHLHPDF816IMG); before an item or a function alone 2.3 Update 2 to 4.0 take it, as that can be boolean.
    - From level 24: `IMPLEMENTS` of the `OBJECT` paragraph without its period (HRLHLHPDZ114IMG of the English 11.0 and 12.0; the Japanese pages to 11.0 draw the period), and `CUSTOM-ATTRIBUTE IS` after a parameter or the returned item of the procedure division header without `AS` (GUID-A39F9673 of the English 11.0 and 12.0; HRLHLHDPF602 before has the clause inside the `AS` phrase alone).
    - From 2.3 Update 1: the class tests DBCS and KANJI (HRLHLHDBCS0ZU903 of ED23U1, ED23U2 and VC23U2 draws GUID-30277FCB; that of ED21 to ED23 says they "are not supported"). JAPANESE is older and stays at every level.
    - From 2.3 Update 1 too: `$REGION` and `$END-REGION`, by the Cumulative Changes of 12.0 (p. 75), the later manual, where the pages of 2.3 Update 1 are silent: GUID-9D3EA245 answers 404 in ED23U1, whose HRLHLHCOMP0J names `$IF`, `$ELSE`, `$END` and `$DISPLAY` alone; ED23U2 and VC23U2 are the first with the page (GUID-C858519F).
    - From 2.3 Update 2: `TRUE` and `FALSE` as the value of a level-78 item (HRLHLHPDF402 of ED23U2 and VC23U2 draws HRLHLHPDF310IMG of 3.0).
  - `known:` lines with their pages, where the grammar takes the same words from another page of that version, or a list of changes dates the syntax: `RECORD DELIMITER` (format 1 of the file control entry of 2.1), `CALL BY CONTENT` and `BY VALUE` with an arithmetic expression (format 2 of `CALL` of 2.1), `USAGE BIT`, and `BINARY`, `COMP-3`, `COMP-4`, `COMP-5` in the RM chapter (GUID-BA7A2ACD of 2.1), `=` in the native `SET` formats and `(n)` from 2.3 (pages of 2.3), several receiving items of `SET` (format 1 of 2.1), `ENTRY` with a literal and the repeated groups of `SET ... TO TRUE` (English pictures of 2.1), `KEY` and `VALUE` of `PERFORM VARYING` and of `READ`, `WRITE`, `REWRITE` and `DELETE` of a collection (Cumulative Changes 12.0, p. 101), `WRITE` of a list (formats 1 and 3 of `WRITE` of 2.1), a constant field with `VALUE` alone (format 4 of 2.1), the declaration of the iterator (Cumulative Changes for VS 10.0, p. 90), the access modifier and the attribute clause of `ITERATOR-ID` (the method header of the managed COBOL reference of 2.1, GUID-CCCCC604, with bytes of its own), `AS`, the access modifiers, `OVERRIDE`, `REDEFINE`, `FINAL` and `ABSTRACT` alone in `METHOD-ID` (`HRLHLHPDFX06` of 2.1), the method signature from 17 (Cumulative Changes 12.0, pp. 87 and 88), and in the RM chapter `AT` identifier, `MODE IS BLOCK`, `WITH` with a screen phrase and `ON EXCEPTION` of `ACCEPT` and `DISPLAY` (formats 5 of `ACCEPT` and 3 of `DISPLAY` of 2.1); also `COLUMN` and `COL` without `AT` there (the same formats underline `AT` only before the identifier), `PERFORM USING` from 2.2 to 2.2 Update 2 (COBCH1660, GUID-2AE60433 of 2.2), `EQUAL` in the boolean `COMPUTE` (GUID-AC747432 of 2.1), the phrases of `METHOD-ID` in any order (`method-id Min using T static`, GUID-C9A2889E of 2.1) and the access modifier of a constructor (GUID-09EFFEEC of 2.1).
  - These levels have no gap of their own: what they take without a source, level 19 takes too, by the same `known:` lines.
  - A picture which only the amc site of a version holds, with no readable page of that version naming it, does not date the syntax alone.
- Pictures of 2.x which draw other syntax than 3.0 get specs of their own, with the marks of the grammar for 16 to 18 which they need: the qualification by the name of a communication description (`lrclan20.gif`, `lrclan26.gif`), the relation condition without `NOT` before `>=` and `<=` and without `NOT EQUALS` and `NOT EXCEEDS` (`lrpdf605.gif`), subscripts without arithmetic expressions (`lrclan24.gif`), and others.
- Every family names 2.1, has a spec of its own for 2.x, or says `before:` (2026-12-22). The pictures which the English pages of 2.1 reference date 2.1 where the site of 2.1 (ED21) serves them: the PM accepted ED21 on 2026-12-25, as 139 of its 140 pictures which the Wayback Machine captured have the bytes of the capture. In ED22U1, ED22U2 and ED23, picture bytes alone date nothing, as amc serves files of 3.0 in those bundles. A picture which a readable page of the bundle names, kept in `reference/`, dates that version (PM 2026-12-25):
  - GUID-F9CE37EA, `STRING` of JVM COBOL, named by the page GUID-0BD5F787 of ED23 (2.3);
  - GUID-7FC564F6, `REWRITE` of a collection, named by the page GUID-54161CCB of ED23 (2.3).
    - Its `FROM` literal is taken from level 16 anyway, as its `KEY` literal: the example of GUID-54161CCB has it from 2.1 on, and COBCH1644 of 2.2 to 2.2 Update 2 (GUID-CE0C473B) names it the correct form (PM 2026-12-25).
- `ENUM-ID` keeps PARTIAL, FINAL, ABSTRACT and CUSTOM-ATTRIBUTE at levels 16 and 17 only (2026-12-25). The Japanese HRLHLHPDFX13 of 2.1 to 2.2 Update 1 draws them (lhpdfx15), and the Japanese pages are the source; the English 2.1 and 2.2 Update 2 on draw ENUMID2010IMG without them, so no spec has them now (test `micro_focus_enum_id_modifiers_of_lhpdfx15_at_16_and_17`).
  - By ED21 the specs of 3.0 of `OPERATOR-ID` (with `B-NOT`, `B-LEFT`, `B-RIGHT` and `EXTENSION`, so the grammar takes them at every level), `ITERATOR-ID`, `STOP ITERATOR`, format 5 of `INSPECT`, `USE FOR DEBUGGING`, the native `CLASS-ID` and `XML PARSE` name 2.1, and the Japanese 2.x specs which drew less were dropped. `XML GENERATE` of 2.1 has the picture of 2.2 to 2.2 Update 2.
  - The test `micro_focus_operators_from_2_1_operatoridext2010img` pins the operators at every level from 16.
- The 15 pictures which a page of 2.x names and which have the bytes of 3.0 (stored in `reference/micro-focus/enterprise-developer-3.0-ja`) are checked against the text of that page: it agrees with 11; for four (DISPLAY, EXIT, the method and MOVE of the managed COBOL reference) a part rests on the picture alone, which their specs say. The specs of 2.x write their operands with the names of 3.0 where the text of 2.1 means the same items (the relation conditions of HRLHLHPDF60B and 60C), and read the brace of ACCEPT and DISPLAY of the chapter for RM/COBOL version 2.0 as 3.0 does, so that no check differs by naming or by drawing alone.
- The managed COBOL reference of 2.x (www.amc.rocketsoftware.co.jp/manuals/ED21 to ED23) is checked the same way: each of its families names the 2.x versions whose page draws it, has a spec `@2.1-2.2U2` or the like, or says `before:` (docs/evidence/README.md).

<a id="micro-focus-12"></a>

### Visual COBOL 12.0

12.0 has the level of 11.0 (24); marks of the product tell the two apart, so `MF:VC-11.0` reports what 12.0 added. Every syntax image of its Language Reference and its JVM COBOL reference was compared with the specifications by 2026-12-20, and 653 specification files have 12.0. The strict mode of both is ✔, as neither has a gap (note 4 of the [version table](../compatibility/README.md)).

How its English Language Reference was compared with that of 11.0, by the `data-hash` of each of its 571 images:

- 556 have the same bytes as in 11.0; 6 are new, 5 changed and 2 gone.
- 467 specifications have 12.0 in their versions: 432 whose image of 12.0 is that of 11.0 and has the size of the Japanese image which the specification transcribes, and 35 of the 82 images of another size which have the syntax of their specification (below).
- The 11 new and changed diagrams have specifications of 12.0 (`@12.0`, and `lists/b12.tsv` for the 7 images with new names).

What the grammar takes from them at 12.0, and reports at the versions before, 11.0 too:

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
- `OCCURS ... COUNT IN data-name` (OCCURS format 4) from 9.0: the English pages of 9.0 draw it first, those of 7.0 and 8.0 do not (The OCCURS Clause, GyHFf_dA_o7BdlHw5wlU5w; HRLHLHPDF40F), and no list of changes names it; `MF:VC-8.0`, also of level 22, reports it;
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
- 11 diagrams of 9.0 which 10.0 left out are drawn again by the English pages of 11.0 and 12.0 (the PERFORM of JVM COBOL by 12.0): parameterized sections, CONTENT-OF, CALL format 2 (with ON EXCEPTION, `@12.0`), the ENTCOBOL compilation group, qualification and identifier format 1. The grammar takes them from level 24 again and reports them at 23, as the PERFORM phrases.

The grammar takes at level 24: VALUE with an arithmetic expression, `**` and the bitwise operators in constant expressions, POINTER TO typedef-name, ASYNC of METHOD-ID, a conditional expression in SET format 20; at 12.0 alone: `[IS] [NOT] CONTAINS`, `NOT INSTANCE OF`.

### By the lists of changes

The lists of changes are Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0, CC, and from Net Express to Visual COBOL for Visual Studio 10.0, VS, which agree; 2010 R4 is taken as level 16, the first with a product known to be of it, 2.1. What they list is reported at the level before in strict mode.

From level 16:

- the `SYNC` modifier of a method (2010 R4, CC p. 104, VS p. 95; lrpdf109 of Enterprise Developer 2.1 to 4.0, the same image in all, is the page of the native method header and has none of the managed syntax of those versions);
- `CREATE`, `RESET` and the `KEY` and `VALUE` phrases of `READ`, `WRITE`, `REWRITE`, `DELETE` and `PERFORM VARYING`, which came with `LIST` and `DICTIONARY` (2.0, CC p. 101; these two are names of types, not reserved words);
- subscripts in square brackets (2.0, CC p. 102);
- `METHOD` before a method group (2.1, VS p. 88; on JVM with 2.1 Update 1, CC p. 95, which is the target, not syntax);
- `PARAM` and `PARAMETER` before a named argument, while a name and `=` alone stay, as custom attributes had them before, and optional parameters (2.2, CC p. 92; `MF:VC-2.1`, also of level 16, reports them).

From level 17: parameters and `RETURNING` in the header of a method, an indexer, an iterator, a constructor and a delegate, and `CONSTANT` on a field (2.2 Update 1, CC pp. 87 and 88).

From level 18, by the product named in parentheses:

- `ANY` as a type argument, as in `TYPE OF type-name[ANY ...]` (2.3, CC p. 81);
- `USING` in `ITERATOR-ID`, a generic iterator, which the grammar did not have before (2.3 Update 1, CC p. 75; GUID-EE7AAA74 names the iterator among the contexts of the generic `USING` phrase);
- the class conditions `DBCS`, `KANJI` and `JAPANESE` (CC p. 76; HRLHLHDBCS0ZU903 of Enterprise Developer 2.1 and lhdbcs0z of Net Express and Server Express 5.0 say that the `DBCS` and `KANJI` tests "are not supported", and the page of 3.0 tells what all three do);
- the directive `NATIONAL`, by which numbers and edited items have `USAGE NATIONAL` (2.3 Update 2, CC p. 72; national items are refused at every level).

Nothing to mark:

- the RM/Panels syntax (2.3 Update 1, CC p. 76), which is the program runpan2.cob, its copybooks and an ADISCTRL configuration under `DIALECT"RM"` (GUID-30E5A736, GUID-3623E30C of Visual COBOL 8.0);
- the "portable syntax for SET - set[string]" of 5.0 (CC p. 57), whose form no page tells: the `SET` pages of 4.0 and 5.0 (HRLHLHPDFC03, GUID-F54BF74D) are the same, text and images, no page here has `>>SET`, and two web searches found nothing (2026-12-17).

A type-of-expression (`TYPE OF type-name`), a primary-expression (GUID-CF8F85BD), was skipped, alone and before a member, and is taken now.

Tests: `micro_focus_managed_by_the_lists_of_changes` in `crates/cobaltite-parser/tests/dialects.rs` and `micro_focus_levels` in `crates/cobaltite-rules/src/options.rs`.

Each language item of these lists, from 2010 R4 to 10.0 (CC pp. 32 to 104), was gone through on 2026-12-17, 52 in all: `docs/dialects/compatibility-notes/mf-item7.tsv` gives for each its version, level, page, kind and what was done with it. None is left open.

### Constants of conditional compilation

From 9.0 on the compiler defines constants of conditional compilation itself, each without a value, for `$IF ... DEFINED`:

- `__unix` or `__windows` for the platform which compiles;
- `__dotnet`, `__jvm` or `__native` for the code it compiles to.

Sources: the pages of `$IF` and `$DISPLAY` of Visual COBOL and Enterprise Developer 9.0, HRLHLHCOMP0N and HRLHLHCOMP0K; CC p. 37 and VS among what 9.0 added.

Which versions define them:

- They are defined for `MF:VC-9.0` and later, `MF:LEVEL-22` and `MF`, not for `MF:VC-8.0`, also of level 22, whose pages do not have them.
- The pages of 8.0 do not have them. The English pages of 11.0 and 12.0 do (F_OHIvRdNqw_07PRG8U6Yw, 92iUBR5~NysOsdQ2WkhOnw); only the Japanese ones of 10.0 and 11.0 do not.

How their values are set:

- The platform is that of the rules (`platform = "windows"` or `"unix"`), not the computer Cobaltite runs on. `-D __windows` or `-D __unix` gives it too (then the other is not defined).
- Where it is not known, a condition of `$IF`, `$ELIF`, `>>IF` or `>>WHEN` with one of them, and a `>>DEFINE`, is worked out for both. The same result is taken; otherwise the program is refused, telling how to give the platform ([guide](../../using/directives.md#conditions-of-if-and-if)).
- No page tells whether `>>IF` knows these constants. With a platform they count there as in `$IF`.
- `run`, `compile` and the other commands count as native code, `cobaltite java` as `__jvm`; nothing is `__dotnet`, as there is no .NET code here.
- Names given with `-D` are defined with them.
- A name of a condition may start with underscores, for Micro Focus alone; before, `$IF __native DEFINED` was an unknown condition and both branches were compiled.

Checked too, without more: the same two pages of 8.0, 10.0 and 11.0 (amc, VC80, VC100, VC110, and Enterprise Developer 11.0); the English pages of microfocus.com refuse automated requests.

Tests: `constants_which_micro_focus_defines` in `crates/cobaltite-parser/tests/dialects.rs` and `crates/cobaltite-backend/tests/backend.rs`, `compiled_as_native_code` and `platform_constants_not_known` in `crates/cobaltite-interp/tests/micro_focus.rs`, `compiled_for_the_jvm_or_natively` in `apps/cobaltite-cli/tests/input.rs`.

<a id="note-5"></a>

## Note 5: reserved words of each Micro Focus version

Each version takes the table of reserved words of its own product (`words/mf`), and `MF"n"` in the source chooses its words up to that level (HRCDRHCDIR4E). A level above that of the version is refused, as no manual says what it does.

The tables:

- Appendix D of the Language Reference of COBOL 3.2 (HP's reprint for MPE/iX 5.0) as its release notes (`changes.1`) correct it, for COBOL 3.2 ([dialect-versions.md](../dialect-versions.md#mf-3-2-version));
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

### Words that no table reserves

A word that the table of a version does not reserve is a name wherever a data name goes, also where other dialects have it as a keyword. Test `words_which_are_names_elsewhere` tries every word of the grammar for each version and level; the words that are still keywords somewhere are listed in `crates/cobaltite-parser/tests/names_elsewhere.tsv`, and any change to that list fails.

- The phrases of the screen in `DISPLAY` and `ACCEPT` (`BLINK`, `BELL`, `HIGHLIGHT`, `REVERSE-VIDEO`, `AUTO`, `SECURE`, the colours and the like) are taken only after `WITH`, which is underlined (format 3 of `DISPLAY`, HRLHLHPDF80D; format 5 of `ACCEPT`, HRLHLHPDF801; "a WITH phrase" in format 3 of `lhpdf80d` of Server Express 4.0 SP2). Without `WITH` the word is another operand if the program declares it: `DISPLAY A BLINK` then displays the item `BLINK`. If it does not, strict mode reports `BLINK` as a phrase without `WITH`. With `PREPROCESS"window1"` only `BEFORE TIME` of `ACCEPT` needs no `WITH` (BKUIUIWNSYS003F001). Test `micro_focus_screen_phrases_after_with_hrlhlhpdf80d`.
- `BOLD`, `BLINKING`, `UNDERLINED`, `COLOR`, `COLOUR` and `SCROLL` are no phrases of Micro Focus after `WITH` either: no version draws them (HRLHLHPDF80D, HRLHLHPDF801), and the table gives them to ACUCOBOL-GT alone (column ACU of HRLHLHARES01U005 of 2.3 Update 2). `DISPLAY A WITH BLINK BOLD` displays `A` and then the item `BOLD`; if the program has no such item, strict mode reports the phrase. Test `micro_focus_words_which_are_no_phrases_after_with_hrlhlhpdf80d`.
- `NEW`, `DECIMAL`, `RAISE`, `END-TRY` and `CONDITION-VALUE`, and from 2.3 Update 1 on `CREATE`, `DECLARE` and `END-SYNC`, are reserved only for managed COBOL (column MGD of HRLHLHARES01U005, before 2.3 Update 1 column NET). `CONSTANT`, `EXCEPTION-OBJECT` and `BIT` are reserved only with `ISO2002` (column I2), below the levels which reserve some of them for every program. `AWAIT` is in no table.
  - What makes code managed is the directive `ILGEN` or `DOTNET` for .NET COBOL, or `JVMGEN` for JVM COBOL. None of them is allowed in `$SET` (HRCDRHCDIRBL, HRCDRHCDIRCR and GUID-A042F670 of 2.3 Update 2), so a source does not say which it is. The defaults are `NODOTNET`, `NOJVMGEN` and, for .NET COBOL, `ILGEN"MAIN"` from 2.3 Update 2 on (`NOILGEN` up to 2.3 Update 1).
  - Without these directives, a program that defines an item, file, index or paragraph of such a name is taken as native, and the word is a name throughout it. For the words of managed COBOL this follows from the pages: such words are reserved "only when the appropriate dialect-control directive is present" (HRLHLHNOTN of 2.1). For `CONSTANT`, `EXCEPTION-OBJECT`, `BIT` and `AWAIT` it is inferred; no page says that a managed program cannot define them.
  - In a program that defines none, the words are keywords of the managed statements, with these directives or without. A paragraph named `RAISE`, `END-TRY` or `END-SYNC` does not count, as `RAISE.` is also a statement; if it is the only such name, it is still read as the statement.
  - With `ILGEN`, `DOTNET` or `JVMGEN` from outside the source, strict mode reports an item whose name the table of that version has in column MGD (or NET). `BYTE` is in it from 4.0 on, `ATTACH` and `NULLABLE` from 6.0 on, `PARENT` from 2.3 Update 1 to 5.0.
  - Tests `micro_focus_managed_words_are_names_in_native_code_hrlhlhares01u005`, `micro_focus_managed_words_as_keywords_hrlhlhares01u005` and `micro_focus_managed_words_of_each_version_hrlhlhares01u005`.
- `END-EXEC` is in no table: only `EXEC` takes it, at its end. `VALIDATE` is reserved only with `ISO2002` (column I2), and Micro Focus has no `VALIDATE` statement, so the word does not start one. Test `micro_focus_end_exec_is_a_name_hrlhlhares01u005`.
- With `MS"2"` the table reserves `SCREEN` at every level (column MS(2) of HRLHLHARES01U005), so the screen section is accepted below level 3 too; it is not accepted with `MS"1"`. Test `micro_focus_screen_section_with_ms2_hrlhlhares01u005`.
- NetCOBOL and ILE COBOL are the same for the phrases of the screen: `WITH` is underlined in format 2 of `ACCEPT` and `DISPLAY` (NetCOBOL V12.2 Language Reference, pp. 492 and 495), and is on the main line of the with-phrase (ILE COBOL 7.3 Language Reference, pp. 267 and 312). RM/COBOL is not: the examples of its manual leave `WITH` out (pp. 311 and 400), so its words stay keywords after an item. Test `fujitsu_and_ile_screen_phrases_after_with`.
- In NetCOBOL the phrases after the item (the position, `FROM CRT` or `UPON CRT`, `MODE IS BLOCK` and `WITH`) may come in any order, in `ACCEPT` as in `DISPLAY` (rule 3 of format 2, pp. 493 and 496 of the V12.2 Language Reference; the same rule is in V10.2, pp. 471 and 473). Test `fujitsu_screen_phrases_in_any_order_p493_p496`.
  - Strict mode does not report a phrase written twice, such as `ACCEPT A AT 0101 AT 0202`, though the format has each phrase once. It is the same in `DISPLAY`, and for Micro Focus and RM/COBOL.
  - `cobaltite run` refuses a second position with the run rules of Micro Focus. With those of NetCOBOL alone it refuses every program, as they do not tell how programs are executed. Test `a_second_position_is_refused`.
- Words of syntax that a dialect does not have, such as `EXECUTE` for `EXEC`, `POS`, `NESTED`, `XML` and `ALLOCATE` in NetCOBOL, are names there, and strict mode reports the syntax. Test `words_of_syntax_which_a_dialect_does_not_have`.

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

◐: 13 to 15 rest on these lists, as no table of Net Express 6.0 SP1, 5.1 WrapPack 5, Studio Enterprise Edition 6.0 or Visual COBOL R1 was found, neither a `lhares01.htm` nor a `HRLHLHARES01.html` (2026-12-17, checked again 2026-12-18; search record in [evidence.md](../../evidence/micro-focus.md#mf-reserved-words-13-15)).

### Server Express 4.0, 5.0 and 5.1

- Server Express 5.0 has the table of Net Express 5.0 (`lhares01.htm` of `supportline.microfocus.com/Documentation/books/sx50/` in the Wayback Machine, seven captures of 2006 to 2012 with one digest), not the Japanese `lhares01.htm` of `SE50` and `SE51` on the amc mirror (2006), which is the table of Net Express 4.0 without the `NESTED` of 4.0 SP1, so not brought up to date.
- Server Express 4.0 without a service pack and 5.1 have no table here. These are left as they are: no table of these products is to be had (2026-12-17; search record in [evidence.md](../../evidence/micro-focus.md#mf-reserved-words-server-express)).

### 10.0 to 12.0

12.0 takes the Reserved Words Table of its Language Reference on docs.rocketsoftware.com (`jutqn6Ry1JwIvl3NwdEOsg` of Visual COBOL 12.0 for Eclipse (Windows), edition of 2026-12-02, in English; the same in Enterprise Developer 12.0 for Eclipse and Visual COBOL 12.0 for Visual Studio; `reference/micro-focus/visual-cobol-12.0-en/`).

- Its levels end at 24, as the page of `LANGLEVEL` of 12.0 says ("24: Visual COBOL and Enterprise Developer 11.0 or later"), so `MF:LEVEL-24` and `MF` are 12.0.
- Unlike the tables of 6.0 to 9.0 it has `CONSTANT`, `LOC` and `UTF-8` at 21, `BOOL` and `BYTE-LENGTH` at 22, `CODEPAGE` at 23, `CONDITION-VALUE` and `IGNORING` at 24 and `VALIDATING` at 16, and no `FIXED`; `CHAR-VARYING` is left out as from 6.0 on.
- It has `DISJOINING`, `JOINING`, `PREFIXING` and `SUFFIXING` at 13, as the tables of 3.0 on do, and no `DATA-POINTER`.

10.0 and 11.0 take the English tables of docs.rocketsoftware.com too (`ts_AAzlpNLhEtIU66aNXAg` of Visual COBOL 10.0 for Eclipse (Windows), edition of 2026-11-10; `FS3BfOSjm3z70o3SWTOicQ` of 11.0, 2026-11-25, the same as that of 12.0; `reference/micro-focus/visual-cobol-10.0-en/`, `visual-cobol-11.0-en/`), not the Japanese ones of amc:

- For 10.0 and 11.0 the Japanese tables of amc are the file of 8.0 byte for byte (`HRLHLHARES01U005` of VC80, VC100 and VC110 alike, uploaded 2024-10-28 and 2025-12-17), with no word at 23 or 24, though the page of the directive in the same folders gives `MF"23"` (VC100) and `LANGLEVEL"24"` (VC110) as the default (HRCDRHCDIR4E).
- The release notes of 10.0 (2024-06-26) tell of "a new default level (MF"23") of reserved words" and that "a number of reserved and context-sensitive words have been added" (666134); those of 11.0 (2025-09-05) of the `IGNORING` phrase of `JSON PARSE` and of `CONDITION-VALUE` in native code, and those for Visual Studio of "a new LANGLEVEL (LANGLEVEL"24")".
- The English table of 9.0 as microfocus.com had it in 2025 (Wayback Machine, `vc90/EclUNIX`, 2025-03-20) is word for word that of docs.rocketsoftware.com, so the tables there were not changed when they were published again.
- Against it, 10.0 adds `VALIDATING` at 16, `CONSTANT`, `LOC` and `UTF-8` at 21, `BOOL` and `BYTE-LENGTH` at 22 and `CODEPAGE` at 23, and has `FIXED` only as context-sensitive; 11.0 adds `CONDITION-VALUE` and `IGNORING` at 24.

No English table of 10.0 or 11.0 from their own year was found (search record in [evidence.md](../../evidence/micro-focus.md#mf-reserved-words-10-11)), so the single words are not dated by a table of that year, but all that is dated agrees with these tables and not with those of amc (2026-12-18).

### Words of 9.0 which are names without strict mode

- Without `--strict`, a name which is one of the eight words newly reserved at 9.0 (`ALLOCATE`, `FREE`, `JSON`, `END-JSON`, `JSON-CODE`, `JSON-STATUS`, `DECLARE`, `POINTER-32`; HRLHLHARES01U005) is told in a warning at the name, once, in `run`, `compile`, `java`, `check` and `lint`, and nothing stops. The warning names the word and the remedies of ppu1743704978514: `$SET REMOVE"word"` or `$SET MFLEVEL"18"` for six words, and `$SET REMOVE"word"` alone for `FREE` and `ALLOCATE`, because `MFLEVEL"18"` does not stop the 9.0 grammar from reading `MOVE FREE TO X` as `MOVE` and `FREE TO X`. Where the table of a version does not reserve the word (2.3 Update 2 and earlier, `MF:LEVEL-18`) there is no warning; the tables from 6.0 on add `JSON-CODE`, `JSON-STATUS` and `DECLARE`, and that of 8.0 `POINTER-32`.
- Strict mode reports every reserved word in the positions which `defined_names` now covers: a `DECLARE` local name, `FUNCTION-ID`, `RD` and report group, class, interface, method, property, delegate, enum, iterator, valuetype and attribute names, and program, function and call prototype names (`DECLARE ACCESS AS BINARY-LONG.`, `CLASS-ID. ACCESS.`, `RD ACCESS.`, `ITERATOR-ID. ACCESS.` were silent under `--strict` before). The strict text itself is unchanged: `{WORD} is a reserved word of {title}.`
- An undefined name which is one of `JSON`, `END-JSON`, `DECLARE` and `POINTER-32` gives the reason with its remedies: declare it and put `$SET REMOVE"word"` or `$SET MFLEVEL"18"`. The `TO` of `MOVE FREE TO X` or `ADD FREE TO X` names `FREE`, the bare verb before it, and the remedy `01 FREE` with `$SET REMOVE"FREE"` (ppu1743704978514). `JSON-CODE` and `JSON-STATUS` are registers, and `FREE` and `ALLOCATE` split into statements, so no undefined-name message arises for them.
- At 9.0 only, the `UFI027` message of `ASSIGN TO` a word declared nowhere says that the compiler makes an item of `PIC X(255)` for it, which the program must set before `OPEN`, and names the literal, the declared item and `EXTERNAL` (eci1743705375553, HRLHLHPDF209); 2.3 Update 1, 2.3 Update 2 and 6.0 still open the file of the word, and the other versions keep their message.
- At 9.0 and below, the message of pointer dereferencing cites What's New 9.0 (`GUID-66AAEFB6`), which names `::` when dereferencing pointers, but no page of 9.0 gives its form (Cumulative Changes 12.0, pp. 32 and 36); the refusal stays as before 10.0.
