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
7. Micro Focus, the gaps behind the ◐ of the version table of compatibility.md (notes ¹⁷ to ¹⁹,
   audited 2026-12-17):
   - Strict mode: syntax by the level it came with, from the lists of changes of each version
     (Cumulative Changes 12.0 goes back to Server Express); today only reserved words and some
     50 level marks of the grammar depend on the level. What 10.0 left out of 9.0 (`PERFORM
     VARYING AUTO` and the rest) should be reported by 10.0 and 11.0 (`MF:10.0`, `MF:11.0`, levels
     23 and 24), which no mark of the grammar tells apart from 9.0 yet.
   - Reserved words (each product by its own table, see dialect-versions.md), what is still open:
     the tables of the products of levels 1 to 9 (before Object COBOL 4.1) and 13 to 15 (Net
     Express 5.1 WrapPack 2 to 6.0 SP1, Studio Enterprise Edition 6.0, Visual COBOL R1), and of
     Server Express 4.0 without SP2, 5.0 and 5.1 (level 12), which have no version of their own; the sites searched are in note ¹⁸ of
     compatibility.md.
   - Layouts: addresses of 64 bits (`MF.toml` has 4 bytes), the offset of `SYNCHRONIZED` items,
     and the sizes of `FUNCTION-POINTER`, `EVENT-POINTER`, `MONITOR-POINTER`, `MUTEX-POINTER`,
     `SEMAPHORE-POINTER` and `THREAD-POINTER` (levels 11 on), which no page we have tells.
8. Syntax diagrams of the other dialects as specifications, the same way as those of Micro Focus (see "Syntax of
   Micro Focus" and `crates/cobaltite-parser/tests/diagrams/`), after Pro*COBOL and Micro Focus: IBM (the text
   syntax diagrams of the Language References), Fujitsu (COBOL文法書), Hitachi, ACUCOBOL-GT, RM/COBOL. The
   coverage of their specifications gives the ✔ of their Syntax and Strict mode cells.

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

## Coverage and debugging

Asked for on 2026-12-17. Neither exists yet. Both start from `cobaltite run` (the interpreter), as it executes
what the other back ends execute and the same tests already compare them; native code and Java come later.
First find out whether the IR keeps the place in the source (file, line, column, copybook) of every
statement and paragraph. Both need it; where it is lost, it has to be kept from the tree.

- Coverage, after the manner of JaCoCo: `cobaltite run --coverage` counts what was executed: statements,
  paragraphs and sections, and branches (each side of `IF`, each `WHEN` of `EVALUATE` with `WHEN OTHER`,
  `AT END`, `INVALID KEY`, `ON SIZE ERROR`, `ON EXCEPTION`, the conditions of `PERFORM UNTIL` and `VARYING`,
  `GO TO DEPENDING ON`): C0 (statements) and C1 (branches), and C2 (conditions): each simple condition of a
  combined one, `AND`, `OR`, `NOT`, abbreviated combined relations such as `A = 1 OR 2`, condition-names (one
  condition, and with several values or `THRU` each value too), and each subject and object of `EVALUATE` with
  `ALSO`, counted as true, false and not evaluated, as the order in which a dialect evaluates them decides which
  are evaluated at all; MC/DC (whether each simple condition was shown to change the outcome alone) on top of C2.
  JaCoCo itself counts only instructions and branches of the bytecode, so C2 and MC/DC go further. Lines from copybooks count for the copybook, and for the program which copied
  them. The counts of several runs and of several programs which call each other are added up. Reports: HTML
  with the source marked line by line, as JaCoCo has, an XML file which CI tools read (the format of
  JaCoCo, and Cobertura), and LCOV, which the VS Code extension shows in the editor. Not executed code
  which no path can reach (after `STOP RUN`, paragraphs no one performs) is shown as such. Tests: a
  program for each kind of branch with the counts it must give, so that the counting does not change
  unnoticed. Then the same for compiled programs (counters put into the code) and for Java (where JaCoCo
  itself counts the Java lines, which have to be mapped back to COBOL lines).
- How coverage is switched on, after the manner of the JaCoCo agent: COBOL has no JVM, but programs which
  `cobaltite run` executes run in our own runtime, so that is where the agent goes. An environment
  variable, `COBALTITE_COVERAGE=destfile=…,append=true` (as `-javaagent:jacocoagent.jar=destfile=…`), turns
  counting on for every program the runtime executes, without changing how tests are started or what they
  call, and children inherit it, so that a test script sets it once for all the processes it starts; `cobaltite run --coverage[=destfile]`
  is the same for one run. At the end of the run unit the counts go to that file, and `cobaltite coverage report` merges such
  files and writes the reports. Compiled programs carry the counters (a flag of `cobaltite compile`, as
  `--coverage` of gcc), and the same variable makes the runtime library write them. Translated Java is
  counted by JaCoCo itself; the Java has to carry the COBOL lines (an SMAP of JSR-45, or a table of our own)
  for the report to show COBOL.
