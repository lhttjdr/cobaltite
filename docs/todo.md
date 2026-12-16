# To do

## Find dynamic SQL by executing the program

`cobaltite sql` does this, with inputs which are [described in files](input.md#finding-dynamic-sql).
Still open:

- The picture in the desktop application shows the text of each statement on the line to its
  tables (see input.md), but it was not tried in the window, only type-checked.
- It was tried on programs written for the tests, one of them a batch program of Pro*COBOL as one
  from practice would be, and on the samples of the Pro*COBOL Guide for dynamic SQL methods 1 to 3
  (see input.md), on none from practice. Programs from practice often need something else which the interpreter refuses, such as subset
  pointers of DL/I.

## Pro*COBOL

Checked on 2026-12-16 against the Pro*COBOL 10.2 Programmer's Guide ("G", pages as in its footers), with the 10.1 Guide,
the Pro*COBOL 1.8 Supplement and the Precompilers 1.8 Programmer's Guide where they say more. Kinds: **parse**, the
statement is not understood, so the program is refused and its tables are not found; **run**, it is understood but
refused or wrong when executed; **find**, tables are missed. "Checked" means a test showed it; the others are from
reading the code.

Precompiler options:

2. Done: `EXEC ORACLE OPTION` is left out where it only tells how the precompiler works, and refuses the program
   where it changes what the program does, in any division (G 14-5 to 14-7). The latter can be followed as 13 to 18
   are done.
3. Done: `EXEC ORACLE DEFINE`, `IFDEF`, `IFNDEF`, `ELSE` and `ENDIF` on a line of their own are directives (G 2-18).
   CMS, MVS, UNIX and VMS, which Pro*COBOL may define itself, refuse the program unless defined; other symbols
   count as not defined, with a remark. Which symbols a Pro*COBOL defines is not known beyond these four.

Declarations and host variables:

4. Done: `PIC X(n) VARYING` is a VARCHAR, also as the text of a dynamic statement.
10. Done: NULL without an indicator gives SQLCODE -1405 and SQLSTATE 22002 and stops putting rows (G 14-30, 7-4, 7-7,
    UNSAFE_NULL=NO). A program which uses SQLERRM or SQLERRD is refused then: the manual has neither the text of
    ORA-01405 nor whether SQLERRD(3) counts the row with the NULL.

Statements:

13. Done: `ROLLBACK TO sp`, with or without the word SAVEPOINT, and `ROLLBACK FORCE` end no cursor (G E-56, E-57).
14. Done: COMMIT and ROLLBACK end only the cursors which are FOR UPDATE, or of CURRENT OF anywhere in the source, as
    with CLOSE_ON_COMMIT=NO, or all without WITH HOLD with YES (G 3-11, 3-12, 5-11, 14-11); so do ALTER, ANALYZE,
    AUDIT, COMMENT, CREATE, DROP, GRANT, NOAUDIT, RENAME, REVOKE and TRUNCATE, also when they fail (G 3-11, E-57,
    Table 2-1; SQL Language Reference 23, chapter 10). A FETCH of such a cursor then needs an answer. Table 2-1 is
    not a complete list of data definition statements, and does not tell ALTER SESSION apart.
15. Done: OPEN of an open cursor opens it again, except with MODE=ANSI (G 14-22, 5-11).
16. Done: the end of the rows is SQLCODE +1403 with `--sql oracle`, or as END_OF_FETCH says, unless the description
    says `not-found` (G 14-14).
17. Done: SQLERRD(3) is 1 or 0 after SELECT INTO, and the running total after FETCH (G 8-6).
18. Done: `MINUS`, `START WITH` and `CONNECT BY` (G E-60), and `LOCK TABLE` of one or more tables (G 3-17).

Dynamic SQL:

24. Done: `EXECUTE IMMEDIATE` with its text not in quotes (G E-32) or a host variable without its colon (G 10-17).
26. Done: `WHENEVER ... DO PERFORM`, `DO CALL ... USING`, `STOP` and `NOTFOUND` (G E-68, 8-11 to 8-13).
27. Done: `RETURNING ... INTO` of INSERT, UPDATE and DELETE, which gives a row back as `SELECT ... INTO` does, and
    is NOT FOUND without one (G 5-7, E-23, E-40, E-64, 8-15).
28. Done: `FOR :n OPEN`, which tells how many elements of the tables of `USING` are processed (G 7-12, E-51, 9-21).
29. Done: `CALL ... INTO`, which receives the value that the function returns, with its indicator (G E-9, 6-16).
30. Done: `COMMIT ... COMMENT`, which ends the current transaction as `COMMIT` does, and `COMMIT ... FORCE`, which
    commits only the in-doubt transaction and leaves the current one (G E-11, 3-17).
31. Done: `PARTITION (p)` of the table which INSERT, UPDATE and DELETE change (G E-23, E-40, E-64).
32. Done: a subquery as the table of INSERT, UPDATE and DELETE, which changes the rows of its base table as
    that of a view is (G E-23, E-40, E-64).

Names of tables:

34. Done: a database link after a table or a procedure is told apart from its name (see input.md).

## Versions of dialects

How it works and the sources are in [dialect-versions.md](dialect-versions.md).
Open:

1. NetCOBOL: whether V13 added reserved words, and marks in the grammar for its syntax
   (listed in dialect-versions.md). Needs the Language Reference (COBOL文法書, `cobwr32.pdf`)
   of V13, which was not found online.
2. ISO 2023: reserved words, and checking the marks; needs the standard.
3. Words which the dialect does not reserve are names where the source defines them, also as
   paragraphs and sections, and then syntax of other dialects is not looked for
   ([dialect-versions.md](dialect-versions.md)). Open: ACUCOBOL-GT and Hitachi have no such
   names, since their reserved words are not known (ACUCOBOL-GT: Appendix B of Book 4; Hitachi:
   the 標準仕様編 of COBOL2002; neither is in `reference/`).
   For GnuCOBOL, of the 22 words which cobc 3.2 does not reserve but has in `DISPLAY` and
   `ACCEPT`, only `AUTO` still differs: cobc also refuses it as an argument of `CALL`, which
   is not followed here. That these words are names where cobc takes them for names was
   only measured in 23 statements (`tests/gnucobol_words.rs` of `cobaltite-parser`); not,
   for instance, after `AT` in `ACCEPT`. And `EXEC`, `EXECUTE` and `END-EXEC` are names
   everywhere for cobc, which has no `EXEC` itself, but are kept as keywords for `EXEC SQL`
   of precompilers.
4. Enterprise COBOL 6.5 (2025) is newer than the versions we know. Its Language Reference and
   migration guide are not in `reference/` (listed there as not found).
5. Versions of ILE, ACUCOBOL-GT, RM/COBOL, COBOL2002, NonStop and GnuCOBOL (after Micro Focus); what `reference/`
   has is in dialect-versions.md. Missing: a second ILE release; for ACUCOBOL-GT the features of
   extend 9.0 to 10.2 themselves; RM/COBOL manuals before 12; the Japanese text of the Hitachi
   change histories (poppler-data, or the HTML manuals); a NonStop manual of another release;
   for GnuCOBOL, versions by `NEWS` are possible for syntax, but not for reserved words.
6. `NUMERIC SIGN` in `SPECIAL-NAMES`: cobc 3.2 takes only `TRAILING SEPARATE`, also with `-std=mf`
   (measured on 2026-12-17), but the grammar takes `LEADING`, and no `SEPARATE`, for GnuCOBOL too.

## Record layouts of GnuCOBOL

The rules and how they were checked are in [gnucobol-layout.md](gnucobol-layout.md).
Still open:

- 32-bit has no rules: there was no cobc for it to measure.
- The rules for executing programs with `-std=cobol85`, `mvs`, `acu`, `rm` and `gcos` were measured
  with the programs of `cobaltite probe` (`crates/cobaltite-rules/tests/probe/`). Only `GC+MVS`
  executes programs: in the others some rules could not be measured, and each of these is needed
  by all programs, so none are executed. Checking these in `cobaltite-ir` only where a program
  needs them would let the others execute more:
  - `GC+COBOL85`: `return-code`, `comp-5`, `floating-point`, `byte-order`, `sort.missing-files` and
    `sort.return-after-end`, whose programs use what `-std=cobol85` does not have.
  - `GC+ACU`, `GC+RM`: `accept`, as `ACCEPT` is on the screen. With `-std=acu` plain `DISPLAY` is
    on the screen as well (`console-is-crt`), which is not a rule here: its programs were
    measured with `-fno-console-is-crt`.
  - `GC+GCOS`: `floating-point`, `byte-order` and `files.length-of-record`, as `COMP-1`, `COMP-2`
    and `COMP-5` stand for other usages there.
- Screens with these values of `-std` are not as with `-std=default` (`tools/screens/gnucobol-*.out`),
  and were not looked into.

## TYPEDEF and SAME AS

The rules are in [typedef.md](typedef.md). Still open:

- Micro Focus: what `OCCURS DEPENDING ON` in a type names, when it is an item of the type, is in no manual
  here. Looked up in HRLHLHPDF40P and HRLHLHPDF40Q of Visual COBOL 3.0 to 11.0 and Enterprise Developer 3.0
  to 11.0, in 8.1.1.22 and 8.1.1.23 of the language reference of Object COBOL 4.1, Net Express 3.0, 3.1
  and 4.0 and Server Express 1.0 and 2.0, and by searching all of them for `TYPEDEF` together with `DEPENDING`;
  Server Express 1.0 does not mention TYPEDEF at all. It is refused.

## Data of GnuCOBOL's test suite

`cobaltite check --dialect GC` reports some things in 16 of the 1255 programs of the
test suite of GnuCOBOL 3.2 which cobc compiles (counted on 2026-12-15, at 773f92a). How to repeat it is in
[corpus.md](corpus.md). What is left:

- `@OPTIONS` of Fujitsu, with `-std=default`.
- 10 programs have a `CONTROL DIVISION` of GCOS. Others which are not parsed have
  the `COBOLX` format, the graphical controls of ACUCOBOL, and superfluous or missing
  periods, commas and semicolons (`syn_misc.at`: "redundant periods", "optional dots", "whitespace handling").
- `-freserved="XX*=BYTE-LENGTH"`: an alias with `*` only counts where its target is a
  keyword. That is not modelled; `compare_cobc` leaves such an alias out, and its test
  passes anyway.

Reserved words of GnuCOBOL, still open: `REMOVE` is refused, as cobc 3.2 crashes with it;
`-freserved-words` with a file of one's own is refused. A second directive on the line of one
is refused, as cobc does, but not where it is in a branch of `>>IF` which is not compiled.

## Calls

- Hitachi: `COBOL2002 言語 標準仕様編` 10.8.4 `CALL` is not among the manuals here. Looked up were 16.3.2
  of `COBOL2002 言語 拡張仕様編`, in the four editions which are here and in the page of the 2017 edition in
  HTML, and 17.1.3 of `COBOL2002 ユーザーズガイド` in HTML: a constant is only in the `BY VALUE` phrase; a
  numeric one has 9 digits at most and no decimal point, and is passed as 4 bytes in binary.
- Fujitsu: the Japanese `COBOL文法書` of NetCOBOL V10.2 and V10.5 could not be read, as no text can be
  taken from those PDF files. The Language Reference of V11.0, V11.1 and V12.2, 6.4.6, syntax rule 8: a
  literal there must be nonnumeric.
- A container is also compared with the programs to which it is passed on, but only if
  these commands name the channel with a literal or an item with a known value, not if
  its name is from `ASSIGN CHANNEL`.

## Small gaps of the command line and the desktop application

- The debug window and the log levels of the Java version did not seem worth adding,
  see [gui-features.md](gui-features.md).

## Running programs in the desktop application

- `npm run bundle`, which puts `cobaltite` into the installers, was not run yet. On macOS
  that has to be signed as well before it is published.
- The window was only tried on Windows, there also with an input method.
  The workflow tests the terminal on Linux each time (it passed on GitHub on 2026-12-14), and on
  macOS only when it is started by hand, which was not done yet.
- The options for a run, finding SQL and translating to Java were not tried in the window,
  only their parts: the command line tool, the index, and building the pages.
- Programs which are called by a name that is read or put together have to be added by hand.
- `SCREEN SECTION` for Micro Focus was not tried in the window.
- The screen of GnuCOBOL was not tried with the terminal of `cobaltite run`, only without one, against what
  [tools/screens](../tools/screens/README.md) measured.

## Language server

- The extension for VS Code (`apps/cobaltite-vscode`) was run in VS Code 1.150 on
  Windows, by a script: problems, the outline, definitions, changes, and starting the
  server again. It can be packed and installed. It was not tried on other systems.
- Names for publishing the extension are to be chosen: its `publisher` is only
  there because it cannot be packed without one.
- After a change only the sentences and the descriptions of data which the change can
  reach are parsed again (`cobaltite_core::kept`). Still done for the whole file: reading
  it into tokens, making the tree from what was kept, the index, and the semantic model.
  For a generated program of 15,000 lines that is about a second altogether.
  `parse_speed`, an example of `cobaltite-parser`, measures the parser and compares its
  results; `change_speed`, an example of `cobaltite-backend`, measures all of it.
- Always parsed again are the sentences with tokens which `REPLACING` puts in more than
  once, and those with text from both the file and a copybook after the change. How much
  memory is needed for what is kept of an open file was not measured.

## Speed of parsing

- Embedded SQL with nested subqueries still takes longer for each line the deeper they are
  nested, though less than it did (see [compatibility.md](compatibility.md#source-formats-and-embedded-languages)):
  117 µs a line for one level to 658 for six (`parse_speed time sql`). Where balancers
  listen, every limiter is still tried at every token, as the balancers remember what
  they found while it read (see the next item). Rules are not remembered where balancers
  listen (`match_scoped`): with one to six levels each rule is matched at the same place
  2.9, 3.2, 3.4, 3.7, 4.0 and 4.3 times on average. Remembering them by all that the
  balancers remember (`balance_number`), the limiters in their order, the observers and,
  where `%nested` or `%notnested` asked, the nearest balancer, and putting back what the
  balancers and limiters were left with, gave the same trees and digests, but only 22% of
  the matches at six levels were found again: in the others what the balancers remember
  or the order of the limiters is not the same. It took longer: 939 µs a line at six
  levels, 495 for 2,000 lines of SQL, with the matches of the balancers in lists which
  share what they have in common (without that, 1,873); those lists alone gave 636 and
  337. So it was not kept. Other ways, which may change the trees, are in the next two
  items.
- To be decided by the user: should balancers look for what closes their pair past the
  limiters of other levels? Now a balancer tries what opens or closes a pair with the
  limits which apply, as in Koopa. In `WHERE X NOT IN ( SELECT Y FROM T2 ) ORDER BY A`
  (`embedded_select_with_a_subquery`) the `%notnested ')'` of the subquery stops the
  stream at its `)`, so the two balancers of the `WHERE` do not find that it closes their
  pair when the parser reads `T2`. Traced: they find it only while the `whereBoundary` of
  the `WHERE` is tried at `T2`, without limits, and keep it for when `T2` comes again;
  when that try is left out, the `WHERE` is water. Koopa keeps such matches on purpose
  (37fc33c, which brought this test), but says nothing of why the balancers can not find
  the `)` by themselves. If they looked past other levels' limiters, they would not need
  the tries of the limiters, which could then be left out where they can not match (six
  levels at 311 µs a line instead of 658). The risk: where a limiter now hides a
  parenthesis from a balancer, the balancer would count it, so trees may differ from
  Koopa's; all of the tests, golden and digests would have to be checked, and each
  difference explained.
- To be decided by the user: should `SQL.kg` have one `%balancing` for a whole statement?
  Now each `WHERE`, search condition, term in parentheses and subquery has its own
  `%upto` and `%balancing`, so at every token each level tries its boundary and each
  balancer looks for pairs. With one balancer for the statement, the boundary of a level
  would be where the parentheses are as deep as where the level began: `%notnested`
  would have to compare with that depth, which the engine can not do yet, or the
  operands of `AND` and `OR` be found by one pass over the tokens, as a native parser.
  The risk: `SQL.kg` is upstream's grammar (4fa7939), whose comments say that explicit
  parentheses or a nested balancing region there "disturbs" the balancer of the search
  condition; the trees would differ from Koopa's wherever the levels end elsewhere, so
  all of the tests, golden and digests would have to be checked, and each difference
  explained.

## Translating to Java

How it works is in [java.md](java.md), and what is supported in
[compatibility.md](compatibility.md#translating-to-java). Everything else is
refused with an error. Still missing, with what is probably needed most first:

- It was tried on none from practice. With `COBALTITE_NIST_JAVA=1`, `tests/nist.rs`
  translates the COBOL 85 test suite and compares the reports with those of `cobaltite run`
  (`java.tsv` and `messages.tsv` in `target/tmp/nist-java/<dialect>`). Of 403, 392 and 403
  programs for `GC`, `IBM` and `ISO:1985`, 370, 367 and 369 are translated, and all of them
  have the same report (before single statements such as `PERFORM ... WITH TEST AFTER VARYING`, `INSPECT` of a signed number, `INITIALIZE ... REPLACING` and `MOVE` of an edited item to a number: 359, 358 and 358; before arithmetic with `ON SIZE ERROR` into several items, into edited items and with `REMAINDER`: 348, 348 and 347; before `USE GLOBAL` and `EXTERNAL`: 344, 344 and 343; before `LINAGE`: 340, 340 and 339; before switches: 337, 337 and 336; before `SEARCH` and `PROGRAM COLLATING SEQUENCE`: 323, 322 and 322; before pictures with `P`,
  `CLOSE` with more than the name of the file and `SAME RECORD AREA`: 294, 292 and 293; before the rules for files
  were followed each alone: 294, 292 and 210; before `DECLARATIVES` were translated: 230, 228 and 180). What is still
  missing, most first, with the programs of `GC`:
  - Single statements are done for the NC programs. Still refused: `DISPLAY` of a number with `P` in its
    picture, `MOVE` to a number of an edited item with `P` in its picture, `INSPECT ... REPLACING` or
    `CONVERTING` in a signed number, and `INITIALIZE ... REPLACING` of a group with `OCCURS` or `REDEFINES`.
    `Cobol.edit` could use the codes of `Editing::symbol_codes` too, as `Cobol.deEdit` does, instead of
    reading the picture once more.
  - `ALTER` (6). Five of them test segments (SG): an altered `GO TO` in an independent segment goes where it went
    at first again when control comes into the segment from another one (`run.independent-segments`), and Java
    has no segments. It would need to know in which segment control is, also after a `PERFORM` comes back.
  - Reports (4), the record of a
    `SORT` file which is also that of another file (2),
    `RECORD CONTAINS` with more characters than the records, the same copybook several times in the
    `PROCEDURE DIVISION`, a `CALL` of a program which is not given.
  - `USE FOR DEBUGGING` (DB102A).
  - Programs which need `--input`, `--debugging` or an operator are not tried.
  - NC214M shows the time of day; `tests/nist.rs` compares its line with `HHMMSSFF FORMAT` without the digits.
  - Numbers without a `VALUE` whose bytes at the start are not a number are in a `Cobol.Area` where
    they may be used before they are set (`assigned.rs`). After a `PERFORM` only what may be unset
    before it counts, and numbers which are only used by their values are fields anyway; of the
    programs of `IBM`, about 190 numbers are in an area only for this, of
    about 420 before. Most of them are only not known to be set first, which the analysis could
    follow too:
    - a `CALL ... BY REFERENCE`: when the program which is called is translated with it, whether it
      reads the item before it sets it;
    - `REDEFINES`, and the records of files: their bytes, followed for each description;
    - a `MOVE` of characters or into a group, and comparisons of characters;
    - tables which a loop fills. Each occurrence of a table with at most 64 is followed alone, but
      a number stored with a subscript which is not a number sets none of them. A loop which
      sets all of them would have to be proved to: its subscripts start at 1 and go up by 1, the
      condition ends it after the last occurrence (of each phrase with `AFTER` as well), it
      stores into the occurrence each time whatever happens in it, and nothing else changes the
      subscript or leaves the loop. A `PERFORM ... TIMES` which adds to the subscript itself
      cannot be proved so. Of the programs of `IBM` that would be about 22 numbers: NC233A (7),
      NC237A (6), NC238A (4), NC134A (3, `TIMES`), NC131A and NC135A.
    - where it is known to have still its bytes from the start, what a statement gets from them
      could be a constant, computed when it is translated with the code of the interpreter, and
      where it is known to be set, the field. This needs whether a number may be set besides
      whether it may be unset, at each block. None of the programs of the COBOL 85 test suite has
      a number which only this would make a field.
- All files which are translated together need the same dialect, rules and encoding in the project.
- `GIVING` of Micro Focus through the system area is only translated for integers in `COMP-5` and `ADDRESS OF`: other
  items would need the bytes of the area (`crates/cobaltite-java/src/calls.rs`).
- Pointers in Java (`crates/cobaltite-java/src/pointers.rs`): `ALLOCATE`, `FREE` and pointers to programs are still to
  come, with the addresses of the interpreter. The address of a parameter which the program only passes on, of a
  parameter of a parameterized section, and of a copy `BY CONTENT` or `BY VALUE` for a parameter whose address the
  program uses, would need Java to have the parameter as the storage of the argument, which it has as a copy.
- Refused for Micro Focus only because Java does not have them yet: a recursive program with programs in it,
  parameterized sections or `DECLARE` (their fields would need to be in its frame, `recursion.rs`), `COMP-1` and `COMP-2`
  (`run.floating-point = "binary"`; the IR refuses floating point with 40 digits too), and items in
  `USAGE NCHAR` or `JAPANESE` of a group used as a whole. A parameterized section which also uses
  what it gets `BY REFERENCE` by its own name, or gets the same record twice, or one of another length: Java gives it
  a copy (`sections.rs`). `COPY PREFIXING` and `$SET` directives are done before the IR and need nothing in Java.

## Before publishing

- Find out whether the test data may be distributed: the licence of the COBOL 85
  test suite is not clear, and its reports say "NOT FOR DISTRIBUTION" and "COPYRIGHT
  1985". Two of its programs are in `crates/cobaltite-cobol/tests/data`. The same for the built-in copybooks.
- Keep the attribution to Koopa and its licence.

## Translations of the documentation

The translations in `docs/zh` and `docs/ja` are up to date with the commit which each names in its
first lines; the English is authoritative. Every document in `docs` but this one has them. Update them after the English changes: translate the
diff of each English file since the commit it names, keep code blocks, tables and the number of headings as
in the English, check every relative link and anchor (GitHub anchors keep CJK characters and drop
punctuation), and do not wrap lines inside Chinese or Japanese paragraphs (GitHub shows the line
break as a space). Both put a half-width space between Chinese or Japanese characters and Latin
letters, digits or inline code (`Micro Focus の画面`, `Micro Focus 的屏幕`, `3 つ`), and none next
to full-width punctuation.

## Building and testing

Builds and tests run only on EC2, so `Cargo.lock` changes there and not in the commits: from
7f26838 to b5d597c `cargo --locked` failed on GitHub. Copy `Cargo.lock` back after a change of
dependencies, and run the full suite with `--locked`.

## The COBOL 85 test suite

`apps/cobaltite-cli/tests/nist.rs` executes the programs of the suite. How to call it
is at its top, and the results are in the tables next to it, in `tests/nist`. All come to
their end:

| `--dialect` | Programs | Tests passed | Failed |
| --- | --- | --- | --- |
| `ISO:1985` | 403 | 9,582 | 0 |
| `IBM` | 392 | 9,435 | 0 |
| `GC` | 403 | 9,546 | 35 |

`ISO:1985` is the one for which the suite is made. The other two are compilers, which can do
otherwise than the standard.

With `IBM` 11 are left out, as they are for optional modules which its compiler does not have, by the
appendix "Industry specifications" of its Language Reference: the 7 programs for the communication
module, and 4 for level 2 of the debug module. There `USE FOR DEBUGGING` is for items (DB201A), files
(DB202A, DB203A) or a `CD` (DB205A), and not only for procedures. `cobaltite` refuses them.
Which programs are for which dialects is in `tests/nist/dialects.tsv`.

The 35 tests fail with `GC` because GnuCOBOL 3.2 in its default configuration does not do there what
the standard demands, and `GC` is to do what that does. The same tests fail when compiled with it.
With `cobc -std=cobol85` the 31 for segments pass, and the other 4 fail as well.

| Tests | The standard | `cobc -std=default`, and `GC` | Rule |
| --- | --- | --- | --- |
| 31: SG102A 1, SG103A 3, SG201A 23, SG203A 4 | A segment with a number from 50 is as at first each time control comes to it from another one. A `GO TO` which `ALTER` changed goes to its first place again | leaves it as `ALTER` left it | `run.independent-segments` |
| 3: NC204M | `ACCEPT` goes on with more lines until the item, here of 200 characters, is full | reads one line. The next two tests then get lines which were for the first one | `run.accept` |
| 1: SM206A | `REPLACING` of `COPY` is also for the words of debugging lines | takes such a line for a comment before that | none: it depends on the dialect |

In the [text of the standard](https://nvlpubs.nist.gov/nistpubs/Legacy/FIPS/fipspub21-2.pdf) the first is on page XVI-2, the
second on VI-71 and the third on XII-4.

`tests/nist/failures.tsv` has each of these tests with its reason. The driver compares it with the
reports: a test which fails and is not there is an error, and so is one which is there and
does not fail.

For IBM, 15 programs are stopped because they use record bytes which the Language Reference of 6.4
calls undefined ("READ statement notes"): RL207A, RL209A, IX105A, IX121A, IX217A, RL106A, SQ107A and
SQ218A to SQ224A; RL208A then fails, as RL207A did not rewrite its records (`failures.tsv`). This
follows the rule that what is not known is refused (`run.files.rest-of-area` = `undefined` in
`IBM-run.toml`). The user was told; whether these programs should instead go on with what is in the
buffer is the user's decision, not made yet.

## Finding out the rules of a compiler

Comparing with the compilers of IBM, Micro Focus, Fujitsu and Hitachi is not to be done, now or later:
the vendors [do not permit it](compatibility.md#compilers-which-are-not-compared). What is open for these
dialects can only be found in documents. GnuCOBOL can be used, also with `-std=ibm` and `-std=mf`.

## Syntax of Micro Focus

Of the syntax in the manual of Visual COBOL 8.0, some is parsed but refused when programs are lowered:
`USAGE BINARY (n)` and the like with fewer bytes than the picture needs, as the manual does not tell what happens to
numbers which do not fit (HRLHLHPDF40Q of Visual COBOL 5.0 to 11.0, the only page on it; TRUNC, HRCDRHCDIR73, cuts only
to the digits of the picture; 3.0 and 4.0 and the older manuals do not have it); level 78 constants whose expressions need the
place of an item outside of the LINKAGE SECTION and EXTERNAL records (`NEXT`, `START OF`, which there count from the
start of the DATA DIVISION or of the LOCAL-STORAGE SECTION, and how the records are placed in it is not told: the
directive ALIGN only says that a level 01 item starts a multiple of its bytes after the one before), `LENGTH OF` an item
with `OCCURS` (one occurrence or all? "the size of the storage allocated for" it, HRLHLHPDF40R and lrpdf4 of Net
Express 4.0, Server Express 2.0 and Object COBOL 4.1, and "the current number of bytes of storage used by" it,
HRLHLHCLANU020 and lrclan, do not tell), or the date (`DATE-COMPILED`), and those with `LENGTH OF` an item where
they are used before the items are laid out, as in a `PICTURE` (other expressions are worked out, by the rule
`types.constant-logic`). `COPY ... PREFIXING` leaves out a copybook with
`ADDRESS` in it, as the Japanese page names "アドレス名" among what is prefixed and no page we have explains it
(HRLHLHCOMP02 of Visual COBOL 8.0 and 11.0, Enterprise Developer 3.0 to 11.0; not in Net Express 3.0 to 4.0, Server
Express 2.0 or Object COBOL 4.1; the standard part of Hitachi, whose syntax it is, is not here); the English page could
not be fetched on 2026-12-17 (the site refuses programs, and the Wayback Machine was offline).

No manual we have tells of these, which are accepted because programs have them: `INVOKED AS` in a call
prototype (the copybook which uses it, of 1994, calls it an early release feature that may go away), an `ELSE` or `WHEN OTHER` without statements, a prototype or method with data but without the
header of its section. `THEN` for `THAN` is accepted, too: message COBCH0676 of Micro Focus is about that. GnuCOBOL refuses it.

The words of Micro Focus depend on the directives `MF`, `ANS85`, `OSVS`, `DOSVS` and `VSC2`, which `$SET`
and `DIALECT` set, and so does the syntax which needs them (`WordDirectives` in
`crates/cobaltite-grammars/src/dialects.rs`, tests `micro_focus_has_these_with_the_words_of_ibm`,
`micro_focus_without_its_own_words` and `notes_of_os_vs_cobol` in `crates/cobaltite-parser/tests/dialects.rs`).
With `NOMF` or `NOANS85`, as `DIALECT"OSVS"`, `"DOSVS"` and `"VSC21"` to `"VSC24"` set them, a keyword which is
no longer reserved is reported. Left out:

- `FLAG"OSVS"`, `FLAG"DOSVS"` and `FLAG"VSC2"` with `FLAGAS"S"` or `"E"`, which these `DIALECT`s set too, report
  what the manual boxes for other dialects (HRLHLHNOTN) through the terms `FLAGOSVS`, `FLAGDOSVS` and `FLAGVSC2`
  of the marks: in the identification division, the environment division, the data division with the screen
  section as a whole, the procedure division, the report writer, intrinsic functions, subscripts and reference
  modification, and `LEADING` and `TRAILING` in `COPY ... REPLACING` and `REPLACE` (HRLHLHCOMP02, HRLHLHCOMP03).
  Formats 2 to 4 of `COPY`, of Hitachi and Fujitsu, have no icon, so it is not known who has them.
- The icons of single rules in the text of the manual are not used for `FLAG`, only the boxes of the syntax
  diagrams and the icons of whole formats and pages. `reference/micro-focus/boxes/texticons.txt` has them: 1617
  sentences on 485 pages have an icon which OS/VS COBOL or VS COBOL II lacks. They are rules in words (the
  categories of operands, what a statement does, where a clause can be), and an icon on a sentence which allows
  something makes that an extension, but one on a sentence which forbids something makes the restriction that
  of the dialect; which it is only reading tells. So they cannot be taken as a whole: each needs a check of its
  own.
- These boxes of Enterprise Developer 11.0 could not be read with certainty, so what they box has no `FLAG` term:
  `ROUNDED` in `COMPUTE` (HRLHLHPDF809); how far the box of the configuration section goes (HRLHLHPDF202); where
  `ANS85` is on the file description of line sequential files (HRLHLHPDF401); `data-name` or `FILLER` (HRLHLHPDF402);
  `RETURNING` in the header of the procedure division, whose icons read `RM`, `ENTCOBOL`, `VSC2`, `OSVS`, `OS390`
  and `MVS` (HRLHLHDPF602). Each of these diagrams is the same image in all versions of Visual COBOL and Enterprise
  Developer 3.0 to 11.0 which have it (8 to 18 of them; checked on 2026-12-17), so none is clearer; the English
  pages, the next place to look, could not be fetched then. Enlarging them three times (nearest neighbour), which
  made the boxes of `SEARCH`, `GO TO` and the report writer readable, is the next thing to try.
- `SET ... UP BY` or `DOWN BY`: the diagram has `( LENGTH OF identifier-4 )` in parentheses (HRLHLHPDFC11IMG of
  Enterprise Developer 11.0), while the rule writes `LENGTH OF identifier-4` without them, as do the rules of
  Enterprise Developer 3.0 and Net Express 4.0. The grammar takes it without; whether the parentheses are part of
  the syntax is not settled. The diagram of 3.0 (`lrpdfc11.gif`) is not downloaded.
- Segmentation (HRLHLHSEGM01IMG of Enterprise Developer 11.0) boxes, with `OSVS` and `MF`, a section header left out,
  so that paragraphs come before the first section. The grammar takes such paragraphs without a mark; HRLHLHPDF601IMG
  boxes paragraphs outside a section only after `END DECLARATIVES`, with other icons. Whether the ones before the
  first section of a program without declaratives get `FLAGVSC2` and the ANS85 terms is not settled. Checked: SEGM01
  and PDF601 of 11.0, and `procedureDivision`, `section` and `sectionsAfterDeclaratives` in Cobol.kg.
- Run `ACCEPT ... FROM ENVIRONMENT` for Micro Focus (format 6 of ACCEPT, GUID-8DFE6307 of Enterprise Developer 4.0 to
  11.0): the parser takes it, but `accept_from_outside` (cobaltite-ir/src/outside.rs) runs it only for GnuCOBOL. By the
  manual the identifier and the name are alphanumeric items or string objects, and the exception phrases are for a
  variable which does not exist.
- A dialect mark before a negative lookahead and nothing else, as `%except(MF) (%not KEY)`, is not reported: the
  parse records no use of it (found with `escapeWithoutKey`, which `%except(MF) %at (%not KEY)` reports). Marks of
  this form are the next column and the next line of a screen item (`%only(ACU MF) (%not integer)` in `columnClause`
  and `lineClause`). Either the parser should record them, or they should take the `%at` form; then check what that
  reports.
- `WRITE ... AFTER POSITIONING` (HRLHLHPDFC32IMG of Enterprise Developer 11.0, icon `OSVS`): only after `AFTER`,
  and only with an identifier or an integer and `LINES`. `writeStatement` takes `POSITIONING` after `BEFORE` too,
  and with `PAGE`, `TAB`, `FORMFEED` and a mnemonic name. Whether OS/VS COBOL itself allows more is not settled;
  only Micro Focus with `OSVS`, `DOSVS` or `VSC2"1"`/`"2"` reaches it.
- A declarative section without its `USE` sentence: the box of HRLHLHPDF601IMG has `MF` only, but the rule of
  the same page has `VSC2` and `MF` (a declarative section need not have a declarative sentence).
  `omittedUseSentence` follows the diagram (`%except(FLAGOSVS FLAGDOSVS FLAGVSC2 ICONMF)`); by the rule it would
  lose `FLAGVSC2`. Which one is right is not settled.

Old manuals of Micro Focus from the Wayback Machine are fetched by
[tools/mf-manuals](../tools/mf-manuals/README.md) into `reference/micro-focus`: `sh tools/mf-manuals/jobs.sh`
for the Language References, and `sh tools/mf-manuals/jobs-guides.sh` for the File Handling, Programmer's
Guide and Error Messages books. On 2026-12-16 these are there: Net Express 3.0, 3.1 and 4.0; Object COBOL 4.1
(with its Programmer's Guide, File Handling, Error Messages and User Interface) and Object COBOL 4.1.20 for
UNIX (File Handling and Programmer's Guide); Server Express 1.0 and 2.0 (with the same books). A download was
still going on (its log is in the temporary folder): the rest of the queue of `jobs.sh` is Net Express 5.0,
5.0 WrapPack 3, 5.1 WrapPack 1 and 6.0; Server Express 2.0.11 SP1, 2.2 SP1, 4.0, 4.0 SP2, 5.1 and 6.0;
Mainframe Express 2.0, 2.5 SP1 and 3.0; the Object COBOL Developer Suite 4.1.40 and 4.2; the infocenter of
Enterprise Developer 2.1 (`list-ed21.tsv`) and Studio Enterprise Edition 6.0 for UNIX (`list-see60ux.tsv`).
`reference/README.md` has a line for each new folder; `reference/SHA256SUMS` was made on 2026-12-16 and is made
again when the download has ended.

Next, decided on 2026-12-16: fetch these, and then search them for the rules of Micro Focus for executing
programs which are not known yet (see [Execute more of COBOL](#execute-more-of-cobol)), the way `DISPLAY` shows
`COMP-3` with a sign and `COMP-X` first. Each rule which is found goes into
[MF-run](../crates/cobaltite-rules/rules/MF-run.toml) with the manual and the page it is from.

## Execute more of COBOL

**Micro Focus comes first.** What is still not known of how it executes programs, after all the manuals here were
searched, is in [semantic-rules.md](semantic-rules.md#run-time-rules): programs which depend on it are refused, and
only a new manual can change that.
The books which the download still brings (Net Express 5.0 to 6.0, Server Express 2.2 to 6.0, Mainframe Express,
Enterprise Developer 2.1) are to be searched for these too.

What `cobaltite run` does not support is in the table of
[compatibility.md](compatibility.md#executing-programs), and is refused when the
program is lowered (`crates/cobaltite-ir`). Next could be, in this order:

1. Intrinsic functions are executed in every dialect, also in those which do not have them, except for
   IBM and Micro Focus: there only those which the Language Reference of the version or level has
   (`OF_IBM` and `OF_MF` in `crates/cobaltite-ir/src/functions.rs`, see
   [compatibility.md](compatibility.md)). Open: the other dialects; for Micro Focus, the levels below 11.
   Without `--strict` the parser takes the functions of all dialects, so the marks of the grammar do
   not help there. The version is that of `syntax` in the rules (`syntax = "IBM:6.2"`, `"MF:21"`):
   `--dialect IBM:6.2` with `--rules` does not change it.
2. `CHARSET"EBCDIC"` of Micro Focus, after its first part (see
   [compatibility.md](compatibility.md#options-in-the-source)): its dialects (`DIALECT"OSVS"`, `"DOSVS"`, `"VSC21"` to
   `"VSC24"`, `"COBOL370"` to `"COBOL372"`, `"ENTCOBOL"`, `"MVS"`, `"OS390"`, `"BS2000"`) set the directives of their pages
   and are refused by the first which is not supported. The directives of theirs which are refused, one by
   one; "the 12 of IBM" are all but BS2000. A session takes a row by writing its name there; the conclusion of each goes
   to compatibility.md (en/zh/ja), and a row which is done leaves the table. `NOANS85` and `ISO2002` are refused on
   purpose (see compatibility.md), so the dialects which set them stay refused unless that changes.

   | Directive | Set by | State | Session |
   |---|---|---|---|
   | `ADV` | COBOL370 to COBOL372, ENTCOBOL, MVS, OS390 | in progress | mf-rules |
   | `AREACHECK` | the 12 of IBM | in progress | mf-rules |
   | `ARITHMETIC"ENTCOBOL"` | ENTCOBOL | not started |  |
   | `ARITHMETIC"OS390"` | OS390 | not started |  |
   | `ARITHMETIC"OSVS"` | OSVS, DOSVS | not started |  |
   | `ARITHMETIC"VSC2"` | VSC21 to VSC24, COBOL370 to COBOL372, MVS | not started |  |
   | `BS2000` | BS2000 | not started |  |
   | `BYTEMODEMOVE` | the 12 of IBM | not started |  |
   | `COBFSTATCONV` | the 12 of IBM | not started |  |
   | `COBOL370"1"` | COBOL371 | not started |  |
   | `COBOL370"2"` | COBOL370, COBOL372 | not started |  |
   | `DBCS"2"` | VSC21 to VSC24 | not started |  |
   | `DBCSSOSI"14""15"` | VSC21 to VSC24, COBOL370 to COBOL372, ENTCOBOL, MVS, OS390 | not started |  |
   | `DOSVS` | DOSVS | not started |  |
   | `DPCINDATA"XML"` | ENTCOBOL | not started |  |
   | `ENTCOBOL` | ENTCOBOL | not started |  |
   | `FPROUNDING"ENTCOBOL"` | ENTCOBOL | in progress | cf |
   | `FPROUNDING"OS390"` | OS390 | in progress | cf |
   | `FPROUNDING"OSVS"` | OSVS, DOSVS | in progress | cf |
   | `FPROUNDING"VSC2"` | VSC21 to VSC24, MVS | in progress | cf |
   | `HOSTCONTZERO` | the 12 of IBM | not started |  |
   | `HOSTFD` | the 12 of IBM | not started |  |
   | `HOSTNUMCOMPARE` | the 12 of IBM | in progress | mf-rules |
   | `HOSTNUMMOVE` | the 12 of IBM | in progress | mf-rules |
   | `INDD"SYSIN 80 R"` | the 12 of IBM | not started |  |
   | `ISO2002` | BS2000 | refused |  |
   | `MAPNAME` | the 12 of IBM | not started |  |
   | `MVS` | MVS | not started |  |
   | `NOANS85` | OSVS, DOSVS, VSC21, VSC22, BS2000 | refused |  |
   | `NODYNAM` | the 12 of IBM | not started |  |
   | `NOSEG` | VSC21 to VSC24, COBOL370 to COBOL372, ENTCOBOL, MVS, OS390 | not started |  |
   | `ODOOSVS` | OSVS, DOSVS | in progress | cf |
   | `OS390` | OS390 | not started |  |
   | `OSVS` | OSVS | not started |  |
   | `OUTDD"SYSOUT 121 R"` | the 12 of IBM | not started |  |
   | `PERFORMTYPE"COBOL370"` | COBOL370 to COBOL372 | in progress | mf-rules |
   | `PERFORMTYPE"ENTCOBOL"` | ENTCOBOL | in progress | mf-rules |
   | `PERFORMTYPE"MVS"` | MVS | in progress | mf-rules |
   | `PERFORMTYPE"OS390"` | OS390 | in progress | mf-rules |
   | `PERFORMTYPE"OSVS"` | OSVS, DOSVS | in progress | mf-rules |
   | `PERFORMTYPE"VSC2"` | VSC21 to VSC24 | in progress | mf-rules |
   | `RDW` | the 12 of IBM | not started |  |
   | `RECMODE"OSVS"` | OSVS, DOSVS, VSC21, VSC22 | not started |  |
   | `REMAINDER"2"` | the 12 of IBM | in progress | cf |
   | `REPORTLINE"132"` | OSVS, DOSVS | not started |  |
   | `RTNCODESIZE"2"` | the 12 of IBM | in progress | cf |
   | `RTNCODETYPE"COMP5"` | BS2000 | not started |  |
   | `STICKYLINKAGE"1"` | the 12 of IBM | in progress | mf-rules |
   | `STICKYPERFORM` | OSVS, DOSVS, VSC21, VSC22 | not started |  |
   | `SWITCHTYPE"3"` | BS2000 | not started |  |
   | `SYSPUNCH"80"` | the 12 of IBM | not started |  |
   | `TRACE` | OSVS, DOSVS | not started |  |
   | `TRUNCCOPY"8"` | the 12 of IBM | in progress | cf |
   | `VSC2"1"` | VSC21 | not started |  |
   | `VSC2"2"` | VSC22 | not started |  |
   | `VSC2"3"` | VSC23 | not started |  |
   | `VSC2"4"` | VSC24 | not started |  |
   | `ZWB` | the 12 of IBM | not started |  |



Pointers of Micro Focus (HRLHLHPDF40Q, HRLHLHPDF90B; tests `pointers` and `initialize_of_micro_focus` in `crates/cobaltite-interp/tests/micro_focus.rs`):

- `INITIALIZE` of object references and `REPLACING OBJECT-REFERENCE` are refused, though objects of Micro Focus
  are executed now. What `INITIALIZE` does to them is told (HRLHLHPDF90B, the same in Visual COBOL and
  Enterprise Developer 3.0 to 11.0): `NULL` with `INITPTR`, and `FASTINIT` copies them like pointers; it is to be
  done as for pointers, also in groups.

National items are there only for IBM. For dialects other than IBM, GnuCOBOL and Micro Focus it has to be found out first what they do, and for DBCS items and
`PIC U` which code page to take, see [compatibility.md](compatibility.md#executing-programs).

Of `EXEC SQL`, these are refused: descriptors in `OPEN`, `FETCH` and `EXECUTE` whose `SQLDATA` is not a pointer, or
with other types than those in [compatibility.md](compatibility.md#what-can-be-executed): graphic ones (464, 468, 472) need
DBCS, binary ones (908, 912) bytes in a description, and LOBs, locators, file references, `ROWID` and the XML flags
of `SQLNAME` were not looked at. `EXECUTE ... FOR 0 ROWS` is refused, though the SQL Reference of Db2 allows 0 to 32767.
`DESCRIBE INPUT`, labels, and the `SQLDA` of Oracle and HiRDB; `MERGE` with tables; `ASSOCIATE
LOCATORS` and `ALLOCATE CURSOR`; and opening a cursor with host variables which another program
declares, without `USING`. `DESCRIBE INPUT` needs its page of the SQL Reference of Db2, which was not read.
`SQLERRD(1)` is not set, as the documents of Db2 13 for z/OS do not agree: "Description of SQLCA fields" in the SQL Reference
says that `SQLERRD(1)` and `SQLERRD(2)` each contain the rows of a static scrollable cursor after the last row, and
"Determining the number of rows in the result table for a static scrollable cursor" in the Application Programming and
SQL Guide that "together [they] form a double-word value", `SQLERRD(1)` being the high-order word. A program which
looks at it then is stopped.
The answers in a [description](input.md#sql) cannot depend on what is in host variables.

Of `EXEC CICS`, [cics.md](cics.md#commands) has what is refused: above all entry-sequenced files and `RBA`, as the
API reference only says that CICS works out the RBA of a new record, which depends on the control intervals of VSAM, and
not whether `REWRITE` can change the length of a record. With `RRN`, `WRITE` to a number which has a record is refused,
as the API reference only has `DUPREC` for a key which is there, and so are `GENERIC` and `KEYLENGTH`, for which it has
no condition.
The first program of the task cannot be given a channel. Of a task which `START` starts, `TIME` and `AT` before now are
refused, as the API reference does not say clearly when it starts then, and so are `RETRIEVE` and `ASSIGN STARTCODE` after
`START CHANNEL`, for which it does not say what they give. Such a task cannot use `SEND` and `RECEIVE` without `TERMID`, nor
`EIBTASKN`, `EIBAID` and `EIBCPOSN`, which only CICS knows. `COMMAREA` with `CHANNEL` is refused, as the API reference does not say what the program gets then, and so is `GET CONTAINER` with
`BYTEOFFSET` which leaves more than there is room for, as it does not say whether that is `LENGERR`.

Of [object-oriented COBOL](compatibility.md#object-oriented-cobol-of-ibm), only classes written in COBOL are executed, for IBM. A Java class, `NEW` with `USING` and
JNI would need a JVM. Translating classes to Java, where they would become Java classes, is not done yet, nor are recursive
programs which use pointers.

Of [object-oriented COBOL of Micro Focus](compatibility.md#object-oriented-cobol-of-micro-focus), classes written in COBOL
are executed with Base and Behavior, by "OO Programming with Object COBOL" and the class library reference of Server
Express 2.0; that of Visual COBOL 3.0 to 11.0 (nxrclr.chm) is not here. Still refused:

- `NIL`, "an object reference referencing a nil object", and the data item which each class of `CLASS-CONTROL` has with
  its name (11.7), which need NilObject and class objects as data.
- `WITH DATA`, `EXTEND`, the `PROCEDURE DIVISION` of a class, `BY VALUE`, OOCTRL, a "doesNotUnderstand" of a class's
  own, and the methods of Base and Behavior listed in compatibility.md.
- The other classes of the class library (the Base Class Library of the reference), which a program names in
  `CLASS-CONTROL` as `"<file>"`; a message to one ends the run as there is no class of that name. Each needs its
  methods from its pages, which are being fetched into `reference/micro-focus/server-express-2.0`:

| Classes | Why they are refused |
|---|---|
| Collection, SequencedCollection, ArrayedCollection, Array, DynamicArrayedCollection, OrderedCollection, SortedCollection, Bag, ValueSet, IdentitySet, RecursiveSet | Collections hold objects or, as templates "ofValues", intrinsic data of a size (opcolu, chapter 17 of "OO Programming with Object COBOL"); they need the intrinsic classes, iterators with Callback ("do", "select", "reject", 17.6), and `equal`/`hash` of the elements. |
| Dictionary, IdentityDictionary, Association, CobolComp5Association, SymbolTable, SystemDictionary | As collections, with keys; dictionaries are made from a clone of Association (opcolu), which needs classes made at run time. |
| intrinsic, COBOLComp5, SignedCobolComp5, cobolcompx, cobolpicx, CobolPicX32, dbcspicx, PicXToObject | The intrinsic classes are templates cloned for each size of `PIC X`, `COMP-X` and `COMP-5` data (opcolu); classes made at run time are not executed. |
| CharacterArray, ByteArray, DBCSCharacterArray | Strings of any length; what `display` and the comparisons do with code pages and DBCS was not read. `className`, `description` and `respondsTo` of Base and Behavior wait for them. |
| Callback, entryCallback, ThreadedCallback | A message or an entry point which is invoked later; ThreadedCallback needs threads. |
| Exceptionmanager, MessageFileHandler, event | Exceptions of the class library are raised with texts from message files, which are not here, and handled by registered methods. |
| DelegateManager, Dependent | Delegation and dependants, which "becomes", "setDelegate" and the signals of Base use; not read. |
| Filename | Names of files of the system, which the file handling of Cobaltite would have to give. |
| nilobject | The class of `NIL`, see above. |

Of the [XML and JSON statements](compatibility.md#xml-and-json), DBCS characters are missing for IBM. For documents which are not well formed, the
codes of IBM are missing, which are in the manual of z/OS XML System Services.
For [Micro Focus](compatibility.md#xml-of-micro-focus) no page tells what references in a document give with `XMLSS`
in native code, nor how `XML GENERATE` writes the letters of hexadecimal bytes, an empty element, the declaration for a
receiver which is not national, and names which start with `xml`.
Never give cobc 3.2 a `SUPPRESS … WHEN` together with `TYPE … ATTRIBUTE` without a limit for the
size of files: it can write to its temporary file without end.

These [options in the source](compatibility.md#options-in-the-source) change what a program does and are refused:

- IBM: `NUMCHECK` with `ABD` for binary items, and floating point with `ARITH(EXTEND)`, as the manuals do not tell
  enough, see [compatibility.md](compatibility.md#options-in-the-source). Reference modification with
  `SSRANGE(ZLEN)` in Java.
- Micro Focus: `DIALECT` with another value than `MF` and `ANS85` (see
  [compatibility.md](compatibility.md#options-in-the-source)), `FDCLEAR"2"` and `"3"` (see there too),
  `MS`, `MS"2"`, `IBM-MS` and `PC1`, whose pages (HRCDRHCDIR4H, 3L, 52) tell which words they reserve, which strict mode
  takes, and that they set `DEFAULTBYTE"0"` and `ACCEPTREFRESH`, but not what else they change for Microsoft COBOL V1 and V2
  or IBM COBOL 1.00, `COMS85`, as the compiler does not support the communication module (COBCH1895 in the
  messages of Visual COBOL 7.0 to 9.0 and Enterprise Developer 8.0 to 9.0), `RM`, `NOANS85` and `ANS85"SYNTAX"` (see
  [compatibility.md](compatibility.md#options-in-the-source)), `ISO2002`, as its page (HRCDRHCDIR3V) names behaviours it
  does not describe, as that of `RETURNING` of `PROCEDURE DIVISION` and `CALL` and the values it adds to the file
  statuses, and others which are not in its lists in `options.rs`. `DIALECT` is refused with the first directive of the
  page of its dialect which is not supported (HRCDRHCDIR2P): `DIALECT"ISO2002"` for `NOANS85`, and so the dialects which set
  `CHARSET"EBCDIC"`, see the item of it above. `DIALECT"RM"` is refused, as its page
  (GUID-FFB75D4D) says that it does more than its directives. `SAA1` and `SAA2` have no page.
- GnuCOBOL: `CALLFH`, `REMOVE`.

For IBM, using the rest of the record area after a shorter record is told only up to a statement which is not followed,
such as `ACCEPT`, `STRING` or `CALL`, not through items which point into the area, and not for a file whose records
all have the length of the area by their descriptions, though one which is read can be shorter. After a `READ` which fails
the whole record area is undefined as well ("READ statement notes" in the Language Reference of 6.4); that is not told.

Rules which differ between compilers go into `crates/cobaltite-rules/src/run.rs`. What
GnuCOBOL does is found out by running cobc, never by reading the source of
libcob, which is under the LGPL. `crates/cobaltite-interp/examples/fuzz_cobc.rs`
compares random programs; it does not make any with files yet.

## Compile programs

`cobaltite compile` makes native programs with LLVM, as [native.md](native.md) tells. It
compiles all programs of the COBOL 85 test suite: 392 by the rules of `IBM`, and 403 by those of
`GC` and of `ISO:1985`. Next, for programs beyond the suite:

- Object-oriented COBOL.
- Windows: the tests of GitHub Actions are to show whether the linker warns that the C runtime
  of clang (`libcmt`) is not that of the runtime (`/MD`), which `-fms-runtime-lib=dll` would
  change, and whether clang adds `.exe` to `-o prog`; [native.md](native.md#windows) tells
  what is known.
- The COBOL 85 test suite compiled on Windows (`COBALTITE_NIST_COMPILE=1` of `tests/nist.rs`).
- Speed: binary, `DISPLAY` and packed numbers are computed in the code
  ([native.md](native.md#how-it-is-made), "Numbers in the code"). Division by anything but a
  constant, and all division where the rules do not limit the decimals of a quotient (GnuCOBOL
  and Micro Focus), still go through the runtime, as does `PERFORM`. `ROUNDED` and
  `ON SIZE ERROR` are in the code: rounding shifts half away from zero, and a value which does
  not fit goes back to the runtime as a literal, so that the size error takes the path it always
  took.
