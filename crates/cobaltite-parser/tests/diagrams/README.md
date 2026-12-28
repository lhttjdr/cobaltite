# Syntax diagrams, transcribed

Each file in `mf/` is one syntax diagram of the Language Reference of Micro Focus (Visual COBOL
and Enterprise Developer, in Japanese, `reference/micro-focus/`), transcribed once.
`tests/diagrams.rs` makes sentences from it and checks them against the grammar.

All diagrams of all dialects, with their pages, versions, specs and what strict mode checks, are listed in
[docs/dialects/syntax-diagrams.md](../../../../docs/dialects/syntax-diagrams.md) (and its Chinese and Japanese copies), which the test
`syntax_diagram_overview_is_current` makes from the lists and specs: `COBALTITE_WRITE_OVERVIEW=1` writes it again.

`procobol/` has the diagrams of the embedded SQL statements in appendix E of the Pro*COBOL Programmer's Guide (12.2 to 26;
CONNECT, which is text from 20 on, as drawn in 12.2 to 19 and as written after). They are read only for the forms of each
statement (`every_form` in `cobaltite-rules`, design/README.md, "Forms"); the grammar is not checked with them yet.

## Name

`mf/<id>.ebnf`, where `<id>` is the name of the image in Enterprise Developer 11.0 without
`-low.gif` or `-low.png`, as `HRLHLHPDF316IMG`. If the diagram is not in 11.0, it is the name of
the image in the newest version that has it.

When a diagram changed between versions, each version gets its own file: `<id>@<versions>.ebnf`,
as `HRLHLHPDF316IMG@3.0-4.0.ebnf`. The test takes all files of one `<id>` as one diagram. If
a sentence of one version cannot be made by another version, the test checks that the levels
of that other version report it.

Images whose bytes are the same in several versions are one diagram. Their file lists all of
those versions. An image of an older version which is named otherwise, as the GIFs of 3.0
(`lrpdf311` for `HRLHLHPDF311IMG`), is named by an `image` line of the file which transcribes it.

## Head

The lines before `---` give `key: value`, one per line. `#` starts a comment line.