- Coverage of integration tests, where many programs run in many processes, some for a long time:
  - Every process writes its own file (the destination may hold the process id and a time), and
    `cobaltite coverage merge` adds them up, as JaCoCo merges its exec files.
  - The counts of a program carry who it is: its name and a hash of its source after `COPY` and
    `REPLACE`, as JaCoCo keeps the id of a class. Counts of another version of the source are not added
    to it, but reported as stale.
  - Programs which run long, as a CICS region of `cobaltite` or the MCS service, give their counts while
    they run: `cobaltite coverage dump --reset` asks them over a local socket (JaCoCo: `output=tcpserver` and
    `jacococli dump`), so that each step of a test can be measured alone.
  - Sessions: a name given with the variable or with `dump` (as `sessionid` of JaCoCo) tells which test
    counted what, so the report can show which tests reach a line.
  - One format for `run`, compiled programs and Java, so that a test where an interpreted program calls a
    compiled one, or Java calls COBOL, comes out as one report.
  - Programs which are reached but whose source is not given (only a load module or a stub) are listed as
    such, not left out.
  Tests: a job of several programs over two processes and one long-running service, with the counts
  which merging must give, stale counts, and a dump with reset in the middle.
- Unit tests: `cobaltite test`, a runner for the Micro Focus Unit Testing Framework (MFUnit), so that tests
  written for Visual COBOL and Enterprise Developer run here as they are: test cases as entry points
  (`MFU-TC-…`), set-up and tear-down, the assertions and messages, and the results as JUnit XML, which CI
  tools read. Its pages are in the books of Visual COBOL and Enterprise Developer 5.0 to 11.0 (Micro Focus 単体テスト
  フレームワーク, GUID-10D3F8CE of 11.0, and the books CBVCEL00_1100_NAUT and _01_JVUT); they are on amc but
  not fetched yet. Coverage is counted while the tests run. Later the frameworks of other dialects, as zUnit
  of IBM, as far as their manuals tell.
- A debugger for IDEs: a Debug Adapter Protocol server, `cobaltite debug`, which VS Code (the extension in
  `apps/cobaltite-vscode`) and other editors which speak DAP start. Breakpoints on lines, also in
  copybooks, and on paragraphs; conditional breakpoints (a COBOL condition) and breakpoints on data which
  changes; step over, into (`PERFORM`, `CALL` of a program which is here) and out; the call stack of
  `PERFORM` and `CALL`; the data of the program as it is described: groups, `OCCURS` with their
  subscripts, `REDEFINES`, the value as `DISPLAY` would show it and the bytes in hexadecimal, files with
  their status and record; changing a value while stopped. Screens and `ACCEPT` go to the terminal of
  the debugged program. Tests: scripted DAP sessions (requests and the answers which must come back), so
  that each feature is pinned. The desktop application can use the same server later.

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
  programs for `GC`, `IBM` and `ISO:1985`, 383, 380 and 382 are translated, and all of them
  have the same report (before reports: 379, 376 and 378; before `USE FOR DEBUGGING`: 378, 375 and 377; before `SAME RECORD AREA` of `SORT` files: 376, 373 and 375; before `ALTER`: 370, 367 and 369; before single statements such as `PERFORM ... WITH TEST AFTER VARYING`, `INSPECT` of a signed number, `INITIALIZE ... REPLACING` and `MOVE` of an edited item to a number: 359, 358 and 358; before arithmetic with `ON SIZE ERROR` into several items, into edited items and with `REMAINDER`: 348, 348 and 347; before `USE GLOBAL` and `EXTERNAL`: 344, 344 and 343; before `LINAGE`: 340, 340 and 339; before switches: 337, 337 and 336; before `SEARCH` and `PROGRAM COLLATING SEQUENCE`: 323, 322 and 322; before pictures with `P`,
  `CLOSE` with more than the name of the file and `SAME RECORD AREA`: 294, 292 and 293; before the rules for files
  were followed each alone: 294, 292 and 210; before `DECLARATIVES` were translated: 230, 228 and 180). What is still
  missing, most first, with the programs of `GC`:
  - Single statements are done for the NC programs. Still refused: `DISPLAY` of a number with `P` in its
    picture, `MOVE` to a number of an edited item with `P` in its picture, `INSPECT ... REPLACING` or
    `CONVERTING` in a signed number, and `INITIALIZE ... REPLACING` of a group with `OCCURS` or `REDEFINES`.
    `Cobol.edit` could use the codes of `Editing::symbol_codes` too, as `Cobol.deEdit` does, instead of
    reading the picture once more.
  - `RECORD CONTAINS` with more characters than the records, the same copybook several times in the
    `PROCEDURE DIVISION`, a `CALL` of a program which is not given.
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
Express 2.0 or Object COBOL 4.1; the standard part of Hitachi, whose syntax it is, is not here); the English page of Visual
COBOL 7.0, from the Wayback Machine, says "address name" and does not explain it either.

No manual we have tells of these, which are accepted because programs have them: `INVOKED AS` in a call
prototype (the copybook which uses it, of 1994, calls it an early release feature that may go away), an `ELSE` or `WHEN OTHER` without statements, a prototype or method with data but without the
header of its section. `THEN` for `THAN` is accepted, too: message COBCH0676 of Micro Focus is about that. GnuCOBOL refuses it.

