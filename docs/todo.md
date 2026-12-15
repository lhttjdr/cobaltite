# To do

## Find dynamic SQL by executing the program

`cobaltite sql` does this, with inputs which are [described in files](input.md#finding-dynamic-sql).
Still open:

- The picture in the desktop application shows the tables, but not the text of each
  statement; the terminal has that. It was not tried in the window.
- It was only tried on programs written for the tests, on none from practice. These
  often need something which the interpreter refuses, such as subset pointers of DL/I.

## From a comparison with another tool for Pro*COBOL

A project which reads Pro*COBOL programs for Oracle compared its own tool with cobaltite (2026-12-15). What
cobaltite was found not to have, checked here as noted:

- Host variables without a colon, as `INTO CNT-01`: whether Pro*COBOL accepts them depends on its options
  (`MODE=ANSI` or Oracle, and others). Its manual has to tell first; then a name without a colon is a host
  variable only if it is a COBOL item, which the data division tells. Not checked how cobaltite parses this
  now; the other tool says the `INTO` is skipped.
- The command line has no export of the whole project, as their tool writes the calls, the graph of calls,
  external programs, missing copybooks and where copybooks are used (and the reverse) as CSV files; the index
  is only in the desktop application and the language server. Neither are there queries such as callers,
  callees, a path between two programs, the programs which use a table with an operation, and who copies a
  copybook (checked: none in `apps/cobaltite-cli`).
- Not checked yet:
  - `REPLACING` which splits words as Micro Focus does: a word with hyphens kept as one word, and pseudo-text
    in parentheses such as `==(AB1234)==`.
  - The order in which the copybook of `EXEC SQL INCLUDE` is looked for: their tool looks first in a folder
    `include` next to the program, up to three folders up, then in all copybook folders.
  - The programs which a `CALL` with an item may call, from `VALUE`, `MOVE` of a literal and `MOVE` from
    another item, and a list of those which cannot be found out. `cobaltite` checks the arguments of calls
    against `USING`; the desktop application wants the programs which are called by a name that is read or
    put together added by hand.
- For finding dynamic SQL, their tool joins the `VALUE` of the items of a group, replaces `:name`, and drops
  `@` with the name of a database link, for each item over all its assignments, without the flow of control.
  `cobaltite sql` follows the flow by executing; whether it handles the database link is not checked.
- Statements of which only a part is known. A common shape: the fixed start of a `SELECT`, with its
  tables, comes from the `VALUE` of an item and is moved into `TEXT(1:n)`; the `WHERE` part is moved
  into `TEXT(n + 1:)` from a parameter of the caller; then `PREPARE S FROM :TEXT`. In their tool a
  move to a part of an item first replaced the whole item, so the unknown second part emptied it and
  no table was found; they changed it to add candidates. `cobaltite sql` stops with an error where a
  description lacks the parameter, and only says that the statement writes or reads SQL which is not
  known. Wanted: keep the bytes of an item which are known apart from those which are not, and take the
  tables from the known part of the text, marked as found from part of it. A statement which is all
  from the caller stays unknown.

## Versions of dialects

How it works and the sources are in [dialect-versions.md](dialect-versions.md).
Open:

1. Micro Focus: the words of levels 23 and 24 (Visual COBOL 10.0 and 11.0). They are in
   the "Reserved Words Table" at docs.rocketsoftware.com, which has to be read with a browser.
2. NetCOBOL: whether V13 added reserved words, and marks in the grammar for its syntax
   (listed in dialect-versions.md). Needs the Language Reference (COBOL文法書, `cobwr32.pdf`)
   of V13, which was not found online.
3. ISO 2023: reserved words, and checking the marks; needs the standard.
4. Words which the dialect does not reserve can be names of data and files, but not of
   paragraphs and sections if they start a statement elsewhere, such as `ERASE`. Not
   in dialects whose reserved words we do not know either. And `DEFAULT` is not
   understood in `INITIALIZE DEFAULT OF G`. For GnuCOBOL about 45 words which it
   does not reserve cannot be names in some statements, such as `AUTO`, `BELL`, `ERASE`,
   `EXAMINE` and `TAB`: it has some of that syntax itself, so see with cobc where they are
   names. `words_which_are_names_elsewhere` in the tests of `cobaltite-parser` lists
   them if it is given `GC` instead of `IBM`.
5. Not checked for the standards: `OCCURS` at level 01, and debugging lines, which
   2014 may have removed.
6. Versions which are newer than those we know: Enterprise COBOL 6.5 (2025) and Visual COBOL 12.0
   (October 2026). What they added has not been looked up.
7. ILE, ACUCOBOL-GT, RM/COBOL, COBOL2002, NonStop and GnuCOBOL have no versions yet.

## Record layouts of GnuCOBOL

The rules and how they were checked are in [gnucobol-layout.md](gnucobol-layout.md).
Still open:

- The other `-std` than `ibm` and `mf`, and 32-bit, have no rules. For these two:
  `--rules GC,GC+IBM` and `GC,GC+MF`.

## TYPEDEF and SAME AS

The rules are in [typedef.md](typedef.md). Still open:

- What Micro Focus does differently from GnuCOBOL has not been looked up.

## Data of GnuCOBOL's test suite

`cobaltite check --dialect GC` reports some things in 19 of the 1255 programs of the
test suite of GnuCOBOL 3.2 which cobc compiles. How to repeat it is in
[corpus.md](corpus.md). What is left:

- `@OPTIONS` of Fujitsu, with `-std=default`.
- A dozen programs have a `CONTROL DIVISION` of GCOS. Others which are not parsed have
  the `COBOLX` format, the graphical controls of ACUCOBOL, superfluous or missing
  periods, and the first test of `XML GENERATE` in `run_ml.at`, which was not looked into.
- `-freserved="XX*=BYTE-LENGTH"`: an alias with `*` only counts where its target is a
  keyword. That is not modelled; `compare_cobc` leaves such an alias out, and its test
  passes anyway.

Reserved words of GnuCOBOL, still open: `REMOVE` is refused, as cobc 3.2 crashes with it;
`-freserved-words` with a file of one's own is refused. A second directive on the line of one
is refused, as cobc does, but not where it is in a branch of `>>IF` which is not compiled.
The corpus count above was not measured again after these changes.

## Calls

- How Micro Focus, Fujitsu and Hitachi pass a numeric literal to `CALL` is not
  in our rules (`numeric-literals` in `crates/cobaltite-rules/rules`), so it is not
  compared with the parameter. The documentation of Visual COBOL has to be read
  with a browser.
- A container is also compared with the programs to which it is passed on, but only if
  these commands name the channel with a literal or an item with a known value, not if
  its name is from `ASSIGN CHANNEL`.

## Small gaps of the command line and the desktop application

- The debug window and the log levels of the Java version did not seem worth adding,
  see [gui-features.md](gui-features.md).
- "Incomplete parse" is reported where the last token which was matched starts (`Parse::final_position`, as
  Koopa does), which can be lines before the text which could not be parsed: for a program in free format whose
  statements start on line 9, it said 8:6, the period after the name of the paragraph. (The line numbers
  are not from 0, as was thought.)
- An entry such as `05 COLUMNS 1 PIC X` in a report of Micro Focus is a parse error, not a warning of strict
  mode: the entry itself declares COLUMNS, which Micro Focus does not reserve, as a name (`declared` looks after
  the level number), and so the column clause of other dialects is not tried for it (`Dialect::names`). Micro
  Focus too would take COLUMNS as the name here, and then not have the `1`; whether strict mode should say
  more than that needs a rule of its own, for what counts as declared when only syntax of other dialects follows.

## Running programs in the desktop application

- `npm run bundle`, which puts `cobaltite` into the installers, was not run yet. On macOS
  that has to be signed as well before it is published.
- The window was only tried on Windows, there also with an input method.
  The workflow tests the terminal on Linux each time (it passed on GitHub on 2026-12-14), and on
  macOS only when it is started by hand, which was not done yet.
- The options for a run, finding SQL and translating to Java were not tried in the window,
  only their parts: the command line tool, the index, and building the pages.
- The options have no switches (`--switches`), no message control system (`--mcs`) and no
  `--debugging`. A description can have all of these.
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

## Translating to Java

How it works is in [java.md](java.md), and what is supported in
[compatibility.md](compatibility.md#translating-to-java). Everything else is
refused with an error. Still missing, with what is probably needed most first:

- It was tried on none from practice. With `COBALTITE_NIST_JAVA=1`, `tests/nist.rs`
  translates the COBOL 85 test suite and compares the reports with those of `cobaltite run`
  (`java.tsv` and `messages.tsv` in `target/tmp/nist-java/<dialect>`). Of 403, 392 and 403
  programs for `GC`, `IBM` and `ISO:1985`, 230, 228 and 180 are translated. For `GC` 228 of them
  have the same report; before numbers in groups kept their characters it was 42 (`IBM` 43,
  `ISO:1985` 32, which were not measured again). What is still missing, most first:
  - `DECLARATIVES` (`USE AFTER ERROR`): 58 programs for `GC` and `IBM`, 32 for `ISO:1985`. With them
    the ST programs make `procedures.rs` panic ("a unit for each procedure") instead of refusing.
  - For `ISO:1985` files with keys or records of several lengths: Java has the rules
    `files.status`, `files.length-of-record` and `files.rest-of-area` only all as IBM or all as
    GnuCOBOL (`rules.rs`), and the standard mixes them: about 60 programs, and 29 more after them.
  - Pictures with `P`, and some edited ones (NC programs), `PROGRAM COLLATING SEQUENCE`, `LINAGE`,
    reports, switches, `ALTER`, `CLOSE ... UNIT`, `EXTERNAL`, `SAME RECORD AREA`.
  - Programs which need `--input`, `--debugging` or an operator are not tried.
  - NC214M shows the time of day, so its report is never the same; IX203A differs in a line
    of information, which was not looked into.
- All files which are translated together need the same dialect, rules and encoding in the project.
- `GOBACK` and `EXIT PROGRAM` with `GIVING` are refused, and so is `CALL ... GIVING` of a program without
  `RETURNING` (`crates/cobaltite-java/src/statements.rs`). The value could go into the field `returnCode`.

## Before publishing

- Find out whether the test data may be distributed: the licence of the COBOL 85
  test suite is not clear, and its reports say "NOT FOR DISTRIBUTION" and "COPYRIGHT
  1985". Two of its programs are in `crates/cobaltite-cobol/tests/data`. The same for the built-in copybooks.
- Keep the attribution to Koopa and its licence.

## Translations of the documentation

The translations in `docs/zh` and `docs/ja` were made from commit 50744e7, which each names in its
first lines; the English is authoritative. Update them after the English changes: translate the
diff of each English file since that commit, keep code blocks, tables and the number of headings as
in the English, check every relative link and anchor (GitHub anchors keep CJK characters and drop
punctuation), and do not wrap lines inside Chinese or Japanese paragraphs (GitHub shows the line
break as a space). The Japanese files differ in style: some put a space between Latin letters and
kana (`Micro Focus の画面`), some not (`Micro Focusの画面`); one is to be chosen.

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

Seen in programs, and not parsed yet:

- `&` with a managed expression: `DISPLAY COL(I) & ": "`.
- `PERFORM` of a section with arguments, as in `PERFORM S(I)`.
- The special registers `LIN` and `COL` of the directive `MS` can be parsed, but are reported as not defined.
- `DISPLAY (1, 1) SPACES WITH BACK 1 FORE 7` is accepted as colours, by one program. A search of the web
  did not find the short names either, nor does the manual of Visual COBOL 8.0: its ACCEPT and DISPLAY of the
  directive MS have only `BACKGROUND-COLOR` and `FOREGROUND-COLOR` (HRLHLHDMSO01U909, U910). `BCOLOR` and `FCOLOR`
  are no syntax: they are words in the value of the item of a CONTROL clause, read when the program runs
  (HRLHLHPDF509), as `BCOLOR=3` or `BCOLOR IS BLUE`.

Of the syntax in the manual of Visual COBOL 8.0, some is parsed but refused when programs are lowered:
`USAGE BINARY (n)` and the like, with the number of bytes, whose storage is laid out (rule
`storage.binary.given-bytes`), but the manual does not tell what happens to numbers which do not fit; level 78 constants whose expressions need the
place of an item (`NEXT`, `START OF`, which in WORKING-STORAGE count from the start of the DATA DIVISION, and
how its records are placed is not told), `LENGTH OF` an item
with `OCCURS` (one occurrence or all?), or the date (`DATE-COMPILED`), and those with `LENGTH OF` an item where
they are used before the items are laid out, as in a `PICTURE` (other expressions are worked out, by the rule
`types.constant-logic`); `COPY ... PREFIXING` and `SUFFIXING`, which
leave the copybook out; and the
XML syntax (`ORGANIZATION XML`, `XD`), which needs the preprocessor of Micro Focus. `USAGE EVENT-POINTER`,
`NCHAR` and `JAPANESE` are parsed, but their sizes are not known. With MFCOMMENT, a line is a
comment if column 1 has `*`; the manual says the same of control characters, which is not done, as a tab
there would make the line a comment.

No manual we have tells of these, which are accepted because programs have them: `INVOKED AS` in a call
prototype (the copybook which uses it, of 1994, calls it an early release feature that may go away), an `ELSE` or `WHEN OTHER` without statements, a prototype or method with data but without the
header of its section. `THEN` for `THAN` is accepted, too: message COBCH0676 of Micro Focus is about that. GnuCOBOL refuses it.

The words of OS/VS COBOL, DOS/VS COBOL and VS COBOL II are only reserved with the directives `OSVS`,
`DOSVS` and `VSC2`, and so is the syntax which needs them (`IbmWords` in
`crates/cobaltite-grammars/src/dialects.rs`, tests `micro_focus_has_these_with_the_words_of_ibm` and
`notes_of_os_vs_cobol` in `crates/cobaltite-parser/tests/dialects.rs`). Left out:

- `DIALECT"OSVS"`, `"DOSVS"` and `"VSC21"` to `"VSC24"` also set `NOMF`, so the words of Micro Focus itself
  are no longer reserved (HRCDRHCDIRBA, BB, BC). Only the words which they add are known.
- Only `$SET` in the source counts, from wherever it is; directives given to the compiler otherwise are not
  known to strict mode. `VSC2(2)` with parentheses is not read (`set_parts` drops what is in them).
- Other syntax of OS/VS COBOL in the manual of Visual COBOL 8.0, marked `OSVS`, which is not parsed:
  `= TO`, `> THAN` and `< THAN` (HRLHLHPDF60A), an abbreviated condition with a relation in parentheses,
  `X (= A OR > B)` (HRLHLHPDF60Q), and no period after the headers of sections, paragraphs and DECLARATIVES
  (HRLHLHDPF602). Each needs a case in the test above, and the mark `%except(... MF OSVS ...)` as the words
  in it need (the columns OS, DVS and VS of HRLHLHARES01U005).
- `FILE-LIMIT`, `TRACK-AREA`, `TRACK-LIMIT`, `ACTUAL KEY` and `TOTALING` are reserved by `OSVS`, but the manual
  of Micro Focus has no syntax with them, so they are still `%except(MF)` or `%only(GC)`.
- A name which is a reserved word is only reported for paragraphs, sections, files, indexes and programs
  (`defined_names`), not for data items: `01 NOTE PIC X` with `$SET OSVS` gets no warning.
- NOTE in free format only comments up to the period, also as the first sentence of a paragraph, as there is
  no area A. Its text is split into tokens first, so an apostrophe in it, as in `NOTE DON'T`, starts a literal.

Old manuals of Micro Focus which are not here yet, though the Wayback Machine has them: run
`sh tools/mf-manuals/jobs.sh` (see its README; it goes on where it stopped). Stopped on 2026-12-15 in Object
COBOL 4.1, of which 279 files are there. Not fetched at all: Net Express 3.1 (but two pages), 4.0, 5.0, 5.0 WrapPack 3,
5.1 WrapPack 1 and 6.0; Server Express 1.0, 2.0 (but one page), 2.0.11 SP1, 2.2 SP1, 4.0, 4.0 SP2, 5.0 (but four pages), 5.1 and 6.0;
Mainframe Express 2.0, 2.5 SP1 and 3.0; Object COBOL 4.1.20 for UNIX and the Object COBOL Developer Suite 4.1.40
and 4.2; the infocenter of Enterprise Developer 2.1 (`list-ed21.tsv`) and Studio Enterprise Edition 6.0 for UNIX
(`list-see60ux.tsv`). Then `reference/README.md` needs a line for each new folder.

## Execute more of COBOL

**Micro Focus comes first.** 7 of the rules for executing programs are not known for Micro Focus, and one
only in part, see [MF-run](../crates/cobaltite-rules/rules/MF-run.toml). The most important is how `DISPLAY` shows
`COMP-3` with a sign, and `COMP-X`: nothing was found. That positive numbers of USAGE `DISPLAY` have a `+` at the end
is only concluded. For these the manuals are not clear either, and programs are refused:
computing with `COMP-1` and `COMP-2`, exponents which are not integers, and functions such as `SQRT`.
Two rules need a value which there is not yet: `reports` and `files.same-area`.
What is missing for screens is listed for [Micro Focus](compatibility.md#the-screen-of-micro-focus) and
[GnuCOBOL](compatibility.md#the-screen-of-gnucobol). The terminal was not tried by hand. For GnuCOBOL, `-std=ibm` and `-std=mf`
show other things on the screen than cobc by default ([records](../tools/screens/gnucobol-ibm.out)), and are refused.

What `cobaltite run` does not support is in the table of
[compatibility.md](compatibility.md#executing-programs), and is refused when the
program is lowered (`crates/cobaltite-ir`). Next could be, in this order:

1. For IBM `NUMVAL` is in fixed point, but the Programming Guide does not have it
   among the functions which are. Only other documents can tell.
2. For IBM `FUNCTION FRACTION-PART(N / 3)` with `N` = 17 gives 0 in the interpreter and in Java:
   the division keeps no decimal places, as its operands have none. That seems to follow the
   intermediate results of the Programming Guide of 6.4 ("Fixed-point data and intermediate results"),
   but was not checked against it. Found by `work-java4` in `crates/cobaltite-java/tests/programs.rs`.

Calls of Micro Focus (`BY VALUE` and `GIVING`, manual HRLHLHPDF804, 907 and 908; test `by_value_and_giving`
in `crates/cobaltite-interp/tests/micro_focus.rs`):

- `CALL ... GIVING ADDRESS OF` and `BY VALUE ... SIZE` are refused. `GIVING ADDRESS OF` is a `SET ADDRESS OF`
  from the system area (804); `SIZE` gives the number of bytes of the `BINARY` item (804, of literal-5).
- `GOBACK` or `EXIT PROGRAM` with `GIVING` also change `RETURN-CODE` of the called program itself, as the system
  area is `RETURN-CODE`; Micro Focus keeps them apart. Give `End::Leave` of the IR a value of its own instead.
- Without `RETURNING` in the called program, `CALL ... GIVING` only checks that the item has the 4 bytes of the
  system area and copies them. The manual wants its type to match what the program gives back; for that the
  `Kind` of the value would have to be kept when the program ends.
- Alphanumeric and national literals `BY VALUE`: the manual allows up to 8 characters, and elsewhere at most 4
  bytes on 32 bits. The stricter 4 bytes are taken.

Pointers of Micro Focus (HRLHLHPDF60E, HRLHLHPDFC03, HRLHLHPDF90B, HRLHLHCLANU020; test `pointers` in
`crates/cobaltite-interp/tests/micro_focus.rs`):

- `DISPLAY` of a pointer is refused, as the manual does not tell how it looks (`displayed_address` in
  `crates/cobaltite-ir/src/pointers.rs`).
- The sizes of `POINTER-32`, `FUNCTION-POINTER` and `PROGRAM-POINTER` were not looked up: `MF.toml` has only
  `address` and `procedure-pointer`, both 4. The manual has them in GUID-1DBCBAE5 and HRLHLHCLANU945.
- `SET ADDRESS OF` may also name an item of `LOCAL-STORAGE` or `WORKING-STORAGE` (C03); only level 01 and 77
  of the `LINKAGE SECTION` are allowed, as for IBM.
- `INITIALIZE` sets pointers to `NULL` with `DIALECT"MF15"` or `"ISO2002"` (90B); only `DIALECT"MF"` is done.
- `ADDRESS OF` an item of the `FILE SECTION` is allowed (CLANU020), but no test executes it.

The order of bytes (`run.byte-order`): rule files of one's own which have `return-code = "s9(9)-comp-5"`
together with `big-endian` still keep `RETURN-CODE` and indexes little-endian; no built-in rules have this.

National items are there only for IBM. For others it has to be found out first what they do, and for DBCS items and
`PIC U` which code page to take, see [compatibility.md](compatibility.md#executing-programs).

Of `EXEC SQL`, these are refused: descriptors in `OPEN`, `FETCH` and `EXECUTE` without pointers, with several rows or other
types than those in [compatibility.md](compatibility.md#what-can-be-executed);
`DESCRIBE INPUT`, labels, and the `SQLDA` of Oracle and HiRDB; `MERGE` with tables; `ASSOCIATE
LOCATORS` and `ALLOCATE CURSOR`; and opening a cursor with host variables which another program
declares, without `USING`. `DESCRIBE INPUT` needs its page of the SQL Reference of Db2, which was not read.
`SQLERRD(1)` is not set: whether it has the rows of a scrollable cursor, as `SQLERRD(2)` has them, or
their high-order part, is not clear, so a program which looks at it then is stopped.
The answers in a [description](input.md#sql) cannot depend on what is in host variables.

Of `EXEC CICS`, [cics.md](cics.md#commands) has what is refused: above all whatever needs pointers, channels
and containers, and files which are not key-sequenced. A task which `START` starts is not executed.

Of [object-oriented COBOL](compatibility.md#object-oriented-cobol-of-ibm), only classes written in COBOL are executed, for IBM. A Java class, `NEW` with `USING` and
JNI would need a JVM. Translating classes to Java, where they would become Java classes, is not done yet, nor are recursive
programs which use pointers.

Of the [XML and JSON statements](compatibility.md#xml-and-json), DBCS characters are missing for IBM. For documents which are not well formed, the
codes of IBM are missing, which are in the manual of z/OS XML System Services. With Micro Focus nothing of it is executed.
Never give cobc 3.2 a `SUPPRESS … WHEN` together with `TYPE … ATTRIBUTE` without a limit for the
size of files: it can write to its temporary file without end.

These [options in the source](compatibility.md#options-in-the-source) change what a program does and are refused:

- IBM: `NUMCHECK` with `ABD` for binary items, and floating point with `ARITH(EXTEND)`, as the manuals do not tell
  enough, see [compatibility.md](compatibility.md#options-in-the-source). Reference modification with
  `SSRANGE(ZLEN)` in Java.
- Micro Focus: `DIALECT` with another value than `MF`, `CHARSET` and `SIGN` with `EBCDIC`, `MS`, `COMS85`, `FDCLEAR` and others which are
  not in its lists in `options.rs`.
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

- What else a description of the input has, for compiled programs: `keys` (with screens),
  `cics` and `ims`; and items which it names in a record which is where a pointer says
  (a parameter whose address a program asks for, or a `BASED` item), whose storage the runtime
  would have to find from the pointer. CICS needs its own flow of control in the code (`LINK`, `XCTL` and `RETURN`
  between programs, `HANDLE CONDITION`, `HANDLE AID` and `HANDLE ABEND` which go to a label,
  abends), and the storage of what each level of `LINK` has, as `cobaltite-interp/src/cics.rs`
  does with its frames; DL/I the PCBs which the first program is called with, `EXEC DLI`, which
  ends a block, and `CALL 'CBLTDLI'` and `CALL 'AIBTDLI'` as calls of programs which are not there.
  What the interpreter does there is to be moved into shared code first, as for `EXEC SQL`
  (`cobaltite_description::sql`).
- Host variables of `EXEC SQL` which are subscripted by an item, reference-modified or moved by
  `OCCURS DEPENDING ON` (the runtime would have to find them as the statement uses them), of
  hexadecimal floating point (the value as the arithmetic of the program computes it), where a
  pointer says, or parameters of a program around the one of the statement.
- Screens, CICS, DL/I, XML and JSON, object-oriented COBOL.
- Windows: not linked yet; [native.md](native.md#windows) tells what is known and what to
  check.
- Speed: numbers which fit in 64 bits could be computed inline, where that is provably the
  same as the runtime does.