| Key | |
| --- | --- |
| `id` | the image, as in the name |
| `page` | the page in the Language Reference that has it, and its title |
| `versions` | the versions whose image has these bytes, as `5.0-11.0` or `3.0 4.0`, or which an `image` line names |
| `image` | `version \| image`: an image of an older version, named otherwise, which this file transcribes, as `3.0 \| lrpdf311`; in a file without `@` it is the same diagram redrawn, in a file `<id>@<versions>` the diagram of those versions. The row of the image in `lists/old.tsv` counts as done. There can be more than one. |
| `place` | where in the program the sentence goes: `special-names`, `file-control`, `file-description` (clauses of `FD FN1`), `file-section`, `working-storage`, `local-storage`, `linkage`, `screen`, `procedure`; `procedure-division` takes the place of its header; `data-division` takes the place of the whole data division |
| `place: source` | the template is the whole source, in free format, with `{}` for the sentence and `{1}` for its first word (as in `END {1}.`); nothing is added but the line of `FLAG`, and `also` is not allowed |
| `template` | the text around the sentence, with `{}` for it, as `01 X1 PIC X {}.`; the default is `{}` |
| `also` | `place \| text`: more text in another place, for names which the sentence uses, as `special-names \| ALPHABET ALPHA1 IS STANDARD-1.` |
| `when` | `WORD \| name \| text`, for `place: source`: `{name}` in the template is the text of the first `when` of that name whose word is a word of the sentence, else nothing; `\n` in the text is a new line |
| `select` | the SELECT entry of FN1, if not `SELECT FN1 ASSIGN TO "F1".`, as for a clause which needs an organization |
| `icons` | the line of icons over the page, if a whole section belongs to other dialects |
| `flag` | `none \| why`: `FLAG` is not checked, for a page drawn without the boxes and icons of the Language Reference (the JVM COBOL reference), whose `FLAG` the diagrams of the Language Reference check; no `icons` then |
| `known` | `sentence \| check \| why`: a check which fails on purpose, and where that is written (docs/dialects/compatibility-notes/diagrams.md, a page). There can be more than one. With the check `refused`, every level must report the sentence, as a rule of the page forbids it, and nothing else is checked. A check `accepted` of a level of the spec, which that level fails, is a gap of the grammar unless it says why it need not be one: `MF:LEVEL-20 accepted (with OSVS)`, the syntax is there only with that directive, and the test checks that the level takes the sentence after `$SET OSVS`; `MF:LEVEL-19 accepted (slip)`, a slip of the drawing, or a sentence which only the drawing makes and which a rule or another page forbids, named in why. The coverage which the test prints counts both kinds (`Coverage` in `tests/diagrams.rs`). Likewise a check `flagged` of a level, which that level does not report, is a gap of strict mode unless it says why it need not be one: `MF:LEVEL-19 flagged (sourced)`, a page, a rule, an example or a list of changes of that level has the syntax, named in why; `MF:LEVEL-19 flagged (elsewhere)`, the analysis reports it, or the program cannot have it without a sentence which is reported. The strict mode which the test prints counts both kinds (`Strict` in `tests/diagrams.rs`). |
| `name` | `name \| text`: what the sentences write for a name of this diagram, in place of what `name_for` gives, where the page asks for a particular kind of it, as `function-name-1 \| CURRENT-DATE` |
| `before` | `flagged \| why`: the syntax is new in the first version of the spec, so each level of the versions of the book before it (which no other file of the diagram has) must report each sentence; `accepted \| why`: the syntax is older than the page, so those levels must take each sentence. Levels which a version of the diagram has are left out, as versions share levels (Micro Focus 3.0 and 4.0 are 19), and strict mode goes by level. A sentence which, by `known:`, no level of the spec takes is left out too. With `by_level` of the book, each diagram which the first version does not have needs `before:` (Micro Focus: docs/dialects/compatibility-notes/strict-mode.md, note 4) |
| `check` | `kind \| why`, for a diagram of a string which the program gives at run time: the sentences go to that check of the run time (`numval`, `numval-c`, `numval-f`, `control`; `CHECKS` in `tests/diagrams.rs`), which has to take each, but those which `known: sentence \| refused \| why` names. No `place`, `template`, `icons` or levels then. For `numval`, `numval-c` and `numval-f` the words are put together without spaces, `space` and `space-string` are a space, `digit` and `n` are `12` and `cs` is `$`; `numval-f` gives the value of the part before `E` with the exponent; for `control` they have a space between them |
| `wrong` | `"text" \| why`, with `check`: a string which the diagram does not make, which the check has to refuse. There can be more than one. |
| `flagged` | `sentence \| why`, in a book with strict mode beyond the diagrams (OpenESQL): a sentence which the diagram does not make, nor any other page (why names them), which the grammar takes; each level of the spec has to report it, the program staying valid. There can be more than one. |
| `note` | free text |

The checks are named as the test prints them:

- `MF:LEVEL-20 accepted`: Micro Focus takes it at that level;
- `MF:LEVEL-19 flagged`: that level reports it, as its version of the diagram does not have it;
- `FLAG"ANS85" flagged`, `FLAG"ANS85" not flagged`: what `FLAG` with `FLAGAS"S"` does.

The levels are those of `LANGLEVEL` (HRCDRHCDIR4E of 11.0): 3.0 and 4.0 are 19, 5.0 is 20, 6.0
and 7.0 are 21, 8.0 and 9.0 are 22. 10.0 and 11.0 (23 and 24) are checked as `MF`, as the grammar
has no later level than 22.

Enterprise Developer 2.1, 2.2, 2.2U1, 2.2U2 and 2.3, and Visual COBOL and Enterprise Developer
2.3U1 and 2.3U2 (levels 16, 16, 17, 18, 18, 18, 18) are the settled versions of the book (`settled`
in `tests/diagrams.rs`), of which every picture was read against the specs:

- A spec names one only where the image of 3.0 which it transcribes has the same bytes in the folder
  of that version (`reference/micro-focus/enterprise-developer-<v>-ja`; for 2.3U1
  `enterprise-developer-2.3-u1-ja`, for 2.3U2 both `enterprise-developer-2.3-u2-ja` and
  `visual-cobol-2.3-u2-ja`).