The words of Micro Focus depend on the directives `MF`, `ANS85`, `OSVS`, `DOSVS` and `VSC2`, which `$SET`
and `DIALECT` set, and so does the syntax which needs them (`WordDirectives` in
`crates/cobaltite-grammars/src/dialects.rs`, tests `micro_focus_has_these_with_the_words_of_ibm`,
`micro_focus_without_its_own_words` and `notes_of_os_vs_cobol` in `crates/cobaltite-parser/tests/dialects.rs`).
With `NOMF` or `NOANS85`, as `DIALECT"OSVS"`, `"DOSVS"` and `"VSC21"` to `"VSC24"` set them, a keyword which is
no longer reserved is reported. Left out:

- `FLAG` does not report `READY TRACE` and `RESET TRACE`, which the directives grammar reads before the parser
  (Directives.kg). Their pages have the icons of OSVS and VSC2 (HRLHLHDEBU08, HRLHLHDEBU09); known lines in
  `HRLHLHDEBU02IMG` and `HRLHLHDEBU03IMG` of `crates/cobaltite-parser/tests/diagrams/mf` pin this.
- The grammar does not tell the levels 19 and 20 apart from later ones where the drawings of 3.0 to 5.0 differ.
  Pinned by known lines in `crates/cobaltite-parser/tests/diagrams/mf` (the files named here, with `@3.0`,
  `@4.0-5.0` and the like for the older drawings):
  - File control (page HRLHLHPDF209; `HRLHLHPDF206IMG`, `HRLHLHPDF208IMG`, `GUID-7691A938`, `GUID-C7FFE7AA`).
    3.0 to 5.0 have `RELATIVE KEY` only inside `ACCESS MODE` and required with `RANDOM` and `DYNAMIC`, `WITH`
    required before `LOCK ON` and `ROLLBACK`, a device name without a file name, `FILE STATUS` without `IS`,
    `SUPPRESS` without `ALL`, and (3.0 only) `SHARING WITH READ ONLY`. All of these are still accepted at
    level 21 and later. 6.0 adds `BINARY SEQUENTIAL`, a `RELATIVE KEY` clause of its own, `DUPLICATES` and
    `SUPPRESS` on the prime key, and `NO DUPLICATES`. None of these is refused at level 19 or 20.
  - The boxes of `FLAG`, which the grammar takes from 6.0 to 11.0 for all levels (same files):
    - In 3.0 to 5.0, `LOCK MODE` is boxed MF and XOPEN, without ISO2002.
    - `OPTIONAL` of relative and indexed files is boxed ANS85.
    - Leaving `RECORD` out of `ALTERNATE RECORD KEY` is boxed OSVS, VSC2 and MF.
    - The omitted `ORGANIZATION` of indexed files is boxed ANS85.
    - 3.0 boxes the whole line sequential format MF, XOPEN and ISO2002.
    - 3.0 and 4.0 draw `USING` of `CLASS-ID` and `REDEFINE` of `METHOD-ID` without a box, under the icons ISO2002
      and MF of their pages. Both are flagged under ISO2002 (`CLASSIDID2010IMG@3.0-4.0`,
      `GUID-AFDE1C5D@3.0-4.0`).
    - Likewise elsewhere: `FLAG` is not by level, as with COMP-5 under COBOL370 and
      `WHEN SET TO FALSE` under ISO2002 (`HRLHLHPDF415IMG@3.0-4.0`, `GUID-2A637728@3.0`).
  - What 3.0 does not have and level 19 does not refuse:
    - `CONSTRAINTS`, `CLASS-ATTRIBUTES` and `ASSEMBLY-ATTRIBUTES` (lrpdf201; `GUID-D063F048`).
    - `SYMBOLIC CHARACTER`, `PICTURE SYMBOL`, `NUMERIC SIGN` other than `TRAILING SEPARATE`, and `XML-SCHEMA`
      (lrpdf204; `GUID-E680C92B`).
    - `GROUP-USAGE UTF-8`, which 3.0 to 5.0 do not draw, is not refused at levels 19 and 20 (`GUID-B59C563A`).
    - `FROM literal` in `RELEASE` and `REWRITE` (lrpdfb11, lrpdfc40, lrpdfc02, lrpdfc03; `HRLHLHPDFB11IMG`,
      `HRLHLHPDFC40IMG`, `HRLHLHPDFC02IMG`, `HRLHLHPDFC03IMG`).
    - `FLAG"ISO2002"` does not report a split key in `READ` at level 19, where 3.0 and 4.0 box it MF alone
      (lrpdfb10; `HRLHLHPDFB10IMG`).
    - `SET`: format 4, `ADDRESS` with `OF` not underlined, ISO2002 MF, which only 4.0 to 6.0 have beside format 3
      (`HRLHLHPDFC55IMG`), and `FALSE` of format 2 without a box at levels 19 and 20 (lrpdfc09 boxes it MF,
      `HRLHLHPDFC09IMG` of 4.0 and 5.0 has no box; `GUID-5A2A8882`).
    - The .NET end markers (`END DELEGATE`, `END ENUM`, `END OPERATOR`, `END STATIC`, `END VALUETYPE`) are not
      refused at level 19. `END METHOD` without the name of the method, which only 3.0 draws, is not refused at
      level 20 and later (`ENDMARKERID2010IMG`).
    - What 5.0 adds to `CLASS-ID`: `STATIC`, `PUBLIC`, `INTERNAL`, `IMPLEMENTS`, the attribute clause, and the
      modifiers without `IS` (`CLASSIDID2010IMG`). What it adds to `METHOD-ID`: `SYNC`, `STATIC`, `EXTENSION`,
      the attribute clause, `USING`, and the access modifiers, `FINAL` and `ABSTRACT` without `IS`
      (`GUID-AFDE1C5D`). None of these is refused at level 19.
    - `THREAD-LOCAL` in the file description, which 3.0 and 4.0 do not draw (lrpdf302; `HRLHLHPDF302IMG`).
  - What 3.0 and 4.0 draw and later levels still accept: `IS` before each of `PARTIAL`, `FINAL` and `ABSTRACT`
    in `CLASS-ID` (`CLASSIDID2010IMG@3.0-4.0`), and `CUSTOM-ATTRIBUTE IS` in `METHOD-ID`
    (`GUID-AFDE1C5D@3.0-4.0`).
  - The other way round, what level 19 refuses although 3.0 draws it: `STATIC`, and a program without its
    header and divisions, both accepted only from level 20 (`HRLHLHPDZ113IMG`, `HRLHLHPDZ114IMG`). Entries
    without the header of their section, which 5.0 to 7.0 box MF, are not parsed at any level
    (`HRLHLHPDF330IMG@5.0-7.0`).
