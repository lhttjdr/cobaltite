# Translating to Java: how it works

How COBOL is translated to Java, for those who change `crates/cobaltite-java`.

Related: [native](native.md) · [compatibility](../dialects/compatibility/README.md) · [all docs](../README.md)

For those who change `crates/cobaltite-java`. What is supported is in
[compatibility.md](../dialects/compatibility/README.md#translating-to-java).

## Aims

- The Java code is to be read and maintained by people. It is not a way to run
  COBOL: that is what `cobaltite run` is for.
- Paragraphs become methods, groups classes, level 88 a method `isXxx()`, and
  comments are kept. Where COBOL makes the code ugly, only that place is ugly.
- The program never does something else silently. Where it can, there is a note;
  what is not supported is refused with an error, never translated roughly.
- The rules which are only assumed are named on the error output when a program is translated, as `compile` does it, not in the Java code.
- There is as little runtime as possible: `Cobol.java`, and those of
  `CobolFile.java`, `KeyedFile.java` (indexed and relative files), `CobolSort.java`,
  `HexFloat.java` (floating point of IBM), `Functions.java` (`SQRT`, `RANDOM` and the like) and
  `CobolMarkup.java` (JSON and XML) which the programs need. `main` reads the description of the input of every
  run, so a program with a `main` also needs
  `CobolDescription.java` and what it uses: `CobolSql.java`, `CobolDatabase.java`, `Unspecified.java`, `HexFloat.java`
  and `Functions.java`.

## Where things come from

The structure comes from the syntax tree, and the meaning from
`cobaltite_ir::lower()`; the two are matched by their positions in the source, with the statements
which copied them in (`COPY`, `EXEC SQL INCLUDE`, `-INC`, `++INCLUDE`), so that a file copied several times into the `PROCEDURE DIVISION` is a place of
its own in each copy (`position` in `syntax.rs`, as `source_place` of the IR). The
interpreter decides what is right, and the tests compare with it.

`translate()` gets all programs at once, as they can call each other:

1. All are lowered. What needs a rule of a compiler which Java has nothing for is
   refused with the name of the rule (`rules.rs`). The items of all programs
   in a source unit get numbers which none of the others has (`nest.rs`).
2. `World` (`calls.rs`) has the names, the classes, and who calls whom.
   Recursion is refused. It also finds which parameters share storage
   (`sharing.rs`).
3. The units (`procedures.rs`) and the fields (`data.rs`) of all are found, those
   of a nested program after the ones around it.
4. The methods are written, those of nested programs first. Only then it is known which groups are used as a
   whole, and so need `text()` and `set()` (`stored.rs`).
5. The declarations and the classes are written.

## Decisions

### EXEC SQL

- `EXEC SQL` stays pure Java: no JNI and no native library.
- The rules of EXEC SQL have two implementations:
  - `cobaltite_description::sql` in Rust, which `cobaltite run` and compiled programs use;
  - `CobolSql.java` with `CobolDescription.java` in Java.
- The Java one follows the Rust method for method, with the Rust names in comments (`Memory::bytes`
  and the like), and the same texts of errors and of what a description of the input records.
- The shared tests keep the two the same:
  - `crates/cobaltite-interp/tests/sql/cases.rs` holds the tests of EXEC SQL, pinned to the
    pages of the manuals;
  - `crates/cobaltite-java/tests/sql.rs` includes that file: each test runs with the interpreter,
    then its program is translated and run as Java;
  - what is displayed, why the run ends, and what the description records for each statement
    (its text, the dynamic statement, the values of host variables and SQLCODE) have to be the
    same byte for byte.
- A test which Java does not run yet is in `NOT_YET` of `crates/cobaltite-java/tests/sql.rs`,
  with why; `not_yet_are_tests` checks that each name is one of `cases.rs`.
- The description of the input is the file which the environment variable `COBALTITE_INPUT` names, as for
  a compiled program, or the system property `cobaltite.input`. Without one a program with `EXEC SQL` ends
  before it starts, as `run` does.
- With a description of the input a program finds its files as `run` and compiled programs do
  ([input](../using/input/README.md), the keys `files` and `other-files`), also without `EXEC SQL`:
  - `files` places a file by the name to which it is assigned, from the folder of the description, in that
    case or in other ASCII case;
  - without `other-files = "environment"`, opening a file which `files` does not place ends the run with the
    message of `run`, after what the program did before;
  - with it, such a file is found by its name, as without a description.
  - `main` reads the description before the program starts whenever one is given (`CobolDescription.describe`),
    so what Java refuses of it is refused before anything runs. A program which runs without the `main` of a
    translated program, as one translated separately and started by Java code, reads it before its first statement
    (`Cobol.describe` at the start of `run`).
  - With a description the date and the time are its `now`, as in `run` (`Cobol.time`): stopped at a moment, or
    `"computer"`; without `now` a program which asks for them (`ACCEPT FROM DATE` and the like, `CURRENT-DATE`,
    `WHEN-COMPILED`, `SECONDS-PAST-MIDNIGHT`) ends there with the message of the interpreter. `tick`, which lets a
    stopped time go on, is refused (test `description_without_sql_files_or_stop_docs_using_input`).
  - Test: `files_which_the_description_places_docs_using_input` (`crates/cobaltite-java/tests/files_and_calls.rs`),
    which runs the same programs in the interpreter and in Java.
- A statement is a `CobolSql.Statement` constant made from the IR. Where it runs, the generated
  code gives `CobolSql` the `Cobol.Area` of each host variable, and `CobolSql` reads and writes
  those bytes as the program does.
- Bytes whose value is not known, as with `UNSAFE_NULL=YES` or the statistics of the ORACA, end
  the program where they are read, as in the interpreter.
- Data of characters other than ASCII: the characters of a data item are one Java `char` for each byte
  (X'00' to X'FF'), and `DISPLAY` writes their bytes as they are (`Cobol.outPrint`, `Cobol.errPrint`), so
  that the bytes are the same as those of the interpreter. A literal, a figurative constant or an initial
  value has any byte.
- Two uses of national data are refused by the translation: a `MOVE` to a national-edited item, and a number with
  `USAGE NATIONAL` by itself. As parts of a group they are translated.
- National items (`PIC N`, UTF-16 with the first byte first) and the character sets of the client of
  Oracle: a `PIC N` item holds its UTF-16 bytes, and `MOVE` to it, and a comparison with it, convert as the
  interpreter does (`Cobol.nationalOf`, `Cobol.nationalPad`, `Cobol.compareNational`: non-national text
  is UTF-8, and the shorter gets national spaces X'0020' after it). The sets of `NLS_LANG` and `NLS_NCHAR`
  are those of `sql/nls.rs` (Pro\*COBOL Programmer's Guide 12.2, 4.33, 4.34): US7ASCII, AL32UTF8, UTF8,
  JA16SJIS, JA16SJISTILDE, JA16EUC, JA16EUCTILDE and AL16UTF16. The Japanese sets are those of Oracle AI
  Database 26ai Free 23.26.4.0.0: the mappings of the JDK character sets `windows-31j` and `EUC-JP`, with
  the wave dash and the others which the TILDE sets map as `nls.rs` says, the one-way codes of `ONE_WAY_SJIS`
  and `ONE_WAY_EUC`, the user-defined characters X'F040' to X'F9FC' of Shift_JIS, and the refusals of
  X'EAA5' to X'EAFC' and of bytes without a character. Tests: the programs nls with the database and varsend
  and descvals; tests of `cases.rs`: `literals_in_the_encoding_of_the_source`,
  `host_text_in_the_character_set_of_the_client`, `var_and_arraylen_of_pro_cobol`, `ansi_types_of_bytes`,
  `warnings_of_pro_cobol` and `oracle_method_4`.
- Parameters of the first program (`parm` and `parameters` of the description, as `given.rs` fills them):
  - `main` hands the parameter areas to `CobolSql.parameters`, which fills each with the values of the
    description and the rest with spaces, low-values, the initial values or bytes not known (`rest`);
  - the texts of `parm` and `parameters` go in as the bytes of their characters in the encoding of the source,
    as in the interpreter and native code (`given::text_bytes`, `give_in`; GUID-12D27CD2): a
    character with no code there, or more than one (∪ is X'81BE' and X'879B' of Shift_JIS), is refused with
    the same message (`CobolSql.textBytes`, which builds the codes of Shift_JIS and EUC-JP from `Cobol.nameOf`).
    The length of `parm` counts those bytes when the program starts; the parse counts characters. A national item
    gets UTF-16. Other encodings than UTF-8, Shift_JIS, EUC-JP, ISO-8859-1 and US-ASCII are refused for texts other
    than ASCII with a "not supported in Java" message, although the interpreter writes them. The user-defined characters of Shift_JIS (U+E000 to U+E757)
    go back to X'F040' to X'F9FC', as in cobaltite-core; ¥, ‾ and − have no code which decodes back
    and are refused, as there. A message names the item as the description
    writes it, and writes the text as Rust's `{:?}` does (`CobolSql.printable`: a table of the code points Rust
    escapes, which the test `debug_escapes_what_rust_escapes` checks against the Rust that builds it). Tests: the
    `description_texts_*` tests
    of `crates/cobaltite-java/tests/sql.rs`, checked against the
    interpreter, with ソ (X'835C') and 表 (X'955C');
  - the items are those of the interpreter, `given::Item` of the data of the IR, with their kinds, tables and BASED
    records, so a value goes in as `given::give_in` puts it:
    - a number goes into a number item, and floating point takes only a number;
    - a JUSTIFIED RIGHT item gets a text at its right end;
    - a pointer or an object reference takes only its bytes, and is NULL with `rest = "spaces"` and `"initialized"`;
    - subscripts name an occurrence, and `rest = "initialized"` puts ZERO into each occurrence of every number,
      floating-point and numeric-edited item (`Z9` gets ` 0`);
    - the names are those of the program in its characters, also in messages;
    - a name of another area, or of a parameter after the one being filled, is refused with the interpreter's words.
    Tests: the `description_parameters_*` tests of `crates/cobaltite-java/tests/sql.rs`, checked against the
    interpreter;
  - the program is called with what the description gives, and only with that: with `parm` the 2 bytes of
    the length and the bytes of the text, with `parameters` the bytes of each record (a longer REDEFINES after it
    goes beyond them), and without the parameters left out at the end. `Cobol.reach` checks
    each place of a parameter which a statement uses, read or written, as `range_at` of the interpreter does: before the statement if it
    gets there in any case, else where the operand is evaluated, as in the second part of `K > 0 AND T(K)` or in `STRING` before an overflow. It has the
    words of the interpreter: `C goes up to byte 102, but the program was called with something of 6 bytes`, `Q is used, but the
    program was called without it`. Tests: `description_parm_shorter_than_the_parameter` and
    `description_parameters_shorter_than_their_area` of `crates/cobaltite-java/tests/sql.rs`;
  - a byte not known is a character of the private use area (`\uE000` on), one for each reason, so that
    MOVE, STRING, UNSTRING and INSPECT carry it as they carry any character;
  - where the interpreter checks (`unknown.rs` and `strings.rs` of the interpreter), the Java does too:
    before a statement which reads an item (`Cobol.known`; `Cobol.knownIfFound` where a subscript, a part or an
    address can be one for which there is no such place, which is left to the statement), in conditions, and where STRING, UNSTRING,
    INSPECT and TRIM compare or delimit; the message names the item, as the interpreter's does;
  - the SQL side finds those characters as unknown ranges, for the partial text with PART;
  - only the first program with parameters has these checks, so other programs translate as before.
  Without a description the first program has none of its parameters: `main` says so in `argumentsGiven`, and the run ends at the statement or comparison which uses one, with `P is used, but the program was called without it` (HRLHLHPDF620S001). `ADDRESS OF` such a parameter is `NULL`, as it uses none of its bytes. A statement which need not get to all of its operands, as `STRING` after an overflow, uses a parameter only where it gets to it. With a description the same holds for the parameters which it does not give. Java code which calls the class of the program itself is not affected. Tests: `crates/cobaltite-java/tests/first_without_parameters.rs`, `refused_when_run.rs`.
  Test: `text_known_in_part` of `cases.rs`.
- Java keeps refusing `plsql = "interpreter"` for now: the database and the answers of the description (`"database"` and `"mock"`) run the blocks of PL/SQL in Java too, and the interpreter of PL/SQL is optional and comes second.

### JSON and XML

`JSON GENERATE`, `JSON PARSE` and `XML GENERATE` do in Java what they do with `cobaltite run`: the rules of
`cobaltite_description::markup` are written a second time in `CobolMarkup.java`, method for method.

- The statement is a constant of the class, made of the JSON which serde writes of it. It has the names, kinds and
  places of the items, so the code of the statement only gives it the storage of the group.
- The records of these statements are `Cobol.Area`, as those of `EXEC SQL` are.
- `JSON-CODE`, `JSON-STATUS` and `XML-CODE` are the fields `jsonCode`, `jsonStatus` and `xmlCode` of the outermost
  program. `ON EXCEPTION` is an `if` which looks at them.
- What no manual settles is refused with the text of the interpreter, as it goes with the statement.
- While the description of the input leaves anything in storage not known, each of these statements ends the run, as in the
  interpreter. Java does not see it if only a copy outside of a `Cobol.Area` is left.

These are refused by the translation:

- `XML PARSE`;
- items whose place or length depends on an `OCCURS DEPENDING ON` which is not at the end;
- a part of a group whose length depends on an item;
- `NOT ON EXCEPTION` of a `DISPLAY`, for GnuCOBOL: without `END-DISPLAY` it takes the phrase of the statement around
  it.

The tests of the interpreter are those of Java:

- `crates/cobaltite-interp/tests/markup/cases.rs` and `unspecified.rs` hold them, with the statements measured with
  cobc 3.2 in `cobc.txt`;
- `crates/cobaltite-java/tests/markup.rs` includes both files, runs each program in both and compares what it displays
  and why it ends. `REFUSED` there names the tests with programs which the translation refuses.

### A database through JDBC

With `[database]` and its `connect` ([input.md](../using/input/databases.md#a-database-for-procobol)) the Java runtime executes the statements of
Pro\*COBOL through the Oracle JDBC driver (`CobolDatabase.java`). It sends the same texts and bind variables, in
the same order, as `run` does through ODPI-C. Where the driver cannot do what OCI does, the program is refused
with why; nothing is made up in its place.

- **The driver** is not part of Cobaltite. Put `ojdbc11.jar` (JDK 17 or later) on the class path; without it a
  program with `connect` of `[database]` ends at its first statement for the database, saying so. Tested with ojdbc11 23.26.4.0.0
  from Maven Central
  (`https://repo1.maven.org/maven2/com/oracle/database/jdbc/ojdbc11/23.26.4.0.0/ojdbc11-23.26.4.0.0.jar`,
  SHA-1 `109dbf464e05f2f1770ea05df582170f069c2d29`, under the Oracle Free Use Terms and Conditions),
  against Oracle Database Free 23.26.4.
- **`plsql`** as in Rust: `"database"`, the default with `connect`, has the database execute the blocks of PL/SQL;
  `"mock"`, the default without it, has the answers of the description stand for them. `"interpreter"` is
  refused: the interpreter of PL/SQL is not in the Java runtime.
- **`kind = "oracle:V"`**: CONNECT checks the major version of the server, as `run` does; Java reads it from
  the driver's `DatabaseMetaData`.
- **The test** is `in_java_with_the_database` in `apps/cobaltite-cli/tests/oracle.rs` (`tools/oracle-test.sh`).
  - Each program of `apps/cobaltite-cli/tests/oracle` is translated, compiled with `javac` and run with the
    database.
  - Its output has to be `<name>.out`, or `<name>.jdbc.out` where the driver writes messages otherwise (below).
  - Both runtimes write what they send into a log: `COBALTITE_DATABASE_LOG` for `run`, the system
    property `cobaltite.database.log` for Java. The two logs have to be the same, with each ROWID as
    `ROWID`, as it is another one each time the tables are made.
  - What Java refuses is in `REFUSED_IN_JAVA`, with why.
- **The codes of the text of a statement** (`CobolSql.Codes`, `Sql::codes`): Java keeps, as `run` does, the code
  which the source or the host variable of dynamic SQL has for a character which the set of NLS_LANG has at more
  than one code, such as X'8790' for ≒ (Pro\*COBOL Programmer's Guide 12.2, 4-33). JDBC takes the text as
  characters. A database of another character set converts the code to its character, so Java executes the
  text as `run` does. One of the set of NLS_LANG would keep the code (GUID-372A5104), so Java refuses such a
  text there (`codesKept`). The driver takes the text of a statement only as a `java.lang.String` (`prepareStatement`,
  `prepareCall`), which it converts from UCS2 (JDBC Developer's Guide 19 and 23, 4.4.3, GUID-CFA6BCB6); an
  `oracle.sql.CHAR` keeps its bytes only as a bind value ([evidence](../evidence/sql.md#jdbc-bytes)). Tests:
  `dynamic_text_with_its_codes_guid_372a5104` of `cases.rs` and `dynamic_text_with_other_codes_in_java_guid_372a5104`
  of `tests/oracle.rs`.
- **Bytes of host variables** (`Bind.sent`): the text of a bind variable whose bytes are not ASCII keeps the bytes
  of its host variable. A database of the set of NLS_LANG in AL32UTF8, where the driver is measured to keep them
  (`CobolDatabase.DRIVER_KEEPS`), gets them as an `oracle.sql.CHAR` in its set, which the driver sends as they are, so bytes which are no character there (X'FF' of AL32UTF8; `sentChars`,
  `tests/oracle/samecharset-bytes.cbl`, and from a bind variable of Method 4, `samecharset-bnddv.cbl`) are not refused,
  except in blocks of PL/SQL, where they stay refused, and in the buffer of LOB WRITE into a CLOB, which the driver takes
  only as characters (`Clob.setString`; `samecharset-lobwrite.cbl`). The log writes these bytes and the text of a statement with its codes,
  as `run` does; `dynamic_text_with_other_codes_in_java_guid_372a5104` compares the two logs. Without the Oracle ID of the
  set of the connection the statement is refused, never sent as characters.
- **At a database of the set of NLS_LANG whose bytes the driver converts**: at one in JA16SJIS the driver
  stores the bytes of an `oracle.sql.CHAR` through their characters, X'8790' as X'81E0', and gives columns in UTF-8
  ([evidence](../evidence/sql.md#jdbc-bytes)); no other set is measured, so only AL32UTF8 counts as keeping them. There
  the runtime sends texts as characters (`setString`, no orai18n.jar needed), but those whose bytes the characters would
  not keep go as they are:
  - The text of a host variable whose code does not come back from its character (X'8790', X'ED40') or which is no
    character (X'82' alone, X'4182') goes as a RAW of its bytes in `NVL(UTL_RAW.CAST_TO_VARCHAR2(:n), :En)`, where
    `:En` is an empty text whose bind makes the expression one of up to 32767 bytes, as the bind of run is (PL/SQL
    Packages and Types Reference, UTL_RAW), which gives the database those bytes as they are, as OCI does where NLS_LANG
    has the set of the database (GUID-372A5104). `CobolDatabase.asBytes` puts the function round each such bind variable
    of the text, reading quotes as `bound` does (`quoteEnd`), so that both see the same marks, also in comments; the log
    has the text as `run` sends it (`invalid-*`).
  - Rows of a host table: where the text of one row goes so, those of all rows of its column do (`bytesSent`); a text
    without known bytes there goes as its characters in the set of NLS_LANG (`rawBytes`), and X'82A0' beside X'8790' as
    its bytes (`table-82a0`).
  - Refused: such a text of more than the 2000 bytes of a RAW (`long-8790`, `table-long`), a character which the set
    does not have, and a text in a block of PL/SQL or a CALL whose bytes characters would not keep, as their bind
    variables may give values back (`call-8790`); texts which characters keep go into a block as characters (`block-82a0`).
    The elements of a host table of a block are not refused: they go in as their bytes (`blocktable-8790`, below).
  - Without orai18n.jar a connection which fails with ORA-17056 is refused with why: after a logon of the JVM which
    worked, ojdbc11 23.26.4 fails a second logon in the same JVM at a database in JA16SJIS, such as AT a database
    ("ORA-17056: Non supported character set", measured); at a first logon the message says it is the first.
    With orai18n.jar both connect; the tests run each program with and without it
    (`second-logon.without-orai18n.out`).
  - It gets the CHAR and VARCHAR2 columns of queries (cursors, SELECT INTO, dynamic SQL) as the bytes which the
    database has, from the server, as no way of the driver gives them
    ([evidence](../evidence/sql.md#jdbc-stored-bytes-ja16sjis)). The query is wrapped as
    `WITH COBALTITE_RAW (C1, ..., Cn) AS (query) SELECT ... FROM COBALTITE_RAW`, each such column as
    `UTL_RAW.CAST_TO_RAW(Ci)` (GUID-E837A246), or, where it can have more than the 2000 bytes of a RAW, as
    `DUMP(Ci, 16, start, 1000)` for each 1000 bytes (GUID-A05793C9). A for_update_clause follows the outer query, where OF
    can name only columns of the WITH (ORA-00904). OF picks only the tables whose rows are locked (GUID-CFA006CA), so of a
    query of one table it is left away (`CobolDatabase.forUpdate`). Comments stay in the text, and its words are
    read without them. The log has the text of the query itself (`CobolDatabase.raw`).
  - RETURNING gives each text into a character host variable as the bytes which the database has
    (`returning-4182`, `returning-8790`). Each such expression `e` of the returning_clause is returned as
    `DUMP(TO_CHAR(e), 16, start, 1000)` 33 times, for the 32767 bytes of a VARCHAR2 with MAX_STRING_SIZE = EXTENDED
    (`CobolDatabase.returnedRaw`, GUID-A05793C9):
    - TO_CHAR makes any value a text of the database character set, as Oracle converts it for a character host
      variable: CHAR data stays as it is, a NUMBER or DATE takes the NLS formats of the session;
    - no text which TO_CHAR gives is longer, so nothing is refused after the statement ran; a returning_clause whose
      expressions the runtime does not read as many as INTO has is refused before it runs;
    - the log has the text of the program.
  - A block gives back each text as `UTL_RAW.CAST_TO_RAW(Qk)` of the variable of its wrap, the bytes which PL/SQL has
    (GUID-E837A246; `block-4182`).
  - A host table of VARCHAR2 in a block (Programmer's Guide 10.2, 6-10 to 6-13) is a local table `Qk` of the wrap of
    the block, so that its elements go in and come back as their bytes (`blocktable-4182`, `blocktable-8790`):
    - before the block, the elements come from a bound table of the hexadecimal characters of their bytes, which the
      driver sends as they are, by `UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW(..))` (UTL_RAW, GUID-E972F35F); after it they go
      back by `RAWTOHEX(UTL_RAW.CAST_TO_RAW(..))` (GUID-E837A246) into another bound table, at the same indexes;
    - the bytes of an element are those of its host variable, X'8790' and X'ED40' too; where an element can have more
      than 16383 bytes, whose hexadecimal characters a VARCHAR2 of PL/SQL does not hold, the bytes after them go and
      come in a second table, by `UTL_RAW.CONCAT` (GUID-D193E419) and `UTL_RAW.SUBSTR` (GUID-B10F57A2,
      `blocktable-long`);
    - the local table has elements of 16000 bytes (8000 characters of two bytes), or 32767 where they need more,
      as `run` binds them (the byte 32767 comes in a third table); the table may be in the block more than once, and a block which uses it whole,
      not by its elements, `:k(i)`, or its methods, `:k.COUNT`, is refused before it runs, as the local table is of
      a type of its own, not that of a parameter (`blocktable-whole.java.out`).
  - A CHARF host variable (the default PICX) in a block is at any database a variable `CHAR(n BYTE)` of the wrap, and a host table of CHARF a
    local table of such elements, of the bytes of the item, as `run` binds them (Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3, 6.6
    GUID-F737A34F; `block-4182`, `blocktable-charf`, `raw_route_host_tables_of_blocks_t0358`):
    - the driver binds no table of CHAR: the elements go in and come back by a table of VARCHAR2, or as hexadecimal characters at a
      database in JA16SJIS;
    - a value which the block gives and which is longer than the item is the point `USQ051`, as in `run`
      (`a_longer_value_for_a_charf_table_in_a_block_usq051`);
    - with NLS_LANG in another character set than the database, one which the block only reads is a CHAR of the bytes of its value in that
      set. One to which the block may give a value is refused before it runs, with `USQ051=measured` too, as PL/SQL does not tell the size of
      the bind there; so is a table whose elements have different numbers of bytes there;
    - a value which ends with an incomplete character of the database, such as X'82' at JA16SJIS or X'E3' at AL32UTF8, goes in whole in `run`,
      but Oracle drops the character from a CHAR variable (`a_charf_which_ends_with_an_incomplete_character_in_a_block_guid_c6e97cc3`). A host variable
      which the block only reads is then a parameter `IN CHAR` of the block, which keeps the character and is compared blank-padded. One to which the block may
      give a value, and an element of a host table which goes in, is refused before the block runs;
    - refused before the block runs: a host table of CHARF as a whole, and one of `EXEC SQL VAR` CHARZ or LONG
      (`host_tables_of_char_which_java_refuses_in_a_block_guid_f737a34f`). One of STRING, VARCHAR or LONG VARCHAR as a whole is refused with
      NLS_LANG and the database in JA16SJIS (`host_tables_of_string_varchar_and_charz_in_a_block_6_11`). Refused before a CALL: a
      CHARF host variable to which it gives a value, or of which the database does not tell, as CALL has no variable of its own and JDBC no CHAR bind of a size in bytes
      (`a_longer_value_by_call_usq051`, `binds_a_block_may_give_values_in_java_guid_edb24807`).
  - A host table of texts or numbers which the driver can bind is a local table too, whose elements the driver gives and gets as they are, where
    the block reads its elements or has them at more than one place (`host_tables_of_limit_and_bulk_collect_t0686`,
    `a_host_table_which_a_block_only_gives_values_t0656`). A table which is only read the driver
    cannot give back: it fails, or gives other characters than the table has; and it binds a placeholder once (ORA-17041).
    - One which the block only reads does not come back at all: the host variables stay as they are.
    - The driver binds the table itself where its only place gets a value, and where the block has it as a whole, which needs the type of the
      parameter. One which is only a target of INTO as a whole, as in `FETCH ... BULK COLLECT INTO`, and is read elsewhere is a local table.
  - A host table of RAW, VARRAW or LONG VARRAW in a block is at any database a local table of
    `RAW(32767)`, with the hexadecimal characters of its elements in three bound tables, the third for the byte 32767, since the driver binds PL/SQL tables
    of numbers and texts only ([evidence](../evidence/sql.md#jdbc-plsql-tables-of-raw-t0656)). A block which uses it
    whole is refused before it runs; `run` executes it (`a_host_table_of_raw_in_a_block_t0656`).
  - Nothing goes into such a local table, of texts or of RAW, where the block only gives its elements values: Oracle has it as
    OUT then, and the elements before the last which gets a value come back NULL, as in `run`
    (`a_host_table_which_a_block_only_gives_values_t0656`).
    - A value which is too long for an element leaves NULL in the local table when a handler of the block goes on, but the host variable as it was
      in `run`. So Java refuses, after the block ran, an element which is NULL after a block with an exception handler, whatever made it NULL, except of a table of numbers and of
      one which the driver binds itself. A block which only declares an exception has no handler (`an_element_which_is_null_after_a_block_with_a_handler_in_java`, `the_interpreter_binds_a_charf_as_the_database_does_guid_c6e97cc3`).
  - For an argument of a call Java looks for the mode of the parameter, which `run` does not need
    (`the_mode_of_a_parameter_by_the_data_dictionary_guid_1f535054`; [evidence](../evidence/sql.md#jdbc-parameter-modes)):
    - of a subprogram which the block declares, by its declaration;
    - of a stored one, by `ALL_ARGUMENTS.IN_OUT` (Database Reference 19, 2.72, GUID-1F535054) of the object which
      `DBMS_UTILITY.NAME_RESOLVE` finds, a synonym too (PL/SQL Packages and Types Reference 19, GUID-4A02342B): one question before each execution
      of a block for all its arguments, only where the block does not tell itself, and not kept, as a routine can be replaced while the program runs;
    - else by having the database compile the block, which tells an IN parameter, but not OUT from IN OUT.
  - Not known is the mode for a routine of a database link, for overloaded ones whose parameters at that position or of that name have different
    modes, and for a name which the block may have for something else. Then Java refuses:
    - before the block runs, a host table as a whole. Its elements, `:k(i)`, can be copied in the block into a table of the type of the parameter;
    - after the block ran, an element of a local table which comes back as it was, if it is before the largest subscript of the block; those after it which have a
      value stay in both.
    - A loop such as `FOR J IN 1 .. 3 LOOP P(:V(J)); END LOOP` names its elements as numbers do, and none of them is refused, as each has
      what its call gave it. Its bounds are numbers or a host variable which the block only reads, and the loop and the call in it
      surely run: they are in no `IF`, `CASE`, other loop or subprogram, the block has no handler, and no `EXIT`, `CONTINUE`,
      `GOTO` or `RETURN` can leave them.
    - With any other subscript, `P(:V(I))`, the largest is not known, and each element which comes back as it was is refused.
  - A LONG column, which no function of SQL takes, and a cursor variable, whose query is in the block which opened it,
    are read through DBMS_SQL, each text as the bytes which PL/SQL has (`longcolumn-4182`, `curvar-4182`,
    `dbms-4182`; PL/SQL Packages and Types Reference 19, DBMS_SQL):
    - a query with a LONG column is opened in a block as a REF CURSOR, and a cursor variable is a local REF CURSOR of
      the wrap of its block; after it, TO_CURSOR_NUMBER makes it a cursor of DBMS_SQL (GUID-C105E213);
    - DESCRIBE_COLUMNS2 (GUID-D78D23FA) gives its types (DESCRIBE_COLUMNS, GUID-E7924792, is ORA-06502 for a column name of more than 32
      bytes, such as that of an expression); with CHAR, VARCHAR2 or LONG columns and else only NUMBER
      columns, each is defined there (DEFINE_COLUMN, GUID-7D8E4D94), each text, a LONG too, as a VARCHAR2 of 32767
      bytes; otherwise TO_REFCURSOR (GUID-6006977D) makes it a REF CURSOR again;
    - each FETCH is a block with FETCH_ROWS, which gives each text as `UTL_RAW.CAST_TO_RAW` (GUID-E837A246), into
      PIC N as TO_NCHAR; a LONG of more than 32767 bytes, which COLUMN_VALUE tells by its actual_length "before any
      truncation" or by ORA-01406 in its column_error (GUID-4BD2A96C), is refused before any of its bytes are taken
      (`longbig-4182`: a LONG of 40000 bytes gave ORA-01406 with an actual_length of 32767, measured with Oracle Free
      23.26.4, so the message says "more than 32767 bytes"); a LONG into PIC N is refused only where there is a row, as in
      `run` (`picn-long-4182`);
    - an error in these blocks loses the lines ORA-06512 of SYS.DBMS_SQL and of the block, as OCI runs the query
      itself and SQLERRMC has none; those of a function which the query calls stay, as in `run`
      (`dbms-error-4182`); an error after TO_CURSOR_NUMBER closes the cursor again before it is raised;
    - those lines go from the innermost call out, so only the last go: those without a unit at the end, of the
      runtime's block, then those of SYS.DBMS_SQL; a line without a unit before them, of a function of the WITH of a
      query which the program's block opened by dynamic SQL, stays (`curvar-with-4182`). A query of a cursor
      with such functions is not opened in a block of the runtime's own, whose lines could not be told from theirs: it
      goes as other queries do (`raw`, refused there with CHAR data, `raw-withfunction`);
    - a LONG is not read by DEFINE_COLUMN_LONG and COLUMN_VALUE_LONG: these gave no bytes of the first of two rows
      whose second LONG was NULL, where FETCH_ROWS ran in another call than the definition, as each FETCH does
      (measured with Oracle Free 23.26.4);
    - after NOT FOUND no FETCH_ROWS is sent, as DBMS_SQL then raises ORA-01002 (measured with Oracle Free 23.26.4);
      CLOSE sends CLOSE_CURSOR;
    - DBMS_SQL does not tell of NULLs which a group function left out: SQLWARN2 of a query with a group function is
      then the point `USQ115` ([flags which are not known](../using/input/sqlca.md#flags-which-are-not-known); test
      `flags_of_rows_which_java_gets_through_dbms_sql_8_9_usq115`);
    - a cursor variable which is closed (`curvar-shared`), or which a block opens again after COMMIT WORK, which leaves
      it open in the database (`curvar-commit`), loses its rows; the statement of the block which opened it, whose
      REF CURSORs other cursor variables may still read, is closed only when none does.
  - Refused, as the driver gives them only as characters and no wrap of the runtime reaches them. A first
    byte of JA16SJIS at the end of such a text would be lost without a sign, as the server drops it when it converts to
    UTF-8 for the driver (GUID-B53EF51C). A NULL is not refused.
    - a LONG column of a scrollable cursor, of a query with functions of its WITH, or beside a locator or a column of
      another type than CHAR, VARCHAR2, LONG and NUMBER (`longscroll-4182`, `longwith-4182`, `longdate-4182`); of the
      scrollable cursor `run` gets SQLCODE -24390 at the FETCH FIRST (`longscroll-4182.out`), where Java refuses the
      FETCH;
    - a column of CHAR data of a cursor variable beside a column of such another type (`dbms-4182.java.out`);
    - CALL with a text bind variable, which binds the variables of the routine as they are, so that no function can be
      put round them: static, dynamic (PREPARE and EXECUTE USING) and beside a cursor variable (`call-82a0`,
      `call-dynamic-82a0`, `call-curvar-82a0`, `.java.out`).
  - Refused: FOR UPDATE of a query of more than one table, as which rows FOR UPDATE of a WITH of a join locks is not
    known to be those which the query locks (`raw-forupdate.java.out`), and a query with functions of its WITH, which
    Oracle does not take inside another WITH (`raw-withfunction`).
  - Where the database holds characters, a CLOB, NCHAR, NVARCHAR2 or a text which Oracle makes, Oracle gives the one
    code of each, X'81E0' for U+2252, as Java does (`Value.held`; `held-8790.cbl`).
  - Tests: the 68 programs of `tests/oracle-sjis` (`two_codes_of_one_character_in_ja16sjis` of
    `tests/oracle_sjis.rs`), each equal to `run` or refused in Java (`<name>.java.out`).
- **Messages and names of columns**: the driver gives the message of an error (SQLERRMC, `CALL "SQLGLM"`) and
  the names of columns of DESCRIBE as characters at any database, while Pro*COBOL gets the bytes which a database of
  the set of NLS_LANG has (GUID-372A5104). There Java refuses one with a character of more than one code, or with
  U+FFFD (`charactersOfTheDatabase`), as far as SQLERRMC or MSG-TEXT holds it; tested by `glm-8790.cbl`, `glm-long.cbl`
  (after the 70 bytes of SQLERRMC, not refused) and `name-8790.cbl` of `tests/oracle-sjis`.
- **Bytes of texts from the database** (`Value.chars`, Rust's `Value::Chars`): at a database of the set of
  NLS_LANG in AL32UTF8 (`Database.carriesBytes`) the runtime gets by `getBytes`, which gives the bytes which the database has
  ([evidence](../evidence/sql.md#jdbc-bytes)), the columns of CHAR, VARCHAR2 and LONG, the texts of RETURNING, and what a
  block or CALL gives back in a bind variable. They take the paths which they take in `run`:
  - as they are into PIC X, VARCHAR and the external datatypes of characters (tested: CHARF and STRING), cut before a
    character, with the indicator counting the bytes (Pro*COBOL Programmer's Guide 10.2, 4-19), also in Method 4 and
    ANSI descriptors, and the ROWID of WHERE CURRENT OF, which is ASCII;
  - read strictly as characters into numbers, and NUMBER, VARNUM and DATE of EXEC SQL VAR: bytes which are no
    character of the set, or a code which is not the only one of its character, are refused (12.2, 4-33, 4-34;
    tested for numbers). A column into PIC N is defined in the national character set instead (`defineColumnType`
    with the national form of use, `getNString`), as in `run` (14.8.5; [character sets](../using/input/sqlca.md#character-sets)).
  - Not as bytes: NCHAR and NVARCHAR2, national data in both runtimes; DATE and RAW, which the database makes into
    texts; a CLOB, which the driver gives only as characters (`getString`, and LOB READ) and which is refused where
    its bytes are not known (`Value.charData`); the elements of host tables which a block gives back, which the driver
    gives as characters (`getPlsqlIndexTable`) and which `tableTexts` refuses where their bytes are not known. Test:
    `tests/oracle/samecharset-table.cbl`, whose X'FF' `run` and compiled programs get as the byte and Java refuses.
  - Tests, at AL32UTF8 with X'E38182FF', which is no UTF-8:
    - `tests/oracle/samecharset-bytes.cbl`: SELECT, FETCH, RETURNING, a block, a VARCHAR and a cut, the same in `run`,
      compiled and in Java;
    - `tests/oracle/samecharset-paths.cbl`: UPDATE and DELETE WHERE CURRENT OF, CHARF and STRING of EXEC SQL VAR,
      Method 4, a CLOB of characters by SELECT and LOB READ;
    - `tests/oracle/samecharset-ansi.cbl`: FETCH INTO an ANSI descriptor and GET DESCRIPTOR DATA;
    - `tests/oracle/samecharset-clob.cbl` and `samecharset-lobread.cbl`: a CLOB with U+FFFD, refused in Java only;
    - `tests/oracle/samecharset-bytes-picn.cbl`: into PIC N, in the national character set, X'FF' as U+FFFD, as Oracle
      converts it, the same in all three;
    - `tests/oracle/samecharset-number.cbl`: into a number, SQLCODE -3400 in all three.

**A block of PL/SQL is sent inside one of the runtime's own.** JDBC cannot bind a placeholder which is in the
block more than once (ORA-17041 by index, ORA-01006 when each one is bound), and gives back NULL for a bind
variable which the block only reads, where OCI leaves it as it was. So each placeholder `:k` becomes a local
variable `Qk` of the same length, declared by its type, and set from and given back through bind variables
of the runtime's own:

```sql
DECLARE Q1 NUMBER := :i1; Q2 VARCHAR2(8191 CHAR) := :i2; BEGIN <the block, :k as Qk> :o1 := Q1; :o2 := Q2; END;
```

- The prefix is on the first line of the block. So the lines of an error are those of the program's block, and
  the runtime gives the column which `run` has. For an error in a statement of SQL that is the column in the text
  which PL/SQL makes of it, with each bind variable as `:B1 ` (measured on Oracle Database Free 23.26.4,
  `the_column_of_an_error_in_sql_of_a_block_t0626`).
- A block with a RETURN statement of its own is the body of a local procedure, `PROCEDURE COBALTITE_RB IS BEGIN <the block> END; BEGIN COBALTITE_RB; :o1 := Q1; END;`,
  as RETURN "exits its own block and all enclosing blocks" (PL/SQL Language Reference 19, 8), and the values would not come back
  (`a_block_which_ends_by_return_gives_its_values_back`). So is a block with a parameter `IN CHAR` for a CHARF which ends with an incomplete character.
  The line of ORA-06512 of the call is taken out of an error; `DBMS_UTILITY.FORMAT_CALL_STACK` in such a block has one line more than in `run`, and in
  every other block the same lines (`a_block_without_return_has_the_call_stack_of_run`).
- `Q` is a letter which no name of the block uses with digits after it; a block in which every letter is so used
  is refused.
- What the block sets is given back only when it ends without an error, as through ODPI-C, which reads its
  bind variables only after a successful execute. A block which sets `:N` and then raises leaves `N` as it
  was (the last case of `tests/oracle/plsql.cbl`).
- Cursor variables, and host tables which are no local table (above), are bound as they are; one which is in the block more
  than once is refused.

**The messages of errors are the driver's.** They are recorded as they are, not changed:

- JDBC writes `ORA-n: text`, an empty line, then the URL of the page of the error; OCI writes
  `ORA-n: text`, then `Help: ` and the URL.
- So the first 70 characters in `SQLERRMC` differ when the text is shorter than about 70 characters:
  `ORA-00922: missing or invalid option\n\nhttps://docs.oracle.com/error-he` through JDBC,
  `ORA-00922: missing or invalid option\nHelp: https://docs.oracle.com/err` through ODPI-C. `SQLCODE` is the
  same. The programs where this shows are commit, forupdate, hosttab, loop, plsql and subquery (their `.jdbc.out`). The `.jdbc.out` of
  rowidget-delete is a refusal: the driver gives no ROWID after DELETE.
- ORA-17000 to ORA-17999 are errors of the driver itself (JDBC Developer's Guide 23, "JDBC Error Messages"),
  not of the database. They are refused, as the DPI- errors of ODPI-C are.

**Fetching.** Rows are fetched one at a time. DATE, RAW, BINARY_FLOAT and BINARY_DOUBLE come as the texts
which the database makes, as for a character host variable, the same as `cobaltite run`:

- A DATE with the NLS formats of the session (Pro\*COBOL Programmer's Guide 23, 4.12), RAW and LONG RAW as
  hexadecimal characters (4.13.5), BINARY_FLOAT 1.5 as `1.5E+000`, not as `Float.toString`.
- A cursor: the driver's `defineColumnType` defines DATE and RAW as texts, LONG RAW as LONG. It ignores the define of
  BINARY_FLOAT and BINARY_DOUBLE (`getString` gave `1.5`, measured with ojdbc11 23.26.4), so those are converted
  as for a cursor variable, below.
- A cursor variable which a block opened: the driver does not define its columns again (ORA-17028, measured
  with ojdbc11 23.26.4), so `CobolDatabase.convertedCell` sends a DATE, BINARY_FLOAT or BINARY_DOUBLE back as it
  is (`getOracleObject`) in `SELECT CAST(:1 AS VARCHAR2(4000)) FROM DUAL`, or `NVARCHAR2` into `PIC N`, and
  writes RAW and LONG RAW as hexadecimal characters itself. This query is not in the log of the database, as
  `run` asks nothing of the kind (`tests/oracle/curvar-text.cbl`, `picn-curvar-*.cbl`).
- Into a host variable of `EXEC SQL VAR ... IS RAW`, `VARRAW`, `LONG RAW` or `LONG VARRAW` a RAW or LONG RAW
  column is not defined and comes by `getBytes`, as its bytes, as in `run`, of a cursor variable too; a FETCH
  which puts a column otherwise than another FETCH of the same cursor or cursor variable is refused as in `run`;
  RETURNING ... INTO registers a RAW (`Types.VARBINARY`) for such a host variable and takes its bytes, as `run`; in a block of PL/SQL it is a local `RAW(32767)` of the wrapped block, and in CALL it is registered as a RAW, and its bytes come back as in `run`, but Java refuses one of more than 32767 bytes before the block is sent; a group of VARRAW or LONG VARRAW gets the bytes and their number, as in `run`, but where fewer bytes come than its data holds Java refuses the statement (USQ078; a limit of Java and compiled programs, where `run` only marks the rest as not known and refuses a program which reads it): the Java runtime keeps unknown marks per whole field, and exact marks are the way out; an ANSI descriptor item of TYPE 15, 23, 24 or 95 gets the bytes of the hexadecimal characters which the column was defined as at OPEN, as in `run`, and so do an item of such a TYPE without DATA, read by GET DESCRIPTOR, and a buffer of an SQLDA of such a SELDVTYP
  ([sql.md](../using/input/sql.md#exec-sql-var-and-arraylen-of-procobol)).
- A CHARF bind variable of more than 32766 characters outside PL/SQL, such as for a LONG column, is refused in Java
  before the statement goes ("not supported in Java yet"): Java binds a CHARF by setFixedCHAR, which the Oracle JDBC
  driver fails above 32766 characters (ORA-17157), while setString and setCHAR, with which it binds the other texts,
  take 40000 (measured with ojdbc11 at Oracle Database Free, `the_text_binds_of_the_jdbc_driver_ora_17157`). `run` and compiled programs bind it through ODPI-C, and with the answers Java does the same as `run`
  (`tests/oracle/indminus2-long.cbl`).
- Other long texts which Java refuses before the statement goes ("not supported in Java yet";
  [interpreters.md](../using/input/interpreters.md)):
  - in a block or CALL, a text or CHARF of more than 32767 bytes;
  - a PIC N of more than 16383 characters, or of more than 32764 bytes of UTF-8;
  - a text which run binds in at most 32767 bytes, but which has more in the database character set.
- In a statement of SQL Java tells the driver the size of a text bind, so that an expression with it can be as long as in
  `run` (`the_declared_size_of_a_text_bind_t0623`), also inside a block of PL/SQL
  (`a_text_bind_in_sql_of_a_block_t0626`; what is refused is in [interpreters.md](../using/input/interpreters.md)).
- At a database in JA16SJIS a text of more than 16383 characters in a block needs orai18n.jar (ORA-17056 of the
  driver without it; `a_text_in_the_set_of_the_database_t0605`).
- `FETCH ABSOLUTE n` with `n` of 0 or less is NOT FOUND, as through OCI; JDBC would count a negative `n` from
  the end.

**Types of bind variables.** A bind variable is sent as the database takes it, as through OCI (`BindKind`):
`Text` as a VARCHAR2, `Number` as a NUMBER, and a host variable of `EXEC SQL VAR ... IS DATE` or `... IS
BOOLEAN` (Pro\*COBOL Programmer's Guide 10.2, 4-4, 4-34; 23, 4.1.2.24) as a DATE (`java.sql.Timestamp`) or a
BOOLEAN. A DATE before 1 AD is refused, as `java.sql.Timestamp` has no year BC. In the wrapper of a block
(`CobolDatabase.wrapped`), the local variable of a bind variable has the type of its kind: `NUMBER`, `DATE`,
`BOOLEAN`, `NVARCHAR2(16383)` for a national text, and for a text a VARCHAR2 of the bytes which PL/SQL has for it
through OCI: `VARCHAR2(32764 BYTE)` where NLS_LANG is the database set AL32UTF8, `VARCHAR2(16382 BYTE)` where it is
JA16SJIS, the bytes of `text_bind` where it is another set, and `VARCHAR2(8191 CHAR)` at a
database in a set which is not measured. The log of the database writes the kind by its name: `["5","Number"]`.
A host table of DATE or BOOLEAN in a block of PL/SQL is refused, as in Rust.

**The ROWID of the last row (`SQLROWIDGET`).** OCI keeps the ROWID of the last row which `INSERT`, `UPDATE` or
`DELETE` changed in `OCI_ATTR_ROWID` (Pro\*COBOL Programmer's Guide 10.2, 4-27). JDBC has no such attribute; the
driver retrieves a ROWID with DML returning (Oracle JDBC Developer's Guide 19c, "Retrieval of Auto-Generated
Keys", 3-4 to 3-6; 23, "DML Returning", 4.6):

- `INSERT ... VALUES` and `UPDATE` are run with `Statement.RETURN_GENERATED_KEYS`, whose driver appends
  `RETURNING ROWID INTO :1` itself; the text in the log of the database is the program's. Measured with
  ojdbc11 23.26.4.0.0 on Oracle Database Free 23.26.4: `INSERT ... VALUES` gives the ROWID of the row inserted,
  and `UPDATE` the ROWID of each row updated, in the order processed; the last of them is the ROWID which OCI
  gives (`UPDATE ... WHERE K >= 1` of five rows gives the row of 5, `WHERE K <= 2` the row of 2, as through OCI).
- Only when the program calls `SQLROWIDGET` does the generated `main` set `CobolSql.rowidUsed`; other programs
  run without the flag.
- Not covered, and a `SQLROWIDGET` after one of them is refused, as if the database gave no ROWID: `DELETE`
  (the driver gives no keys); `INSERT ... SELECT` and `INSERT ALL` (with the flag they fail with ORA-03048 and
  ORA-03049, as the driver appends `RETURNING ROWID` where Oracle does not take it); `RETURNING` (cannot be
  combined with auto-generated keys, 23, 4.6.4); a block of PL/SQL, `CALL` and queries (OCI gives none there
  too); host tables (`execute_many`).
- Not translated yet: the default runtime context, 0 `BY VALUE` or a null address of `OMITTED` or `NULL`
  ([input.md](../using/input/sql.md#sqlrowidget)), as `CobolSql.sqllib` is not told how an argument is passed.

**LOBs with a database.** A locator of a LOB is a LOB of the database through OCI (`BindKind::Locator`) and
an `oracle.sql.BLOB`, `CLOB`, `NCLOB` or `BFILE` of the JDBC driver through JDBC; a statement of LOBs calls
`DBMS_LOB` in PL/SQL blocks as `oracle.rs` does (Pro\*COBOL Programmer's Guide 10.2, 13-8 to 13-19). The tests
are the programs lob, loberr, lobfile and lobload, with the database, where Java displays the same and sends
the same lines to the log of the database. Host tables of locators of LOBs (the program lobtab) are refused in
Java as not done there yet; Rust does them. Measured with ojdbc11 23.26.4.0.0 on Oracle Database Free 23.26.4:

- The driver binds by the order in which the bind variables first appear in a block, as OCI does, so the
  wrappers of `CobolDatabase` put the LOB first (`:1`).
- Each LOB bind variable which the block changes (IN OUT) is registered as OUT and bound in; one which is only
  IN is not registered and is not read back: for a temporary LOB bound IN only, `DBMS_LOB.WRITE` fails with
  ORA-22922, and `getObject` of an IN LOB whose value is temporary fails in the driver itself
  (`ArrayIndexOutOfBoundsException`). So `APPEND`, `ASSIGN` and `COPY` give back only their destination or
  target.
- `EMPTY_BLOB()`, `EMPTY_CLOB()` and `CAST(EMPTY_CLOB() AS NCLOB)` give the empty LOBs of `ALLOCATE`; the
  driver gives the last as an `oracle.sql.CLOB`, which `oracle.sql.NCLOB(CLOB)` wraps. A BFILE is an
  `oracle.sql.BFILE`, bound by the driver's `setBfile`; its DIRECTORY and FILENAME are the `getDirAlias` and
  `getName` of the driver.
- `RETURNING ... INTO` a locator registers a return parameter of the LOB type, and the LOBs of
  `RETURNING`, `SELECT INTO` and `FETCH` into locators are the locators of the rows.
- `CHUNKSIZE` of a BFILE is refused with the reason of Pro\*COBOL Programmer's Guide 10.2, Table 13-3, as in
  Rust; `DBMS_LOB.GETCHUNKSIZE` itself does not take a BFILE (PLS-00306).
- As in Rust through OCI, `ENABLE BUFFERING`, `DISABLE BUFFERING` and `FLUSH BUFFER` with a database are
  refused, as the LOB Buffering Subsystem (Pro\*COBOL Programmer's Guide 10.2, 13-7) is of neither client.

**Refused in Java, as the driver does otherwise than OCI** (measured with ojdbc11 23.26.4.0.0):

| What | Through OCI | Through JDBC |
|---|---|---|
| A TIMESTAMP or INTERVAL column into characters | the NLS formats of the session (Programmer's Guide 23, 4.12) | the driver's own format; `defineColumnType` is not taken. `TO_CHAR` makes it a text |
| A BLOB column into characters | ORA-00932 (SQL Language Reference 23, Table 2-9) | the driver's own error ORA-17004 |
| An IN parameter of `CALL` | the bind variable keeps its value | NULL, as for one which the routine sets to NULL. So Java asks the database before the `CALL` whether the parameter of a bind variable with a value is IN, by `DBMS_SQL.PARSE`, and registers only the others as OUT parameters; where the database does not tell, the `CALL` is refused before it runs. A `CALL` whose text has a function which only SQL has, as `DECODE`, is refused before it runs with `CASE` as the remedy; for a `PIC X` with PICX=CHARF, with the block too ([a prepared CALL](../using/input/databases.md#procobol-prepared-call); `a_prepared_call_with_the_database_6_16_9_22`, `parameters_of_a_call_which_the_database_does_not_tell_9_23`) |
| An empty text (a VARCHAR of length 0, a PIC X of blanks with `PICX=VARCHAR2`) or a VARRAW of length 0 which a block only reads | it stays empty | NULL, as for PL/SQL. Java keeps it empty where the block only reads it, for an argument of a call by the mode of the parameter (above). An element of a host table as an OUT or IN OUT argument is NULL where it is in `run`. Where the mode is not known, an empty text is refused after the block; so is an empty element of such a local table, unless compiling the block tells that the parameter is not IN and a call surely had this element or one after it (`an_empty_text_which_a_block_only_reads_t0662`) |
| `SQLROWIDGET` after `DELETE`, `INSERT ... SELECT`, `RETURNING` or host tables | the ROWID (`OCI_ATTR_ROWID`) | no ROWID: refused at the call |
| `NCHAR` and `NVARCHAR2` in `DESCRIBE OUTPUT` (the program ansinat) | OCTET_LENGTH in bytes (`OCI_ATTR_DATA_SIZE`; Programmer's Guide 10.2, 10-12, 10-13) | no size in bytes: refused |
| A host table which a block only reads | its elements stay as they are | the same by a local table or an IN parameter; the driver cannot give it back, so one as a whole whose mode is not known is refused before the block (`an_empty_text_which_a_block_only_reads_t0662`) |
| A host table of CHARF (`PICX=CHARF`) for a PL/SQL table of VARCHAR2 | PLS-00418 (Programmer's Guide 10.2, 6-11, Table 6-1) | as a whole it is refused before the block, as the driver would bind it as a table of VARCHAR2 |
| `INSERT`, `UPDATE`, `DELETE` or `MERGE` with host tables whose row count is not told | `SQLERRD(3)` | `Statement.SUCCESS_NO_INFO` |

### Numbers and arithmetic

- **Numbers** are `int`, `long` or `BigDecimal` by the range of their values.
  Text is kept without spaces at the end.
- **`COMP-1` and `COMP-2`** are `float` and `double`, by the rules of GnuCOBOL.
  - Java would round each result, so what is computed from them is a `BigDecimal` with all
    digits (`Cobol.exact`), and `Cobol.toDouble` cuts off what has no room.
  - Only the program knows how many decimals such a number has, so a quotient which needs
    that is `Cobol.quotient`, and what it is made of gets its decimals with `setScale`
    (`Translator::exact`).
  - `Cobol.compareFloating` is for two items or literals which are also equal if they differ
    a little.
  - As characters they are the bytes of the number (`Format` in `stored.rs`).
  - For Micro Focus `DISPLAY` shows them with an exponent, with 8 and 18 digits, such as
    `-.12500000E-01` (`Cobol.showWithExponent`).
  - The IR refuses computing and comparing with them for Micro Focus, as no manual tells how
    that is done ([semantic-rules.md](../execution/semantic-rules.md)), so they are only moved, shown and
    in groups.
- **Floating point of IBM** is hexadecimal, and a `HexFloat` (`hexadecimal.rs`). If something in an
  expression is in floating point, or an item which gets the result is, then all of it is computed
  with them, as IBM does it. So are functions such as `SQRT`. The digits are those which the
  interpreter has, as both round to the nearest number. Where IBM has a size error there is a
  `HexFloat.SizeError`, which ends the program, or is caught for `ON SIZE ERROR`. A `HexFloat` keeps the
  bytes which it was made from, as a `MOVE` of a group can give it some which no result has.
- **Functions without an exact result**, such as `SQRT`, are in `Functions.java`, with the digits which the
  interpreter has for GnuCOBOL: up to 96 of them, computed as in `elementary.rs`. `HexFloat` takes the same series, and
  rounds them to its own digits. For Micro Focus each result of the thirteen functions (`SQRT`, `EXP`, `EXP10`, `LOG`,
  `LOG10`, `MEAN`, `MEDIAN`, `MIDRANGE`, `VARIANCE`, `STANDARD-DEVIATION`, `ANNUITY`, `PRESENT-VALUE` and `RANDOM`) is
  computed in the register of 40 digits, in `Functions.mfMean`, `mfMedian`, `mfMidrange`, `mfVariance`,
  `mfStandardDeviation`, `mfAnnuity`, `mfPresentValue` and `mfPresentValueOfAll` (with `Cobol.forty` and
  `Cobol.fortyQuotient`), and the elementary functions as above cut to 40 digits by `Cobol.forty`; every one of the
  thirteen is cut to 39 digits by `Cobol.thirtyNine`. The other Micro Focus arithmetic stays cut to 40 digits.
- **Powers** whose exponent is not an integer literal are `Functions.power` for GnuCOBOL, with all digits for an
  integer exponent and otherwise those of a function, as in `exact.rs`. A negative number to a power with decimals
  is a `Functions.NoPower`, which is caught as division by zero is. With `ON SIZE ERROR` the statement is in a
  `try` (`compute_parts_checked`). Zero to the power of zero is stored as one, but is still a size error there:
  `Functions.power` sets `Functions.zeroPower` then, which the statement sets to false before.
- **The subscript ALL** is a stream of all occurrences, made into an array for the function
  (`every` in `functions.rs`).
  - For IBM each step of a sum has no more digits before the point than the most digits (30)
    leave besides the decimals of the arguments, as in the interpreter. Where a sum or a range
    can have more, `HexFloat.carriedSum` and `HexFloat.carried` cut off the first digits, with a
    warning ([what that changes](../using/other-results.md#more-than-30-digits-on-the-way)).
  - For IBM other arguments are computed as anywhere else, with the digits of each step.
  - Where IBM computes the function in floating point, for an item in floating point or for
    `MEAN` and the like, it is a `HexFloat[]` (`every_hexadecimal`, `all_arguments` in
    `hexadecimal.rs`).
- **DISPLAY of a function which gives a number** shows it as GnuCOBOL does, with `Cobol.shownComputed`: the
  digits of a binary number which has room for it, or as many as are needed. `MAX`, `MIN` and `MEDIAN` show the
  argument which they are, also one which the subscript ALL stands for: `shown_arguments` makes a `String[]` of
  what `DISPLAY` shows of each, where the path of the occurrence takes the place of the item (`occurrence`).
  `MEDIAN` is that only for an odd number of them, the first which is the same (`Functions.shownMedian`).
- **RANDOM** gives the same numbers as the interpreter. All programs of a run go on from one state, which is zero
  at first. It is called just once for each statement. Where `DISPLAY` shows an argument of `MAX` or `MIN` and
  `RANDOM` is among them, the position is computed first, then the state is put back and the arguments are
  computed again for what is shown, as the interpreter does (`Functions.pickedAgain`).
- **The rules of compilers** are asked for where they matter, as `self.ir.rules`.
  - With exact arithmetic (GnuCOBOL) a quotient has the decimals which its target needs, or
    all if the divisor is a literal such as 100. If something else is computed from it, it
    has 38 decimals, and more if the dividend has more than the divisor (`decimals_of`).
    Where that depends on the result of a function, such as `NUMVAL`, the program finds out,
    as for floating point.
    - Division by zero, which changes nothing there, becomes an `if`. If there is also a
      function which can end the program, takes long or is `RANDOM`, nothing can be tested
      before: then it is a `Functions.DivisionByZero`, which is caught (`unless_any_is_zero`).
    - For Micro Focus (`run.division-by-zero = "undefined"`, from `CHECKDIV"ANSI"`,
      `CHECKDIV"ISO2002"` or `NOCHECKDIV`), the result of a division by zero without
      `ON SIZE ERROR` is undefined (Z6vC1BSsRIsd7rmAXRBZ4A, HRCDRHCDIR1U). The `if` then gets an
      `else` which throws the interpreter's refusal (`refuse_otherwise`), and the catch of
      `Functions.DivisionByZero` throws it too; only `Functions.NoPower` is still caught.
    - Zero in `MOD` and `REM` ends the program there, also with `ON SIZE ERROR`.
  - For Micro Focus each result is cut to 40 digits, a quotient too (`Cobol.forty`,
    `Cobol.fortyQuotient`), and its `COMP-5` and `COMP-X` keep the whole result while it fits their bytes
    (`stored_as`), beyond which a size error without `ON SIZE ERROR` ends the program (see below);
    `ON SIZE ERROR` goes by their picture.
    - `BINARY(n)`, `COMP-5(n)` and `COMP-X` are declared as the IR stores them
      (`number_of_item`).
    - A power is exact and then cut to 40 digits, and 1 is divided by it for a negative
      exponent (`Functions.fortyPower`); 0 to a power which is not above zero is a
      `Functions.NoPower`, caught as a size error.
- **A size error with several targets** sets a `boolean sizeError`, and `ON SIZE ERROR` is chosen by it at the
  end. A target which does not fit, or whose own division is by zero, is left as it was, and the others are
  stored. `ADD` and `SUBTRACT CORRESPONDING` share the flag among their pairs. `DIVIDE ... REMAINDER` with
  `ROUNDED` or `ON SIZE ERROR` divides twice, as the remainder is that of the quotient which is not rounded;
  after a size error of the quotient only GnuCOBOL still stores the remainder (`divide_by_store`). For a
  picture with `P` only its digits are tested and stored, and for a numeric-edited item the digits of its
  picture before the point (`checked_value`).
- **A size error without `ON SIZE ERROR` whose value is undefined** ends the program with the message of `run`
  (`Unchecked` of the IR, [semantic-rules.md](../execution/semantic-rules.md#micro-focus)).
  - While such a statement is translated, `Translator::unchecked` names its targets.
  - Where a store can have too many digits, `stored_as` passes the value through `Cobol.undefined` (the digits
    before the point) or `Cobol.undefinedBytes` (`COMP-5`, `COMP-X`: their bytes), and `edited` through
    `Cobol.undefined`. A constant which does not fit becomes `Cobol.undefinedInt`, `undefinedLong` or
    `undefinedBig`. These throw the message of `statements::Undefined`.
  - A sum into a 4-byte `COMP-5` item is then not done in `int`, which would wrap.
- **MOVE of a numeric-edited item to a number** is `Cobol.deEdit`, a port of `Editing::number` of
  the interpreter. It gets the symbols of the picture as `Editing::symbol_codes` gives them, so the picture is
  read only once, in the runtime of the interpreter (`de_edited`). `Cobol.edit`, which
  puts a number into such an item, is a port of `Editing::edit_by_symbols` and gets the same codes, with the
  digits and the scale of the picture (`edited`).
- **HOST-NUMMOVE and HOST-NUMCOMPARE** of Micro Focus (HRCDRHCDIR8U, HRCDRHCDIR8T): a `MOVE` of a numeric item of
  `USAGE DISPLAY`, also by `INTO` and `FROM`, and a comparison with one stop the program when its characters are not a valid number, as in `run`;
  a valid number is moved and compared as without the directives. An item which Java keeps as a number without its
  characters, not in an area, can only be a valid number: no guard is written for it and its class `NUMERIC` is true.
  The IR lowers the checks as `Operation::Fail` for a `MOVE` (`check_moved`) and `Condition::Fail` in a comparison; Java writes the guard with the `MOVE`
  (`host_num_move_guard`) and translates `Condition::Fail` as `Cobol.fail`. Test:
  `host_nummove_and_host_numcompare_hrcdrhcdir8u_8t`, which runs the same programs in the interpreter and in Java and
  compares the messages of the failures.

### Control flow

- **PERFORM and GO TO:** a paragraph which is only performed is a method. If
  there are jumps which are not just an early return, a method gives the next
  paragraph, and a loop goes on with it.
- **PERFORM which is executed again before it has come back** comes back in Java
  to each place, as with GnuCOBOL. For Micro Focus, GnuCOBOL and ISO:1985 the interpreter does the
  same. For the other dialects it does as Enterprise COBOL does, and a note (`AGAIN`) tells of the difference.
- **With `--rules GC,GC+IBM` and `GC,GC+MVS`** the end of any active PERFORM comes back. Where a program can come to
  another end than that of the innermost, `Cobol.AnyEnd` keeps the active ones, and the exception `Cobol.CameBack`
  leaves the methods down to the one which comes back. In other programs a PERFORM is a call as above.
- **PERFORM WITH TEST AFTER VARYING with AFTER** is a `while (true)` whose end tests the innermost
  item first, and goes on with `continue` (`perform_varying_after`).
- **`SEARCH`** is a `while (true)` loop, as the interpreter has it (`cobaltite-ir/src/searching.rs`): `AT END` when
  the index is past the occurrences there were at the start, each `WHEN` in turn, then the index and the item of
  `VARYING` go on. `SEARCH ALL` halves the part of the table which is left with `low` and `high`, key by key.
  `EXIT PERFORM` in a `WHEN` leaves the inline `PERFORM` by its label.
- **ALTER** puts the constant of the paragraph into a field for the paragraph whose `GO TO` it
  changes, which is `null` where it went at first; the `GO TO` returns it, as other jumps do,
  if it is not `null`, and one without a name does nothing until then (`procedures.rs`).
  - Where the rules renew independent segments (IBM, Micro Focus, the standard) and such a
    `GO TO` is in one, the field `segment` has the segment which control is in, 0 if none.
  - Each paragraph of a segment from 50 renews its `GO TO`s when control comes in from
    another one, by `PERFORM`, `GO TO` or from the end of the one before, and puts its number
    there; the others put 0 there.
  - Control which comes back from what was performed is in its segment again without
    renewing it, as in the interpreter.
- **STOP RUN** in a called program is the exception `StopRun`. `GOBACK` is a
  `return`, or the exception `GoBack` if it is inside of a performed paragraph.
- **The exit status** of a translated program is that of `cobaltite run`:
  - `StopRun` has the RETURN-CODE of the program which ends the run, whichever program the run started with (HRLHLHPDFC06). `main` takes
    that, or what the first program gives back when it comes to its end, closes the files, and calls `Cobol.ends`.
  - The class library of Micro Focus can end the run too (the system exception handler). It does not know a RETURN-CODE, so `run` of the
    program or method which called the library gives `StopRun` its own (`StopRun.in`).
  - A run-time error of Micro Focus ends with 255, on Windows 32, and every other error with 3, whatever RETURN-CODE has: [the rule](../using/status.md#a-run-time-error-ends-with-255).
  - An item after `GIVING` of `GOBACK` which cannot be the status (`UCA041`) ends `main` with its message before the first statement,
    if the program runs first ([what to write instead](../using/status.md)).
  - On UNIX the system keeps the low 8 bits: 300 becomes 44.
  - The tests write the code after what a program displays, where it is not 0 (`with_code` of `tests/common/mod.rs`), so each comparison
    with the interpreter compares it. The cases are in `design/cases/calls.tsv`.
- **Long texts** are `String.join` of several constants, as a constant of Java has at most 65535 bytes: a long `EXEC SQL` statement or block of PL/SQL, a `VALUE`, the literals of a `DISPLAY` or `STRING`, also with items between them. Tests: `statements_longer_than_a_constant_of_java_6_6`, `texts_longer_than_a_constant_of_java` and `literals_with_items_between_them_longer_than_a_constant_of_java`.
- **STOP with a literal** is `Cobol.pause(text)`: it shows the text and waits for a line of the standard input, as
  the interpreter does (IBM SC27-8713-03, p. 457: the literal goes to the operator, and the program goes on after
  the operator). With a description of the input (`COBALTITE_INPUT`) it goes on at once, as there with one
  without `accept = "standard-input"`. `main` reads the description before the program starts, and Java refuses
  that key there, before anything is executed. A program translated separately and started without that `main`,
  as by Java code, reads the description before its first statement (`Cobol.describe`;
  test `stop_with_a_literal`). A run which uses the screen is refused with it: Java has no screen.
- **A run-time error** tells where it happened as the interpreter does, `<file>:<line>:<column>: <text>`
  on the standard error. Each class has a field `COBOL_LINES`, which gives for
  a line of the Java source the place of the COBOL statement it was translated from (the file as given to
  `cobaltite java`, a copybook relative to the folder of the program); `main` catches the exception and
  `Cobol.failed` looks up the first frame of a translated class in it. If the class library starts a program or method and that
  fails before its first statement, the statement which called the library is told.
  The words for a division by zero, a subscript outside its table and a part outside its item are those of the interpreter,
  though the Java library finds them: a field `COBOL_SUBSCRIPTS` has the items with a subscript of each statement. Where a
  statement has several tables of one size with different subscripts, the message names all of them (`a subscript of A or B is 4`).
  For Micro Focus with BOUND, a subscript in a table of tables can leave its own range within the outermost table (HRCDRHCDIR1H): where
  the record is a `Cobol.Area`, `Area.reachInTable` looks at the place alone. A table which is a Java array stays one, and the run ends
  there, not yet otherwise (test `table_cases`, TABLE-009, 414 to 416, 449, 546 to 550, 556).
  With NOBOUND and NOBOUNDOPT a subscript can reach the rest of its record: a record with such a subscript is a
  `Cobol.Area`, `Area.reach` looks at all subscripts of a place together, and a parameter with such a table is the storage of its
  argument (test `table_cases`, TABLE-055, 421 to 425, 540 to 545).
  A subscript, a position or a number of occurrences which can have more digits than an `int` is looked at before it becomes one
  (`Cobol.occurrence`, `Cobol.position`), so 4294967297 is never taken as 1. A position tells so in words of its own.
  - An error in a part of a statement has the place of that part, by a line of its own in the Java source: the `WHEN` of `SEARCH` and
    `EVALUATE`, the file of `SORT` and `MERGE`.
  - What a program gives back and the `CALL` cannot take has the place of the `GOBACK` or `EXIT PROGRAM` which was reached, also in another
    source. Only a program for which that can happen keeps it, in its field `leftAt`. A program which came to the end of its statements has the place of their last character.

### Programs and calls

- **Sources with different settings**: the files translated together can have different dialects, rules and
  encodings, as the `[[override]]`s of a project give them. Each program is analysed by the rules of its file, and
  `translate` lowers each source with the source encoding of the thread set to its own (`Options::encodings`), as
  `cobaltite run` lowers each file right after reading it; so the literals of each have the bytes of its encoding. Two
  rules hold for the whole run, which the interpreter takes from its first program (`cobaltite_interp::run_in`):
  `run.invalid-zoned` and `run.zoned-moves` (`run_unit.rs`).
  - `main` sets `Cobol.readsLowBits` and `Cobol.stopsWith163` by the rule of its own program, which starts the run;
  - a called program is translated by the rules of the programs which start the runs that reach it: which storage is
    an area (`areas.rs`) and the check before a MOVE of a zoned number (`zoned_move_guard`) follow them;
  - where two of those programs differ in them, the called program is refused, as its Java code cannot know where
    the run started;
  - a class which a program invokes counts as reached by it, with its methods: any class, as the object of a reference,
    a callback or the class library can be of any;
  - programs which no program translated with them starts keep their own rules, as the program which starts their runs
    is not known; one which reaches another with other ones is refused, as no run can have both;
  - tests: `crates/cobaltite-java/tests/mixed_sources.rs`, which runs each case with the interpreter and in Java.
- **CALL:** a called class has one object, `program`, as it keeps its data
  between calls. Parameters are its fields: the caller sets them, calls `run()`,
  and takes back those which can be changed there. That is a copy, which is as good
  as the storage itself while nothing else can see it.
- **Parameters which share storage:** if something else can see the storage of an argument during the call, and one of them
  changes it, then both are a `Cobol.Area`, and the parameter gets the place of the other one with `shareWith`
  (`sharing.rs`). This counts for `CALL` and `INVOKE`, also through the programs which these call:
  - the same storage passed twice, also as records of files in SAME RECORD AREA;
  - `GLOBAL` and `EXTERNAL` items and the data of an object, which the program or method has by their names;
  - `WORKING-STORAGE` of a recursive program which is called again.
- **What comes back from a call:** first the parameters which are copies, then what the program gives back, so that an item
  which is an argument and after `GIVING`, or `RETURN-CODE` as an argument, has what was given back.
  - What EXEC SQL sets of a parameter comes back as well.
  - An argument with a subscript is the occurrence of the time of the `CALL`: a subscript which the call can change is kept
    in a local variable.
  - What can be executed during the `CALL` is found in one place (`executed.rs`): the programs and methods called, also
    through others, and the `GLOBAL` declaratives which are performed there, with what these call.
  - A program which such a declarative, a method or an entryCallback of the class library can call or cancel while it is
    running is counted (`Cobol.enters`), also the first one and a suite of `cobaltite test`: the run ends as in the
    interpreter. One which can be called again by `CALL` alone is refused, if it is not `RECURSIVE`.
  - A record which is where a pointer says can be any storage whose address some program takes: an argument with such an
    address is shared with the called program if that has such a record. `SET ADDRESS OF` and `ADDRESS OF` a `GLOBAL`
    record of `LINKAGE` are refused in a contained program.
  - For Micro Focus each contained program has a `RETURN-CODE` of its own (HRLHLHCLANU020).
  - Refused: an object reference which would have to be shared, and `RETURN-CODE` as an
    argument, if it is given twice, or, for IBM and GnuCOBOL, a contained program uses it as well: by its name, by a `CALL` without `RETURNING`
    or `GIVING`, which sets it, or by `STOP RUN` or the end of a further contained program, which read it. A `GLOBAL`
    index-name, `JSON-CODE`, `JSON-STATUS`, `XML-CODE` and `LINAGE-COUNTER` are refused alike. For `INVOKE`, and for a
    `CALL` of a name in an item, the run ends there when it is made ([what to do](../using/java-calls.md#return-code-for-a-contained-program)).
- **Parameters with zoned numbers**, alone or in a group, are a `Cobol.Area`, as the argument need not have numbers in
  them when the program is called, and a copy `BY CONTENT` may only fill a part of them. Their bytes are read only where
  the program reads the parameter, so a number which is not one ends the program there, by `run.invalid-zoned`, as in
  the interpreter.
- **Parameters with packed numbers** are a `Cobol.Area` for the same reason: an item without a `VALUE` given to the
  `CALL` has the bytes of `run.data-without-value`, for Micro Focus spaces (`DEFAULTBYTE"32"`, HRCDRHCDIR2L), which
  are not a packed number. They stay fields only if the program stores a number into all of them before it can read
  them or end, on each path (`sets_parameter_first` in `assigned.rs`): then the `CALL` does not give them the bytes of
  the argument at all, and takes back what the program stored. Such an item of the caller is in an area itself, and
  gives its bytes as they are, as a zoned one does. Test: `packed_without_value` in
  `tests/micro_focus.rs`.
- **The unused half byte of packed numbers** (`unused_half.rs`): with the rules of GnuCOBOL an `ADD` past the picture leaves a
  digit there. A number is in a `Cobol.Area` for it only where the program can see the half byte: in a group or another
  description which is used, in a `MOVE` to a packed item, in a key of `SORT` or in a comparison which it can end. `Cobol.addedPacked` and
  `Cobol.movedPacked` store it there, `Cobol.keyWithHalf` counts it in the key, and `Cobol.compared` ends the run where two packed
  items with decimals, or others for which it is not yet done, are compared. What becomes of such a half byte is told by `main`, or by `run` of the first program which Java code starts.
  Limit: that rule stays for the JVM. After a GnuCOBOL program, one of IBM or Micro Focus started with `run` in the same JVM leaves the half byte out
  too, without a message: start it with its `main`, or in a JVM of its own.
  UAR022 stays too: after a program of Micro Focus, one of another dialect in the same JVM, also with its `main`, keeps the sign of a
  negative number cut to zero and can stop at UAR022: run it in a JVM of its own.
  Tests: NUM-594 to NUM-690 in `arithmetic_cases`, `unused_half_byte_without_main_uar020_uar027` in `programs.rs`.
- **CALL with fewer arguments than parameters** (`missing.rs`): the program runs, and the run ends where it uses a parameter
  without an argument, with the words of the interpreter (HRLHLHPDF620S001, HRLHLHPDF804).
  - The caller sets the field `argumentsGiven` of the program, and `Cobol.given` checks it: before MOVE, SET, DISPLAY,
    INITIALIZE, ACCEPT, INSPECT, the arithmetic statements, GO TO DEPENDING and the `switch` of an EVALUATE, and in a condition at
    each comparison, so that AND and OR leave out what the interpreter leaves out.
  - Only programs which some CALL gives fewer arguments have the field.
  - The CALL is refused if the program uses the parameter elsewhere, where control need not get to it: in other
    statements (as an argument of a CALL, in STRING, UNSTRING, READ INTO, PERFORM TIMES or EXEC SQL), in a division, a power, a
    function or a computation with ON SIZE ERROR, in the description of a file, or in a program in it.
  - It is refused too if a class of the class library which calls programs (as Callback) is used, and so is INVOKE of a method
    with fewer arguments than it uses.
  - Tests: `fewer_arguments_*` of `crates/cobaltite-java/tests/micro_focus.rs`.
- **CALL of a name in an item** is a `switch` with all given programs whose
  parameters fit, and which cannot be active already. A note names them.
  For IBM the item finds a program in this one by its own name, and one which is not in
  another program by the name of its module, from `Cobol.calledName`. If the two are the same,
  `Cobol.calledApart` puts a `/` before the name of the module, and so do the labels of the
  `case`s of the `switch` for the programs which are not in another one.
- **CALL of a literal name which is not among the given programs** does what `cobaltite run` does without
  a description of the input which tells of the program (`not_given` in `calls.rs`): `ON EXCEPTION` or
  `ON OVERFLOW` if it has one, or else the run ends with "there is no program". A routine of the compiler's library is
  [executed or ends the run](../using/library-routines.md). Before that it
  ends, as `check_known` of the interpreter, if an item which it gives has bytes which are not known: a parameter
  which the description of the input tells only in part, or what EXEC SQL left. Where a program runs with a
  description, which cannot tell of calls in Java (`calls` is refused), the run ends there, also with `ON
  EXCEPTION`, as in the interpreter: "there is no program …, and nothing about it in the description of the
  input". So does a `CALL` of a name in an item which no given program has (test
  `description_without_sql_files_or_stop_docs_using_input`). A note says so, as the description could tell
  of the program. The calls of IMS (`CBLTDLI`, `AIBTDLI`) and IBM MQ (`MQ...`) are refused.
- **CALL with a literal and NODYNAM** of IBM: the class of the program keeps in
  `calledDynamically` how it was called, as long as the program is there. A program called
  both so and dynamically would be there twice, and is refused when that happens.
- **ON EXCEPTION** of a `CALL` of a program given together is left out, with a note: those programs are all there.
- **CANCEL** makes a new object. Files of the program are closed before, with
  `closeFiles()`. If the name is in an item it is a `switch`, as for `CALL`.
- **Nested programs** are inner classes, with one object in the program around
  them. So they use GLOBAL data as fields, like that one does. No name is used
  twice in a source unit, apart from `run` and `closeFiles`.
- **LOCAL-STORAGE** are fields which `run()` sets first, with `startLocalStorage()`. The index of a table in `LOCAL-STORAGE` or `LINKAGE` of a program with its own call (Micro Focus with a `LOCAL-STORAGE SECTION`, IBM with `RECURSIVE`, a method), and the field `xIsSet` beside it when the program looks at the index, are such fields too.
- **Recursive programs** have one object as well.
  - A first program which calls itself and is recursive has `main` and starts the run as `run` does.
  - Not yet: a run of which no class has a `main`, because the first program is called by another program of the run, and every other program is called too. `cobaltite java` tells so: `A is called by a program of the run, so no class has a main and none can start a run; start it by a program which calls it`.
  - A `CALL` of one which can be running keeps what the running call has of its own with
    `saveFrame()`: its LOCAL-STORAGE and the items of `DECLARE` and of parameterized sections
    (the objects which `startLocalStorage()` made), its indexes of each call with `xIsSet`, its
    parameters and the item after RETURNING (the characters of a group or an area), where its
    LINKAGE records are, the counters of loops and the places which statements keep (the
    count of `PERFORM … TIMES`, the result of a section), and the fields of `ALTER` and the
    field of the segment. While no activation of the program is running, `saveFrame()` gives
    null, so that the call begins as the program was last left, with its `ALTER` and its
    segment as they were, and `restoreFrame()` does nothing (`Cobol.isRunning`).
  - After the call it takes what is given back into local variables, gives the frame back
    with `restoreFrame()`, and only then stores into the items of the caller, which can be
    those of the frame (`recursion.rs`).
  - Programs in it have one object each, as the interpreter has one storage for them.
  - A call of one which uses pointers or has parameters `BY REFERENCE` of sections is
    refused, as the interpreter does not give addresses to such a frame.
- **Parameterized sections** of Micro Focus are methods as other sections. Their parameters, RETURNING item and
  DECLARE items are fields. A PERFORM, also of a section as a function, computes the arguments into local variables,
  keeps the fields of the section in others, sets the parameters, calls the method and gives the fields back what they
  had, so a section can perform itself (`sections.rs`). A parameter `BY REFERENCE` is a `Cobol.Area` which shares the
  storage of the argument, an area as well, until its frame is given back, so the section also sees what it changes by
  the name of the argument; `BY CONTENT` copies into it. Control which goes on into such a section throws an `IllegalStateException`.
- **RETURN-CODE** is one field for a program and those in it for IBM and GnuCOBOL. For Micro Focus each program has a field of
  its own (HRLHLHCLANU020), and a class has one. Between programs with fields of their own it is handed
  on after each call if any of the programs uses it, or if a `CALL` without `GIVING` can call a program which has
  `GIVING` after `GOBACK` or `EXIT PROGRAM` (Micro Focus). For GnuCOBOL `CALL ... RETURNING` of a
  program without `RETURNING` in its header moves its field to the item, and the one which calls
  keeps its own.
  Where the two programs describe it otherwise, as in two dialects, the field gets the number as by a `MOVE`, so one of IBM keeps four digits.
  Not yet: what a program of Micro Focus gives with `GIVING` to a caller of another dialect, in its `RETURN-CODE` or the item after `RETURNING` (the latter gets the `RETURN-CODE` of the called program).
  A program of Micro Focus ends the run at the `CALL` of one of another dialect, as in `run` ([guide](../using/calls.md#return-code-of-a-program-of-another-dialect)).
- **The system area of Micro Focus:** a program which has no `RETURNING` in its header and
  `GIVING` after `GOBACK` or `EXIT PROGRAM` keeps the number given in `givenArea`, and
  `systemArea()` gives that, or else its RETURN-CODE.
  - After the call the item after `GIVING` or `RETURNING` gets it, or else the RETURN-CODE of
    the program which called; the program which runs first gives it to `Cobol.ends`.
  - `STOP RUN GIVING` throws `Cobol.StopRun` with the number, as a `STOP RUN` without it does with the RETURN-CODE.
  - An integer in `COMP-5` is given as its value; another item as its bytes, which
    `givenArea` has as `COMP-5` of the size of the area would, and `GIVING ADDRESS OF` as the
    address.
  - `givenKind` tells the type and usage of what was given, as the interpreter tells them
    apart: the item after `GIVING` of the `CALL` has to have the same, or the program ends,
    and gets the bytes (`area_kind` in `calls.rs`).
  - An object reference after `RETURNING` of a `CALL` is refused, with a header too, and so is one after `GIVING` of `GOBACK`
    or `EXIT PROGRAM`.
  - With `RETURNING` in the header the item is the storage of the one of the `CALL` or `INVOKE` (HRLHLHDPF602). Java copies it into the field or area of the program before the call and back after it (`give_returning` and `take_back` in `calls.rs`), and leaves out the first copy where the program sets the item first. The subscripts are kept in local variables before the call. An item in a record which is where a pointer says has to be in the storage there before the program or method runs (`check_returned_is_there` in `pointers.rs`), else the run ends at the statement, as in `run`. Where the program can see the item by another name, both are one `Cobol.Area`, as for parameters (`sharing.rs`). Object references are always copied: the same one after `USING` and `RETURNING` of an `INVOKE` is refused if the method can use the parameter after it set what it returns.
  - A first program with `RETURNING` in its header is refused, as in `run` ([what to do](../using/calls.md#a-program-with-returning-which-was-given-first)); `check --for java` sets `Options::is_part` and does not refuse it.
  - RETURN-CODE gets them as a `MOVE` of what was given, also of characters and edited numbers. A
    binary item of 8 bytes without a sign (`P64`) gives its low 64 bits.
  - The call convention 1024, by which the item of `RETURNING` is the first parameter (HHMXCHMIXL19), is refused: Micro
    Focus has `DEFAULTCALLS` for native COBOL only (HRCDRHCDIR2M).
  - Call prototypes (`PROGRAM-ID. X IS EXTERNAL.`) are not translated, and a `CALL` takes `BY VALUE` or `BY REFERENCE` and the size of a literal from its prototype, as in the interpreter ([Call prototypes of Micro Focus](../dialects/compatibility/execution.md#call-prototypes-of-micro-focus)). The copies for `DELIMITED` and for a binary item of another size, `BY VALUE` or after `RETURNING`, are refused.
- **Switches** are `CobolSwitches.on`, which all programs share, as all programs of a run in the interpreter
  do. It is a class of its own, made when a program uses a switch, with the values which
  `cobaltite java --switches` gives, as native code has those of `compile --switches`. `SET` changes them.

### Names in the encoding of the source

Names of programs, entry points, methods and files are read in the encoding of the source, strictly, as
`cobaltite run` reads them (`encoded.rs`).

- A literal is read when the program is translated, with `Program::name_of_bytes`; bytes which are no
  character of the encoding are refused, naming them.
- An item is read when the program runs: `Cobol.programName`, `Cobol.fileName` and `Cobol.methodName` call
  `Cobol.nameOf`, a decoder of the WHATWG encoding standard in pure Java for UTF-8, Shift_JIS and EUC-JP
  (and ISO-8859-1, US-ASCII). The JDK sets `windows-31j` and `EUC-JP` serve only as the tables jis0208 and
  jis0212. Another encoding is refused where a name is read when the program runs.
- The test `decoders_are_those_of_cobaltite_core` (`tests/names_in_source_encoding.rs`) compares
  `Cobol.nameOf` with `decode_strict_with` of cobaltite-core for every sequence of one and two bytes, and of
  three in EUC-JP: the same characters, or the same bytes refused at the same offset.
- The errors have the texts of the interpreter: `not supported: the name of the program in N: bytes X'8EFF' at
  offset 0 are no character of EUC-JP, the encoding in which the source is read`.
- `Cobol.Objects` keeps the names of methods as the characters of their UTF-8, a byte each, and compares
  them in the case of ASCII letters only, as the interpreter does.
- Messages which name a method or entry point show its characters, read strictly from those bytes, so that they are
  the interpreter's text byte for byte: `does not understand "出金"`, and the messages of a Callback or entryCallback
  (`"invoke" of an entryCallback for "未定"`). The test `messages_show_japanese_method_names_clcalb06` compares them
  in Shift_JIS and EUC-JP.
- Messages which name a data-name or the file of a class show its characters too, byte for byte as the
  interpreter's: an argument of INVOKE (`"becomes" with 依存`), the item after RETURNING of INVOKE and of a
  Callback, the parameter BY VALUE and the item after RETURNING of the method a Callback calls, and the class
  `口座` (`an object of 口座 does not understand "出金"`).
  - The translator writes data-names into the Java source as their characters (`\uXXXX`).
  - The file of a class stays the characters of its UTF-8, a byte each, as CALL of a class extension compares it;
    messages read it strictly.
  - The test `messages_show_japanese_data_and_class_names_hrlhlhdbcs01s007` compares them in Shift_JIS and EUC-JP.
- The messages of statements and of checks at run time show data-names as their characters as well: pointers
  (`指標 would point outside the record which it points into`), CALL through a pointer
  (`the program in 手続 is called, but it is NULL`), INSPECT of a signed number, the checks of bytes which are not
  known or undefined, STRING and UNSTRING, the routines of unit tests, and refusals with a file or program name.
  - Names which are also compared stay the bytes of their UTF-8: the keys of EXTERNAL records and files, the
    program which owns undefined bytes, and SQL parameter names.
  - The class library compares the name in CLASS-ID with the file of the class (`className`, `display`) as
    characters in lower case, as the interpreter does; Java lowered the bytes of their UTF-8, which changed
    X'C0' to X'DE' too (the Greek `Α` of a class `口座Α`).
  - The tests `messages_of_statements_show_japanese_data_names_hrlhlhdbcs01s007` and
    `class_names_for_people_are_compared_as_characters_clbase06` compare them in Shift_JIS and EUC-JP.
  - What the class library gives the program, the names of classes (`className`, `description`, `display`,
    `Name`) and the message of `whatdidntIUnderstand`, is in the encoding of the source, not UTF-8, as in the
    interpreter: `bytesForPeople` encodes the characters as `text_in_encoding` of cobaltite-runtime does (no JIS
    X 0212 in EUC-JP) and refuses a character of no single code with its message (test
    `class_names_in_the_encoding_of_the_source_clbase06`).
  - `tests/messages_in_source_encoding.rs` runs a program for each of the other sites in Shift_JIS, in Java and the
    interpreter: EXTERNAL records, entry points, pointers, FREE, undefined bytes after READ, parameters which are
    not known, and the system area of CALL. An item of a LINKAGE record without an address, passed to a program
    which takes its address, is refused with the name of the record, as the interpreter names it. RETURNING of an
    item without the type and usage of what a program gave back through the system area names RETURN-CODE or the
    item after GIVING, as the interpreter does, not "the system area".
  - The variable of the object of a program which is called is not named as its class when the name has no case
    (`副`), as it hid the class.
  - A class which would have the name of one of Java that the translation or its runtime uses by its simple name gets a
    number: `Short2` for the program `SHORT`, `String2`, `BigDecimal2`. So do the classes of groups, and the field of an
    item `JAVA` (test `programs_and_groups_named_as_classes_of_java`).
- On UNIX a file name beyond ASCII goes to the file system as the bytes of the program. Java gives a path
  only as characters, which the JVM makes bytes in its encoding of file names (`sun.jnu.encoding`).
  After the filename mapping, `CobolFile` checks each part of the name which goes to the file system as it
  is: the JVM has to make the bytes of the program of it, or it is refused, as for a Shift_JIS program on a
  JVM in UTF-8: run Java with a locale of that encoding. On Windows the name goes as its characters. The machine
  decides which, not `platform` of the rules. An element which an environment variable maps is
  no matter: `フォルダ/a.txt` with `dd_フォルダ` set to a path of ASCII is opened on any JVM.
- A literal file name beyond ASCII in a program read in ISO-2022-JP is refused when the program is translated, before
  it runs: its kanji are bytes of ASCII after ESC $ B (WHATWG Encoding Standard 12.2.1), which `Cobol.nameOf` cannot
  read, and the interpreter gives the file system those bytes, not the UTF-8 which the JVM would make. Test
  `assign_file_names_in_iso_2022_jp_refused_bkfhfhnameu002` (crates/cobaltite-java/tests/names_in_source_encoding.rs).
- OPEN and SORT `USING` and `GIVING` name their files so. The value of an environment variable which gives
  the place of a file (`dd_`, `DD_`, `COBDATA`) is refused on UNIX if it has bytes which are no character of
  that encoding, as the JVM has U+FFFD for them and would give other bytes.
- Names which the class library takes in data are read so too, with `Cobol.Objects.encoding`, which the
  program sets before `INVOKE` where a program of the run has an encoding other than UTF-8: the message of
  "respondsTo" (clbeha0m) and "implements" (clbeha0b), of a Callback (clcalb06) and a SortedCollection, and
  the entry-point of an entryCallback (clentr09).
- Variables which the program sets (`DISPLAY UPON ENVIRONMENT-NAME` and `ENVIRONMENT-VALUE`, HRLHLHPDF80D;
  `SET ENVIRONMENT` of GnuCOBOL) are `Cobol.Environment`, for the run unit, and the filename mapping reads
  them before those of the system (BKFHFHNAMEU002), as `cobaltite run` does. The name is read when it is
  given, the value when a file is mapped with it, in the encoding of the program which opens the file
  (`namesIn` of the file); on UNIX its bytes have to be those which the JVM makes, as for a file name.
- On UNIX the interpreter has the names of variables as the bytes of the program, Java as characters:
  - a name beyond ASCII of the environment of the run is looked up by the bytes which the JVM gives the
    name of each variable; one which the JVM read with U+FFFD may be it, and then the name is refused;
  - a character with more than one code in the encoding of the source (X'ED40' and X'FA5C' of Shift_JIS
    are both U+7E8A) is refused in the name of a variable which the program sets, in one looked up in the
    environment, and in a part of a file name, as Java does not know which bytes the program gave
    (`Cobol.bytesIn`, test `variables_with_a_character_of_two_codes_are_refused_hrlhlhpdf80d`).
- The component framework reads the names of signals, sockets and methods in the encoding of the source,
  and refuses other bytes of the same characters as a name before; `getMessage` of a Callback or
  entryCallback gives back the bytes which the program gave (clentr06), as the interpreter (tests
  `component_signals_in_japanese_clbase0a`, `get_message_gives_the_bytes_of_the_program_clentr06`).
- Not yet: `ACCEPT` from the arguments, the command line and environment variables, and `DISPLAY UPON
  ARGUMENT-NUMBER` and `COMMAND-LINE`, which are refused.
- `tests/names_in_source_encoding.rs` runs the programs of `run_time_names_*` of the interpreter in both and
  compares what they show and write (`check_groups`). Where Java refuses what the interpreter does, a part
  of a file name beyond ASCII of a program in Shift_JIS or EUC-JP on a JVM in UTF-8, or a name with a
  character of two codes, the refusal is pinned instead.

### Native OO COBOL of Micro Focus

**Native OO COBOL of Micro Focus** (`objects.rs`): a class is a Java class whose one object,
`program`, has the class WORKING-STORAGE, and whose `KIND` tells `Cobol.Objects` of the
runtime how its objects are made and which methods it has.

- Its CLASS-OBJECT paragraph is the inner class `Factory`, its OBJECT paragraph `Instance`;
  each object, and each class object, has one of them for each class of its hierarchy, as in
  the interpreter.
- A method is an inner class of these, and each invocation is a new object of it, so a
  method can invoke itself.
- An object reference is a `long`, the number of its object from 1, 0 for none, so "hash"
  gives what it gives in the interpreter.
- `INVOKE` asks `Cobol.Objects` for the method, which also does what Base, Behavior, the
  NilObject, CharacterArray, ByteArray, the collections Dictionary, IdentityDictionary, Bag,
  Array, OrderedCollection, ValueSet and IdentitySet, Association and the intrinsic classes
  do, as the class library of cobaltite-runtime does them, with the same messages.
  - A class of CLASS-CONTROL as an argument is a local variable which
    `Cobol.Objects.libraryClass` gives.
  - A method of the class library reads an argument, and puts characters into the item after
    `RETURNING`, in its `Cobol.Area`, so that each data item of `INVOKE` has one.
  - A literal argument of a method of the class library is in a `Cobol.Area` of its own, as
    BY CONTENT copies it.
  - The methods which can have the name are then called as programs are,
    `doesNotUnderstand` without the arguments, between `Cobol.Objects.understanding` and
    `understood`, which keep the message for "whatdidntIUnderstand".
- The WORKING-STORAGE of a method, which all its invocations share (OOCTRL(-W)), is static
  fields of its class, and so is that of an object or class object with -W, which all its
  objects share.
- The `PROCEDURE DIVISION` of a class is `initialize` of its `KIND`, executed before the
  first message, those of the classes it inherits from first.
- A paragraph of a class which inherits `WITH DATA` extends that of the other class, whose
  fields are its copied items.
- A class extension has a `KIND` whose `extended` is the class it extends, which lists it in
  `extensions`.
  - A `CALL` of its name, as a literal or in an item, registers it with `Cobol.Objects`,
    which then looks for its methods after those of the class and tells as the interpreter
    does when one is invoked before that, or a class has a method twice with its extensions.
  - An invocation of one is in a new `Factory` or `Instance` of the extension for the
    object, which has no data of its own; `WITH DATA` it points to that of the class it
    extends.
  - `SUPER` in it is of that class.
- SortedCollection, Callback, entryCallback and the ExceptionManager execute methods written
  in COBOL: the sort method and "lessThanOrEqual" (opfwcl, rhclex05), the method of a
  Callback (clcalb05), the program of an entryCallback (clentr08) and the exception handler
  (clexpt06, 20.2).
  - A method or a program then implements `Cobol.Objects.Entered`, by which the runtime gives
    it the arguments and calls it.
  - An argument which is an object reference carries how to read and set it, as a Callback
    keeps its address.
  - `Cobol.Objects.entries`, which `INVOKE` sets, gives the programs which an entryCallback
    can call, as the program finds them.

Refused:

- a group, table or redefinition which a class inherits `WITH DATA`;
- the `PROCEDURE DIVISION` of a class extension, which the IR refuses too;
- "copy" of an object whose data has groups or tables (when it is executed);
- two methods of one paragraph whose names differ only in case;
- when it is executed: an item which is not an object reference after `RETURNING` of
  "invoke" of a Callback or an entryCallback, whose `RETURNING` the method would share;
- `ON EXCEPTION` of `INVOKE`: it is not in the general format of Micro Focus
  (HRLHLHPDF90D), and the IR refuses it. No other manual was found which has it: searched
  were the Server Express 4.0 SP2 manuals on amc.rocketsoftware.co.jp (`lrpdf9` and `lrooxt`
  are not there, `opclap` tells only that `doesNotUnderstand` of Base raises an exception),
  with "Micro Focus COBOL INVOKE statement "ON EXCEPTION" object oriented";
- object-oriented COBOL of IBM: its classes are Java classes on z/OS, whose methods are told
  apart by their signatures, and Java code for them would have to be written to fit those
  classes.

### Pointers

**Pointers** are `long` numbers: the addresses which the interpreter gives (`pointers.rs`,
`Cobol.Addresses`).

- A piece of storage, a record, gets one when the program first asks for it, from 0x10000 on
  and 16 bytes after the end of the one before rounded up to 16, so a program shows the same
  addresses in Java as with `cobaltite run`.
- A record whose address the program takes, or which is where a pointer says, is a
  `Cobol.Area`. One of the `LINKAGE SECTION` starts as `Cobol.Area.unset`, and `pointTo`
  finds the storage at the address. It need not fit there, as in the interpreter: only what
  is used has to be in it, so a part by reference modification is read and written alone.
- Micro Focus without `STICKY-LINKAGE` unlinks the records of the `LINKAGE SECTION` which are not parameters
  (HRCDRHCDIR6S): `run()` and `enterAt` of the program do it at each call.
- For Micro Focus the area of a record of a program which is where a pointer says has a class of its own, so that a use of its
  bytes while it has no address names the record, as `cobaltite run` does. `ADDRESS OF` and `SET ADDRESS OF` use none.
- `CALL ... RETURNING` or `GIVING ADDRESS OF` a record gives it the address which the program gave back.
- An address of no storage, or of storage which is gone, ends the program where it is used.
- `DISPLAY` shows `0x` and 16 hexadecimal digits for GnuCOBOL, else 10 digits; addresses are
  compared as numbers without a sign; `SET UP BY` and `DOWN BY` add, for Micro Focus only
  within the record.
- In a group, or in a record kept in bytes, a pointer has the bytes of the address in the
  byte order of the rules, and one of 4 bytes ends the program if the address does not fit.
- After `CANCEL`, and for `LOCAL-STORAGE` after the call, `forgetStorage()` and
  `forgetLocalStorage()` forget the addresses of the storage.
- A parameter whose address the program uses is where the argument is: the caller works out
  the address of the argument, whose record is a `Cobol.Area` for that, and the parameter
  gets it by `pointTo` before `run()`, in the order of the records, as the interpreter does
  when the program starts.
  - So what the program puts there the caller has at once, a missing argument gives `NULL`
    (for IBM one without an address ends the program), and `SET ADDRESS OF` the parameter
    only changes where the program looks.
  - A copy `BY CONTENT` or `BY VALUE` for it is a new `Cobol.Area` with an address of its
    own, forgotten after `run()`.
- A parameter which the program only passes on to one whose address is used is shared with
  the argument together with its piece of storage
  (`Cobol.shareWith(parameter, area, first, size)`), and `Cobol.addressShared` gives the
  address from that piece.
  - So does a parameter of a parameterized section whose address is used, and its copy
    `BY CONTENT` is a `Cobol.copyAt` for each argument, the same storage each time, as in the
    interpreter.
  - Refused: a record where a pointer says passed on to such a parameter, as it is not known
    which storage it is in.
- `ALLOCATE` gives new storage, with zeros or what `INITIALIZED` puts there, as a
  `Cobol.Area` with an address of its own; as in the interpreter there are at most
  2^30 bytes in all, and without room, also in the heap, the pointer gets `NULL`. Its characters are one array
  of Java `char`, made with zeros directly and never copied, so the most (2^30 characters) takes 2 GiB of the heap.
- `FREE` forgets its addresses and makes the pointer `NULL`; an address which `ALLOCATE` did
  not give ends the program, but for GnuCOBOL nothing happens. An argument in a record where a
  pointer says is shared with the parameter, so that it is gone for the program called when
  that storage is freed.
- `SET ... TO ENTRY` gives a program an address from the same numbers, the same each time, in
  a table from addresses to programs, where `CALL` through the pointer finds it; `CANCEL`
  takes it away, but for GnuCOBOL. A program in another one has no address and is refused, as
  is an unknown name, which is `NULL` for GnuCOBOL.
- [MF] `ADDRESS OF PROGRAM` is `outermost_address` in `calls.rs`: a literal is decided while translating, a name in an item by a `switch` over the separate programs. `0L` is `NULL`, and `Cobol.noted` keeps the warning of a name in an item. In a condition nothing can be done before it is reached, so a name in an item is refused there. A `CALL` of a pointer finds every separate program, also where a contained one has the same name.

Where the interpreter gives an address (`crates/cobaltite-interp/src`), and where Java does:

| Where | Interpreter | Java |
| --- | --- | --- |
| `ADDRESS OF` an item: `SET`, comparisons, `INITIALIZE ... REPLACING DATA-POINTER`, `CALL ... ADDRESS OF` | `address`, `address_at` in `pointers.rs` | `Cobol.address`, `Cobol.addressIn` from `pointer_value` in `pointers.rs` |
| A parameter whose address the program uses, when it starts | `tell_addresses` in `pointers.rs` | `tell_addresses` in `calls.rs`: `pointTo` before `run()` |
| `GIVING ADDRESS OF` of `GOBACK` and `EXIT PROGRAM` (Micro Focus) | `address` | `give_back` in `calls.rs` |
| `ALLOCATE` | `new_storage` in `pointers.rs` | `Cobol.Addresses.allocate` from `allocate` in `pointers.rs` |
| `SET ... TO ENTRY`, `ADDRESS OF` a program | `address_of_program` in `pointers.rs` | `Cobol.Addresses.ofProgram`, `ofEntry` for an entry point, from `program_address` in `calls.rs` |
| `CALL "SQLADR"` of Pro*COBOL | `sql.rs` | `sqllib` in `sql.rs`: `Cobol.address` of the argument, for `CobolSql.sqllib` |
| `EXEC CICS ADDRESS`, `GETMAIN`, `DFHCOMMAREA` | `cics.rs` | ✘ Java has no `EXEC CICS` |
| The PCB of DL/I | `dli.rs` | ✘ Java has no `EXEC DLI` |

### Data and storage

- **Storage which is looked at in several ways** is a `Cobol.Area`, which has the
  characters (`areas.rs`): several records of a file, `REDEFINES` where more than
  one item is used, `RENAMES`, and numbers which may be none, as with
  `IS NUMERIC` or after `MOVE HIGH-VALUES` to their group. Each description is a
  class with methods to get and set its items. All other data stay fields, and
  also a `REDEFINES` of which only one side is used. Where the program names neither side, a number whose
  bytes at the start are none is an area all the same, as its group has them.
- **Data without a `VALUE`** starts with the bytes which the interpreter gives it: for IBM
  `LOW-VALUES`, for GnuCOBOL what the rule `initialized` puts there. Text is those
  characters, such as `"\000".repeat(8)`.
  - A `DISPLAY` or `COMP-3` number whose bytes are not a number is still a field if the
    program always sets it before it uses it, as Java finds whether a variable is definitely
    assigned (`assigned.rs`). After a `PERFORM` it may be unset only if it may be unset before
    the `PERFORM` and at the end of the procedure, so a paragraph which is performed at the
    start does not count for later ones.
  - A number which is only used by its value (in arithmetic, comparisons of numbers and
    `MOVE` to numbers, `only_by_value`) is a field in any case, with what the interpreter
    reads from those bytes with `Number::get`, also when the program starts anew. Not a zero with a minus
    sign where the rules keep that sign (`run.sign-of-zero`), which no field has.
  - Otherwise it is in a `Cobol.Area`, with a comment which says why: it can be used before
    it is set on some path, or that is not known.
  - Each occurrence of a table with at most 64 is followed alone where its subscripts are
    numbers.
  - It is not known for a number in a larger table, with `REDEFINES`, `GLOBAL` or
    `EXTERNAL`, given to a `CALL`, changed by `ACCEPT` of a line, `STRING`, `UNSTRING`,
    `INSPECT REPLACING`, a file, or a write into its group or a part of it which is not a
    number stored into all of it, and in programs with pointers or `ALTER`.
  - `BINARY`, `COMP-5` and floating point are a number with any bytes, and stay fields.
- **`BINARY` which holds more than its `PICTURE`** has the number of all its bytes, as in the interpreter.
  `TRUNC` of Micro Focus (HRCDRHCDIR73) and `TRUNC(STD)` of IBM cut a number when it is stored, not when it is read.
  - Only items which something else than a stored number can set get the type and the bounds of their bytes
    (`filled.rs`, `Program::filled`): `9(9) COMP` is then a `long`, and `9(18) COMP` a `BigDecimal`. All others keep
    those of their `PICTURE`.
  - They are items with `REDEFINES` or `RENAMES`, in a group which gets characters, in a record which is read, `EXTERNAL`,
    where a pointer can point, in the `LINKAGE SECTION`, given `BY REFERENCE`, after `RETURNING`, and items without a
    `VALUE` which can be used before they are set.
  - By the rules of IBM an intermediate result has the digits of the `PICTURE`s. One with more is a size error, tested
    before with `ON SIZE ERROR` (`size_tests`); without it the run ends (`HexFloat.limited`). This also holds for `ABS`,
    `MAX`, `MIN` and other functions of such an item. Where a step has as many digits as there can be, 30 or 31, one with
    more is no size error: `HexFloat.carried` cuts off its first digits (`cuts_digits`), also in each step of `SUM` and
    `RANGE` (`limited_steps`), and in the quotient, the product and the difference of `DIVIDE` with `REMAINDER`
    (`carried_quotient`, `carried_remainder`, as `limited_division` of the interpreter). It is written only where the
    `PICTURE`s, or the bytes of a binary item, allow so many.
  - With `ARITHMETIC"OSVS"` and `"VSC2"` of Micro Focus (HRCDRHCDIR1A) nothing is stored then, and the run goes on. With a
    division by an item a `try` keeps the order: only a division by zero which comes first ends the run. `SUM` and
    `RANGE` where a step can have too many digits are refused there without `ON SIZE ERROR`.
  - `BINARY (n)` of more than 8 bytes (HRLHLHPDF40Q) is a `BigDecimal`. 16 bytes without a sign whose highest bit is set
    end the run where they are read, as in the interpreter ([semantic rules](../execution/semantic-rules.md)), so such an
    item of `COMP-5` is always in an area (`find_areas`), and one of `BINARY` where a `CALL` can set its bytes: a `CALL`
    passes its characters, and does not read it.
  - `COMP`, `COMP-5` and `COMP-X` of Micro Focus with 19 to 38 digits, and `X(9)` to `X(16)`, are the same (HRLHLHCLANU935,
    HRLHLHCLANU943; test `binaries_of_19_to_38_digits_hrlhlhclanu935_hrlhlhclanu943`).
  - A counter of `TALLYING` ends the run where it has no room (`counting_range`): beyond the `PICTURE` for `COMP` and for
    `COMP-5` of Micro Focus (HRLHLHCLANU943), beyond the bytes for `COMP-5` of IBM and GnuCOBOL.
  - `POINTER` and `GO TO DEPENDING ON` take such an item: a number which is no `int` is no position and no procedure
    (`Cobol.intOrZero`), and the pointer then stays as it is. As a subscript it ends the run (`Cobol.occurrence`).
    Any other `POINTER` with more digits than an `int` has is taken in the same way, as `PIC 9(12)` (test
    `pointers_of_twelve_digits` in `tests/programs.rs`).
  - What `RETURNING` of a `CALL` gives is stored as by `MOVE`, as in the interpreter, so that a larger number is cut to
    the `PICTURE` (`take_returned` in `calls.rs`, test `filled_in_other_ways_hrcdrhcdir73`).
  - Programs translated separately do not call each other (see "CALL of a literal name which is not among the given
    programs"), so classes made with different levels of the point USQ097 never pass such an item.
  - Test: `tests/filled_binaries.rs`.
- **Numbers in a group which gets any characters**, by a `MOVE` (but of `ZERO` to zoned numbers),
  `ACCEPT`, `STRING`, `UNSTRING` or `INSPECT`, and those in a record which the program reads, are in
  a `Cobol.Area` (`items_with_any_characters` in `areas.rs`), so that they keep the characters, as in
  the interpreter. A number is looked at only when it is used; zoned ones are shown and moved as their
  characters (`xxxText()`), and a `MOVE` of a group to a number puts the characters there
  (`setXxxText`). Elsewhere, as for a record which a nested program reads, spaces in such a number
  become zeros, and other characters which are not digits end the program; there is a note for each.
- **A group with OCCURS DEPENDING ON** always has all of its table. Only its text is
  cut, with `substring`, where the group is used as a whole, but not in a `WRITE` or `REWRITE` to a file
  whose records have one length: that gets the whole record area (`writes_whole_area`). `INITIALIZE` is a method
  with the number of occurrences.
- **`USAGE NCHAR` and `JAPANESE`** of Micro Focus are fields of their bytes, as alphanumeric ones. The IR refuses
  all which uses one of them by itself, so only the groups with them use them (`is_text` in `data.rs`).
- **MOVE to several items** takes what is moved again for each of them. Where one of them can change that, it is taken
  once, into a local variable before the first (`sent.rs`):
  - a subscript, a reference modification or a function of the sender is evaluated once ("MOVE statement", p. 429 of the
    Language Reference of Enterprise COBOL 6.4; HRLHLHPDFA02);
  - no page tells what the later items get where the sender shares its storage with an item, by its name or by a pointer:
    Java does as the interpreter;
  - by the rules of GnuCOBOL an item without a subscript or reference modification is read again, as measured with cobc 3.2.
- **MOVE of Micro Focus to an item which can start within what is moved** asks for the distance when the program runs
  (HRCDRHCDIR8G). Without `BYTE-MODE-MOVE` it ends the run (`Cobol.notWithin`); with it the characters are moved one after
  the other (`Cobol.movedOver`), also by `READ INTO`: those which are there then, also after another item of the same `MOVE`
  ([example](../using/java-calls.md#move-within-the-sender)).
- **MOVE of a zoned number of GnuCOBOL** to an item which shares bytes with it ends the run, as in the interpreter
  (`run.zoned-moves`). Where only a pointer tells that, it is asked when the program runs (`Cobol.shareBytes`).
- **Numbers which a pointer can reach** keep their characters, as other descriptions can set them (`is_at_address`).
- **INITIALIZE with REPLACING** by a literal, and of an edited item, puts the bytes which the IR has into each
  item which they cover (`initialize_replacing`), or into the area of a group which is in bytes. Each item has the
  subscripts of the one named after `INITIALIZE`, which can have an `OCCURS` of its own; where there is more than one
  line, they are in local variables, as the first can change them (`found_once`); not with
  GnuCOBOL, which finds them again for each item. A group with
  `OCCURS` or `REDEFINES` in it is in bytes for this (`find_areas`): the IR has the bytes of all occurrences, and
  none of the items which redefine others. With an item after `BY` it is the `MOVE`s of the IR.
  The IR moves to each occurrence of an item in a table at its address, with only the subscripts of the
  group after `INITIALIZE`; Java gives it the others as numbers, from that address and the tables of its
  `Datum` (`element_of`; for a GLOBAL item that of the program which has it), and refuses it where they
  cannot be found. The undefined marks which such a `MOVE` carries go to the same occurrence. With FASTINIT
  of Micro Focus and a table whose first element gives its `FILLER` items or pointers to the others, an item
  after `BY` is refused, as there is no group to copy them in.
- **FASTINIT** of Micro Focus: the IR copies the `FILLER` items of the first element of a table to the others before
  `INITIALIZE`. The record is then a `Cobol.Area`, and these copies are copies of its bytes (`fast_copy`,
  `cobaltite_ir::undefined::first_element_copy`), with the marks of undefined bytes and of bytes not known: `Cobol.copyMarks`
  gives the receiving part the marks of the source, also those of `ACCEPT ... FROM ENVIRONMENT` and of a NULL, and the
  source is no use of its bytes (HRLHLHPDF90B).
- **`PROGRAM COLLATING SEQUENCE`** is a field `collation`, a `Cobol.Order` with the position of each character
  and the first character at each position. Comparisons of characters use it (`collation.compare(a, b)`), and
  so do `MAX`, `MIN`, `ORD-MAX` and `ORD-MIN` of characters; `ORD` and `CHAR` where `run.ord-and-char` is
  `by-sequence`. The key of a `SORT` or `MERGE` takes the order of the statement, or else that of the program.
- **WHEN-COMPILED** is when the program started, as with `cobaltite run`: `Cobol.STARTED`, which takes the
  time when `Cobol` is loaded. The property `cobaltite.clock` makes that clock a fixed one for tests.
- **The date and time** come from `Cobol.clock`, so that tests can set it.

### Strings

- **STRING** is a sum of texts, put into its target by `Cobol.insert`. If the line
  before only clears the target, or the counter of `INSPECT TALLYING`, the
  statement sets it itself (`take_clearing`). Where a later item, a delimiter or the
  pointer can be in the target, `Cobol.Stringing` puts one item there after the other, as the
  interpreter (`string_by_items`); no page tells what is right there. For GnuCOBOL, which
  evaluates them in turn, it is refused where a subscript, a length or an argument of a function is in the target by its name.
  An item, delimiter or function which can end the run, as one with a subscript in an item, is put there in the same way if the
  statement need not come to it: behind a possible overflow, or with a `POINTER`. It stands in `if (!string.overflows())`.
- **UNSTRING** takes its pieces from an object, `Cobol.Pieces`. Subscripts which the statement evaluates once are local variables before it. A receiver which can end the run stands in `if (pieces.hasNext())`, and with a `POINTER` so do such delimiters. **INSPECT** uses
  `String.replace`, `Cobol.count` and the like where no phrase takes something
  away from another one, and otherwise `Cobol.tally` and `Cobol.replacing`.
- **INSPECT** counts in a number with a sign its digits without the sign, as the interpreter does
  (`inspected`). `REPLACING` and `CONVERTING` in such a number (only zoned ones are allowed) change its digits
  and keep its sign, also when it becomes zero, as `Number::put_characters` does; a character which is not a
  digit ends the program. A Java number has no negative zero, so the number keeps its characters: it is in a
  `Cobol.Area` (`items_with_any_characters`), and `Cobol.fieldDigits` and `Cobol.putDigits` read and set them.
- **Numbers with `P` in their picture**: `DISPLAY` shows their digits with the zeros which `P` stands for, or
  the point before them, as `display` in `moves.rs` of the runtime (`Cobol.showScaled`). `MOVE` of an edited
  item with `P` to a number takes the number which it shows, with the zeros of `P` (`Cobol.deEdit` with a
  negative scale). By the rules of Micro Focus (`run.display-numbers = "micro-focus"`) `DISPLAY` shows only the
  digits which are stored, without the zeros of `P` and without a point, as other numbers are converted to
  USAGE DISPLAY (HRLHLHPDF80D) and `P` is no character of the item (HRLHLHPDF40G); `display_as` in `moves.rs`
  does the same.
- **Counters and pointers** which get too large end the program, with
  `Cobol.counted`.

### Files and reports

- **Files:** `read()` gives null at the end. With `FDCLEAR` of Micro Focus the record area gets the byte
  of `DEFAULTBYTE` after each `write`, for a file with keys before `INVALID KEY`,
  `NOT INVALID KEY` and the declaratives (`clear_record`). A `write` with an invalid key, or beyond the boundaries of the
  file, leaves it as it is (`leavesRecordArea()`). A record which is only used by
  `WRITE ... FROM` and `READ ... INTO` gets no field if it is a group or plain text, for which the `MOVE` changes
  no characters. A number, an edited or a `JUSTIFIED` record has its field, and is moved by the rules of `MOVE`.
- **RECORD VARYING ... DEPENDING ON:** `length()` gives the length of what was read,
  and `withLength(n)` comes before `write`. What is written is the start of the
  record area, as in COBOL, so records of several lengths are a `Cobol.Area`.
- **Files with keys** are a `KeyedFile` (`keyed.rs`), which is told the key and then
  what to do: `c.at(id).find()`. A method with `try` gives false where COBOL has
  `INVALID KEY`; the one without it ends the program, or only sets the
  `FILE STATUS`. `READ PREVIOUS` (`readPrevious()`) goes on from where reading is, as in the
  interpreter, whose states `KeyedFile.Reading` copies. For Micro Focus, `locksRecords(...)` says how the file
  locks its records, by its `LOCK MODE` and the directives, and `reading(...)` gives a `READ` its phrase for locks.
  `UNLOCK` (`unlock(...)`) frees those locks, and `COMMIT` and `ROLLBACK` those of all files
  (`CobolFile.freeAllRecords()`). For GnuCOBOL there are no locks for records, and `UNLOCK` only sets the `FILE STATUS`.
- **The rules for files** are each followed alone, as in the interpreter: `asGnuCobol()` for the
  statuses of GnuCOBOL (`files.status`), `counted()`, `varying()` or `headed(...)` for the length before a record
  (`files.length-of-record`), for a file with keys too: an indexed file with `headed()` has the same bytes as one of `run`, `ofMicroFocus()` for lines (`files.line-sequential`), and `over(...)` and, for a relative file, `keepsRest()` for the rest of the
  area (`files.rest-of-area`). So the standard has the statuses of IBM with the lengths and the area of
  GnuCOBOL.
- **`CLOSE`** with `LOCK`, `NO REWIND`, `REEL` or `UNIT` is `closeWithLock()`, `closeNoRewind()` or
  `closeReel()`, and `OPEN … NO REWIND` is `noRewind()`. They give the statuses of the interpreter: a file
  closed with `LOCK` gives 38 when it is opened again, and one which is not a tape gives 07.
- **A file whose name is in an item** is told the name each time before it is opened: `f.named(path).openInput()`.
- **OPTIONAL files** are told so (`optional()`). One which is not there has no records for input, and is made
  for the rest, as in the interpreter; the status of `OPEN` is "05" then, for `OUTPUT` only for lines of
  GnuCOBOL. As cobc does it, an I-O file of GnuCOBOL whose directory is missing, a sequential or relative one,
  and lines opened I-O, are not made: they have no records, `REWRITE` gives "43" and `WRITE` to a relative
  file "24". For GnuCOBOL the first `READ` by a key of one which is not there tells the end.
- **The rest of the record area** stays by the rules of GnuCOBOL when a shorter record is read. So
  `over(area.text())` tells what is there, before `read()`. `READ ... INTO` only gets what was read,
  `whole(text)`. In a relative file all of the area is kept, with the length of the record.
- **A fixed-length record which is not complete** at the end of a file is read by the rules of GnuCOBOL and ISO 1985, and the run goes on: each `READ` has `over(…)` with the record of the program. If the program has no field for the record, as only `INTO` and `FROM` name it, the file keeps it itself: `keepsRecord()`.
- **Bytes which READ left undefined** for IBM, after a shorter record, end the program where the
  interpreter ends it, by the rules of `cobaltite_ir::undefined` (`undefined.rs`). The records of such
  a file are an area, and `Cobol` keeps the undefined bytes of areas: `Cobol.readTo` after `READ`,
  `Cobol.used` for what a statement uses, checked at its start, `Cobol.defined` in a condition,
  `checking` before `WRITE` and `REWRITE`, and `Cobol.passedOver` before `INITIALIZE`, which leaves
  the marks as they are and tells when such bytes are used. No statement forgets the marks of bytes
  which it does not store. What is put into an area is not undefined any more; a `MOVE` to a part of
  such an item puts only that part.
- **A `CALL` with a part of such a record** asks with `Cobol.usedBehind`, before the program is entered, for what is after the argument,
  as far as the parameter of the program called goes. A parameter which is passed on to a longer one has a second field, as `behindA`,
  in which each `CALL` puts the record from the argument on (`undefined::carried`). A part as `R(1:N)` for a longer parameter gets the
  bytes of the record behind it (`Cobol.charactersFrom`). Not yet: a longer parameter which the program called uses
  ([the guide](../using/other-results.md#a-call-with-a-part-of-a-shorter-record)).
- **`SAME RECORD AREA`**: the records of the files which share it are in one `Cobol.Area`, as large as the
  largest of them; a smaller record is a part of it. `READ` fills it also where the program only names the record of
  another of the files. Also those of a `SORT` file. The area is declared before the
  record which is described first, whatever the order of the `SELECT`s is.
- **`RECORD CONTAINS` with more characters than a record** (`has_longer_area`): the records are a `Cobol.Area`
  as long as the clause, as the storage of the interpreter is, and its bytes after the first record start as the
  interpreter has them. Where all records have the length of the clause (for IBM, and Micro Focus with `RECMODE"F"`),
  `WRITE` and `REWRITE` of a shorter one give the file all of the area. A `SORT` file with it is still refused.
- **`EXTERNAL`** records are areas whose storage `Cobol.external(record, name, size, byteAtFirst, program, canBeShorter, nulls...)` gives:
  the first program makes it, for Micro Focus with the byte of its `DEFAULTBYTE` everywhere but in object references, which are null
  (`nulls` has the place and size of each), otherwise with bytes 0, and the others get the same, as long as the size allows it. A program
  which describes it longer, or shorter where the rules do not allow that, ends the run with the message of the
  interpreter (`the EXTERNAL record 共有 has 6 bytes in 副, but 4 bytes in the program before`) when it is first
  called, before anything of it is done: its object is made then, in the initializer of its class, and `main`
  tells the failure inside the `ExceptionInInitializerError` (`Cobol.failed`). `CANCEL` of a program
  which was not called yet does nothing, as in the interpreter, and does not touch its class (`Cobol.isLoaded`). An
  `EXTERNAL` file is one `CobolFile`, which `CobolFile.external(name, () -> ...)` makes for the first program;
  each program still sets its own `FILE STATUS` and has its own declaratives.
- **`LINAGE`**: before each `OPEN` the file gets the values the clause has then, `f.paged(lines, footing, top, bottom)`,
  and before a `WRITE` only if that goes to the next page, `if (f.turnsPage(1)) { f.paged(...); }`. It keeps the page
  and `LINAGE-COUNTER` (`f.linageCounter()`) itself, as `write_on_page` of the runtime does. `WRITE` with `END-OF-PAGE` asks `f.isAtEndOfPage()` after it, and `NOT END-OF-PAGE` comes after
  a `WRITE` without an error which did not reach it.
- **Declaratives** for errors of files are fields of the class `CobolFile.Declarative`, which perform their section.
  A statement tells the file which ones the program has for it, `f.declaring(errors).openInput()`, and
  `f.declare()` performs the one which is needed then, the first one for the mode in which the file was opened.
  If it does, the rest of the statement is left out: `if (!f.declare()) { ... }`. `unexpected()` says
  that the end of the file or an invalid key is an error, as the statement has no phrase for it.
  A `USE GLOBAL` one of a program around the one of the file is the field of that program's class, which is
  around the class of this one: `Outer.this.errUse`. For all dialects but Micro Focus it is `Outer.this.errUse.apart()`,
  which has the PERFORMs and the counts of `TIMES` of its own.
  With Micro Focus `SORT` and `MERGE` ask `f.declare()` for each file of `USING` and `GIVING` too, and
  `CobolSort.goOn` tells whether the statement goes on when the procedure comes back (`UFI043`).
- **SORT** is a `CobolSort` (`sorting.rs`), a list in memory. Each key is a
  comparator which takes its part out of the text of the record. A zoned number is read as the interpreter reads it
  (`Cobol.fromZoned`), also where its characters are not digits: by the rule `run.invalid-zoned`, for GnuCOBOL by the
  last four bits of each character, and for the others the program ends, for Micro Focus with error 163. The main
  method of the program sets `Cobol.readsLowBits` and `Cobol.stopsWith163` by the rule. If the records
  have different lengths each keeps the spaces at its end which belong to it, but by the
  rules of GnuCOBOL (`asGnuCobol`) all are as long as the area.
- **Reports** (`reports.rs`): the IR makes the statements for them of other operations, on places which no item
  has (`ReportStorage`). LINE-COUNTER, PAGE-COUNTER, the counters of SUM and what is known of the controls are fields;
  each line which is printed is a `Cobol.Area`, whose items have methods as those of an area have. Each routine of
  the IR, such as what prints a group, is a method: its blocks are the cases of a `switch` in a loop where control
  goes back, else one after the other. What `GENERATE` adds is found by the place of the entries with `SUM`, also in a copybook. `CobolFile.print` and `printPage` print the lines and go to the next page, as
  the interpreter does.

## Tests

- `programs.rs`, `files_and_calls.rs`, `nested_and_shared.rs` and `keyed_and_sorted.rs` have
  programs for each feature, and also compare whole classes as text.
- `hexadecimal.rs` is for floating point of IBM, and `gnucobol.rs` has those for the rules of
  GnuCOBOL, and the random programs are also compared by them, if they are not refused.
- `random.rs` makes programs with random data, strings, control flow, records, records with
  several descriptions or lengths, nested programs, files whose records have different
  lengths, and files with keys; `COBALTITE_FUZZ` is how many, and `COBALTITE_SEED` where to
  start.

They need a JDK (17 or later). With `COBALTITE_COBC` as the path of `cobc`, programs with the
note `AGAIN` are compared with GnuCOBOL; without it they are left out.

`COBALTITE_NIST_JAVA=1` makes `apps/cobaltite-cli/tests/nist.rs` translate the programs of the
COBOL 85 test suite as well, and compare their reports with those of `cobaltite run`; see its top. Programs with
a description of the input get it in `COBALTITE_INPUT`; that of NC214M stops the date and time (`now`), so its
report, which shows them, is compared whole.