- 2.3U1 and 2.3U2 show, on most pages, the pictures of 2.3. Where they show a picture of 3.0
  instead, the spec of 3.0 names them and a `#` line says which page draws it; the `@2.1-2.3`
  file of the same diagram then stops at 2.3 or 2.3U1. The file names keep the versions they had.
- Their sentences are checked at their levels: `MF:LEVEL-18` for 2.2U2 to 2.3U2, which stands for 2.3U2,
  the latest product of level 18. What 2.3U1 or 2.3U2 draws and 2.3 does not has a mark of the
  grammar that names the product (`MF<VC-2.3-U1`, `MF<VC-2.3-U2`); the test
  `micro_focus_2_3_updates_by_product` of `tests/dialects.rs` checks that `MF:VC-2.3` and `MF:VC-2.2-U2`
  report it.
- `by_level` and `before:` start at 2.1: a diagram which one of these versions lacks says
  `before:`, and its value is checked at the levels of 2.1 to 2.3U2 too.
- Each level has its own `known:` lines; the levels of one reason stand in one line
  (`MF:LEVEL-16,MF:LEVEL-17,MF:LEVEL-18,MF:LEVEL-19 flagged`).
- The test prints, for each, how many families name it, how many begin with a later version and how
  many end before it (a family of 2.x only, as `HRLHLHDRMF03IMG` of 2.1 to 2.2U2, listed in
  `lists/old.tsv`), and fails if a family names versions before and after it but not it. Every picture
  of 2.1 to 2.3U2 was read against the specs (`docs/dialects/compatibility-notes/diagrams.md`): where a page draws a picture of other
  bytes with the same syntax, a `#` line of the spec says so.

## Diagram

After `---`, the diagram, written the way it is drawn (HRLHLHNOTN):

| Written | Drawn |
| --- | --- |
| `EXTERNAL` | a word in capitals; it is required if underlined |
| `[ IS ]` | a word that is not underlined, which may be left out |
| `identifier-1` | a name in lower case, which the programmer writes |
| `"("` | a character, or a word written as it is |
| `{ a \| b }` | one of them |
| `[ a \| b ]` | one of them, or none |
| `{\| a \| b \|}` | one or more of them, each once, in any order |
| `x ...` | `x` once or more; `x` is the bracket, brace or name before it |
| `( a b )` | grouping, where the drawing has none but the text needs it |
| `<ISO2002 MF: a>` | `a` in a box, with those icons at its edge |
| `x <OSVS MF: ...>` | the ellipsis alone in a box: writing `x` a second time is what the icons have |
| `a ~ b` | `a` and `b` with no space between them, for the parts of a literal: `N ~ quote ~ { character-1 } ... ~ quote` is `N"C1"`; `quote` and `apostrophe` are the characters |
| `(* ... *)` | a comment, to the end of the line |

A box drawn around a bracket means that the part was required in the standard of 1974 and
can now be left out. It is written `<omit ICONS: [ ... ]>`: only leaving the part out goes
through the box. A box with brackets inside it, `<ICONS: [ ... ]>`, is an extension
when it is written.

The names which the test knows are in `name_for` of `tests/diagrams.rs`. Add a kind there when
a diagram needs a new one. `new-line` is a line break, for `place: source` where a page says
that what follows starts a new line; a sentence with one cannot be named in `known:`.

## Sentences

The test makes one sentence with the shortest choice everywhere, and then one for each
alternative, each optional part present, each repetition taken twice, and, for `{| |}`, all of
them in both orders. Everything else in the sentence is the shortest choice. There are no
random numbers, so the sentences are always the same.

A sentence that goes through a box is expected to be reported by each dialect of `FLAG` that
has none of the box's icons. `FLAG"ANS74"` reports every box. `FLAG` is checked at the last level of
the versions of the spec, as the boxes of 3.0 to 5.0 are not all those of 6.0 to 11.0.
Where the diagram makes the same words in more than one way, as `BY CONTENT identifier-6` of
CALL in a box VSC2 MF and in a box ANS85, `FLAG` is expected to report them only if every way goes
through a box without its icons.

A failure names the file, the image, the sentence, the check, and what the parser said.

## Lists