- `FLAG` does not tell the formats of `SET` apart which only the usages of the names tell (HRLHLHPDFC03): a pointer
  (formats 3 and 5, VSC2 and ISO2002 MF), a procedure pointer (8, MF), an object reference (9, ISO2002 MF), the pointers of
  events, monitors, mutexes and semaphores (10 to 17, MF), a mnemonic name (1, ANS85) and .NET data (20, 21, NET JVM)
  have the words of the formats of indexes and conditions (2, 6, 7), which have other icons. The marks of the grammar
  only give the icons of the words which one format alone has (`ADDRESS OF`, `ENTRY`, `NULL`, the monitor
  values, `=`, `SIZE`, `CONTENT`, literals and expressions). Like the split keys (`split_key_uses` in
  `crates/cobaltite-grammars/src/dialects.rs`), the usages would come from the data division. Pinned by known lines
  in `HRLHLHPDFC11IMG`, `HRLHLHPDFC14IMG`, `HRLHLHPDFC35IMG` (and their `@3.0` files), `HRLHLHPDFC36IMG`,
  `HRLHLHPDFC37IMG`, `HRLHLHPDFC39IMG`, `HRLHLHPDFC41IMG` to `HRLHLHPDFC44IMG`, `GUID-7E83ECBD` and `GUID-CAD90412`.
  `START` is the same: with one name it is taken as the `START` of a file (HRLHLHPDFC17IMG), while for a thread
  pointer or a procedure pointer it is format 3, whose icons are MF (HRLHLHPDFC45IMG, known lines there).

The book "Adis" (GUID-D9C822FD of Visual COBOL 11.0) is compared (compatibility.md, the screen of Micro Focus).
Still to check against it on the screen of Micro Focus: that a second `ACCEPT` of a screen item without a
`DISPLAY` between them starts from what the first one left, that `FILLER` in a group skips its positions, that an
`AT` below the screen scrolls one line, and that a `DISPLAY` of a binary item shows its bytes as they are stored.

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

