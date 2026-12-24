# To do

The open items, by area.

Related: [evidence](evidence/README.md) · [compatibility](dialects/compatibility/README.md) · [all docs](README.md)

## Find dynamic SQL by executing the program

`cobaltite sql` does this, with inputs which are [described in files](using/input/README.md#finding-dynamic-sql).
Still open:

- The picture in the desktop application shows the text of each statement on the line to its
  tables (see input.md), but it was not tried in the window, only type-checked.
- It was tried on programs written for the tests, one of them a batch program of Pro*COBOL as one
  from practice would be, and on the samples of the Pro*COBOL Guide for dynamic SQL methods 1 to 3
  (see input.md), on none from practice. Programs from practice often need something else which the interpreter refuses, such as subset
  pointers of DL/I.

## Executing whole programs of the references (2026-12-19)

`run` is tested on the NIST suite and on small programs written for one page each. No whole program of Micro Focus from
the references is executed yet; the sample programs of the Pro*COBOL Programmer's Guide are (input.md, "A database
for Pro\*COBOL").

1. The 76 sources of the Personal COBOL 1.1 class library (`reference/micro-focus/personal-cobol-1.1`): compile and
   execute them as Micro Focus OO programs with `run`, with the expected results in tests. Today they are only cited as
   evidence. Their `$SET` lines (MFOO, LINKCOUNT(n), NOSMALLDD, LOCALCOUNT(n)) are taken with `--dialect MF:OC4.1` (any level up to 12), not at the last level.
   - 2026-12-21: all 76 parse with `check --dialect MF:OC4.1 --preprocess` (and `MF`); guibase.cbl, superclass of 35 GUI classes, was the last: a method with neither DATA DIVISION nor WORKING-STORAGE SECTION header (now taken at levels 10, 20, 21; test `micro_focus_method_without_data_headers`). horiscrl and vertscrl inherit scrollbr, which is not in the folder.

   Tally of 2026-12-21, at the level of this code: `cobaltite run --dialect MF:OC4.1 --rules MF --preprocess -I
   copybooks`, the sources in the order of their inheritance, gives 98 messages. At the default level (Visual
   COBOL 11.0) more come from `$SET MFOO`, `LINKCOUNT`, `NOSMALLDD` and method WORKING-STORAGE without
   OOCTRL(-W). The test `class_library_refusals_pcw` pins these 98 (`tests/pcw/library-refusals.txt` of
   cobaltite-interp; it reads the sources from `reference/` or COBALTITE_PCW, and says "Skipped" without them).

   Not yet executed with expected results (test `class_library_classes_run_pcw` has those which are): nil (no driver yet), alarm (PANELS2), callback (an address set of its
   `RETURNING` item), exptnmgr (class initialization code, below), systemd and persist (classes not in
   CLASS-CONTROL), and the classes which need refused ones (collections, intrinsic data, GUI).

   What is left, by cause:

   - 25: the `PROCEDURE DIVISION` of a class (class initialization code) does not see the data and constants of its
     class object, nor `SELF` (associtn, compasoc, comp5, compx, picx, exptnmgr, mouse, p2emgr, guibase). "You use
     it for initializing factory object data" (opclap of Server Express 4.0 SP2), and the class initialization
     code of an intrinsic class "must set ... STORAGEREQUIREMENTS", which Intrinsic declares (opfwin); lrooxt 17.4
     of Object COBOL 4.1, format 2, names only class methods for the Object-Storage Section.
   - 12: REMAINDER with a quotient which can have more digits than its picture (valueset, dictinry, idictnry, iset).
   - 11: object references used as data (`INVOKE ... AS`, `MOVE` and the like of an object reference).
   - 15: parts of a `RETURNING` item, its address set, and one with `REDEFINES`, and what follows from them (base,
     collectn, associtn, behavior, callback, chararry).
   - 13: guibase.cbl: `CALL WINAPI` (7) and `EXIT PROGRAM` in its window procedures (6); 1 `IF` after a
     `SET ... TO TRUE` it does not take.
   - 3: a class name as an operand (`DEPENDENT`, `INTRINSIC`); 3: `HASHVALUE` without characters to take a part of;
     2: reference modifications out of range; 4: classes not in CLASS-CONTROL (persist, systemd, p2emgr); 3: `WITH
     DATA` of a class whose source is not in the folder (scrollbr) or is the class itself (picx32); 1: OBJECTDELETED.

   Running the library itself also needs 17 routines `oops...` of the run-time, called by the sources (most:
   `oopsindexeddataoffset`, `oopsnewindexedinstance`, `oopsallocmemory`, `oopsnewinstance`; also `oopsgrow`,
   `oopsbecomes`, `oopsshallowcopy` and others), and PANELS2 for the GUI classes. None of the manuals in
   `reference/micro-focus`, of any product or version, names any of them (searched for `oops` in all the pages on
   2026-12-21); the class library references document only the methods. So they stay refused, with that reason,
   and are not guessed; what the methods do is executed from their pages instead, as now.

## Pro*COBOL

What Pro\*COBOL statements and directives do here, with their pages and tests, is in
[input.md](using/input/sql.md#what-statements-and-directives-of-procobol-do-here); what is refused, with the manuals
checked, in [input.md](using/input/sql.md#statements-of-procobol-which-are-refused) and under
[A database for Pro\*COBOL](using/input/databases.md#a-database-for-procobol). Still open, of the Pro\*COBOL cells of the version
table of compatibility.md which are not ✔ (◐, note ¹⁷):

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

    Where it stands (2026-12-21): units 1, 2 and 4 are done, unit 3 is begun; 105 of the 106 shared tests run in
    Java. `[database]` through JDBC is in docs/translation/java.md, "A database through JDBC", with what the driver does
    otherwise than OCI and is refused. Medium priority since 2026-12-20.
    - The other one is in `NOT_YET`: the blocks of the interpreter of PL/SQL, #40.
    - Characters other than ASCII in data and national items are done in Java (docs/translation/java.md): data are bytes,
      one character to a byte in the Java strings, and written as their bytes; the character sets of
      `NLS_LANG` and `NLS_NCHAR` are those of `sql/nls.rs`, with the mappings of Oracle Free 23.26.4 for the
      Japanese sets; `PIC N` items are UTF-16 with the first byte first. The six tests of `cases.rs` that
      waited for these run in Java; with the database, nls, varsend and descvals pass in Java too.
    - LOB locators with a database are done in Java: lob, loberr, lobfile and lobload display the same and
      send the same lines to the log (docs/translation/java.md, "LOBs with a database"). Host tables of locators stay
      refused, as in Rust.

40. Interpreter of PL/SQL (the second step, after PL/SQL by its answer and by the database), of `[database] plsql = "interpreter"` with
    `kind = "oracle:23"` (docs/using/input/interpreters.md, "The interpreter of PL/SQL"). Unit 9 (c2) ended the item; near
    term only the mode of the real database matters, and the rest is of lower priority.
    - Done, units 1 to 9 and parts of 10 to 21 (◐):
      - crate cobaltite-plsql: the lexer, the AST and a parser of blocks; Oracle NUMBER; implicit
        conversions and TO_CHAR, TO_NUMBER, TO_DATE and TO_TIMESTAMP with their format models; the control
        statements, with the iteration controls of 21c in FOR (BY, WHILE, WHEN, REPEAT, several
        controls, VALUES OF, INDICES OF, PAIRS OF, MUTABLE and IMMUTABLE, and the types of the
        iterands; evidence.md, control.toml and collections.toml); exceptions with SQLCODE, SQLERRM
        and the error stack; compile-time checks; messages of 26ai with the Help line;
      - the SQL functions for characters, numbers, NULL and regular expressions, the length and
        position functions by unit, and the functions of dates (ADD_MONTHS, LAST_DAY,
        MONTHS_BETWEEN, NEXT_DAY and ROUND and TRUNC of a date) in src/functions.rs, with their
        evidence (evidence.md);
      - DBMS_OUTPUT with GET_LINES and the errors raised inside the package, and DBMS_RANDOM
        (VALUE, NORMAL, RANDOM, STRING, SEED, INITIALIZE, TERMINATE), in src/packages.rs;
      - NCHAR and NVARCHAR2, and in expressions SOUNDEX, COMPOSE, DECOMPOSE, NCHR and CAST
        (tests/cases/national.toml and cast.toml, evidence.md, input.md);
      - NLS_UPPER, NLS_LOWER, NLS_INITCAP, NLSSORT (BINARY, BINARY_CI), NLS_CHARSET_NAME, NLS_CHARSET_ID,
        NLS_CHARSET_DECL_LEN and EXTRACT (tests/cases/nls_functions.toml and extract.toml,
        evidence.md, input.md);
      - characters other than ASCII in UPPER, LOWER, INITCAP, ASCII, CHR above 127, SUBSTRB which
        cuts a character (also in NCHAR and NVARCHAR2), NEXT_DAY and date formats (src/case_map.rs,
        tests/cases/character_sets.toml, measure/case_map.sql and case_map.js, evidence.md, input.md);
      - BINARY_FLOAT and BINARY_DOUBLE: types, literals, constants, IEEE arithmetic and comparisons,
        IS NAN and IS INFINITE, the conversions, TO_BINARY_FLOAT, TO_BINARY_DOUBLE, NANVL, TO_CHAR,
        and their variables and columns in static SQL (tests/cases/binary_float.toml,
        docs/evidence/plsql.md#plsql-binary-float, input.md);
      - HEXTORAW, RAWTOHEX and UTL_RAW (all its functions and constants; CONVERT of four
        character sets) in src/utl_raw.rs, tests/cases/utl_raw.toml, evidence.md;
      - USER, UID, SYS_CONTEXT and SYS_GUID, from the database or from `[database.session]` of
        the description (Rust and Java read the same keys), in src/session.rs,
        tests/cases/session.toml, input.md, docs/evidence/plsql.md#plsql-session-functions;
      - local subprograms (PROCEDURE and FUNCTION in the declare section, IN, OUT and IN OUT
        parameters, defaults and named arguments, RETURN, recursion and forward declarations),
        tests/cases/subprograms.toml, evidence.md; overloads in overloads.toml;
      - stored subprograms and packages (CREATE PROCEDURE, FUNCTION, PACKAGE and PACKAGE BODY,
        DROP, CALL of SQL, and the static SQL of a block in their bodies with the package variables,
        types and exceptions in scope; src/stored.rs, tests/sessions.rs, tests/oracle/stored.cbl and
        storedsql.cbl, evidence.md); overloads (tests/cases/overloads.toml, tests/oracle/overload.cbl,
        evidence.md); NOCOPY and package bodies without a spec are refused;
      - records and collections (d4): src/composite.rs, src/collections.rs, tests/cases/records.toml
        and collections.toml, evidence.md; %ROWTYPE is refused until static SQL;
      - crate cobaltite-plsql-base, which the grammars depend on in place of the interpreter;
      - the shared cases in crates/cobaltite-plsql/tests/cases/*.toml, checked against Oracle Free 23.26;
      - the releases 19, 21, 23 and 26 of Oracle Database (`kind = "oracle:V"`): the texts of
        19 and 21 from the 19c and 21c tabs of the error help pages and Database Error Messages
        19 and 21, the extended iterators of FOR and OTHERS of a qualified expression (21c)
        refused for 19, and the other releases refused as their texts are not known
        (tests/versions.rs, docs/evidence/plsql.md#plsql-versions, input.md);
      - static SQL in blocks (unit 9), which goes to the database or to the answers of the description
        (input.md, evidence.md); WHERE CURRENT OF on explicit FOR UPDATE cursors (from blocks and
        stored subprograms, with database and answers), FORALL SAVE EXCEPTIONS with
        SQL%BULK_EXCEPTIONS, an empty VALUES OF collection and a lower bound above the upper
        (tests/cases/cursors.toml and sql.toml, tests/sessions.rs); FORALL INDICES OF and
        VALUES OF collections of all kinds, their compile errors (PLS-00668, PLS-00667,
        PLS-00707, PLS-00201 at INDICES or VALUES), ORA-22160 of a missing element or a NULL
        value and `a(i).f` in the DML statement (tests/cases/forall.toml);
      - the numeric and math functions of SQL in expressions (ABS, CEIL, FLOOR, MOD, REMAINDER
        with a half to the even integer, POWER with fractional exponents, SQRT, EXP, LN, LOG, SIGN,
        ROUND and TRUNC of numbers, SIN, COS, TAN, ASIN, ACOS, ATAN, ATAN2, SINH, COSH, TANH,
        GREATEST and LEAST; WIDTH_BUCKET and the other SQL-only names are PLS-00201 or PLS-00204)
        in src/math.rs and src/functions.rs, tests/cases/arithmetic_functions.toml, evidence.md;
      - host tables in blocks (unit 10), which are PL/SQL tables of INDEX BY BINARY_INTEGER in the
        interpreter: `:T(i)` read, written and in SQL, with ORA-01403 and ORA-06513 outside 1 to n
        (input.md, evidence.md; tests/oracle/hosttab).
    - Later, of lower priority:
      - in blocks with host tables, the ORA-01405 of OCI when a CHAR element after the first is
        padded to 2000 characters and the first is not (evidence.md, "PL/SQL: host tables in a
        block"): whether the interpreter is to give it too, as the database path does, or not;
      - in static SQL: WITH, LOCK TABLE, SET TRANSACTION, BULK COLLECT INTO a collection,
        RETURNING INTO single-row and BULK COLLECT, also in FORALL and with more than one record
        target, FORALL (with and without SAVE EXCEPTIONS, SQL%BULK_ROWCOUNT,
        SQL%BULK_EXCEPTIONS, empty VALUES OF and a lower bound above the upper, INDICES OF and
        VALUES OF of all kinds), WHERE CURRENT OF and the positions of ORA-00913/00947 of
        SELECT INTO are done (input.md);
        left: static MERGE with RETURNING INTO (refused by the parser; Oracle 23.26.4 runs it,
        two rows are TOO_MANY_ROWS with SQL%ROWCOUNT 0, evidence.md), and RETURNING BULK COLLECT
        INTO a scalar and then a collection of records (Oracle: PLS-00497 and PLS-00494 with one
        ORA-03057, refused); columns and variables of
        DATE, TIMESTAMP, RAW, ROWID and BOOLEAN are done (input.md); columns and variables of
        INTERVAL YEAR TO MONTH and DAY TO SECOND, NCHAR and NVARCHAR2, UROWID, CLOB and NCLOB,
        and fields of records and elements of collections in a statement are done
        (tests/cases/static_types.toml, input.md, evidence.md); BLOB columns and UROWID
        variables stay refused;
      - cursors and dynamic SQL: explicit cursors with parameters, attributes and FOR loops,
        weak and strong REF CURSOR RETURN with OPEN FOR, BULK COLLECT in FETCH and EXECUTE
        IMMEDIATE, cursor variable FOR loops, %ROWTYPE and FETCH into records (tests/cases/cursors.toml,
        rowtype.toml, input.md, evidence.md); BULK COLLECT into collections of records is done
        (bulk_records.toml, input.md, evidence.md); left: in BULK COLLECT and record fields, the
        conversions to and from BOOLEAN which Oracle does (0 FALSE, texts true/yes/Y/on/1 TRUE,
        ORA-61800 otherwise; measured, no page), the SQL errors of a value which does not convert
        (ORA-01722 with ORA-03302 details, ORA-01858, ORA-01465), fields which are records or
        collections, and other cursor expression forms;
      - the other SQL functions and packages (NLSSORT of BINARY_AI and linguistic sorts, and
        the others; the time zone regions such as Europe/Paris, refused as their offsets need the
        time zone file of the database (docs/evidence/plsql.md, plsql-time-zones); DBMS_LOB is done for the
        LOBs of a block, input.md; the LOB of a Pro*COBOL locator bound in a block stays refused),
        and the Java side (#39).
      - of BINARY_FLOAT and BINARY_DOUBLE (docs/evidence/plsql.md#plsql-binary-float): the other SQL functions
        of them, whose results are of their types (SQRT(2d) is 1.4142135623730951E+000, ROUND(2.5d)
        2.0E+000; each to be measured); CAST to and from them; TO_NUMBER of them with a format and
        the TME format in TO_NUMBER; BULK COLLECT of their columns and their NaN and infinities into
        a NUMBER by FETCH (the column type has to reach the conversion, as for SELECT INTO); them in
        USING of dynamic SQL; UTL_RAW.CAST_TO_BINARY_FLOAT and CAST_TO_BINARY_DOUBLE, which give a
        NUMBER and should now give values of these types (then NaN and the infinities need no
        refusal), and CAST_FROM_BINARY_* of them. An infinity or a value of 1.0E+126 or more into a
        NUMBER stays refused: Oracle Free 23.26.4 makes a NUMBER shown as ~.
    - IvorySQL PL/iSQL and orafce only for the structure, not as evidence of what PL/SQL does.

41. A lint rule of the group SQL (a new code `SQL0nn`, `lint.sql.<name>`, source Oracle) which shows text in
    columns 73 to 80 of a line of EXEC SQL with FORMAT=ANSI. Pro\*COBOL ignores that text, "columns 73
    through 80 are ignored" (Programmer's Guide 8.0.5, 3-2), and so does Cobaltite without a remark
    ([input.md](using/input/procobol-options.md#comp5-and-format), ledger T0123); the rule would show a statement cut there. It needs
    the source text, as the identification area is not in the tree which the lint rules read.


41. The byte order of the length fields of EXEC SQL VAR ... IS VARCHAR, VARRAW, LONG VARCHAR and LONG VARRAW with
    little-endian rules (Micro Focus). They are read high-order byte first, as `PIC S9(4) COMP` (4-21), while the
    buffers of Method 4 use the order of the machine ([input.md](using/input/README.md), "More of Method 4").
    No page says whether `COMP-5=yes` converts a length field which the program declares itself ("potential host
    variables", Getting Started for Windows 10.2, 2-2). Search the platform manuals further; then read them in the
    order of the machine or refuse COMP there, with a test.
42. A first byte of JA16SJIS before trailing blanks which are sent (CHARF, VARCHAR, LONG; T0352) is still refused
    (`sjis_lead_without_trail` of sql/nls.rs, `sjisLeadWithoutTrail` of CobolSql.java), though Oracle makes it one
    U+FFFD with the first blank (measured, T0335). The refusal stays because the text of a statement of dynamic
    SQL is read with its blanks and trimmed afterwards (`partial_text`), and it is not known whether Pro\*COBOL
    takes the blanks off such a text. Settle that, then read each text so that the decoder knows whether its
    blanks are sent.
43. The text which is only shown of the bytes of a host variable that go to a database as they are differs:
    Rust shows X'4182' as `A\u{FFFD}` (`decode_shown`), Java as `A` (`decode`). What is sent is the same; only the
    log or the description shows it differently. Make the two show the same (T0342 notes, T0352).
44. The PL/SQL interpreter counts the bytes of a CHAR (and VARCHAR2) in AL32UTF8. With NLS_LANG and the database of
    `connect` in one other set (JA16SJIS for both, the production setup), a block which may give a CHARF host
    variable or table element a value is refused at every level, as the interpreter cannot give it the CHAR of the
    bytes in that set which Oracle gives it (Pro\*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3; T0391). Count
    the bytes of texts in the set of the database, then lift the refusal (`charf_given_unsized` of
    sql/interpreted.rs; test `a_charf_given_a_value_with_the_interpreter_at_this_database_t0391`).

Programs with `PREPROCESS(cobsql)` of Micro Focus run as Pro\*COBOL, except what is refused. The directive is read and its options are
checked ([compatibility.md](dialects/compatibility/README.md#cobsql-of-micro-focus)); to be done, each with a test that names its
page:

- The LSP and the desktop application choose Pro\*COBOL from the file as it is saved (`Project::settings_for` reads
  it), not from the text in the editor: a `$SET P(cobsql)` added or removed and not saved yet changes nothing until
  it is saved. Give `settings_for` the text of the editor where there is one. Test `cobsql_of_unsaved_text`.
- CSTOP (kzt1742952534548), refused now: allow it once a test shows that every path rolls back at an abnormal end
  (Rust with ODPI-C, Java with JDBC, the description), or do it as an explicit rollback. Oracle rolls back the
  transaction of a failed program (Pro\*COBOL 26ai, 3.5).
- "Constants in a Value clause" of usv1742952511467: search the other COBSQL pages, the Oracle guides and the Server
  Express pages for what it means; until then level-78 definitions and their names in VALUE clauses are refused
  outside copybooks ([evidence.md](evidence/sql.md#mf-cobsql)).

## Versions of dialects

How it works and the sources are in [dialect-versions.md](dialects/dialect-versions.md).
Open:

1. NetCOBOL: whether V13 added reserved words, and marks in the grammar for its syntax
   (listed in dialect-versions.md). Needs the Language Reference (COBOL文法書, `cobwr32.pdf`)
   of V13, which was not found online.
2. ISO 2023: reserved words, and checking the marks; needs the standard.
3. Words which the dialect does not reserve are names where the source defines them, also as
   paragraphs and sections, and then syntax of other dialects is not looked for
   ([dialect-versions.md](dialects/dialect-versions.md)). Open: ACUCOBOL-GT and Hitachi have no such
   names, since their reserved words are not known (ACUCOBOL-GT: Appendix B of Book 4; Hitachi:
   the 標準仕様編 of COBOL2002; neither is in `reference/`).
   For GnuCOBOL, of the 22 words which cobc 3.2 does not reserve but has in `DISPLAY` and
   `ACCEPT`, only `AUTO` still differs: cobc also refuses it as an argument of `CALL`, which
   is not followed here. That these words are names where cobc takes them for names was
   only measured in 23 statements (`tests/gnucobol_words.rs` of `cobaltite-parser`); not,
   for instance, after `AT` in `ACCEPT`. And `EXEC`, `EXECUTE` and `END-EXEC` are names
   everywhere for cobc, which has no `EXEC` itself, but are kept as keywords for `EXEC SQL`
   of precompilers.
4. Enterprise COBOL 6.5 (2025): its syntax is not marked in the grammar and there is no `IBM:6.5` yet.
   What it added (`TYPEDEF` and `TYPE`, `::`, `OPTIONAL` and `IS OMITTED`, `COUNT BYTES`, VSAMDB),
   with the pages, is in [evidence.md](evidence/README.md#ibm-6-5-manuals); its reserved words are those of 6.4.
   `reference/` has its Language Reference only in Japanese.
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
8. What the grammar lacks for `ACU` by the diagrams of ACUCOBOL-GT (`tests/diagrams/acucobol/`,
   [compatibility-notes.md](dialects/compatibility-notes/diagrams.md#acucobol-diagrams)): 1473 sentences of 65 specs are `known:`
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

## Directive lines of GnuCOBOL

- In free format an indented `$SET`, `$IF`, `$ELSE`, `$END`, `$DISPLAY` (and the other words) is refused outside
  blocks of `EXEC SQL`, although cobc 3.2 runs it as a directive (measured, `-std=default` and `mf`; evidence.md,
  mf-dollar-column). Reading it needs the directive parser to take indented lines only outside those blocks, where a
  `$` line of PL/SQL may stand (Koopa's free `Directives.stage` keeps them no directives). Test `mf_dollar_column`.

## STRING receivers of GnuCOBOL

- cobc 3.2 takes an edited, a `JUSTIFIED` and a binary item as the receiver of `STRING` with every -std and puts the
  bytes there left-justified: `"12"` into `PIC Z(5)9` gives `12   0`, into `PIC X(6) JUSTIFIED RIGHT VALUE "abcdef"`
  `12cdef`, into `PIC 9(4) COMP` the bytes X'3132' (measured 2026-12-25, T0410). The GC dialect still refuses them by
  ISO 2002 14.10.39.2 rules 1 and 4; for GnuCOBOL the measurement is the evidence, so they could become rules of the GC
  dialect, with the interpreter, Java and compiled programs writing the bytes as cobc does. Test
  `string_into_a_number_by_dialect_vi_131_hrlhlhpdfc07` (cobaltite-interp, `tests/programs.rs`) pins the refusal;
  evidence: [evidence](evidence/README.md#mf-syntax-rule-violations-t0412).

## Record layouts of GnuCOBOL

The rules and how they were checked are in [gnucobol-layout.md](dialects/gnucobol-layout.md).
Still open:

- 32-bit has no rules: there was no cobc for it to measure.
- The rules for executing programs with `-std=cobol85`, `mvs`, `acu`, `rm` and `gcos` were measured
  with the programs of `cobaltite probe` (`crates/cobaltite-rules/tests/probe/`). `GC+MVS`, `GC+ACU`
  and `GC+RM` execute programs ([gnucobol-layout.md](dialects/gnucobol-layout.md)); in the others some rules
  could not be measured, and each of these is needed by all programs, so none are executed. Checking
  these in `cobaltite-ir` only where a program needs them would let the others execute more:
  - `GC+COBOL85`: `return-code`, `comp-5`, `floating-point`, `byte-order`, `sort.missing-files` and
    `sort.return-after-end`, whose programs use what `-std=cobol85` does not have.
  - `GC+ACU` and `GC+RM`: `ACCEPT` from the console and, with `GC+ACU` (`console-is-crt: yes`),
    `DISPLAY` without `UPON` or `UPON CONSOLE` are on the screen, which was not measured, so they are refused.
  - `-std=realia` has `console-is-crt: yes` as well, but goes with `GC+MVS`, whose `DISPLAY` is on the
    console: realia needs rules of its own which say so.
  - `GC+GCOS`: `floating-point`, `byte-order` and `files.length-of-record`, as `COMP-1`, `COMP-2`
    and `COMP-5` stand for other usages there.
- Screens with these values of `-std` are not as with `-std=default` (`tools/screens/gnucobol-*.out`),
  and were not looked into.

## Data of GnuCOBOL's test suite

`cobaltite check --dialect GC` reports some things in 16 of the 1255 programs of the
test suite of GnuCOBOL 3.2 which cobc compiles (counted on 2026-12-15, at 773f92a). How to repeat it is in
[corpus.md](ai/corpus.md). What is left:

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

- Hitachi COBOL2002: the receiving items which table 17-1 of the 使用の手引 手引編 (17.1.3 (2)) allows for each
  constant `BY VALUE` are not checked, as `BY VALUE` is not executed for Hitachi (no `run.by-value`). The
  cells are in [compatibility.md](dialects/compatibility/README.md#constants-as-arguments-of-call-in-cobol2002).
- A container which a program puts into its own current channel (`PUT CONTAINER` without
  `CHANNEL`, or with a name from `ASSIGN CHANNEL`) is compared with no program, as only its
  callers know the name of that channel ([cics.md](execution/cics.md#storage-and-channels)).
- When a container is followed through a program, only that program's own `PUT`, `MOVE`
  and `DELETE CONTAINER` count as changing it. A program which it links to first with the
  same channel, and which puts the container again, is not looked at, so the container can
  be compared with the size it had before.

## Small gaps of the command line and the desktop application

- The debug window and the log levels of the Java version did not seem worth adding,
  see [gui-features.md](using/gui-features.md).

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
- A red-green tree, for parsing again while the user types: measured on 2026-12-22, recommended not to
  build it now; the user decides. The numbers are in [ai-loop.md](ai/ai-loop.md#is-reparsing-the-bottleneck-2026-12-22).
  - What it is: a "green" tree holds the content and the width of each node, not where it is; a "red" tree
    over it gives the positions when asked. After a change only the path to the change is built again, the
    rest is used as it is (Roslyn of C#, `rowan` of rust-analyzer).
  - With hash-consing, equal subtrees are one, as the same copybook in many programs of a project.
  - What it could shorten: the parse with what `kept` kept is already a quarter of a cold parse, and its part
    after reading the tokens is 59, 150 and 490 ms for programs of 3,000, 10,000 and 30,000 lines. The semantic
    model of the same programs takes 83, 367 and 1,857 ms, and the graph unit 0.32 s, 8.8 s and 8.5 minutes.
  - Memory is no reason for it either: a check of a 30,000-line program peaks at 206 MB
    ([performance.md](execution/performance.md#memory-at-real-size-2026-12-22)).
  - Cost: the API of the tree, the XPath queries, finding a node by position in the language server, and
    the output of `kept` and the golden files would all change.
  - Before it, as the measurement found:
    - The semantic model is made again in full after each change and grows faster than the program.

## Coverage and debugging

Coverage is done in the interpreter, in compiled programs and in Java: see [coverage.md](execution/coverage.md) and
[graph-export.md](ai/graph-export/README.md) for the positions and ids. What is left of what was asked for on
2026-12-17:

- Unit tests, beyond what `cobaltite test` does ([mfunit.md](execution/mfunit.md)): the reports of a test case which
  failed, once a page shows them (none of the English and Japanese pages of 5.0 to 12.0 does,
  [evidence.md](evidence/micro-focus.md#mfunit-failed-test-cases)); metadata, data-driven tests and fixture files of
  MFUnit, whose items no page declares. Coverage of the test cases is done ([coverage.md](execution/coverage.md#unit-tests)).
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
  nested, though less than it did (see [compatibility.md](dialects/compatibility/sources.md#source-formats-and-embedded-languages)):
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

How it works is in [java.md](translation/java.md), and what is supported in
[compatibility.md](dialects/compatibility/README.md#translating-to-java). Everything else is
refused with an error. Still missing, with what is probably needed most first:

- It was tried on none from practice. With `COBALTITE_NIST_JAVA=1`, `tests/nist.rs`
  translates the COBOL 85 test suite and compares the reports with those of `cobaltite run`
  (`java.tsv` and `messages.tsv` in `target/tmp/nist-java/<dialect>`). Of 403, 392 and 403
  programs for `GC`, `IBM` and `ISO:1985`, 383, 380 and 382 are translated, and all of them
  have the same report (before reports: 379, 376 and 378; before `USE FOR DEBUGGING`: 378, 375 and 377; before `SAME RECORD AREA` of `SORT` files: 376, 373 and 375; before `ALTER`: 370, 367 and 369; before single statements such as `PERFORM ... WITH TEST AFTER VARYING`, `INSPECT` of a signed number, `INITIALIZE ... REPLACING` and `MOVE` of an edited item to a number: 359, 358 and 358; before arithmetic with `ON SIZE ERROR` into several items, into edited items and with `REMAINDER`: 348, 348 and 347; before `USE GLOBAL` and `EXTERNAL`: 344, 344 and 343; before `LINAGE`: 340, 340 and 339; before switches: 337, 337 and 336; before `SEARCH` and `PROGRAM COLLATING SEQUENCE`: 323, 322 and 322; before pictures with `P`,
  `CLOSE` with more than the name of the file and `SAME RECORD AREA`: 294, 292 and 293; before the rules for files
  were followed each alone: 294, 292 and 210; before `DECLARATIVES` were translated: 230, 228 and 180). What is still
  missing, most first, with the programs of `GC`:
  - Programs which need `--input` or `--debugging` are not tried:
    - `--debugging` (the DB programs): Java has no switch for `USE FOR DEBUGGING`, whose sections are left out. The
      IR puts the calls of the sections inside the statements (`End::Debug` after `Condition::Debugging`), which the
      translation, by statements, does not have places for yet.
    - `--input`: the CM programs, whose communication module Java refuses anyway, and DB205A.
  - A program without `EXEC SQL` or parameters does not read the description of the input
    (`COBALTITE_INPUT`), so it neither uses nor refuses what it has: `CALL` of a program which is not given
    goes on as without one (`calls.rs`, where the interpreter looks in the description and ends the run if
    nothing there tells of the program), and its keys which Java refuses (`accept`, `calls`, …) are not
    refused. Only STOP with a literal reads it there (T0029). Needs main to read the description whenever
    one is given, and `CobolDescription` in every run.
  - STOP with a literal in a program translated separately from the one which starts the run waits for a line
    of the standard input also with a description of the input: only main of the programs translated together
    reads it (`Cobol.describedRun`, procedures.rs). Same fix as the item above.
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
- The file handler configuration file of Micro Focus (EXTFH, `extfh.cfg`) is read by `run` and compiled programs
  (dialects/compatibility/execution.md, "The file handler configuration of Micro Focus"), but not by the translated
  Java: it needs the same reading in the Java runtime, or a refusal when one is there, after finding whether JVM COBOL
  reads it (T0416).

## Before publishing

- Decide whether the built-in copybooks other than `mq/CMQV.cpy` may be published: the 36 which
  reproduce vendor declarations and the 6 of our own text whose names come from the vendors' lists
  (a legal question; `crates/cobaltite-copybooks/tests/licence.rs` lists them by class).
- Keep the attribution to Koopa and its licence.
- Check the name Cobaltite in the trademark registers of the EU (TMview) and Japan (J-PlatPat)
  before anything is published.
- Clean the git history before the repository is made public, or a crate, extension or release
  is published: removing a file from HEAD does not remove it from the history. Use `git filter-repo`,
  or publish from a fresh repository without history. Files that may not be published
  (docs/evidence/README.md#nist-suite-and-copybooks-licence):
  - the NIST programs `NC215A.CBL` and `SQ101M.CBL`, once in `crates/cobaltite-cobol/tests/data`,
    and their golden dumps `nc215a_all.txt` and `sq101m_all.txt` in `tests/golden`;
  - `testdata/koopa/test/cobol/koopa/cobol/sources/test/All.NC215A.sample`;
  - the NIST fragments that T0132 replaced with own text and that stay in the history: the NC205A
    lines in `testdata/koopa/test/cobol/koopa/cobol/sources/test/ContinuationOfLines.sample`, and the
    NC211A and NC238A conditions in `testdata/koopa/test/cobol/koopa/cobol/grammar/test/Conditions.stage`;
  - any built-in copybooks still not cleared (see the item above).

## Translations of the documentation

The translations in `docs/zh` and `docs/ja` are up to date with the commit which each names in its
first lines; the English is authoritative. Every document in `docs` but this one has them. Update them after the English changes: translate the
diff of each English file since the commit it names, keep code blocks, tables and the number of headings as
in the English, check every relative link and anchor (GitHub anchors keep CJK characters and drop
punctuation), and do not wrap lines inside Chinese or Japanese paragraphs (GitHub shows the line
break as a space). Both put a half-width space between Chinese or Japanese characters and Latin
letters, digits or inline code (`Micro Focus の画面`, `Micro Focus 的屏幕`, `3 つ`), and none next
to full-width punctuation.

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

## Separators of literals

What strict mode checks between literals is in [Note 23](dialects/compatibility-notes/README.md#note-23-what-may-not-follow-a-numeric-literal). Still open (T0321):

- Literals of COPY, REPLACE and compiler directives take either decimal point, where `DECIMAL-POINT IS COMMA` does not apply (ISO/IEC 1989:2002 12.2.6, note to general rule 14): they should take the period only.
- A minus sign right after a closing quote is a concatenation operator for cobc 3.2 (`'A'-'B'` is `AB`); the grammar has no such operator, so `GC` takes `DISPLAY 'A'-1` as two literals, which cobc refuses.
- `E(C+1)` is two subscripts for cobc 3.2; the grammar takes a relative subscript.
- A binary operator right after a name (`C+C`, `C+ 2`) is not reported, though the manuals want a space before it too.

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

The XML Extensions of Micro Focus (GUID-94C902E2) wait for the text of `lixmlall.cpy`, `lixmlrpl.cpy` and
`lixmldef.cpy` or for another manual which tells what its statements do as syntax; see compatibility.md for what
was searched.

Gaps of the grammar against the syntax diagrams of Micro Focus 3.0 to 8.0 (compatibility.md, note 7; plain `known: … accepted` lines of the specs, pinned by `MF_COVERAGE` of `crates/cobaltite-parser/tests/diagrams.rs`). Each version stays ◐ there until its gaps are gone (8.0 for its missing image):

- `STRING` without `DELIMITED` and `REWRITE … FROM` a literal of the managed COBOL reference of 3.0 (GUID-F9CE37EA, GUID-7FC564F6): strict mode cannot tell managed code from native; 3.0 and 4.0.
- A working-storage entry with neither the header of the data division nor that of its section (GUID-CDE1F36E, HRLHLHPDF330IMG@5.0-7.0): taken only after the header of the division; 5.0 to 7.0.

The BASIS mechanism of Micro Focus (`PREPROCESS(BASIS)`, HRLHLHCOMP0C to 0F): refused (compatibility.md, `LIBRARIAN` and `PANVALET`). To do it, the parser would read the file which `BASIS` names in place of the edit control file, leave out the lines which `DELETE` names and insert the lines after `INSERT`, by the sequence numbers in columns 1 to 6, and keep each line's own file and line for the messages. Open: how a text-name of `BASIS` finds its file (the page says only that it is a file name, in upper case).

Gaps of strict mode against the syntax diagrams of Micro Focus 3.0 to 12.0 (compatibility.md, note 4; plain `known: … flagged` lines of the specs at the levels 19 to 22 and `MF`, pinned by `MF_STRICT` of `crates/cobaltite-parser/tests/diagrams.rs`). The level takes syntax which no page of its versions has; each version stays ◐ there until its level has none (gaps of 2026-12-22: 77 at level 19, 73 at 20, 45 at 21, 37 at 22, 9 at `MF`):

- Managed syntax which only the JVM COBOL reference of 12.0 draws, taken at levels 19 to 22: level-78 and property entries, `TYPE TO` (GUID-BAE7479C), `NULLABLE`, `ITERATOR-ID`, `AS IF`, an expression after `SIZE`, the method and procedure division headers with `AS`, the attribute clause and `BY OUTPUT` left out (GUID-133F7EF0, GUID-718D1097, GUID-C37C8AC1, GUID-CCCCC604, GUID-9DC35258, GUID-0B8BD1F7, GUID-39FA2022, GUID-E8D2C1D1, GUID-A39F9673); and `PERFORM … UNTIL EXIT` and `PERFORM USING` of the JVM reference of 9.0, taken at levels 19 to 21 (GUID-1C3D56C7, GUID-77BEC52C, GUID-4FAFD785).
- `INSPECT … BEFORE x OR y`, which 7.0 draws first (HRLHLHPDF917IMG to 920IMG), taken at levels 19 and 20.
- `ADD` without `TO`, which only 3.0 and 4.0 draw, in a box of ANS85 (lrpdf807), taken at levels 20 to 24; the `ADD` page of 5.0 to 11.0 (HRLHLHPDF802) has no rule for it.
- `IMPLEMENTS` of `OBJECT` without its period (HRLHLHPDZ114IMG of 12.0), taken at levels 16 to 22; `CONTENT` in the suppress phrase of `XML GENERATE`, taken from IBM at levels 20 to 22 (GUID-117DEEB2).
- What 5.0 draws first, taken at level 19: `COMPUTE … EQUALS` and the order of the size error phrases (lrpdf816), `EXHIBIT` without `NAMED` or `CHANGED` (lrpdf907), a boolean subject of `EVALUATE` (lrpdf903), a mnemonic-name in `ENTRY` (lrpdf901), `GOBACK GIVING ADDRESS` without `OF` (lrpdf912), `SUPPRESS` identifier-8 without `WHEN` (the rule is on HRLHLHPDFC0G of 5.0 on); and `STATIC` or `VOLATILE` in a file description, which no page of 3.0 gives (lrpdf301).
- Each needs a mark of the grammar by level, or a page found which gives the syntax at that level; then the line becomes `flagged (sourced)` or goes, and `MF_STRICT` and note 4 change.

The cells of Micro Focus in the version table of compatibility.md which are not ✔:

- Strict mode (◐ before 3.0, note ⁴; for 3.0 to 12.0 the gaps above): the diagrams of 3.0 to 12.0 check each level. Before 3.0
  the Language References here are in part and their diagrams are images only (list and counts of
  2026-12-19: docs/dialects/compatibility-notes/diagrams.md#micro-focus-diagrams).
  - Enterprise Developer 2.1 to 2.3 Update 2 are partial versions of the book (docs/dialects/compatibility-notes/strict-mode.md#micro-focus-2x):
    547 of 677 families in 2.1 and 2.2, 558 in 2.2 Update 1, 564 in 2.2 Update 2, 571 in 2.3 (2026-12-22), 575 in 2.3 Update 1, 577 in 2.3 Update 2 (2026-12-25); each of the others says `before:`, which is checked at the levels of 2.1 to 2.3 Update 2 too. To make them
    full, in batches:
    - the English pages of 2.1 (`reference/micro-focus/enterprise-developer-2.1-en`, and their images on the
      Wayback Machine) draw for many families the images of 3.0 with the same bytes, where the Japanese
      pages of 2.1 to 2.3 draw older pictures with less syntax. The 3.0 specs of these families name 2.1 to
      2.3 (2026-12-21): `DELEGATE-ID`, `VALUETYPE-ID`, the procedure division header, qualification,
      subscripts, identifier format 2, the condition-name entry, and 10 families which the Japanese pages
      lack. The 6 images of 2.1 fetched from the Wayback Machine for this are in `reference/micro-focus/enterprise-developer-2.1-en`. What is still to do with them:
      - fetch from the Wayback Machine the English images of 2.1 which are not here (`ENUMID2010IMG`,
        `OPERATORIDEXT2010IMG`, `HRLHLHPDF323IMG`, `HRLHLHDEBU04IMG`,
        `HRLHLHOOXT01IMG`, `HRLHLHPDFC49IMG` and 13 more had no capture on 2026-12-21, or the archive was
        offline) and compare them with 3.0; where they have its bytes, drop the spec `@2.1…` of the Japanese
        picture and its marks of the grammar for 16 to 18 (`ENUM-ID` PARTIAL, FINAL, ABSTRACT and CUSTOM-ATTRIBUTE
        below 18; `OPERATOR-ID` B-NOT, B-LEFT and B-RIGHT from 2.3 Update 1, and
        `UNBOUNDED` from 19). `TRY` is settled by the text of the English page (CATCH without identifier from 16, docs/evidence/README.md);
    - `partial` can drop 2.1 to 2.3 now that `PARTIAL_OPEN` is empty (T0103, 2026-12-22; compatibility-notes.md, the paragraph of `PARTIAL_OPEN`);
    - gaps at 16 to 18, `known:` lines without a source (T0103): `POSITION` after `AT` (HRLHLHPDF804IMG,
      805, 821, 822) and `NOT` before `>=`, `<=`, `EQUALS`, `EXCEEDS` (HRLHLHPDF605IMG); a mark needs relop of
      `START` apart from that of the relation condition, and a decision on the `before: accepted` of
      GUID-DE5C25AD and HRLHLHPDF607IMG, which rest on the pages of 3.0; `USING` of `PERFORM` at 16 and 17
      (GUID-4FAFD785; the `before: accepted` of GUID-79A3B97F and GUID-0A827FF0 rest on 3.0 too) and `SET CONTENT
      ... TO (value)` with one identifier or arithmetic expression (GUID-924AD690; taken as an arithmetic
      expression); `EQUAL`, `EQUALS` and a boolean function in the boolean `COMPUTE` (GUID-DAF10DD2); the reversed order of the `READ` phrases taken at 18 on pictures dated only by the sites of 2.2 Update 2 and 2.3 (HRLHLHPDFB06IMG, B09, B10); the order and the combinations of the modifiers of `METHOD-ID` and `FOR TYPE` (GUID-E8D2C1D1); the screen phrases of `ACCEPT` and `DISPLAY` of the RM chapter without `WITH`, with an alphanumeric `AT` or `COLUMN`, `COLUMN` without `AT`, `PROMPT CHARACTER` with an identifier, `NEXT SENTENCE` after `ON EXCEPTION` (GUID-279929B9, HRLHLHDRMF07IMG);
  - Next after them: Server Express 4.0 SP1 (English, the whole Language Reference with its images), then the
    chapters of Object COBOL 4.1, the same way. Not the scans of LEVEL II COBOL, whose OCR is garbled.
- Syntax of Object COBOL 4.1 and before (◐ "in part", note ³): the Language References here are listed with
  their pages and images in docs/dialects/compatibility-notes/diagrams.md#micro-focus-diagrams. Levels 2 to 9 and 13 to 15 have none
  here or in the archives searched (README of reference/). All diagrams before 3.0 are images (GIF, or the
  scans of LEVEL II COBOL), none is transcribed.

## Execute more of COBOL

**Micro Focus comes first.** What is still not known of how it executes programs, after all the manuals here were
searched, is in [semantic-rules.md](execution/semantic-rules.md#run-time-rules): programs which depend on it are refused, and
only a new manual can change that. All the old manuals which the Wayback Machine has are fetched and were searched for it
([evidence.md](evidence/micro-focus.md#mf-old-manuals-download)).

What `cobaltite run` does not support is in the table of
[compatibility.md](dialects/compatibility/execution.md#executing-programs), and is refused when the
program is lowered (`crates/cobaltite-ir`). Next could be, in this order:

1. Intrinsic functions are executed by the dialect: only those which its manual has, by the version or
   level for IBM, Micro Focus and ISO (`OF_IBM`, `OF_MF` and `functions_of` in `crates/cobaltite-ir/src/functions.rs`, see
   [compatibility.md](dialects/compatibility/README.md)). Open: the functions of Micro Focus levels 13 to 15 (Net Express 5.1 WS2 to 6.0 SP1, Visual COBOL R1), taken to be the 56 of levels 12 and 16, with those which came later refused as not known, as no list of them was found (searched again 2026-12-20, see [evidence.md](evidence/micro-focus.md#mf-functions-13-15): the help of Studio Enterprise Edition 6.0 SP1 in the Wayback Machine is cut before its function table; next lead, a complete copy of one of those CHMs or of the Visual COBOL 1.0 Eclipse help jar); the standard functions of Hitachi COBOL2002, in "COBOL2002 言語 標準仕様編", which is only on CD-ROM (all seven Hitachi manuals here searched again on 2026-12-18, the older editions of 拡張仕様編 among them: no other name); those of ISO/IEC 1989:2023, of which only the contents are here; COBOL 1985 with its amendment, 2002 and 2014 by the published standards, as only drafts are here (FCD 2001, CD 1.2 of 2009; a refusal names the draft).
   Without `--strict` the parser takes the functions of all dialects, so the marks of the grammar do
   not help there. The version is that of `--dialect` (`--dialect IBM:6.2`), or else
   of `syntax` in the rules (`syntax = "MF:21"`).
2. RM/COBOL, after the items of Micro Focus and Pro*COBOL. What the Language Reference of RM/COBOL 12 has but
   lowering refuses, found on 2026-12-18 by lowering the 2633 programs which its syntax diagrams make
   (`crates/cobaltite-parser/tests/diagrams/rm`) as `--dialect RM` does. Clauses which lowering passes over
   without a word are not in it. 15 items in 6 groups, after group R:
   - R. Rules of execution which the manuals leave unknown. Since 2026-12-24 none is needed by every program, so
     programs of `--dialect RM` run, and what depends on one of these is refused with its name
     ([compatibility.md](dialects/compatibility/execution.md#executing-programs), [evidence.md](evidence/README.md#rm-run-rules), pages in
     `crates/cobaltite-rules/rules/RM-run.toml`). Open, each to let more run:
     - `run.arithmetic`: a value for RM/COBOL, which guarantees 36 digits and 18 for exponentiation (UG p. 448)
       but tells neither the decimals of a quotient nor how longer intermediate results are cut (LRM pp. 200–205,
       292, 316). Until then division, `**` and results of more than 30 digits are refused. With it, a size error
       of a binary item without `ON SIZE ERROR` keeps what its bytes hold (`COMPUTE` stores 32767 in
       `S9(4) BINARY(2)`, where `MOVE` stores 2767, LRM pp. 19–20).
     - One more value or a split: `run.comp-5` (BINARY with the bytes of the machine, LRM pp. 143–144),
       `run.display-numbers` (the bytes as they are without `CONVERT`, LRM pp. 301, 306), `run.accept` (a number,
       but the end of the input ends the run, UG p. 44), `run.pointers` (ordered, LRM pp. 207, 209), and the
       fill character in `EXTERNAL` records (UG pp. 205, 367), which are refused.
     - Files, all refused while these five are unknown: `run.files.status` (READ PREVIOUS and LINAGE as
       GnuCOBOL, status 02 as IBM: UG p. 419, LRM pp. 379, 440), `run.files.length-of-record`, `rest-of-area`
       (UG p. 248), `run.files.record-contains` (LRM pp. 105–106), `run.files.assigned-name` (an item of 256
       characters for a name which is not described, LRM p. 80); and `run.files.line-sequential` (UG p. 248).
     - Not told: `run.program-names`, the case of a name which `CALL` "matches" (UG p. 240; a word has its value
       in upper case, LRM p. 21), so `CALL` and `CANCEL` are refused.
     - Storage: `SYNCHRONIZED` pads items of any usage to an even length (LRM pp. 139–140), which `storage.sync`
       cannot say, so they are refused; `BINARY (n)` with fewer bytes than the picture has its size error by the
       bytes (LRM p. 143), but what `MOVE` and arithmetic without `ON SIZE ERROR` store is not told, so it is
       refused. Java has no signs in a digit but those of `SIGN"ASCII"`, so not those of RM (UG p. 458).
   - A. (1) The communication module: CD (pp. 151–152), `DISABLE` and `ENABLE` (pp. 298–299, 318–319), `PURGE`,
     `RECEIVE` (pp. 386–388), `SEND` (p. 401). `run.communication` of RM is now `standard`
     (LRM pp. 151–152), and programs with a CD run since group R; its statements are not lowered yet. The forms of RM of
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

   In this order: first what is open of group R, `run.arithmetic` and the files; then what does not need the terminal (A, B, C,
   D, 14, 17, 20, 22 to 25); the terminal, the
   screen section and locks (15, 16, 18, 19, 21) last, after the rules of execution are looked for in
   the manual, as for some of them it gives only the syntax.


National items are executed only for IBM. What the other dialects do with them, and which code page DBCS items and `PIC U` of IBM take, is found ([compatibility.md](dialects/compatibility/execution.md#national-and-dbcs-items-of-other-dialects), T0042), and the refusals name each dialect's option or say that it has none (T0333). Still open:

- `PIC U` of IBM, always UTF-8 (CCSID 1208), is refused with its pages: the runtime has none of its three forms (`PIC U(n)`, `BYTE-LENGTH`, `DYNAMIC LENGTH`; Language Reference 6.4, pp. 176, 195, 207), nor their moves, comparisons and functions. Executing them is a task of its own, for the interpreter, native code and Java together.
- The national space of COBOL2002 without `-UniObjGen` is told only by an example (拡張仕様編 04-70, 24.3.5), and the encoding of `PIC N` in its EUC environment by no page.

`DYNAMIC LENGTH` items, of `PIC X` and `PIC U` alike, and the groups which hold them are refused in every dialect with their pages (Enterprise COBOL 6.4 Language Reference, pp. 177, 195–196; GUID-281996F7 of Visual COBOL 7.0 to 12.0; Hitachi COBOL2002 3021-3-605-60, 22.5.1, p. 435; ISO/IEC 1989:2014, 13.18.19; T0347). Executing them is still open, for the interpreter, native code and Java together:

- storage which grows as the item is given more, up to `LIMIT`, with truncation at a character boundary (pp. 195–196);
- moves and comparisons, which dynamic-length groups do not allow with other groups (p. 177);
- `SET LENGTH OF` (Format 8 of `SET`), `LENGTH OF` and `FUNCTION LENGTH` of such items, and their use as parameters and `RETURNING` items.

Of `EXEC SQL`, these are refused: descriptors in `OPEN`, `FETCH` and `EXECUTE` whose `SQLDATA` is not a pointer, or
with other types than those in [compatibility.md](dialects/compatibility/execution.md#what-can-be-executed): graphic ones (464, 468, 472) need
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
The answers in a [description](using/input/sql.md#sql) cannot depend on what is in host variables.

Of `EXEC CICS`, [cics.md](execution/cics.md#commands) has what is refused: of entry-sequenced files, `SYNCPOINT ROLLBACK` of a
new record, and `REWRITE` with another length, as the API reference does not say what then. With `RRN`, `WRITE` to a number which has a record is refused,
as the API reference only has `DUPREC` for a key which is there, and so are `GENERIC` and `KEYLENGTH`, for which it has
no condition.
The first program of the task cannot be given a channel. Of a task which `START` starts, a time just six hours before now is
refused, as "Expiration times" only says "within the previous six hours", and so are `RETRIEVE` and `ASSIGN STARTCODE` after
`START CHANNEL`, for which it does not say what they give. Such a task cannot use `SEND` and `RECEIVE` without `TERMID`, nor
`EIBTASKN`, `EIBAID` and `EIBCPOSN`, which only CICS knows. `COMMAREA` with `CHANNEL` is refused, as the API reference does not say what the program gets then, and so is `GET CONTAINER` with
`BYTEOFFSET` which leaves more than there is room for, as it does not say whether that is `LENGERR`.
Micro Focus comes first here too: Enterprise Developer 11.0 supports about 220 commands and many options which are
refused here ([cics.md](execution/cics.md#enterprise-developer-of-micro-focus)), such as `SYSID` of `LINK` to a described remote system (distributed program link; files, queues and `START` are shipped, [cics.md](execution/cics.md#function-shipping)),
`SET` of `SEND MAP` (item 3 above), and the conversion of
the data of containers to another CCSID (which needs the conversions of z/OS in the description; code pages, `CONVERTST(NOCONVERT)` and the UTF-16 CCSIDs 1200, 1201 and 1202 are executed, [cics.md](execution/cics.md#conversion-of-containers)). Each needs what CICS
does with it from the API reference, and what it needs from the description. The labels of its pages are in
`reference/micro-focus/other-books/cics-support.tsv` (git-ignored, made from the `COBEC*.html` pages).

Of [object-oriented COBOL](dialects/compatibility/execution.md#object-oriented-cobol-of-ibm), only classes written in COBOL are executed, for IBM. A Java class, `NEW` with `USING` and
JNI would need a JVM. Translating classes to Java, where they would become Java classes, is not done yet, nor are recursive
programs which use pointers.

Of the [XML and JSON statements](dialects/compatibility/execution.md#xml-and-json), DBCS characters are missing for IBM. For documents which are not well formed, the
codes of IBM are missing, which are in the manual of z/OS XML System Services.
Never give cobc 3.2 a `SUPPRESS … WHEN` together with `TYPE … ATTRIBUTE` without a limit for the
size of files: it can write to its temporary file without end.

For IBM, using the rest of the record area after a shorter record is told only up to a statement of the same program which
is not followed and does not tell what it changes, such as `STRING` or `INSPECT`, not through items which point into the area, and not for a file whose records
all have the length of the area by their descriptions, though one which is read can be shorter. After a `READ` which fails
the whole record area is undefined as well ("READ statement notes" in the Language Reference of 6.4); that is not told.

For IBM, bytes of the rest of the record area which a program called puts there keep their marks, so a later use of
them is refused though they are defined: those after the end of an argument `BY REFERENCE`, which it can reach up to
the end of the record, and those of `GLOBAL`, `EXTERNAL` or addressed records which a statement of it changes in ways
which are not followed. Open: following what a program called changes there, in the interpreter, Java and compiled
programs alike.

For GnuCOBOL a `MOVE` of a numeric item of `USAGE DISPLAY` whose characters are not digits is refused to numeric
edited, packed, national and DBCS items, with `P` in a picture, to an item over the source, and with a sign which is
not valid from a subscripted source to more than one item. Java refuses more: such characters to a zoned item or an item of
characters, and a negative zero to a signed zoned item. cobc 3.2 moves the characters there by rules which
are not followed yet, see "MOVE of DISPLAY numbers which are not digits" in [compatibility.md](dialects/compatibility/README.md).

Rules which differ between compilers go into `crates/cobaltite-rules/src/run.rs`. What
GnuCOBOL does is found out by running cobc, never by reading the source of
libcob, which is under the LGPL. `crates/cobaltite-interp/examples/fuzz_cobc.rs`
compares random programs; it does not make any with files yet.

## Compile programs

`cobaltite compile` makes native programs with LLVM, as [native.md](translation/native.md) tells. It
compiles all programs of the COBOL 85 test suite: 392 by the rules of `IBM`, and 403 by those of
`GC` and of `ISO:1985`. Next, for programs beyond the suite:

- Object-oriented COBOL (in progress, cf: native OO of Micro Focus, as far as `cobaltite run` executes it).
- Windows: the tests of GitHub Actions are to show whether the linker warns that the C runtime
  of clang (`libcmt`) is not that of the runtime (`/MD`), which `-fms-runtime-lib=dll` would
  change, and whether clang adds `.exe` to `-o prog`; [native.md](translation/native.md#windows) tells
  what is known.
- The COBOL 85 test suite compiled on Windows (`COBALTITE_NIST_COMPILE=1` of `tests/nist.rs`).
- Speed: binary, `DISPLAY` and packed numbers are computed in the code
  ([native.md](translation/native.md#how-it-is-made), "Numbers in the code"). Division by anything but a
  constant, and all division where the rules do not limit the decimals of a quotient (GnuCOBOL
  and Micro Focus), still go through the runtime, as does `PERFORM`. `ROUNDED` and
  `ON SIZE ERROR` are in the code: rounding shifts half away from zero, and a value which does
  not fit goes back to the runtime as a literal, so that the size error takes the path it always
  took.

## Subsystems and databases still to come

Decided 2026-12-21: these are to be done; they are drawn in grey in [architecture.svg](start/architecture.svg). Each starts with research of the manuals (ledger T0062–T0068). The design is in [input.md](using/input/interpreters.md#the-interpreter-of-plsql): one shared frame of embedded SQL (host variables, SQLCA, answers), and for each database its own interpreter of its procedural language, in its own crate, after its manual and error codes. As for Oracle, each database then chooses what runs its procedural SQL: the database, the interpreter, or the answers of the description.

- Db2: `EXEC SQL` against a real Db2 database, as Oracle is reached through ODPI-C and JDBC. Today Db2 statements run only with the answers of a [description](using/input/sql.md#sql).
- OpenESQL: `EXEC SQL` against databases through ODBC (SQL Server, PostgreSQL, Db2 and others), as OpenESQL of Micro Focus does. Today only with the answers of a description.
- An interpreter of SQL PL, the procedural language of Db2: compound statements, handlers, cursors, dynamic SQL, with the SQLCODE and SQLSTATE of Db2; its own crate, not a mode of the PL/SQL interpreter (input.md). After the Db2 path.
- An interpreter of T-SQL, for the procedures of SQL Server which COBOL programs call through OpenESQL (variables, IF and WHILE, TRY/CATCH, functions, temporary tables), only as far as programs need it (input.md). After the ODBC path.
- DL/I under CICS: a status of `EXEC DLI` which the program does not get ends the task with the abend DH and the status (CICS/MVS 2.1.2 Messages and Codes, SC33-0514-2, 1991, p. 263), which `HANDLE ABEND` would get; today it is refused, naming the code, as the abend does not reach the machinery of CICS in the interpreter and in compiled programs (`exec_dli` of cobaltite-description, `cbl_dli` of cobaltite-native). T0368.
- IMS TM: message queues (`GU`, `GN`, `ISRT`, `CHNG`, `PURG` on the I/O PCB and alternate PCBs) and MFS formats, beside DL/I of IMS DB, which is executed.
- IBM MQ, the steps still open: answered by a description (`[mq]` in mode "mock"), and tests which run the same programs with it and with the mode "ibm-mq"; Cobaltite's own MQI after the IBM MQ manuals, checked against the real queue manager; MQCNO version 2 to 5 and MQOD and MQPMO version 2 and later, which have pointers. Done: the CFG/DFD export of 18 calls ([graph-export.md](ai/graph-export/README.md#ibm-mq); open there: MQCTL, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP, MQSTAT, MQSUBRQ, MQCB_FUNCTION and the fields of MQOD in the data flow, [evidence.md](evidence/cics-mq.md#ibm-mq-calls)), and the mode "ibm-mq", which passes 12 calls to a real queue manager from `cobaltite run` and from compiled programs alike, refuses the others with their pages, and which Java refuses ([communication.md](execution/communication.md#ibm-mq-the-mode-ibm-mq)). A modern broker only as a transport later.
- `CBL XOPTS(...)` without the option `CICS` says that the program has no CICS commands (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 86); a program with `EXEC CICS` and such a card is executed all the same, as nothing checks which commands the translator was told to take ([translator options](execution/cics.md#translator-options)).
- `EXEC CICS` and `EXEC DLI` under `CHARSET"EBCDIC"`, which `DIALECT"ENTCOBOL"` sets: refused today; first find out whether the IBM dialect of Cobaltite runs in EBCDIC.
- OpenTP1 of Hitachi, a transaction monitor as CICS is: its services called by `CALL` (RPC, transactions, MCF messages, DAM and TAM files, and XATMI and TX of X/Open), answered by a description. Today only its copybooks are known (`opentp1_copybooks` in crates/cobaltite-backend/tests/project.rs). High priority (user, 2026-12-21). Also its DML under `--dialect HITACHI` (`HITACHI-run.toml`):
  - `CD`, `SEND`, `RECEIVE`, `ENABLE` and `DISABLE`, the data communication function, which COBOL2002 only parses and whose meaning OpenTP1 defines (3021-3-605-60, chapter 8);
  - `COMMIT` and `ROLLBACK`, which OpenTP1 adds to them as its DML, only with TP1/Server Base (3000-3-D55-A0, chapter 3).

## Behaviour no manual settles (2026-12-24)

The policy refuse / measured / unguaranteed is in [unspecified-behaviour.md](unspecified-behaviour.md); its module is implemented, and no place asks it yet. Open:

- `SELDOM_NEEDED` replaced by the resolver, and the rules read for other subjects split.
- The 490 places of [unspecified-inventory.tsv](unspecified-inventory.tsv) moved onto the resolver, area by area.

## Layouts at versions whose storage rules are not known (T0415)

`layout` and `run` refuse a version of a dialect at which its storage rules are not known to hold, and `check` warns
([dialect-versions.md](dialects/dialect-versions.md)). Two places still show layouts by the rules of the dialect at any
version, without a word:

- the hover of the language server (`apps/cobaltite-lsp/src/analysis.rs`, the offset and length of an item);
- the inspector of the desktop application (`apps/cobaltite-gui/src/inspector.ts`).

They should say that the storage rules are not known at that version (`cobaltite_project::storage_unknown`), or not
show the numbers.