`lists/*.tsv` name every diagram, one per line: the image, its page, the title of the page, the
kind, and the versions. `#` starts a comment line. The kind is `syntax`; `run-time` for a string
which the program gives at run time (the arguments of `NUMVAL`, `NUMVAL-C` and `NUMVAL-F`, the item of the
`CONTROL` clause), whose spec has `check:`;
`not-syntax` for figures, flowcharts and the notation legend; `missing` for an image which is not
to be had. The lists are by chapter, so that each session transcribes its own:

| List | |
| --- | --- |
| `b1` | part 2: the identification and environment divisions, the compilation group, the compiler-directing statements |
| `b2` | part 2: the data division |
| `b3a`, `b3b` | part 2: the procedure division |
| `b4` | part 1, the concepts, and part 3, the additional topics |
| `b6` | the second count of 11.0: images under other headings than the general format |
| `jvm` | the JVM COBOL reference (the images of Visual COBOL 8.0, the same bytes as those of 11.0; the managed COBOL reference of 3.0 to 7.0 has most of them) |
| `b12` | the images of Visual COBOL 12.0 (English) whose name 11.0 does not have, or which a spec of another name transcribes |
| `old` | what only 2.1 to 10.0 have (of 2.1 to 2.3 Update 2, only families which no later version has, as `HRLHLHDRMF03IMG`); not counted in the 635 |

The test prints, for each list, how many of its diagrams are transcribed, and the total of the
635 of 11.0 and 12.0 (all kinds but `not-syntax`). A spec whose image is in no list fails.

## Level 12 of Micro Focus

`mf12/` has the pictures of the Language References of level 12 which draw less than those of the later
versions, in the same format, checked by the test `diagrams_of_micro_focus_level_12` as a book of its own.

- The id is the name of the picture in Net Express 5.1 WrapPack 1, as `lhpdfx03`; `page` is its page there.
- The versions are `4.0SP2` (Server Express, `MF:SX-4.0-SP2`), `5.0` (`MF:NE-5.0`) and `5.1` (`MF:NE-5.1`).
- `FLAG` is not checked: the specs of 3.0 in `mf/` have the same boxes.
- `lists/mf12/level12.tsv` lists them. `lhpdf830` is left out, with the reason in
  docs/dialects/compatibility-notes/diagrams.md.

## IBM Enterprise COBOL

`ibm/` has the diagrams of the Language References of Enterprise COBOL for z/OS
(`reference/ibm/enterprise-cobol-*-language-reference.pdf`) in the same format, checked by
the test `diagrams_of_ibm`. Their diagrams are drawn as vector graphics, so they are
transcribed from the pages as images; the text of the PDF has the words but not the lines.

- The id is `lr<page>` with a letter for the diagrams of that page in order, `<page>` being the
  printed page of the Language Reference of 6.4 (SC27-8713-03) where the diagram, or its frame,
  begins: `lr311a` is format 1 of ADD.
- The versions are those of the books: 4.2, 5.2, 6.1, 6.2, 6.3 and 6.4, checked as `IBM:4.2` and
  so on. A diagram that changed gets a file per version, as for Micro Focus.
- There is no `FLAG`, and there are no boxes or icons.
- `lists/ibm/*.tsv` list the framed diagrams of 6.4, one list per part of the book. Their rows
  were first found from the frames of the PDF and are checked against the pages when a part
  is transcribed.

The checks are named `IBM:6.4 accepted`, `IBM:6.1 flagged`.
## Hitachi COBOL2002

`hitachi/` has the formats of "COBOL2002 言語 拡張仕様編" 04-70 (3021-3-605-60,
`reference/hitachi/`), checked by the test `diagrams_of_hitachi` with the dialect `HITACHI`.
The book has the extensions only: the standard part is in "COBOL2002 言語 標準仕様編", which
is issued on CD-ROM alone and which we do not have. So the formats of the standard are not
transcribed; where the lists name them they are `missing` rows, and they are not counted.

- The id is `lr<page>` with a letter for the images of that page in the order of
  `pdfimages`, `<page>` being the printed page (the same as the page of the PDF): `lr71b` is
  the second image of p. 71. A format set as boxed text, not as an image, gets `lr<page>t<n>`:
  `lr433t2` is the second such format of p. 433. Such formats were found by comparing, page by
  page, the headings 形式 and 一般形式 with the images (chapters 9 and 22).