The rules of Micro Focus for executing programs which are not known yet (see [Execute more of COBOL](#execute-more-of-cobol),
and the header of [MF-run](../crates/cobaltite-rules/rules/MF-run.toml)) were searched again on 2026-12-17 in all the books
which were fetched, with Server Express 4.0 SP2 complete; what was found is in MF-run.toml with the page. Mainframe
Express is not here yet: when it is, search it for these rules as well.

The window syntax of ACUCOBOL-GT (`PREPROCESS"window1"`, BKUIUIWNSY of Visual COBOL 11.0) is executed on the screen of
Micro Focus, but for what the pages leave open (compatibility.md). Still to do: check when the source is read that the
statements and `EXIT PROGRAM` are each alone on a line, the fixed format, no `COPY REPLACING` or `REPLACE`, and ANS85
(BKUIUIWNSYS004); search other manuals of ACUCOBOL-GT for the characters of `BOXED`, `SHADOW`, `DISPLAY LINE` and
`DISPLAY BOX`, and for the colours of a window.

The XML syntax of Micro Focus: check the other limits of HRLHLHXMLS16 (no level 78 in an `XD`, no `AT END` or
`INVALID KEY`, names beginning `PREXML--`). XML
Extensions (GUID-94C902E2) wait for the text of `lixmlall.cpy`, `lixmlrpl.cpy` and `lixmldef.cpy` or for another
manual which tells what its statements do as syntax; see compatibility.md for what was searched.

Syntax diagrams as specifications. Every diagram of 3.0 to 11.0 has been compared with the grammar by hand
(compatibility.md, 2026-12-17), but that comparison is done once and proves nothing later. Transcribe each diagram
into a machine-readable specification and generate the tests from it; the format and the test harness are set in
`crates/cobaltite-parser/tests/diagrams/`, and each item below follows
them. The ✔ of the columns Syntax and Strict mode of the version table is given by the coverage of these
specifications in the output of the tests; until then those cells stay ◐. By the chapters of Enterprise Developer
11.0 (628 diagrams, the same in Visual COBOL 11.0):

1. The procedure division, the statements from `ALTER` to `XML` (108).
2. The concepts of the language (part 1) and the additional topics of part 3: report writer, debugging,
   segmentation, double-byte characters, the extensions of object orientation and of XML, other dialects (77).
3. The 95 diagrams under headings other than the general format (object orientation, JSON, `COPY ... JOINING`,
   declaratives and the rest).
   Open of them (2026-12-17): HRLHLHPDF601IMG and HRLHLHPDF602IMG. Format 2 boxes the header of the
   procedure division `MF` as a part that can be left out, and the grammar takes that only after another part of the
   program, so that statements alone, as in a copybook, are no program; the page says nothing either way. Both
   formats box the periods after a paragraph name and a section header `OSVS`, drawn dashed, which the notation
   (HRLHLHNOTN) does not explain; the grammar leaves them out only before something else.
4. The 84 diagrams of the JVM COBOL reference.
5. The 444 diagrams which only Enterprise Developer and Visual COBOL 3.0 to 10.0 have, with the version of each,
   so that the specifications also give syntax by level (see item 7 of "Versions of dialects").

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
   [compatibility.md](compatibility.md)). Open: the other dialects; for Micro Focus, levels 7 to 9, whose books are not here.
   Without `--strict` the parser takes the functions of all dialects, so the marks of the grammar do
   not help there. The version is that of `--dialect` (`--dialect IBM:6.2`), or else
   of `syntax` in the rules (`syntax = "MF:21"`).
