# To do

## Formatter validation (2026-12-20)

Found by formatting non-NIST code; results in [formatter.md](formatter.md), "Validation on MF and
Pro*COBOL code".

- Parser gaps in Pro*COBOL SQL: these samples of `apps/cobaltite-cli/tests/oracle` are refused as not
  understood: `at.cbl` (`SET NLS_DATE_FORMAT = 'YYYY'`), `commit.cbl` (`FORCE '1.2.3'`),
  `datetime.cbl` (`VALUES (DATE ..., TIMESTAMP ...)`), `loop.cbl` (`CBL_SEQ`), `rowid.cbl`
  (`ORGANIZATION INDEX`), `subquery.cbl` (`WITH READ ONLY`, `DIMENSION BY ... MEASURES ... RULES`),
  `vardate.cbl` (`B` at 57:56 and 60:60).
- A copybook whose paragraph name is a placeholder (`:TAG:-SQL-ERROR-00.`, as the `ERRnn.cpy` which
  `write-corpus` writes) does not parse alone; `format` refuses it as not parsed.

## AI loop rehearsal (2026-12-20)

Open items from the rehearsal on the Harbor Books sample (docs/ai-loop.md, tools/ai-loop). Fixed
here, no longer open: the COPY chain of lowering errors in a copybook (cobaltite-ir), the ArcadeDB
local import setting of tools/arcadedb.sh, lint.sql.unchecked in the sample.

- (owner: 8a analyze) Copybook vertices and COPY edges are in docs/graph-export.md but not in the
  graph: `SELECT expand(out('COPIES')) FROM Program` is empty and no Copybook vertex exists, while
  the doc lists both. Emit them, or take them out of the doc.
- (owner: 8a analyze) The edges of files and tables are labelled `READs` and `WRITEs`; the doc
  and the other labels say `READS` and `WRITES`. Make code and doc agree.
- (owner: 8a analyze) A CALL of a built-in routine (MFU_ASSERT_FAIL_Z of mfunit.cpy) makes a
  Program vertex with no `source` and `analysed: false`; the sample has 25 Program vertices for 24
  programs, and `SELECT id FROM Program WHERE source IS NULL` finds it. Mark built-ins another
  way, or say in the doc what they are.
- (owner: 8a analyze) `analyze --base`: a program added to or deleted from a source folder
  recomputes every unit of that folder which copies a copybook (8 of 24 in add-program and
  delete-program), because the key hashes the listing of the folders a unit looks in for
  copybooks, with every file of the folder. Only copybooks (.cpy and the like) can shadow a
  copybook; limiting the listing to them would recompute only the units which changed.
- (owner: 8f formatter) `cobaltite format --project .` is refused (exit 2: --project is only for
  check, lint, run, ir, sql, java, compile, export, find and analyze), though format reads the
  dialect, format and encoding of the files; a project with sql oracle or Shift_JIS needs the
  project's settings. `--dialect MF --format fixed` is a workaround for the first two only.

## Find dynamic SQL by executing the program

`cobaltite sql` does this, with inputs which are [described in files](input.md#finding-dynamic-sql).
Still open:

- The picture in the desktop application shows the text of each statement on the line to its
  tables (see input.md), but it was not tried in the window, only type-checked.
- It was tried on programs written for the tests, one of them a batch program of Pro*COBOL as one
  from practice would be, and on the samples of the Pro*COBOL Guide for dynamic SQL methods 1 to 3
  (see input.md), on none from practice. Programs from practice often need something else which the interpreter refuses, such as subset
  pointers of DL/I.

## Feedback from use on programs from practice (2026-12-19)

Micro Focus dialect Pro*COBOL batch programs (Shift_JIS sources, `PIC N` as Shift_JIS DBCS) were run with
`cobaltite run --dialect MF --encoding Shift_JIS --preprocess --sql oracle:19 --precompiler-option MODE=ORACLE`
and the cargo feature `oracle` against Oracle XE 21c, as a check before the real test environment. Of 263 programs
29% were accepted as they are and 98% with six local patches; 96 of 97 programs without CALL and 85 of 98 with CALL
ran to the end; one batch main reproduced the expected error message in 12 of 19 test cycles (1 differs only by B1
below). The patches and gaps below are the users' reading: each is to be settled by the manuals (MF, Pro*COBOL,
Oracle) before it changes anything, with a test naming the page, and refused with the manuals checked if they are
silent. Reproductions for B1 to B3 are offered (two small tables, one NULL row). First check (2026-12-19), against
the code and the Pro*COBOL 12.2 guide (ja): A1, A6, B1, B2, C1 (alias, hints) hold; C1 (no colon) does not.

Their local patches (A), which they offer as pull requests with tests:

From a comparison with their own tools (C), to look at:

- C6. Memory: about 1.1 KB for each word after COPY (200 copies of a 150-line copybook, 578,000 words: 625 MB).
  Measured with heaptrack on EC2 (release build, `cobaltite check --preprocess`), before the steps below: peak heap
  704 MB, RSS 751 MB (on the merged main, 717 MB and 757 MB).
  Where it goes:
  - leaves of the tree (`TreeBuilder::leaf`, `add_child`): about 190 MB;
  - splitting lines into tokens (`subtoken`, `from_parts`) and `ProgramArea`: about 265 MB;
  - `WaterTagger`, which copies every token to tag it LAND or WATER (`with_tag_set`): 116 MB;
  - `holding_push`: 24 MB; the `Vec`s of `read_all`: about 48 MB.

  Steps, each its own commit, with the peak measured before and after (`parse_speed generate-copies N` writes the
  program; `parse_speed time copies` parses it):
  1. Done: LAND and WATER without copying the token, in a `Cell` on it, as `skipped` is (`Token::with_island` in
     `data.rs`). Peak heap 717.3 MB → 656.6 MB (RSS 775.6 MB → 709.9 MB; heaptrack peak RSS 824.5 MB → 755.5 MB).
     `parse_speed generate-copies` and `time copies` added.
  2. Done: compact positions; a `Position` is 24 B, not 48, as the file and the columns of the line are
     in a shared `Rc<Place>` (the columns only where they differ, for tabs). Peak heap 633.8 MB → 564.5 MB
     (RSS 688.4 MB → 625.0 MB). Golden full passed (test `position_is_small`).
  3. Done: slimmer leaves; a `Tree`, one for each token, is 80 B, not 96: the parent in a `Cell`, not a
     `RefCell`, and the place among the children an `i32` beside the two flags. Peak heap 564.5 MB → 537.4 MB
     (RSS 625.0 MB → 598.5 MB). Golden full passed (tests `tree_is_small`, `parent_and_place`).
  4. Done: `shrink_to_fit` of the children of a node at `up()`, and exact capacities in `read_all` (the `Vec`
     of the source gives back its spare room). Peak heap 656.6 MB → 633.8 MB (RSS 709.9 MB → 688.4 MB).

  After all four: peak heap 717.3 MB → 537.4 MB (−25%), RSS 775.6 MB → 598.5 MB, about 0.93 KB a word.

  Next, first: measure the peak on a program of real size, the size of the programs of the project of the
  feedback, not 200 copies of one copybook. Go on only if that does not fit. The largest part left then is the
  tokens of the lines, split and joined (`subtoken`, `from_parts`).

  The time of 3 to 17 s, over 120 s for 443 KB, was from `EXEC` statements without `END-EXEC`: fixed, now linear
  (see compatibility.md).

## Executing whole programs of the references (2026-12-19)

`run` is tested on the NIST suite and on small programs written for one page each. No whole program of Micro Focus from
the references is executed yet; the sample programs of the Pro*COBOL Programmer's Guide are (input.md, "A database
for Pro\*COBOL").

1. The 76 sources of the Personal COBOL 1.1 class library (`reference/micro-focus/personal-cobol-1.1`): compile and
   execute them as Micro Focus OO programs with `run`, with the expected results in tests. Today they are only cited as
   evidence.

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
    UNSAFE_NULL=NO), and SQLERRMC the text of ORA-01405 of the Error Messages of the release (input.md). A
    program which uses SQLERRD is refused then (G 8-9), and one which uses SQLERRM with 1.8, 20, 21 or 23.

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

The cells of Pro*COBOL in the version table of compatibility.md which are not ✔:

37. Running (◐, note ¹⁷): PL/SQL runs by its answer only. Three statements stay refused,
    as no manual says what they do (input.md#statements-of-procobol-which-are-refused): `WHENEVER ... DO
    CALL` of a name without quotes (checked: the Programmer's Guides of 8.1.5 to 26, the Release Notes of
    12.1 to 23, the Getting Started guides, the Pro*COBOL 1.8 Supplement, the Precompilers 1.8 Programmer's
    Guide); tables of host variables in `RETURNING ... INTO` (the guides of 8.1.5 to 26, the SQL Language
    Reference of 19, 23 and 26); a subquery as the table of INSERT, UPDATE and DELETE beyond one table,
    names of columns and WHERE (the SQL Language Reference 23, CREATE VIEW: it depends on the keys of the
    database).
    With a database (decided 2026-12-18; [input.md](input.md#a-database-for-procobol)), plan of 2026-12-19:
    `DO CALL` without quotes stays refused, as the database cannot tell what the name is; tables in
    `RETURNING ... INTO` stay refused, as the database tells what Oracle gives back, not what Pro\*COBOL puts
    into the tables. Each unit is a commit with tests in apps/cobaltite-cli/tests/oracle naming the manual
    page, in this order (units 1, a subquery as the table which the compiler cannot judge, 2, `FORCE`
    and `COMMENT`, 3, a block which gives back NULL, 4, `CALL ... INTO`, 5, `FOR UPDATE` and `CURRENT OF`, 6, `RETURNING`, 7, scrollable cursors and `FETCH` other
    than `NEXT` (with the crate `oracle` 0.6.3 vendored in vendor/oracle for `dpiStmt_scroll`), and 8,
    columns of dates, times, intervals, LOBs, RAW and BOOLEAN, and 9, `AT` and runtime contexts, are done:
    input.md), what `from_database`
    (crates/cobaltite-description/src/sql/to_database.rs) still refuses, the large
    ones: (12) the handles of LOBs (cursor variables, SQL-ROWID and runtime contexts in CALL
    "SQLROWIDGET" are done:
    tests/oracle/curvar, rowid and rowidget; `EXEC SQL VAR` of all external datatypes is sent now, DATE
    and BOOLEAN as such: tests/oracle/varsend, varrowid and vardate). Units 10,
    host tables, and 11, descriptors, `DESCRIBE` and the SQLDA (Sample Programs 10 and 12), are done
    (input.md). Open: host tables in a block by the interpreter of PL/SQL (item 40);
    with a descriptor or an SQLDA, `FOR` and values of ROWID, DATE and the raws (refused now).
    `CREATE PACKAGE BODY` is taken by the grammar now (input.md; tests/oracle/packagebody).
    `NCHAR` and `NVARCHAR2` in `DESCRIBE OUTPUT` of an ANSI descriptor are done (TYPE 96 and 1, LENGTH in
    characters, OCTET_LENGTH in bytes, NATIONAL_CHARACTER 2: tests/oracle/ansinat); into the SQLDA of
    Method 4 they stay refused, as the guides tell nothing of them there (input.md). Java refuses them,
    as JDBC gives no size in bytes.
    - `FOR n` with a descriptor or an SQLDA (G 10-7, 10.4.2; 11.8, 11-33) is not done, stopped on
      2026-12-21. What it needs with a database: `FOR n EXECUTE` of a prepared INSERT, UPDATE, DELETE or
      MERGE as one execution of n rows of binds (`execute_many`), with the values of each item taken
      for its n elements (`ansi_values` and `oracle_values` already give them in that order), and
      `FOR n FETCH ... INTO DESCRIPTOR` / `USING DESCRIPTOR` as a fetch of n rows into the descriptor
      (`ansi_put_rows` and `oracle_put_row` take them). Then the same in the Java runtime, and a test
      in tests/oracle with the database and with answers. Without a database it works (cases.rs,
      `ansi_arrays`, `oracle_method_4_fetch_for`).
    Locators of LOBs which `SELECT INTO`, `FETCH` and `RETURNING ... INTO` get, the statements of LOBs on
    them, the locators which statements send (bound as the crate's `Clob`, `Blob`, `Bfile`, or NULL) and
    `ALLOCATE` with an empty LOB, are done (input.md, tests/oracle/lob), a BFILE which `LOB FILE SET`
    sets (tests/oracle/lobfile; no DIRECTORY object, so no file is read), and the errors of the database
    and the gaps of writing after the end (tests/oracle/loberr, which has no toml). Open for them: host
    tables of locators (tests/oracle-refused/lob-table), and `LOAD FROM FILE` and `FILE CLOSE ALL` with a
    test (a directory object and a file on the box).
    Java is item 39, the interpreter of PL/SQL item 40.

39. Java: EXEC SQL (answers, then JDBC). The translated Java stays pure Java, so the rules of EXEC SQL
    get a second implementation in the Java runtime (`CobolSql.java`, `CobolDescription.java`).

    It follows `cobaltite_description::sql` and to_database.rs method for method, so that a difference
    is easy to find.

    What keeps the two the same:
    - the tests of the interpreter are in crates/cobaltite-interp/tests/sql/cases.rs;
    - crates/cobaltite-java/tests/sql.rs runs each of them in Java as well;
    - it compares, byte for byte, what is displayed, why the run ends, and for each statement its text,
      the values of its host variables and SQLCODE;
    - a test which Java does not run yet is in its list `NOT_YET`, with the reason.

    Units:
    1. Host variables and indicators, the SQLCA and `SQLSTATE`, `WHENEVER`, statements of one row.
    2. Cursors.
    3. The rest of the tests, until `NOT_YET` is empty: dynamic SQL, descriptors, the SQLDA of Method 4
       and the routines of SQLLIB, LOBs, NLS, dates and times, OpenESQL.
    4. `[database]` through JDBC, with the texts and bind variables of to_database.rs:
       - compared with the ODPI-C path;
       - checked against Oracle Database Free with the programs of apps/cobaltite-cli/tests/oracle.

    Where it stands (2026-12-20): units 1, 2 and 4 are done, unit 3 is begun; 98 of the 106 shared tests run in
    Java. `[database]` through JDBC is in docs/java.md, "A database through JDBC", with what the driver does
    otherwise than OCI and is refused. Medium priority since 2026-12-20.
    - The other 8 are in `NOT_YET`, by what they need:
      - characters other than ASCII, and national items (6);
      - bytes of a parameter which the description does not have, through a MOVE (1);
      - the blocks of the interpreter of PL/SQL, #40 (1).
    - With the database, nls and varsend wait for the characters other than ASCII.

40. Interpreter of PL/SQL (the second step of item 37), of `[database] plsql = "interpreter"` with
    `kind = "oracle:23"` (input.md, "The interpreter of PL/SQL"). Unit 9 (c2) ended the item; near
    term only the mode of the real database matters, and the rest is of lower priority.
    - Done, units 1 to 9 and parts of 10 to 21 (◐):
      - crate cobaltite-plsql: the lexer, the AST and a parser of blocks; Oracle NUMBER; implicit
        conversions and TO_CHAR, TO_NUMBER, TO_DATE and TO_TIMESTAMP with their format models; the control
        statements; exceptions with SQLCODE, SQLERRM and the error stack; compile-time checks; messages of
        26ai with the Help line;
      - the SQL functions for characters, numbers and NULL (src/functions.rs) and DBMS_OUTPUT
        (src/packages.rs);
      - records and collections (d4): src/composite.rs, src/collections.rs, tests/cases/records.toml
        and collections.toml, evidence.md; %ROWTYPE is refused until static SQL;
      - crate cobaltite-plsql-base, which the grammars depend on in place of the interpreter;
      - the shared cases in crates/cobaltite-plsql/tests/cases/*.toml, checked against Oracle Free 23.26;
      - static SQL in blocks (unit 9), which goes to the database or to the answers of the description
        (input.md, evidence.md).
    - Later, of lower priority:
      - in static SQL: text binds of 8191 characters (SELECT ... INTO :1 of a column and of ROWID,
        WHERE ROWID = :1, DUMMY = :1, DATE ... = :1, which Oracle Free 23.26.4 took on 2026-12-20);
        BULK COLLECT, RETURNING INTO, WHERE CURRENT OF, WITH, LOCK TABLE, SET TRANSACTION; columns and
        variables of other types than numbers and texts; the errors of the compilation other than
        ORA-00904, which Oracle tells at another place than DBMS_SQL;
      - the date functions, kept on the branch plsql-dates (705ee960c), to merge with their evidence;
      - the iteration controls of 21c in FOR (BY, WHEN, WHILE, REPEAT, several controls, VALUES OF,
        INDICES OF, PAIRS OF, a type of the iterand), refused now;
      - cursors and cursor variables, %ROWTYPE, local (d4) and stored subprograms and packages,
        dynamic SQL, BULK COLLECT and FORALL, the other SQL functions and packages (GET_LINES of
        DBMS_OUTPUT, its own errors), other versions than 23, and the Java side (#39).
    - IvorySQL PL/iSQL and orafce only for the structure, not as evidence of what PL/SQL does.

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
   has is in dialect-versions.md. Missing: a second ILE release; for ACUCOBOL-GT the release notes of extend
   10.1.1 and 10.2.1; for RM/COBOL, marking the diagrams by version with the manuals of 7.5 to 11, which
   `reference/` has since 2026-12-18; the Japanese text of the Hitachi
   change histories (poppler-data, or the HTML manuals); a NonStop manual of another release;
   for GnuCOBOL, versions by `NEWS` are possible for syntax, but not for reserved words.
6. `NUMERIC SIGN` in `SPECIAL-NAMES`: cobc 3.2 takes only `TRAILING SEPARATE`, also with `-std=mf`
   (measured on 2026-12-17), but the grammar takes `LEADING`, and no `SEPARATE`, for GnuCOBOL too.
7. Syntax diagrams of the other dialects as specifications, the same way as those of Micro Focus (see "Syntax of
   Micro Focus" and `crates/cobaltite-parser/tests/diagrams/`), after Pro*COBOL and Micro Focus: IBM (begun; the
   count is in compatibility.md), Fujitsu (COBOL文法書), Hitachi, RM/COBOL. The
   coverage of their specifications gives the ✔ of their Syntax and Strict mode cells.
   Found with the floating-point literal of Fujitsu (`tests/diagrams/fujitsu/lr12a.ebnf`, p. 12): the parser asks
   for no separator between a literal and the word after it, so `VALUE .5E` is taken as `.5` and the
   alphabet-name `E` of a condition-name (`VALUE literal [IN] alphabet-name`); a character-string such as `.5E` is
   one word and should be refused.
8. What the grammar lacks for `ACU` by the diagrams of ACUCOBOL-GT (`tests/diagrams/acucobol/`,
   [compatibility-notes.md](compatibility-notes.md#acucobol-diagrams)): 1473 sentences of 65 specs are `known:`
   lines, each with its page. Most are the graphical statements and phrases: `MODIFY` (pp. 6-267, 6-270),
   `INQUIRE` (pp. 6-234, 6-236), `DESTROY` (p. 6-132), `CREATE` (p. 6-126), `ACCEPT` of a control (format 7,
   p. 6-69), `DISPLAY` of windows, controls, `TOOL-BAR`, `SUBWINDOW`, `LINE` and `BOX` (pp. 6-143 to 6-213), the
   controls of the screen section (formats 2 and 3, pp. 5-92 and 5-95), `USAGE HANDLE OF` (p. 5-61), `SET ...
   TO HANDLE` (format 11, p. 6-328) and `USE` format 5 (p. 6-374). The smaller ones: `RECORD-POSITION OF`
   (p. 5-19); `IS SPECIAL-NAMES` (p. 5-45); the `PROCEDURE` phrase and `POSITION` of a screen entry
   (pp. 5-115, 5-117); `DEFAULT`, `SAME`, `NUMERIC-FILL`, `CONTROL KEY`, `ALLOWING MESSAGES`, `UNTIL`, `FROM
   CONFIGURATION` and `FREE` of `ACCEPT` (pp. 6-32, 6-64 to 6-71); `NO` without `ADVANCING`, `OUTPUT LEFT`
   without `JUSTIFIED`, `SCROLL` without `UP` (pp. 6-44, 6-45, 6-51); `ADD TABLE` and `SUBTRACT TABLE`
   (pp. 6-105, 6-361); the HP COBOL parameters of `CALL` (p. 6-110); `CLOSE WINDOW` (p. 6-121); the phrases of
   `READ` and of `WAIT` in any order (pp. 6-300, 6-382); and `$` in place of `FUNCTION` (ECN-4489 of 10.2),
   which has no diagram. Two sentences pass only as a word is taken for a data name: `SET H1 TO HANDLE OF
   PB1` and `SUBTRACT TABLE E1 FROM E2`; check them when the rules are there.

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

A currency symbol in lower case in a picture (`CURRENCY SIGN IS "f"` with `PIC ff9.99` or `FF9.99`): cobc 3.2 refuses it with "invalid PICTURE character 'F'" with `-std=default`, `ibm` and `mf` (measured 2026-12-19), while `GC` takes it, as pictures are read in upper case.

## Calls

- Hitachi: `COBOL2002 言語 標準仕様編` 10.8.4 `CALL` is not among the manuals here. Looked up were 16.3.2
  of `COBOL2002 言語 拡張仕様編`, in the four editions which are here and in the page of the 2017 edition in
  HTML, and 17.1.3 of `COBOL2002 ユーザーズガイド` in HTML: a constant is only in the `BY VALUE` phrase; a
  numeric one has 9 digits at most and no decimal point, and is passed as 4 bytes in binary.
- A container is also compared with the programs to which it is passed on, but only if
  these commands name the channel with a literal or an item with a known value, not if
  its name is from `ASSIGN CHANNEL`.
- `NULL` as an argument of `CALL` without `BY VALUE`, as in `CALL "SQLROWIDGET" USING NULL rowid` of
  the Pro*COBOL Programmer's Guide 10.2 (4-27) for the default runtime context, is refused as not
  supported (`passed_pointer` in crates/cobaltite-ir/src/calls.rs). Open: which dialects allow it, and
  what the called program gets (a null address as the argument, or the address of a null pointer).
  Checked so far: the Pro*COBOL guides 8.1.5 to 26 (8.0.5 has no SQLROWIDGET), which only show the
  call. The language manuals of IBM and Micro Focus for `CALL` are not here.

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
- A red-green tree, for parsing again while the user types, decided only when that is the goal (2026-12-19).
  - What it is: a "green" tree holds the content and the width of each node, not where it is; a "red" tree
    over it gives the positions when asked. After a change only the path to the change is built again, the
    rest is used as it is (Roslyn of C#, `rowan` of rust-analyzer).
  - With hash-consing, equal subtrees are one, as the same copybook in many programs of a project.
  - Memory alone is no reason for it: within one program a copybook is mostly copied once, and with
    `REPLACING` the copies differ; the leaves are already 80 bytes (C6 of the feedback, (c)2 and (c)3); and the
    largest part left, the tokens and `ProgramArea`, is not in the tree. First measure as C6 says.
  - Cost: the API of the tree, the XPath queries, finding a node by position in the language server, and
    the output of `kept` and the golden files would all change.

## Coverage and debugging

Asked for on 2026-12-17. Done: `cobaltite run --coverage[=<file>]` and `COBALTITE_COVERAGE` count statements,
procedures, branches, conditions and MC/DC (C0, C1, C2) in the interpreter; `cobaltite compile --coverage` counts
C0 and C1 in compiled programs, written by the runtime when `COBALTITE_COVERAGE` is set; translated Java is
counted by JaCoCo, with an SMAP which maps its classes back to COBOL (`cobaltite java --classes`); a program which
runs long gives its counts over TCP (`output=tcpserver`, `cobaltite coverage dump --reset`); `cobaltite coverage merge`
and `coverage report` (text, LCOV, JaCoCo XML, Cobertura, HTML) add files up and report them
([coverage.md](coverage.md)). Left: compiled programs for conditions (C2, MC/DC).

The IR keeps the place in the source of every statement and procedure (test `places_of_statements_and_procedures`
in crates/cobaltite-interp/tests/coverage.rs):

- every operation and the end of every block: file, line and column, as before;
- with the COPY statements which brought the text in (`Position::copied_at`), also nested, from the tree;
- `Program::statements`: each statement, also those which execute nothing, as CONTINUE, with its procedure;
- `Program::procedure_positions`: the header of each section and paragraph.

Reports and IDs follow the position and ID notation which the JSON output of `check`, `run` and `test` and the
CFG/DFD export share: docs/graph-export.md, "Ids", "Positions" and "Control flow" (branch cfg-export), with its
branch cases (`true`/`false`, `when:<n>`, `when:other`, `at-end`, `invalid-key`, `size-error`, `exception`, `loop`, `go-to:<n>`).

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
- Unit tests, beyond what `cobaltite test` does ([mfunit.md](mfunit.md)): the reports of a test case which
  failed, once a page shows them (the English pages, when they can be fetched); metadata, data-driven tests
  and fixture files of MFUnit; coverage counted while the tests run.
  Later the frameworks of other dialects, as zUnit of IBM, as far as their manuals tell.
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

## Speed of a scan of a whole repository

For the analysis of whole repositories of Micro Focus and Pro\*COBOL (compatibility.md, "A scan of a whole
repository"). Done: the files on threads (`--jobs`) with one set of grammars shared by all of them, 9 min 21 s
to 7.6 s for 1,000 programs of 3,000 lines. Open:

- Memory: each thread holds the trees of its file, about 30 MB for 3,000 lines (4.1 GB with 128 threads).
  Sharing the grammars took it from 10.7 GB; what of the trees can be smaller is not measured yet.
- The grammar matching (0.33 s a file) has no single hot spot: in a flat profiler run of `batch` on 20
  programs, Parse::rewind 5.5%, base_skip 4.6%, holding_push and holding_pop 5.6%, matches 3.5%, peek 3.3%,
  ChoiceTable::next 2.5%, malloc and free about 3%. Not looked into yet.
- The export for the indexer of the user (eb), when it is there: measure it the same way.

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
no longer reserved is reported.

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

Syntax diagrams as specifications: the diagrams of 3.0 to 11.0 are transcribed into the specifications of
`crates/cobaltite-parser/tests/diagrams/`, all of them, those of strings at run time with `check:` (compatibility-notes.md). Open: the ✔ of the
column Syntax of the version table, which the coverage of these specifications in the output of the
tests is to give; until then those cells stay ◐.

The cells of Micro Focus in the version table of compatibility.md which are not ✔:

- Strict mode (◐ before 3.0, note ⁴): the diagrams of 3.0 to 12.0 check each level. Before 3.0
  the Language References here are in part and their diagrams are images only (list and counts of
  2026-12-19: compatibility-notes.md#micro-focus-diagrams).
  - Enterprise Developer 2.1 to 2.3 are partial versions of the book (compatibility-notes.md#micro-focus-2x):
    430 of 677 families in 2.1 to 2.2 Update 1, 440 in 2.2 Update 2, 441 in 2.3 (2026-12-20). To make them
    full, in batches:
    - specs `@2.1-2.3` (with marks of the grammar for 16 to 18) for the pictures read which draw other
      syntax than 3.0: `lrclan20`, `lrclan26`, `atdebu04` (qualification by a communication description),
      `lrclan24` (subscripts), `lrooxt01` (`CLASS-ID`), `lrpdf605` (relation condition), `lrpdf307`
      (the data description entry in one picture), `lrpdf309` (`WHEN SET TO FALSE` without `IS`), `lrpdf310`
      (level 78), `lrpdf323` (no `UNBOUNDED`), `lrpdf603` (no `OPTIONAL`), `lrpdfc0h` (`TRY`), `lhpdfx11`
      (`OPERATOR-ID`), `lhpdfx10`, `lhpdfx13`, `lhpdfx15` (2.1 to 2.2 Update 1), `hrlhlhpdfc49img-low` (2.1;
      2.2 to 2.2 Update 2); `lrpdf607` and `lrfrnt01` still to read; `before: accepted` for
      `HRLHLHGLOS01IMG`, whose picture 2.x lacks;
      parked red on 2026-12-20, for the graph export, on the branch `parked-mf-2x` (178c86f95). It has:
      - these specs, except `lrpdf605` and `lrpdf307`;
      - grammar marks for 16 to 18;
      - `known:` lines over several levels.

      695 checks of `diagrams_of_micro_focus` still fail. The kinds, and what is left, are in the
      todo of that branch;
    - read the families still without 2.x (pages which the 2.x folders lack) and give each its 2.x
      versions, an `@<versions>` spec or `before:`;
    - give `before:` to each family which 2.x lacks, so that `partial` can drop 2.x and `by_level` start at
      2.1; then rewrite the `before:` lines written for 3.0 whose syntax came at 16 to 18 (as `SUPPRESS` of
      XML GENERATE, level 18; section parameters, 22), as they would apply to 16 and 17;
    - empty `PARTIAL_OPEN` (21 families, with `INVOKE` and format 3 of `PERFORM` since 2026-12-20) with
      marks of the grammar for 16 to 18;
    - the JVM COBOL reference of 2.x is not here (81 families with `flag: none`): fetch it or leave those out
      with the reason.
  - Next after them: Server Express 4.0 SP1 (English, the whole Language Reference with its images), then the
    chapters of Object COBOL 4.1, the same way. Not the scans of LEVEL II COBOL, whose OCR is garbled.
- Syntax of Object COBOL 4.1 and before (◐ "in part", note ³): the Language References here are listed with
  their pages and images in compatibility-notes.md#micro-focus-diagrams. Levels 2 to 9 and 13 to 15 have none
  here or in the archives searched (README of reference/). All diagrams before 3.0 are images (GIF, or the
  scans of LEVEL II COBOL), none is transcribed.

## Execute more of COBOL

**Micro Focus comes first.** What is still not known of how it executes programs, after all the manuals here were
searched, is in [semantic-rules.md](semantic-rules.md#run-time-rules): programs which depend on it are refused, and
only a new manual can change that.
The books which the download still brings (Net Express 5.0 to 6.0, Server Express 2.2 to 6.0, Mainframe Express,
Enterprise Developer 2.1) are to be searched for these too.

What `cobaltite run` does not support is in the table of
[compatibility.md](compatibility.md#executing-programs), and is refused when the
program is lowered (`crates/cobaltite-ir`). Next could be, in this order:

1. Intrinsic functions are executed by the dialect: only those which its manual has, by the version or
   level for IBM, Micro Focus and ISO (`OF_IBM`, `OF_MF` and `functions_of` in `crates/cobaltite-ir/src/functions.rs`, see
   [compatibility.md](compatibility.md)). Open: the functions of Micro Focus levels 13 to 15 (Net Express 5.1 WS2 to 6.0 SP1, Visual COBOL R1), taken to be the 56 of levels 12 and 16, with those which came later refused as not known, as no list of them was found (searched again 2026-12-20, see [evidence.md](evidence.md#mf-functions-13-15): the help of Studio Enterprise Edition 6.0 SP1 in the Wayback Machine is cut before its function table; next lead, a complete copy of one of those CHMs or of the Visual COBOL 1.0 Eclipse help jar); the standard functions of Hitachi COBOL2002, in "COBOL2002 言語 標準仕様編", which is only on CD-ROM (all seven Hitachi manuals here searched again on 2026-12-18, the older editions of 拡張仕様編 among them: no other name); those of ISO/IEC 1989:2023, of which only the contents are here; COBOL 1985 with its amendment, 2002 and 2014 by the published standards, as only drafts are here (FCD 2001, CD 1.2 of 2009; a refusal names the draft).
   Without `--strict` the parser takes the functions of all dialects, so the marks of the grammar do
   not help there. The version is that of `--dialect` (`--dialect IBM:6.2`), or else
   of `syntax` in the rules (`syntax = "MF:21"`).
2. RM/COBOL, after the items of Micro Focus and Pro*COBOL. What the Language Reference of RM/COBOL 12 has but
   lowering refuses, found on 2026-12-18 by lowering the 2633 programs which its syntax diagrams make
   (`crates/cobaltite-parser/tests/diagrams/rm`) as `--dialect RM` does. Clauses which lowering passes over
   without a word are not in it. 15 items in 6 groups, after group R:
   - R. Rules of execution which the manuals leave unknown, each with its pages in
     `crates/cobaltite-rules/rules/RM-run.toml`; while one which all programs need is unknown, every program of
     `--dialect RM` is refused. Not told: `run.arithmetic` (30 digits but in `COMPUTE`, LRM pp. 201, 205; 36
     guaranteed, UG p. 448), `run.division-by-zero` and `run.invalid-zoned` (undefined, LRM pp. 202–203),
     `run.program-names` (the case of a literal in `CALL`), `run.files.assigned-name` (an item of 256 characters
     for a name which is not described, LRM p. 80). No value of the rule fits, so the rule needs one more or has
     to be split: `run.return-code` (RETURN-CODE is `S9999 COMP-4`, LRM p. 21, but an index-name holds the
     displacement, UG p. 177), `run.data-without-value` (the fill character is in `EXTERNAL` records too, UG
     p. 367), `run.comp-5` (a size error by the picture, and no wrapping, LRM pp. 143–144), `run.display-numbers`
     (the bytes as they are without `CONVERT`, LRM pp. 301, 306), `run.accept` (a number, but the end of the
     input ends the run, UG p. 44), `run.files.status` (READ PREVIOUS and LINAGE as GnuCOBOL, status 02 as IBM:
     UG p. 419, LRM pp. 379, 440), `run.files.length-of-record`, `rest-of-area`, `line-sequential` (UG p. 248),
     `run.files.record-contains` (LRM p. 106), `run.pointers` (ordered, LRM pp. 207, 209). What RM
     does not have, for which the rule needs a value `none`: `run.floating-point`, `run.length-digits`,
     `run.integer-dates`, `run.ord-and-char`, `run.numval-f-sign` (no intrinsic functions, LRM p. 445),
     `run.debug-item`, `run.debug-subjects`, `run.reports` (not implemented, LRM p. 443, UG p. 673),
     `run.sort.sort-return` and `run.sort.tables` (LRM p. 410). Storage: `SYNCHRONIZED` pads items of any usage
     to an even length (LRM pp. 139–140), which `storage.sync` cannot say, so they are refused; `BINARY (n)`
     with fewer bytes than the picture has its size error by the bytes (LRM p. 143), but what `MOVE` and
     arithmetic without `ON SIZE ERROR` store is not told, so it is refused. But `COMPUTE` without
     `ON SIZE ERROR` stores `MAX-VALUE` of `S9(4) BINARY(2)`, 32767, where `MOVE` stores 2767 (LRM pp. 19–20), so
     a size error of a binary item without the phrase keeps what its bytes hold; `run.arithmetic` cannot say that yet. Java has no signs in a digit but
     those of `SIGN"ASCII"`, so not those of RM (UG p. 458).
   - A. (1) The communication module: CD (pp. 151–152), `DISABLE` and `ENABLE` (pp. 298–299, 318–319), `PURGE`,
     `RECEIVE` (pp. 386–388), `SEND` (p. 401). `run.communication` of RM is now `standard`
     (LRM pp. 151–152), which waits only for group R. The forms of RM of
     `DISABLE` and `ENABLE` (`INPUT [TERMINAL]`, `I-O TERMINAL`, `OUTPUT`, `TERMINAL`, `[WITH] KEY`) are not
     supported either.
   - B. Identifiers: (9) the special registers `WHEN-COMPILED` and `PROGRAM-ID` in `VALUE` clauses (pp. 21–22).
   - C. Conditions: (11) `LIKE` in `START ... WHILE` (p. 420); a pattern in a pointer, made by `C$CompilePattern`
     (UG p. 576).
   - E. `ACCEPT` and `DISPLAY`: (14) `ACCEPT FROM CENTURY-DATE`, `CENTURY-DAY`, `DATE-AND-TIME`,
     `DATE-COMPILED`, `DAY-AND-TIME`, `ESCAPE [KEY]`, `EXCEPTION [STATUS]` (p. 252); (15) the phrases of the
     terminal formats, which are `UNIT`, `CONTROL`, `CONVERT`, `CURSOR`, `ECHO`, `ERASE`, `NO BEEP`, `OFF`,
     `PROMPT CHARACTER`, `TAB` and `SIZE`, with several items in one statement, and a position with a
     line but no column or a column but no line (pp. 255–267, 303–312); (16) of the screen section
     `BLANK REMAINDER`, the colour names of `BACKGROUND` and `FOREGROUND`, `SIGN` and `ERASE SCREEN`
     (pp. 164–176).
   - F. Files: (17) `DELETE FILE` (p. 297); (18) `OPEN` with `EXCLUSIVE`, `LOCK` and `REVERSED` (pp. 358–362);
     (19) `READ` with `LOCK`, `NO LOCK` and `PREVIOUS` (pp. 379, 383); (20) `START` with `KEY FIRST` and
     `KEY LAST`, and `SIZE` (pp. 416, 419); (21) `WRITE ... TO LINE` (pp. 436, 439).
   - G. Other statements: (22) `ENTER ASSEMBLER` (p. 321); (23) `INITIALIZE` with `ALL` or a category
     `TO VALUE`, `DEFAULT` and `WITH FILLER` (p. 333); (24) `INSPECT ... TRAILING` (pp. 337–338); (25) `STOP`
     with an identifier, and `STOP RUN` with a value (p. 424).

   In this order: first group R, as every program waits for it; then what does not need the terminal (A, B, C,
   D, 14, 17, 20, 22 to 25); the terminal, the
   screen section and locks (15, 16, 18, 19, 21) last, after the rules of execution are looked for in
   the manual, as for some of them it gives only the syntax.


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
`TOKEN` of `READNEXT` and `READPREV` (RLS only), `SET` of `SEND MAP` (item 3 above), and the conversion of
the data of containers (which needs the conversions of z/OS in the description). Each needs what CICS
does with it from the API reference, and what it needs from the description. The labels of its pages are in
`reference/micro-focus/other-books/cics-support.tsv` (git-ignored, made from the `COBEC*.html` pages).

Of [object-oriented COBOL](compatibility.md#object-oriented-cobol-of-ibm), only classes written in COBOL are executed, for IBM. A Java class, `NEW` with `USING` and
JNI would need a JVM. Translating classes to Java, where they would become Java classes, is not done yet, nor are recursive
programs which use pointers.

Of the [XML and JSON statements](compatibility.md#xml-and-json), DBCS characters are missing for IBM. For documents which are not well formed, the
codes of IBM are missing, which are in the manual of z/OS XML System Services.
Never give cobc 3.2 a `SUPPRESS … WHEN` together with `TYPE … ATTRIBUTE` without a limit for the
size of files: it can write to its temporary file without end.

These [options in the source](compatibility.md#options-in-the-source) change what a program does and are refused:

- IBM: `NUMCHECK` with `ABD` for binary items, and floating point with `ARITH(EXTEND)`, as the manuals do not tell
  enough, see [compatibility.md](compatibility.md#options-in-the-source); `NUMCHECK` with `ABD` for zoned or packed items,
  as numbers which are not valid do not stop programs here. Reference modification with
  `SSRANGE(ZLEN)` in Java.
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