- There is one version, 04-70, checked as `HITACHI`; the earlier editions (605-50, 605-40,
  3020-3-D45-Q0) are kept for reference only.
- The Japanese names of the formats are written as the English names of the other books
  (一意名 identifier, データ名 data-name, 定数 literal, 整数 integer, 呼び名 mnemonic-name,
  無条件文 imperative-statement); names of Hitachi alone keep a name of their own, as
  `record-view-name` for レコードビュー名. Each spec says in its `note` how it named them.
- A word drawn without an underline is written `[ WORD ]`, as the notation of the book
  makes such words optional. Where that cannot be meant, the word stays required and the
  `note` says why: `TO` of `SET`, `FROM` of `ACCEPT`, `SELECT`, `SYSCSV` and `OR` of a
  relational operator. A bracket drawn around words without underlines, as `[USAGE IS]`, is
  one optional phrase.
- `lists/hitachi/c<N>.tsv` list the images of chapter N, one row each; examples, figures and
  tables are `not-syntax` with the reason in the title.

## OpenESQL

`openesql/` has the syntax diagrams of the statements of OpenESQL in Visual COBOL 11.0 (and the other versions, below), those of
埋め込み SQL 文 (HRDBRHESQL25, `reference/micro-focus/visual-cobol-11.0-ja`). The pages draw them as
text, most in `<pre class="pre codeblock railroad">`, some in a plain `<pre>` (format 2 of DECLARE
CURSOR, BIND, GET and UNBIND CONNECTION). They are checked by the test `diagrams_of_open_esql` at
the level `MF+OpenESQL`: strict mode of Micro Focus with the embedded SQL of OpenESQL
(`--sql openesql`). The pages have no FLAG.

- The id is the page with a letter for each diagram of that page, in order: `HRDBRHESQL07b`
  is format 2 of CONNECT.
- `place` is `procedure` with the whole statement, `EXEC SQL` to `END-EXEC`, as drawn;
  BEGIN and END DECLARE SECTION and INCLUDE go in the working-storage section.
- Host variables are `:ID1` to `:ID3`, the items of the program; the names of SQL are words
  which no list of HRDBRHESQL14 has, and what goes to the driver (a query, a condition) is one
  short piece of SQL (`name_for`).
- `flagged:` gives what the grammar takes beyond the diagram, where no other of these pages has
  it either, with the pages: strict mode reports it (`src/open_esql.rs` of cobaltite-grammars).
- `lists/openesql/statements.tsv` lists the 50 diagrams of the HRDBRHESQL pages; HRDBRHESQL0O,
  0P and 0Q, the result sets of QUERY ODBC, are `not-syntax`. `lists/openesql/others.tsv` lists
  the 12 of the other pages under 埋め込み SQL 文: the GUID pages, PERSIST (BKDBDBESQLS027), and
  SET ERRORMAP, which mf-toc puts under it though HRDBRHESQL25 does not link it.
  `lists/openesql/enterprise-developer.tsv` lists the 3 which only Enterprise Developer has:
  ALLOCATE CURSOR, ASSOCIATE LOCATORS (GUID-9AF327F1, GUID-CD58633C) and format 2 of CALL.
- The versions are those of Visual COBOL 3.0 to 12.0 and Enterprise Developer 2.1 to 12.0 in
  `reference/micro-focus`, Japanese and English; a version is both products of its number. Enterprise
  Developer 2.2 update 1 and 2 draw them as 2.2. Each
  spec has the versions whose page draws the diagram the same way, compared by the page of the
  statement, not by the index, which some sets do not link; a diagram which differs is
  `<id>@<versions>.ebnf`, with `,` between ranges in the name, as `HRDBRHESQL08a@7.0-10.0,12.0`.
  A version can be in two specs of a diagram where the Japanese and English pages or the two
  products differ. All versions are the one level `MF+OpenESQL`; what a version draws which
  strict mode reports (EXEC ADO, WITH RETURN, PROCOB, DIALECT=MAINFRAME) is `known:`, with why.