2. OpenESQL, the precompiler of Micro Focus: `sql = "openesql"` executes it (footnote ¹⁶ of
   [compatibility.md](compatibility.md#precompilers)). What its pages tell and is not done yet
   (`refused_in_open_esql` in `crates/cobaltite-ir/src/sql.rs`): `CALL` with `FOR` and
   tables, once for each row (ストアド プロシージャおよび結果セットの操作); `GET NEXT RESULT SET`, which needs
   several result sets in an answer; and the options of the directive `SQL` which are refused as not done yet
   (`open_esql` in `crates/cobaltite-rules/src/options.rs`), of which those which change what OpenESQL itself does are
   `ALLOWNULLCHAR`, `ARRAYCHECK`, `BEHAVIOR` and its primitive directives, `CHECKDUPCURSOR`, `CURSORCASE`, `DATE`, `TIME`
   and their delimiters, `DECDEL`, `DETECTDATE`, `ERRORMAP`, `NIST`, `ODBCV3`, `PICXBINDING`, `TARGETDB` and
   `USER-SQLDA` (HRDBRHSQLO03 and the pages after it).
3. BMS mapsets (DFHMSD/DFHMDI/DFHMDF) are not read; SEND MAP only echoes the fields. Needed for map placement, ACCUM,
   PAGING (APG 5.3 ch. 45, pp. 829–833). The source is to be read (not geometry copied into the description); SEND MAP
   and RECEIVE MAP field layouts need it too. What the pages say, read so far (Application Programming Guide of CICS TS
   5.3, SC34-7403, chapter 45, "BMS logical messages" to "ASSIGN options for cumulative processing"):
   - A logical message begins at the first `ACCUM` or `PAGING`; the disposition (`PAGING`, `TERMINAL`, `SET`), `ACCUM`
     and `REQID` must be the same on all its commands, else `INVREQ`, or `IGREQID` for `REQID`. `SEND PAGE` completes
     it, `PURGE MESSAGE` deletes it; `SYNCPOINT` or the end of the task end it "as if you had issued SEND PAGE", but the
     last page of `ACCUM` is lost. `CURSOR` and the WCC come from the last command; `ERASE`, `NLEOM`, `FORMFEED` from any.
   - The page size is `PAGESIZE`, or `ALTPAGE` for the alternate screen size, of the terminal definition.
   - Placement: by `JUSTIFY` (`FIRST` goes to a new page unless only overflow headers are on it; `LAST` and `BOTTOM`
     put the map as low as it fits), `LINE` (a number at or below the start of the last map, else a new page; `NEXT`
     the first unused line; `SAME` the start line of the last map), then the horizontal check with `LEFT`/`RIGHT` and
     `COLUMN` (a number, `NEXT`, or `SAME`: that of the last map with the same `JUSTIFY` which was not a header or
     trailer), moving the start line down one line at a time until it fits; a map placed makes the lines above it,
     and the columns from its edge to the page edge down to the last used line, unavailable.
   - Overflow: intercepted with `HANDLE CONDITION OVERFLOW`, or `NOFLUSH` with `RESP` or `NOHANDLE`. Then, unless the
     map is a trailer, room is kept for the largest `TRAILER` map of the mapset (the one with most lines), and a map
     which does not fit raises `OVERFLOW` without being sent; overflow processing lasts until the first `SEND MAP` of
     a map which is neither header nor trailer. Without interception the page is disposed of and a new one begun.
     `INVMPSZ` if the map is too wide, or too long while `HANDLE CONDITION OVERFLOW` is active. `ASSIGN MAPLINE`,
     `MAPCOLUMN`, `MAPHEIGHT`, `MAPWIDTH` give the last map placed.
   - `PAGING` puts the pages in temporary storage (queue REQID, `**` by default, and six digits) for CSPG, which shows
     them as the operator asks (next, previous, a page, copy, query, purge, chaining), or `AUTOPAGE` for printers;
     `RETAIN` shows them within the task, which becomes conversational, and `RELEASE` ends the task. The description
     would have to give the operator's page requests. `SET` gives "a list of completed pages" with `RETPAGE`, whose
     format is that of the internals of BMS ("the page buffer"), which no page found so far describes.
4. SortedCollection, Callback, entryCallback and the ExceptionManager of Micro Focus in Java: `run` and compiled
   programs execute them (see compatibility.md, native.md), but their methods execute methods written in COBOL, so
   the runtime has to call back into the program: the sort method of "setSortMethod" of a SortedCollection, or
   "lessThanOrEqual" of its elements (opfwcl, rhclex05), "invoke" of a Callback (clcalb05) and of an entryCallback
   (clentr08), and the exception handler which "register" of the ExceptionManager registers (clexpt06, 20.2). Java
   refuses them (`is_java_library` in `crates/cobaltite-java/src/objects.rs`). Session: koopa-rs-82.


National items are there only for IBM. For dialects other than IBM, GnuCOBOL and Micro Focus it has to be found out first what they do, and for DBCS items and
`PIC U` which code page to take, see [compatibility.md](compatibility.md#executing-programs).

Of `EXEC SQL`, these are refused: descriptors in `OPEN`, `FETCH` and `EXECUTE` whose `SQLDATA` is not a pointer, or
with other types than those in [compatibility.md](compatibility.md#what-can-be-executed): graphic ones (464, 468, 472) need
DBCS, binary ones (908, 912) bytes in a description, and LOBs, locators, file references, `ROWID` and the XML flags
of `SQLNAME` were not looked at. `EXECUTE ... FOR 0 ROWS` is refused, though the SQL Reference of Db2 allows 0 to 32767.
`DESCRIBE INPUT`, labels, and the `SQLDA` of HiRDB; `MERGE` with tables; `ASSOCIATE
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
The first program of the task cannot be given a channel. Of a task which `START` starts, a time just six hours before now is
refused, as "Expiration times" only says "within the previous six hours", and so are `RETRIEVE` and `ASSIGN STARTCODE` after
`START CHANNEL`, for which it does not say what they give. Such a task cannot use `SEND` and `RECEIVE` without `TERMID`, nor
`EIBTASKN`, `EIBAID` and `EIBCPOSN`, which only CICS knows. `COMMAREA` with `CHANNEL` is refused, as the API reference does not say what the program gets then, and so is `GET CONTAINER` with
`BYTEOFFSET` which leaves more than there is room for, as it does not say whether that is `LENGERR`.
Micro Focus comes first here too: Enterprise Developer 11.0 supports about 220 commands and many options which are
refused here ([cics.md](cics.md#enterprise-developer-of-micro-focus)), such as `SYSID` of another system, `WRITE` with `RBA` and `XRBA`,
`TOKEN` of `READNEXT` and `READPREV` (RLS only), `SEND MAP ACCUM` and `PAGING` (item 3 above: they need the BMS
mapsets), and the conversion of
the data of containers (which needs the conversions of z/OS in the description). Each needs what CICS
does with it from the API reference, and what it needs from the description. The labels of its pages are in
`reference/micro-focus/other-books/cics-support.tsv` (git-ignored, made from the `COBEC*.html` pages).

Of [object-oriented COBOL](compatibility.md#object-oriented-cobol-of-ibm), only classes written in COBOL are executed, for IBM. A Java class, `NEW` with `USING` and
JNI would need a JVM. Translating classes to Java, where they would become Java classes, is not done yet, nor are recursive
programs which use pointers.

Of [object-oriented COBOL of Micro Focus](compatibility.md#object-oriented-cobol-of-micro-focus), classes written in COBOL
are executed with Base, Behavior and some of CharacterArray, ByteArray, Dictionary, IdentityDictionary, Bag, Array, OrderedCollection, ValueSet and IdentitySet, by "OO Programming with Object COBOL" and the class library reference of Server
Express 2.0; that of Visual COBOL 3.0 to 11.0 (nxrclr.chm) is not here. Still refused:

- The `PROCEDURE DIVISION` of a class extension, in a class extension the WORKING-STORAGE of its objects and two methods of one name, OOCTRL(-F), (+G) and (+P), the WORKING-STORAGE of an object without OOCTRL(+W) and of a method without OOCTRL(-W), a "doesNotUnderstand" of a class's own with
  parameters or for an `INVOKE` with `RETURNING`, and the methods of Base and Behavior listed in compatibility.md.
- The other classes of the class library (the Base Class Library of the reference), which a program names in
  `CLASS-CONTROL` as `"<file>"`; a message to one ends the run as there is no class of that name. Each needs its
  methods from its pages, which are being fetched into `reference/micro-focus/server-express-2.0`:

| Classes | Why they are refused |
|---|---|
| Collection, SequencedCollection, ArrayedCollection, Array, DynamicArrayedCollection, OrderedCollection, SortedCollection, Bag, ValueSet, IdentitySet, RecursiveSet | A Bag, an Array, an OrderedCollection, a ValueSet and an IdentitySet "ofReferences", and all of them but IdentitySet "ofValues" of COBOLComp5, cobolcompx and cobolpicx and their clones, are executed (see compatibility.md), and a SortedCollection with "lessThanOrEqual" or `setSortMethod` (see compatibility.md); of it wait: elements of CharacterArrays, ByteArrays and cobolpicx, as no page tells how characters or bytes are ordered, elements which the sort method puts neither before nor after each other, `setSortEntry` and `withAllandSortMethod`, whose pages contradict themselves, and `asSortedCollection` of the other collections; and of Array and OrderedCollection the methods which make new collections, the iterators, and those whose pages leave cases open. Collections hold objects or, as templates "ofValues", intrinsic data of a size (opcolu, chapter 17 of "OO Programming with Object COBOL"); they need the intrinsic classes, iterators with Callback ("do", "select", "reject", 17.6), and `equal`/`hash` of the elements. |
| Dictionary, IdentityDictionary, Association, CobolComp5Association, SymbolTable, SystemDictionary | A Dictionary and an IdentityDictionary "ofValues" with Association or a clone of it as the template are executed (see compatibility.md); `includes` and `occurrencesOf` of an IdentityDictionary wait for a page which tells how it compares the data. "ofAssociations" needs instances of Association; iterators and `keys`/`display` need the order of the entries; keys with an `equal` or `hash` of their own need methods written in COBOL to be invoked from the library. |
| intrinsic, COBOLComp5, SignedCobolComp5, cobolcompx, cobolpicx, CobolPicX32, dbcspicx, PicXToObject | COBOLComp5, cobolcompx and cobolpicx and their clones by `newClass` are executed as the templates of collections "ofValues" (see compatibility.md). Waiting: `INVOKE ... AS`, which sends messages to intrinsic data (18.2.2), and with it the methods of the intrinsic classes; `new` of an intrinsic class; SignedCobolComp5, CobolPicX32, dbcspicx and PicXToObject, which are not read. |
| CharacterArray, ByteArray, DBCSCharacterArray | Strings of any length. Of CharacterArray and ByteArray, the methods whose pages tell what they do are executed (see compatibility.md); the others wait: `new` and `withLength`, whose "contents are undefined", `withSpaceTerminator`, whose name and page disagree, the comparisons by order, as no page tells how characters or bytes are ordered (the pages of `compareTo`, `greaterThan` and `lessThan` of ByteArray in Server Express 4.0 SP2 do not either) (SortedCollection waits for them too), `hash` and `description`, whose values no page tells, `getValueWithSizeAtPosition` (offset from 0 or 1), `equalsIgnoreCasebyLengthValue` (broken page), growing by `growTo`, the intrinsic objects of `asPicX` and `asCOMP5Object`, and the comparisons with code pages and DBCS. DBCSCharacterArray: not read. |
| ThreadedCallback | Callback and entryCallback are executed (see compatibility.md); ThreadedCallback needs threads. Waiting: `invoke` of an entryCallback with four to nine parameters, which its page both forbids and lists (clentr08), and `description`, whose value no page tells. |
| Exceptionmanager, MessageFileHandler, event | `register`, `cancel` and the exceptions which objects written in COBOL raise are executed (see compatibility.md). Missing texts: the message files, among them that of the class library with the numbers of its "approximately ninety exception conditions" (opexcu 8.1), without which its exceptions are not passed to handlers and `errorMessage`, `registermessagefile`, `querymessagefile`, `registermessagestring` and `setSystemHandler` wait (`errorMessage` looks in OOCOBOL.LNG below 10,000, USERDF.LBR\USER.LNG below 65536, else in registered files, clexpt03 of Server Express 4.0 SP2); `getSystemHandler`, as its page tells only that it returns the system handler (clexpt04). The message texts were looked for in sotocc, optocc and emtocc of Server Express 4.0 SP2, by web search ("OOCOBOL.LNG", "class library" "exception" "Micro Focus") and in reference/, and not found; the Wayback Machine, tried again on 2026-12-17 when it was back, has no capture of `*oocobol.lng*` nor of a page of the supportline books named with oocobol, clerr or ooerr; its captures of opexcu and clexpt (oc41books, ocds4140, ocds42, sx2011sp1, sx20books, sx22sp1) have the same tutorial and method pages as the local ones of Server Express 2.0 and 4.0 SP2, without a table of numbers; its search of all of microfocus.com for files ending in .lng or .err answered "Temporarily Offline": to try again for that search, for OOCOBOL.LNG and the tables of exceptions of each version of the cl* pages; MessageFileHandler needs National Language files. |
| DelegateManager, Dependent | Delegation and dependants, which "becomes", "setDelegate" and the signals of Base use; not read. |
| Filename | Names of files of the system, which the file handling of Cobaltite would have to give. |
| nilobject | Its methods are executed (see compatibility.md) but `storingObjects`, whose page (clnill0b) does not tell what it gives back. |

Of the [XML and JSON statements](compatibility.md#xml-and-json), DBCS characters are missing for IBM. For documents which are not well formed, the
codes of IBM are missing, which are in the manual of z/OS XML System Services.
For [Micro Focus](compatibility.md#xml-of-micro-focus) no page tells what references in a document give with `XMLSS`
in native code, nor how `XML GENERATE` writes the letters of hexadecimal bytes, an empty element, the declaration for a
receiver which is not national, and names which start with `xml` (ED and VC 3.0 to 11.0, NX and SE read, 2026-12-17).
Never give cobc 3.2 a `SUPPRESS … WHEN` together with `TYPE … ATTRIBUTE` without a limit for the
size of files: it can write to its temporary file without end.

These [options in the source](compatibility.md#options-in-the-source) change what a program does and are refused:

- IBM: `NUMCHECK` with `ABD` for binary items, and floating point with `ARITH(EXTEND)`, as the manuals do not tell
  enough, see [compatibility.md](compatibility.md#options-in-the-source); `NUMCHECK` with `ABD` for zoned or packed items,
  as numbers which are not valid do not stop programs here. Reference modification with
  `SSRANGE(ZLEN)` in Java.
- Micro Focus: `DIALECT` with another value than `MF` and `ANS85` (see
  [compatibility.md](compatibility.md#options-in-the-source); before a mainframe dialect is taken, the size of its
  `PROCEDURE-POINTER` has to be decided: 8 bytes "with a mainframe dialect" (HRLHLHCLANU945 of 8.0 to 11.0, which
  names none), 4 before unless `COBOL370`; `micro_focus_run_time_directives` in options.rs fails then, as it holds
  them refused), `FDCLEAR"2"` and `"3"` (see there too),
  `COMS85` from level 13 on, as the compiler does not support the communication module (COBCH1895; up to level 12 see
  [communication.md](communication.md)), `RM"BEEP"` and `FILE STATUS` with `RM` (see
  [compatibility.md](compatibility.md#options-in-the-source)), `NOANS85` and `ANS85"SYNTAX"` (see
  [compatibility.md](compatibility.md#options-in-the-source)), `ISO2002`, as its page (HRCDRHCDIR3V) names behaviours it
  does not describe, as that of `RETURNING` of `PROCEDURE DIVISION` and `CALL` and the values it adds to the file
  statuses, and others which are not in its lists in `options.rs`. `DIALECT` is refused with the first directive of the
  page of its dialect which is not supported (HRCDRHCDIR2P): `DIALECT"ISO2002"` for `NOANS85`, and so the dialects which set
  `CHARSET"EBCDIC"`, which stay refused (see [compatibility.md](compatibility.md#options-in-the-source)). `DIALECT"RM"` is refused, as its page
  (GUID-FFB75D4D) sets a subset of the flags of `IBMCOMP` which it does not name, and a flag for `CALL`. `SAA1` and `SAA2`, from the lists of Server Express, set
  `ODOOSVS`.
- GnuCOBOL: `CALLFH`, `REMOVE`.

For IBM, using the rest of the record area after a shorter record is told only up to a statement which is not followed,
such as `ACCEPT`, `STRING` or `CALL`, not through items which point into the area, and not for a file whose records
all have the length of the area by their descriptions, though one which is read can be shorter. After a `READ` which fails
the whole record area is undefined as well ("READ statement notes" in the Language Reference of 6.4); that is not told.

A `MOVE` from a numeric item of `USAGE DISPLAY` whose characters are not digits to another one of `USAGE DISPLAY`
(also an edited one) moves the number which `run.invalid-zoned` reads. For GnuCOBOL that is not what cobc 3.2 does: it
copies the characters by the point, as they are, but makes a space a zero. `'12A'` in `PIC 999` gives `012A` in
`PIC 9999` and `2A` in `PIC 99`; `' 1 '` gives `0010`. Into an item with a sign in its last digit the character
there is kept if it is a digit or one with the negative zone, and else becomes `0`: `'12:'` gives `+0120`, `'12y'` gives
`-0129`. A sign of its own is `-` only for `-`. This was measured with all values of `-std`, and needs a rule of its own
for the interpreter and Java.

Rules which differ between compilers go into `crates/cobaltite-rules/src/run.rs`. What
GnuCOBOL does is found out by running cobc, never by reading the source of
libcob, which is under the LGPL. `crates/cobaltite-interp/examples/fuzz_cobc.rs`
compares random programs; it does not make any with files yet.

## Compile programs

`cobaltite compile` makes native programs with LLVM, as [native.md](native.md) tells. It
compiles all programs of the COBOL 85 test suite: 392 by the rules of `IBM`, and 403 by those of
`GC` and of `ISO:1985`. Next, for programs beyond the suite:

- Object-oriented COBOL (in progress, cf: native OO of Micro Focus, as far as `cobaltite run` executes it).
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
