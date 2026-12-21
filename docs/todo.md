# To do

The open items, by area.

Related: [evidence](evidence.md) · [compatibility](compatibility.md) · [all docs](README.md)

## Analyze on the COBOL of the tests

`analyze` on the complete programs of the tests found no crash and no error
([graph-export.md](graph-export.md#the-cobol-of-the-tests)). Not tried yet:

- The texts which `crates/cobaltite-interp/tests` and `crates/cobaltite-java/tests` build with
  `format!` from fragments (for example the `data` and `procedure` of `lowered`), as they are not
  complete programs in the files.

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

What was found and measured is in [corpus.md](corpus.md#programs-from-practice-2026-12-19).

- C6. Memory: measure the peak on a program of real size, the size of the programs of the project of the
  feedback, not 200 copies of one copybook. Go on only if that does not fit. The four steps done so far and
  what is left (the tokens of the lines, split and joined) are in
  [performance.md](performance.md#memory-of-a-program-with-many-copy-statements-2026-12-21).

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
[input.md](input.md#what-statements-and-directives-of-procobol-do-here); what is refused, with the manuals
checked, in [input.md](input.md#statements-of-procobol-which-are-refused) and under
[A database for Pro\*COBOL](input.md#a-database-for-procobol). Still open, of the Pro\*COBOL cells of the version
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
    Java. `[database]` through JDBC is in docs/java.md, "A database through JDBC", with what the driver does
    otherwise than OCI and is refused. Medium priority since 2026-12-20.
    - The other one is in `NOT_YET`: the blocks of the interpreter of PL/SQL, #40.
    - Characters other than ASCII in data and national items are done in Java (docs/java.md): data are bytes,
      one character to a byte in the Java strings, and written as their bytes; the character sets of
      `NLS_LANG` and `NLS_NCHAR` are those of `sql/nls.rs`, with the mappings of Oracle Free 23.26.4 for the
      Japanese sets; `PIC N` items are UTF-16 with the first byte first. The six tests of `cases.rs` that
      waited for these run in Java; with the database, nls, varsend and descvals pass in Java too.
    - LOB locators with a database are done in Java: lob, loberr, lobfile and lobload display the same and
      send the same lines to the log (docs/java.md, "LOBs with a database"). Host tables of locators stay
      refused, as in Rust.

40. Interpreter of PL/SQL (the second step, after PL/SQL by its answer and by the database), of `[database] plsql = "interpreter"` with
    `kind = "oracle:23"` (input.md, "The interpreter of PL/SQL"). Unit 9 (c2) ended the item; near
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
        evidence.md#plsql-binary-float, input.md);
      - HEXTORAW, RAWTOHEX and UTL_RAW (all its functions and constants; CONVERT of four
        character sets) in src/utl_raw.rs, tests/cases/utl_raw.toml, evidence.md;
      - USER, UID, SYS_CONTEXT and SYS_GUID, from the database or from `[database.session]` of
        the description (Rust and Java read the same keys), in src/session.rs,
        tests/cases/session.toml, input.md, evidence.md#plsql-session-functions;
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
        (tests/versions.rs, evidence.md#plsql-versions, input.md);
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
        time zone file of the database (evidence.md, plsql-time-zones); DBMS_LOB is done for the
        LOBs of a block, input.md; the LOB of a Pro*COBOL locator bound in a block stays refused),
        and the Java side (#39).
      - of BINARY_FLOAT and BINARY_DOUBLE (evidence.md#plsql-binary-float): the other SQL functions
        of them, whose results are of their types (SQRT(2d) is 1.4142135623730951E+000, ROUND(2.5d)
        2.0E+000; each to be measured); CAST to and from them; TO_NUMBER of them with a format and
        the TME format in TO_NUMBER; BULK COLLECT of their columns and their NaN and infinities into
        a NUMBER by FETCH (the column type has to reach the conversion, as for SELECT INTO); them in
        USING of dynamic SQL; UTL_RAW.CAST_TO_BINARY_FLOAT and CAST_TO_BINARY_DOUBLE, which give a
        NUMBER and should now give values of these types (then NaN and the infinities need no
        refusal), and CAST_FROM_BINARY_* of them. An infinity or a value of 1.0E+126 or more into a
        NUMBER stays refused: Oracle Free 23.26.4 makes a NUMBER shown as ~.
    - IvorySQL PL/iSQL and orafce only for the structure, not as evidence of what PL/SQL does.


41. The byte order of the length fields of EXEC SQL VAR ... IS VARCHAR, VARRAW, LONG VARCHAR and LONG VARRAW with
    little-endian rules (Micro Focus). They are read high-order byte first, as `PIC S9(4) COMP` (4-21), while the
    buffers of Method 4 use the order of the machine ([input.md](input.md), "More of Method 4").
    No page says whether `COMP-5=yes` converts a length field which the program declares itself ("potential host
    variables", Getting Started for Windows 10.2, 2-2). Search the platform manuals further; then read them in the
    order of the machine or refuse COMP there, with a test.

`PREPROCESS(cobsql)` of Micro Focus is still refused. The manuals have been searched (ledger T0070), and the
facts are in [compatibility.md](compatibility.md#cobsql-of-micro-focus). To be done, each with a test that names
its page:

- Directives: END-COBSQL, END-C and END end the COBSQL options; without ENDP the rest goes to COBSQL and not to the
  compiler (qfm1742952511753, vso1742952352784); the short names CSQLT, CST, CSP, DEB and DIS (vso1742952352784).
  Tests: `cobsql_end_markers`, `cobsql_without_endp`, `cobsql_short_names`.
- A COBSQLTYPE other than SYBASE or INFORMIX-NEW (none, ORACLE, ORACLE8, ORA, ORA8 or a wrong value) sets
  `sql = "oracle"`; only the last COBSQLTYPE counts, and a wrong last one gets the warning of CSQL-I-003
  (pbg1742952534367, xqe1742952536056). SYBASE and INFORMIX-NEW are refused, as there is no precompiler of theirs here.
  Tests: `cobsql_type_chooses_oracle`, `cobsql_last_type_counts`, `cobsql_sybase_informix_refused`.
- The options between END-C and ENDP are Pro\*COBOL options, as `--precompiler-option` is
  ([input.md](input.md#options-of-procobol)); test `cobsql_options_reach_pro_cobol` (qfm1742952511753). Their order
  against the project and the command line is to be decided, as no page tells it.
- Options which only change listings, messages, debug files or the build do nothing: DEBUGFILE, DISPLAY, KEEPCBL,
  SQLDEBUG, TRACE, VERBOSE, HSFTRACE, SQLBGP, STOPCHK, CSTART, and BELL, BRIEF, CONFIRM, LIST, WARNING
  (vso1742952352784, ysj1742952534248); test `cobsql_options_which_do_nothing`. XAID (Enterprise Server) is refused.
- CSTOP (kzt1742952534548), the rollback at an abnormal end, is refused until a test shows that every path rolls back
  then: Rust with ODPI-C, Java with JDBC, and the description; or it is done as an explicit rollback. Oracle rolls back
  the transaction of a failed program (Pro\*COBOL 26ai, 3.5). Test `cobsql_cstop`.
- COMP and COMP-4 of Working-Storage become COMP-5 by default, only in a Declare Section with MAKESYN, not at all
  with NOMAKESYN or KEEPCOMP (fcx1742952535182, vue1742952535100). Open: how DECLARE_SECTION and MODE=ANSI limit it
  (wsr1742952511382), BINARY items with `comp5=yes` (znh1742952511316), and the "provided automatically" of Oracle's
  guide for MAKESYN (Pro\*COBOL 26ai, F.1). This waits for COMP5 of Pro\*COBOL, which stays refused ([input.md](input.md#comp5-and-format), ledger T0069). Test
  `cobsql_comp_to_comp5`.
- Refused with COBSQL: object-oriented and nested programs (qzy1742952329320), a SOURCEFORMAT other than FIXED,
  VARIABLE or TERMINAL (zak1742952538582, mwm1742952510851), the items which Pro\*COBOL 8 rejects outside copybooks
  (pointers, level 88, ..., usv1742952511467), `*>` comments in the Data Division (wsr1742952511382), and `==` in a
  `$SET`. Test `cobsql_refused_programs`.
- `cobsql.dir`, which COBSQL reads from the current directory or COBDIR (vpw1742952351254): read it, or refuse a
  program for which one exists. Test `cobsql_dir`.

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

Coverage is done in the interpreter, in compiled programs and in Java: see [coverage.md](coverage.md) and
[graph-export.md](graph-export.md) for the positions and ids. What is left of what was asked for on
2026-12-17:

- Unit tests, beyond what `cobaltite test` does ([mfunit.md](mfunit.md)): the reports of a test case which
  failed, once a page shows them (none of the English and Japanese pages of 5.0 to 12.0 does,
  [evidence.md](evidence.md#mfunit-failed-test-cases)); metadata, data-driven tests and fixture files of
  MFUnit, whose items no page declares. Coverage of the test cases is done ([coverage.md](coverage.md#unit-tests)).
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
  - Single statements are done for the NC programs, and the last ones refused (`DISPLAY` of a number with
    `P`, `MOVE` of an edited item with `P` to a number, `INSPECT ... REPLACING` or `CONVERTING` in a signed
    number, `INITIALIZE ... REPLACING` of a group with `OCCURS` or `REDEFINES`) are translated, see
    [java.md](java.md) and `single_statements` in `crates/cobaltite-java/tests/programs.rs`. For Micro Focus
    `DISPLAY` of a number with `P` at its end is still refused (`run.display-numbers = "micro-focus"`).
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

- Decide whether the built-in copybooks other than `mq/CMQV.cpy` may be published: the 36 which
  reproduce vendor declarations and the 6 of our own text whose names come from the vendors' lists
  (a legal question; `crates/cobaltite-copybooks/tests/licence.rs` lists them by class).
- Keep the attribution to Koopa and its licence.
- Check the name Cobaltite in the trademark registers of the EU (TMview) and Japan (J-PlatPat)
  before anything is published.
- Clean the git history before the repository is made public, or a crate, extension or release
  is published: removing a file from HEAD does not remove it from the history. Use `git filter-repo`,
  or publish from a fresh repository without history. Files that may not be published
  (docs/evidence.md#nist-suite-and-copybooks-licence):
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

For IBM, 12 programs stay refused because they use record bytes which READ left undefined; the user
decided on 2026-12-22 to keep refusing them ([evidence.md](evidence.md#ibm-rest-of-area), with the
check of all 14: none lets the bytes decide a PASS or FAIL). Still open: IX217A and SQ224A only copy
the whole record to an item as long as the area and later look only at bytes which the record had.
They could run if the marks went with a `MOVE` to its target and only a later use were an error, as
for bytes which are not known (`cobaltite_runtime::unknown`); that is a change of the rule for all
three back ends.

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

The window syntax of ACUCOBOL-GT (`PREPROCESS"window1"`, BKUIUIWNSY of Visual COBOL 11.0) is executed on the screen of
Micro Focus, but for what the pages leave open (compatibility.md). Still to do: check when the source is read that the
statements and `EXIT PROGRAM` are each alone on a line, the fixed format, no `COPY REPLACING` or `REPLACE`, and ANS85
(BKUIUIWNSYS004); search other manuals of ACUCOBOL-GT for the characters of `BOXED`, `SHADOW`, `DISPLAY LINE` and
`DISPLAY BOX`, and for the colours of a window.

The XML syntax of Micro Focus: check the other limits of HRLHLHXMLS16 (no level 78 in an `XD`, no `AT END` or
`INVALID KEY`, names beginning `PREXML--`). XML
Extensions (GUID-94C902E2) wait for the text of `lixmlall.cpy`, `lixmlrpl.cpy` and `lixmldef.cpy` or for another
manual which tells what its statements do as syntax; see compatibility.md for what was searched.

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
  2026-12-19: compatibility-notes.md#micro-focus-diagrams).
  - Enterprise Developer 2.1 to 2.3 are partial versions of the book (compatibility-notes.md#micro-focus-2x):
    498 of 677 families in 2.1 and 2.2, 505 in 2.2 Update 1, 512 in 2.2 Update 2, 531 in 2.3 (2026-12-21). To make them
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
        below 18; from 19 `OPERATOR-ID` B-NOT, B-LEFT and
        B-RIGHT and `UNBOUNDED`). `TRY` is settled by the text of the English page (CATCH without identifier from 16, docs/evidence.md);
      - `lrpdf605` (relation condition), `lrpdf307`, `lrpdf607` and `lrfrnt01` still to read.
    - read the families still without 2.x (pages which the 2.x folders lack) and give each its 2.x
      versions, an `@<versions>` spec or `before:`;
    - give `before:` to each family which 2.x lacks, so that `partial` can drop 2.x and `by_level` start at
      2.1; then rewrite the `before:` lines written for 3.0 whose syntax came at 16 to 18 (as `SUPPRESS` of
      XML GENERATE, level 18; section parameters, 22), as they would apply to 16 and 17;
    - empty `PARTIAL_OPEN` (27 families, with `INVOKE` and format 3 of `PERFORM` since 2026-12-20, and six
      JVM families whose pictures of 2.1 to 2.2 Update 2 draw less than 2.3, docs/evidence.md) with
      marks of the grammar for 16 to 18;
  - Next after them: Server Express 4.0 SP1 (English, the whole Language Reference with its images), then the
    chapters of Object COBOL 4.1, the same way. Not the scans of LEVEL II COBOL, whose OCR is garbled.
- Syntax of Object COBOL 4.1 and before (◐ "in part", note ³): the Language References here are listed with
  their pages and images in compatibility-notes.md#micro-focus-diagrams. Levels 2 to 9 and 13 to 15 have none
  here or in the archives searched (README of reference/). All diagrams before 3.0 are images (GIF, or the
  scans of LEVEL II COBOL), none is transcribed.

## Execute more of COBOL

**Micro Focus comes first.** What is still not known of how it executes programs, after all the manuals here were
searched, is in [semantic-rules.md](semantic-rules.md#run-time-rules): programs which depend on it are refused, and
only a new manual can change that. All the old manuals which the Wayback Machine has are fetched and were searched for it
([evidence.md](evidence.md#mf-old-manuals-download)).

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

Of `EXEC CICS`, [cics.md](cics.md#commands) has what is refused: of entry-sequenced files, `SYNCPOINT ROLLBACK` of a
new record, and `REWRITE` with another length, as the API reference does not say what then. With `RRN`, `WRITE` to a number which has a record is refused,
as the API reference only has `DUPREC` for a key which is there, and so are `GENERIC` and `KEYLENGTH`, for which it has
no condition.
The first program of the task cannot be given a channel. Of a task which `START` starts, a time just six hours before now is
refused, as "Expiration times" only says "within the previous six hours", and so are `RETRIEVE` and `ASSIGN STARTCODE` after
`START CHANNEL`, for which it does not say what they give. Such a task cannot use `SEND` and `RECEIVE` without `TERMID`, nor
`EIBTASKN`, `EIBAID` and `EIBCPOSN`, which only CICS knows. `COMMAREA` with `CHANNEL` is refused, as the API reference does not say what the program gets then, and so is `GET CONTAINER` with
`BYTEOFFSET` which leaves more than there is room for, as it does not say whether that is `LENGERR`.
Micro Focus comes first here too: Enterprise Developer 11.0 supports about 220 commands and many options which are
refused here ([cics.md](cics.md#enterprise-developer-of-micro-focus)), such as `SYSID` of `LINK` to a described remote system (distributed program link; files, queues and `START` are shipped, [cics.md](cics.md#function-shipping)),
`SET` of `SEND MAP` (item 3 above), and the conversion of
the data of containers to another CCSID (which needs the conversions of z/OS in the description, and for 1201 and 1202 their byte orders; code pages and `CONVERTST(NOCONVERT)` are executed, [cics.md](cics.md#conversion-of-containers)). Each needs what CICS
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

## Subsystems and databases still to come

Decided 2026-12-21: these are to be done; they are drawn in grey in [architecture.svg](architecture.svg). Each starts with research of the manuals (ledger T0062–T0068). The design is in [input.md](input.md#the-interpreter-of-plsql): one shared frame of embedded SQL (host variables, SQLCA, answers), and for each database its own interpreter of its procedural language, in its own crate, after its manual and error codes. As for Oracle, each database then chooses what runs its procedural SQL: the database, the interpreter, or the answers of the description.

- Db2: `EXEC SQL` against a real Db2 database, as Oracle is reached through ODPI-C and JDBC. Today Db2 statements run only with the answers of a [description](input.md#sql).
- OpenESQL: `EXEC SQL` against databases through ODBC (SQL Server, PostgreSQL, Db2 and others), as OpenESQL of Micro Focus does. Today only with the answers of a description.
- An interpreter of SQL PL, the procedural language of Db2: compound statements, handlers, cursors, dynamic SQL, with the SQLCODE and SQLSTATE of Db2; its own crate, not a mode of the PL/SQL interpreter (input.md). After the Db2 path.
- An interpreter of T-SQL, for the procedures of SQL Server which COBOL programs call through OpenESQL (variables, IF and WHILE, TRY/CATCH, functions, temporary tables), only as far as programs need it (input.md). After the ODBC path.
- IMS TM: message queues (`GU`, `GN`, `ISRT`, `CHNG`, `PURG` on the I/O PCB and alternate PCBs) and MFS formats, beside DL/I of IMS DB, which is executed.
- IBM MQ: the calls of the MQI (`MQCONN`, `MQOPEN`, `MQPUT`, `MQGET`, `MQCLOSE`, `MQDISC`), first answered by a description, a real queue manager later. Today MQ is only in the copybook table of [compatibility.md](compatibility.md).
- IBM MQ in steps: first in CFG/DFD export (done for 18 calls with the parameters and directions of their IBM MQ 9.4.x pages, [graph-export.md](graph-export.md#ibm-mq); open: MQCTL, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP, MQSTAT and MQSUBRQ, whose pages are not yet read, and the fields of MQOD in the data flow, [evidence.md](evidence.md#ibm-mq-calls)), then answered by a description (`[mq]` in mode "mock"), then Cobaltite's own MQI after the IBM MQ manuals, checked against a real IBM MQ (IBM MQ Advanced for Developers in a container on the EC2 box; licence checked 2026-12-22, plan in [communication.md](communication.md#ibm-mq-against-a-real-queue-manager)); a modern broker only as a transport under it later. MQENC_NATIVE is refused where no manual gives it (Micro Focus on Linux and AIX). See [precompilers.md](precompilers.md#subsystems-the-product-decides-not-the-dialect).
- IBM MQ, before the first run against a real queue manager ([communication.md](communication.md#ibm-mq-against-a-real-queue-manager)): the user, as licensee, accepts L-HYGL-6STWD6 (IBM MQ Advanced for Developers 9.4: the image 9.4.5.1-r1, the C client 9.4.5.1, and `com.ibm.mq.allclient.jar` with the jars it requires, copied from the image for the Java tests); unclear: whether automated tests count as "unit testing" under the developer licence (no version of the licence defines it; the only answer found from an IBM employee, mq-container issue #484, says a test pipeline beyond unit testing should be licensed; the user decides as licensee); `tools/mq-qm.sh` refuses every image but the pinned 9.4.5.1-r1 (the 9.4.0 and 9.4.1 images are under L-CLXQ-ADXTK3); choose the MQI calls of the first tests (`MQCONN` to `MQDISC`), each with the page ID of the IBM MQ manual. The jar on Maven Central is not used: it comes under L-ASCR-N5A7RX, where testing without a paid entitlement is the 90-day evaluation licence i125-5543-06. The pinned 9.4.5.1 collects no usage data (that begins with IBM MQ 10.0.1) and needs no licensing tool.
- The translator options of CICS as directives: `CBL XOPTS(...)` of CICS TS and `CICSECM(...)` of Enterprise Developer; `LINKAGE` and `DLI`/`EXECDLI` taken, the others refused with their pages.
- `EXEC CICS` and `EXEC DLI` under `CHARSET"EBCDIC"`, which `DIALECT"ENTCOBOL"` sets: refused today; first find out whether the IBM dialect of Cobaltite runs in EBCDIC.
- Hitachi and Fujitsu have no communication module of ISO (Hitachi's `CD`, `SEND` and `RECEIVE` belong to OpenTP1): a run rule with tests.
- OpenTP1 of Hitachi, a transaction monitor as CICS is: its services called by `CALL` (RPC, transactions, MCF messages, DAM and TAM files, and XATMI and TX of X/Open), answered by a description. Today only its copybooks are known (`opentp1_copybooks` in crates/cobaltite-backend/tests/project.rs). High priority (user, 2026-12-21).
