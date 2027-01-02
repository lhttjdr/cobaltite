# The SQLCA and the answers of Pro*COBOL

English · [简体中文](../../zh/using/input/sqlca.md) · [日本語](../../ja/using/input/sqlca.md)

Part of [Describing the input of a program](README.md). Related: [all docs](../../README.md)

With MODE=ORACLE and ANSI13 the status is in the SQLCA, which has to be in the scope of the SQL statements (G 2-7, 2-20, in the Programmer's Guide of 8.0.5 to 26); a program with an `SQLCODE` of its own and no SQLCA is refused. Only 8-9 hints otherwise ("if you have explicitly declared SQLCODE and not included SQLCA"), and it is about SQLGLM.

- With NESTED=YES, the default, the SQLCA, ORACA and SQLDA of `EXEC SQL INCLUDE` are GLOBAL, so a nested program without its own has them (2-17, 14-23).
- One which the program declares itself is as it is written, and with NESTED=NO none is GLOBAL.
- `EXEC SQL INCLUDE SQLCA.ANX` gives an SQLCA which is EXTERNAL (2-20); a file of that name is found before `SQLCA.cpy`.

## The ORACA

With ORACA=YES the ORACA is filled after each statement (8-17 to 8-21); it then has to be in the scope of the statements, from `EXEC SQL INCLUDE ORACA` (14-24), or the program is refused. ORACA=YES and NO can be given as the other options below, and in `EXEC ORACLE OPTION` in the source, where it holds from there to the end of the file (14-6).

- ORASTXTF tells when the text of the statement is saved: 0 never, 1 on SQLERROR, 2 on SQLERROR or SQLWARNING, 3 always (8-19); another value stops the program, as the manual says nothing of it.
- ORASTXTC holds the bytes which `CALL "SQLGLS"` gives, at most 70, and ORASTXTL the number of bytes of the whole text (19, 8.4.5.8, 8-22: "At most, the first 70 characters of text are saved" into the PIC X(70) of Figure 8-3).
  - So a character which the encoding has at two codes keeps the code of the source, and the text is cut before a character, in the interpreter, compiled programs and Java alike.
  - Where those bytes are not known, or a character is not in the set of NLS_LANG, the fields are not known instead of refused as SQLGLS is: the statement runs, and a program which reads them stops. Only ORASTXTL is not known when such a character lies after the 70 bytes. ORASTXT and the ORACA, which have them, are not known either (test `oraca_groups_with_orastxtc_not_known_8_22`); Java stops there too, but names the field, not the group (not yet in Java).
  - Tests: `orastxtc_holds_the_bytes_which_sqlgls_gives_8_22` and `statement_bytes_with_a_host_name_not_in_nls_lang_8_16_8_22` (cobaltite-interp tests/sql/cases.rs, also in Java); tests/compile/sql-oracle-orastxtc-sjis.cbl (cobaltite-cli, compiled as with `run`); `oraca_text_not_known_stops_a_compiled_program_8_22` (cobaltite-cli tests/compile.rs: a compiled program goes on and ends at the look).
- CONNECT, FETCH, COMMIT and ROLLBACK are parsed by Pro\*COBOL, so their text is not saved (8-20). EXECUTE IMMEDIATE, PREPARE, EXECUTE, OPEN and the other statements sent to Oracle save theirs; the samples of methods 2 and 3 show the text of a prepared statement after a failed EXECUTE or OPEN (9-11 to 9-17). For CLOSE, DESCRIBE and the like the manual does not tell whether Oracle parses them, so the text fields are not known after them.
- ORASFNMC has the name of the source file without its folder, at most 70 bytes, and ORASFNML the number of bytes stored (19, 8.4.5.9, 8-23: "At most, the first 70 characters are stored"). ORASLNR has the line where `EXEC SQL` starts (the manual says "at (or near)", 8-20).
  - The bytes are those of the name in the encoding of the source, as a literal has them, cut before a character; NLS_LANG plays no part, as only the program which Pro\*COBOL generated has the name when SQLLIB fills the ORACA. The Guide does not say which bytes; the interpreter, compiled programs and Java do the same.
  - Where a character in the 70 bytes has no code in that encoding, or more than one (≒, X'81E0' and X'8790' of Shift_JIS), both fields are not known: the statement runs, and a program which reads them stops. Java refuses a name other than ASCII in an encoding other than UTF-8, Shift_JIS, EUC-JP, ISO-8859-1 and US-ASCII.
  - Tests: `orasfnmc_holds_the_bytes_of_the_name_of_the_file_8_23` (cobaltite-interp tests/sql/cases.rs, also in Java); `orasfnmc_in_the_encoding_of_the_source_compiled_8_23` (cobaltite-cli tests/compile.rs, 顧客更新.cbl in Shift_JIS, compiled as with `run`).
- The statistics of the cursor cache (ORAHOC, ORAMOC, ORACOC, ORANOR, ORANPR, ORANEX) are what SQLLIB did with the database, which is not here: after COMMIT or ROLLBACK, which set them (8-20), they are not known.
- ORACCHF, ORADBGF and ORAHCHF only make SQLLIB check itself, which does nothing here.
- ORACAID and ORACABC are left as the program has them, as the manual does not say when SQLLIB sets them.

`run`, a compiled program and Java do the same with a field which is not known: the program goes on after the statement and ends, with the reason, where it looks at the field ([The SQLCA as a whole](sql.md#the-sqlca-as-a-whole)).

## Warnings and cut text

An answer can set the flags SQLWARN2 to SQLWARN5 of the SQLCA (8-8, 8-9), which then set SQLWARN0:

```toml
[[sql]]
statement = "SELECT AVG(SAL) ..."
rows = [[1500]]
sqlwarn = [2]          # NULLs were left out of a group function
```

- SQLWARN1 is set when a text is cut. SQLWARN4, 6 and 7 are not in use (8-9); with the release 8.0 SQLWARN4 is set after UPDATE and DELETE without WHERE (8.0.5, 9-25).
- With a database, each with SQLCODE 0 (6-16, 8-7):
  - SQLWARN2: a group function left out NULLs, with SQLSTATE 01003 (8-9, 8-22): at `SELECT INTO`, and at the `FETCH` which gets the row, or, with rows fetched ahead ([`PREFETCH`](databases.md#rows-fetched-ahead)), its batch. The `FETCH` which ends with NOT FOUND has none, as the client of Oracle gives none then.
  - SQLWARN3: the query has more columns than there are host variables, which get the first ones (8-9). More host variables than columns are the point `USQ116`, refused.
  - SQLWARN5: a static `EXEC SQL CREATE` of a procedure, function, package or package body which does not compile (6-16, 8-9). After other statements which compile something with errors (types, triggers, views, `ALTER`, dynamic SQL) the flag is the point [`USQ120`](../../unspecified-behaviour.md#points-of-exec-sql), and after a block `USQ115`.
  - SQLSTATE is 01000, the class "warning" of Table 8-4, with SQLWARN3, SQLWARN4 or SQLWARN5 alone, and 01004 for a cut text.
- Some flags are not settled by a page or a measurement: [flags which are not known](#flags-which-are-not-known).
- Tests: tests/oracle/sqlwarn and sqlstate (run, compiled and Java), `flags_of_sqlwarn_in_doubt_usq115_8_9_5_8`, `flags_of_sqlwarn_which_are_not_known_8_9_5_8_usq115`.
- `WHENEVER SQLWARNING` is for SQLWARN0 too, also with `sqlcode = 0` (8-11).
- A text longer than its host variable is cut, with its length in the indicator; for `PIC N` and `PIC G` both count in characters (4-30).

### Flags which are not known

After these statements the flags named are the point [`USQ115`](../../unspecified-behaviour.md#points-of-exec-sql), and SQLWARN0 with them, unless another flag is set:

| Statement | Flags |
| --- | --- |
| UPDATE or DELETE without WHERE, static, of `EXECUTE IMMEDIATE`, or at its `PREPARE`, from release 8.1 on (5-8, E-66 against 8-9) | SQLWARN4, SQLWARN5 |
| INSERT, UPDATE, DELETE, MERGE, CREATE TABLE ... AS SELECT or CREATE MATERIALIZED VIEW with a group function (8-9), also at the `EXECUTE` of a prepared one, or with a database at the `PREPARE` of a `CREATE`, which executes it (9-4); not for `COUNT(*)` nor a function with `OVER`, nor for a view BUILD DEFERRED or ON PREBUILT TABLE, which executes no query | SQLWARN2 |
| a warning of the database with release 8.0 (9-20 against 9-25 of 8.0.5) | SQLWARN2, SQLWARN5 |
| a block which compiled an object with errors (8-9) | SQLWARN5, SQLSTATE |

- A program which does not look at them runs. `cobaltite run`, a compiled program and Java stop where the program looks at such a flag, or at `WHENEVER SQLWARNING` where no other flag is set; a look at SQLWARN1 alone, for a cut text, goes on.
- The message has `SQLWARN after DELETE without WHERE`, `SQLWARN after INSERT with a group function` or the like, and the pages which disagree.
- A view whose query has the group function is not told: the program sees no flag.

To go on, write the statement so that nothing is in doubt:

```cobol
           EXEC SQL DELETE FROM CBL_SWT WHERE 1 = 1 END-EXEC.
```

```cobol
           EXEC SQL SELECT SUM(V) INTO :N FROM CBL_SWT END-EXEC.
           IF SQLWARN2 = "W" DISPLAY "NULLS LEFT OUT" END-IF.
           EXEC SQL INSERT INTO CBL_SWT VALUES (2, :N) END-EXEC.
```

Look at SQLWARN2 between the two statements: the `SELECT` sets it when the function left out NULLs, and the `INSERT` resets it.

Or accept blank flags with `--unspecified USQ115=unguaranteed`, which gives a warning.

**Programs this changes.** In earlier versions the flags of the table above were blank, by `run`, compiled and in Java.

| A program which | Old result | New result | What to do |
| --- | --- | --- | --- |
| looks at such a flag, or at SQLWARN0, after a statement of the table | it saw a blank and went on | it stops at the look; the statement, and what stands between the two, is done | Write the statement as above, or accept blank flags |
| has `WHENEVER SQLWARNING` with an action in force at such a statement | the action was not taken | it stops after the statement, which is done | The same |
| has `WHENEVER SQLWARNING` with an action in force, or looks at SQLWARN2, at a `SELECT INTO` or `FETCH` from a database whose group function leaves out NULLs | the flag was blank | SQLWARN0 and SQLWARN2 are "W", and the action is taken | Leave the NULLs out in the query, as with `WHERE V IS NOT NULL`, if they are no reason for a warning |
| makes a procedure, function or package with a static `CREATE` which does not compile, and looks at SQLWARN5 or has `WHENEVER SQLWARNING` with an action in force | the flag was blank | SQLWARN0 and SQLWARN5 are "W", and the action is taken | Correct the text of the unit |

This program displays `DELETED` and stops at the `IF`:

```cobol
           EXEC SQL DELETE FROM CBL_SWT END-EXEC.
           DISPLAY "DELETED".
           IF SQLWARN0 = "W" DISPLAY "WARNING" END-IF.
```

The message has:

```text
what is in it is not known, as it comes from SQLWARN after DELETE without WHERE
```

With `WHERE 1 = 1` in the `DELETE` it goes on. Without a change of the source it goes on, with a warning, by:

```sh
cobaltite run --dialect ibm --sql oracle --preprocess --input input.toml --unspecified USQ115=unguaranteed PROG.cbl
```

## Numbers

- A number too large for its host variable is an error of Oracle, with an answer as with a database. The code depends on the item:

  | Host variable | Error | SQLSTATE |
  | --- | --- | --- |
  | COMP, BINARY, COMP-4, COMP-5 | ORA-01455 | 22003 |
  | COMP-3, and DISPLAY with `SIGN LEADING SEPARATE` | ORA-01457 | 22003 |
  | DISPLAY of any other form: `PIC S9(n)`, `PIC 9(n)`, `SIGN LEADING`, `SIGN TRAILING SEPARATE` | ORA-24353 | 99999 |
  | COMP-1, also for a number too small for it, as 1E-38; COMP-2 holds each NUMBER | ORA-01426 | 22003 |

  - The SQLSTATE is that of Table 8-4 (8-24), which has no entry for ORA-24353. The codes were measured with the client of Oracle Database Free 23.26.4; Error Messages 10.2 has the texts. A program which tests `SQLCODE = -1457` for a DISPLAY item tests -24353 too, or `SQLCODE < 0`.
  - A binary item then has the low-order bytes of the number where 8 bytes hold it, as 7 for 65543 in `PIC S9(4) COMP`. A DISPLAY item has `:` in the places of its digits where the number is too large only as it is rounded, as 999.5 for `PIC S9(3)`. The others keep their value. The host variables before it have their values, those after it and its indicator do not change (measured with Oracle Database Free 23.26.4).
  - The next `FETCH` of the cursor is the point `USQ117`, refused: `CLOSE` and `OPEN` it again.
  - A number below 0 which a query gives to a DISPLAY item without a sign is ORA-24355, SQLSTATE 99999, and the item has its digits: 002 for -1.5 in `PIC 9(3)` (measured). Declare the item with `S`. From CALL, RETURNING, a block or a descriptor it is refused, not yet done. For a COMP-3 item without a sign it is refused, as no page tells what it becomes (4-12).
  - Tests: tests/oracle/sqlrows, tests/oracle/hostdisp, tests/oracle-refused/negative-unsigned, `a_number_too_large_for_its_host_variable_4_31_8_24`, `the_sign_of_a_number_cut_to_0_and_the_limits_of_comp_1_4_5`.
- What `PIC N` sends are its characters.
- A number for a character host variable (`PIC X`, `VARCHAR`, and CHAR, CHARF, LONG, LONG VARCHAR, VARCHAR and VARCHAR2 of `EXEC SQL VAR`) becomes its characters, left-justified and blank-padded, and if they do not fit, scientific notation as in the guide's example, 123456789 in 6 characters as `1.2E08` (4-8 of 12.2; the same from the Precompilers 1.8 guide to 26).
- A number with more decimals than a numeric host variable has loses them. Whether it is cut or rounded depends on the item: `SELECT 2 / 3 INTO :D FROM DUAL` gives

  | Host variable | The decimals are | 2 / 3 |
  | --- | --- | --- |
  | `PIC S9(4) COMP`, BINARY, COMP-4, COMP-5 | cut | 0 |
  | `PIC S9(5)V99 COMP-3` | cut | .66 |
  | `PIC S9(5)V99 SIGN LEADING SEPARATE` | cut | .66 |
  | `PIC S9(5)V99`, `PIC 9(5)V99`, `SIGN LEADING`, `SIGN TRAILING SEPARATE` | rounded, a half away from zero | .67 |

  - COMP, COMP-4, COMP-5 and BINARY are INTEGER, COMP-3 and PACKED-DECIMAL are DECIMAL (Table 4-6 on 4-12): "digits after the decimal point are truncated" (4-5). For DISPLAY no page tells it: measured with the client of Oracle Database Free 23.26.4, with each of the five types which Table 4-6 has for it.
  - A program whose items have to agree uses `TRUNC(x, 2)` or `ROUND(x, 2)` in the query: then each item has the same number.
  - A number below one unit of the last place of a DISPLAY item which is rounded gives 0, but 1 unit from 0.9995 units on: .9 is 0 in `PIC S9(3)`, .9995 is 1 (measured).
  - It is so for each way a value comes: SELECT, FETCH, RETURNING, CALL, an ANSI descriptor and an INTEGER of an SQLDA.
  - A block rounds what it gives to a COMP-3 or DISPLAY item: `EXEC SQL EXECUTE BEGIN :D := 1.999; END; END-EXEC` gives `PIC S9(5)V99 COMP-3` the number 2.00, where a query gives 1.99. In the block the item is a `NUMBER(7,2)`, whose scale "determines where rounding occurs" (PL/SQL User's Guide 10.2, 3-3; measured with the client of Oracle Database Free 23.26.4). COMP and COMP-5 are cut there too.
  - A scale of `EXEC SQL VAR ... IS DECIMAL(p,s)` or `DISPLAY(p,s)` rounds (4-35): 2 / 3 is .67.
  - A DECIMAL (7) of an SQLDA whose format has fewer decimals than the number is refused by default, the point `USQ128`: 11-14 says that a scale rounds, 4-5 that a DECIMAL is truncated, and no page tells which holds for the format. A program with such a FETCH ends with `not supported: the number ... for select-list item 1, a DECIMAL whose format has 2 decimals`. Round it in the query, as `ROUND(X, 2)`, or run with `--unspecified USQ128=unguaranteed`, which rounds: 2 / 3 is .67 with the format `05.+02`.
  - A number below 0 which is 0 after the cut goes into a COMP or COMP-3 item as 0, also without a sign. A DISPLAY item with a sign keeps it: -1 / 3 is `-000` in `PIC S9(3) SIGN LEADING SEPARATE` and `00p` in `PIC S9(3)`; from a block it is a zero without a minus (measured). In a comparison of numbers it is 0; only the bytes differ.
  - The indicator is 0 and SQLWARN1 blank, as no text is truncated (5-3, 8-9).
  - Tests: tests/oracle/hostcut, tests/oracle/hostdisp, tests/oracle/hostsign, tests/oracle/hostlong, `numbers_with_more_decimals`, `a_number_of_40_digits_by_each_way_into_a_numeric_item_4_5_10_12_11_12`.
- COMP-1 and COMP-2 are sent with at most 15 digits: .1 of COMP-2 is .1 in a NUMBER, and .1 of COMP-1, which binary floating point does not have exactly, is .100000001490116 (measured with Oracle Database Free 23.26.4). A `WHERE` finds the row whose COMP-2 value was stored. Tests: tests/oracle/hostfloat, hostfloat-sent, hostfloat-mf, hostfloat-where, hostfloat-fetched.
- COMP-1 and COMP-2 get the binary number which the client of Oracle makes of a NUMBER, bit for bit. It is often not the nearest one: 1.9, .35 and .7 are one unit in the last place above it, 12 / 7 is 20 units below.
  - The guide has only that "FLOAT stores binary (not decimal) numbers" (4-5). The arithmetic is that which gives each number measured with the client of Oracle Database Free 23.26.4, more than 10000 of 1 to 40 digits with exponents from -130 to 125, by a query, a block and CALL ([probes](../../../design/probes/procobol-sqlca/README.md)). Other releases are not measured.
  - The client uses at most the first 18 digits, so a NUMBER of 39 or 40 digits, as 1 / 3, goes there too. A COMP-1 is made from the number for a COMP-2.
  - A binary number can be a little below the decimal one, .29 is, and a `MOVE` to a decimal item cuts it to .28. A column with decimals belongs into a COMP-3 item.
  - Tests: tests/oracle/hostfloat-digits, hostmf, `a_number_into_floating_point_is_that_of_the_client_4_5`, `a_number_of_40_digits_into_floating_point_4_5`, `numbers_as_the_client_of_oracle_gives_them_4_5`.
- A CHAR, VARCHAR2, NCHAR or NVARCHAR2 column of a query goes into a numeric host variable if its text is a number: '1234' gives 1234 (4-31). Then it is as a NUMBER of that value.
  - Numbers are texts with a sign, digits with a point, and `E` with an exponent, and blanks, tabs and line feeds around them: ' 12 ', '-1.5', '.5', '5.', '1E3', '1e-3' (measured with the client of Oracle Database Free 23.26.4).
  - A text which is no number, as '10F', '- 5', '5-', '1E', '1.2.3' or blanks, is SQLCODE -3400, SQLSTATE 99999, from Oracle Database 23. So is one with a character which is not ASCII, as a full-width digit or space. The item and its indicator stay; host variables before it in the row have their values. SQLERRMC is refused where the program looks at it.
  - After -3400 the next `FETCH` of the cursor is the point `USQ117`, refused: `CLOSE` and `OPEN` it again, or use `TO_NUMBER(x)` in the query.
  - Refused, as the rule by which Oracle converts it is not known: a text beyond the range of a NUMBER, as '1E126'. With `TO_NUMBER(x)` in the query the database converts the text, not the client.
  - The decimal character is that of the session, NLS_NUMERIC_CHARACTERS: with a comma there, '1,5' is 1.5 and '1.5' is no number (4-31).
- A DATE, TIMESTAMP, INTERVAL, RAW, BLOB, CLOB, NCLOB or BFILE column for a numeric host variable is SQLCODE -932, SQLSTATE 42000, from Oracle Database 23 (Table 4-9; measured with 23.26.4).
  - The type decides, not the value: it is so for a NULL and for a query without a row too. No host variable of the statement gets anything, also none before that column. `OPEN` is no error, each `FETCH` into the number is.
  - The cursor stays at its row: a `FETCH` into a `PIC X` gets the row which the one with -932 did not (measured for a cursor and a cursor variable).
  - In Java a `SELECT INTO` whose first row has an error of its own, as a division by zero beside the DATE, has the SQLCODE of that error, as JDBC fetches the first row with the execution. `run` and compiled programs have -932, as Oracle does.
  - A column of the type ROWID, UROWID, LONG, LONG RAW or JSON for a number is refused, as is a value of BINARY_FLOAT or BINARY_DOUBLE. Not yet: the rule by which Oracle converts the latter is not known.
- From a release before 23 a text which is a number is taken; one which is none, and a column of such a type, are refused, as no manual tells which error they give.
- Not yet, and refused: texts for a number from a block, CALL, RETURNING, a descriptor and an answer of a description.
- Tests: tests/oracle/hosttextnum, tests/oracle/hosttextnum-time, tests/oracle/hosttextnum-cursor, tests/oracle-refused/text-number-*, tests/oracle-refused/fetch-after-no-number, `texts_into_numbers_4_31`, `texts_into_numbers_as_in_rust_4_31`.
- Numbers in `rows` and `sets` and from the database can be each NUMBER of Oracle.
  - A NUMBER has up to 20 pairs of digits from the decimal point to both sides, 39 or 40 digits (SQL Language Reference 10.2, 2-10), and an exponent from -130 to 125 (23, 2-12). 1 / 3 has 40 digits, 12 / 7 has 39, and so have most divisions and results of AVG. One with more pairs is refused.
  - With 39 or 40 digits it goes into COMP, COMP-5, COMP-3, DISPLAY, COMP-1 and COMP-2. Into `PIC X`, `VARCHAR`, and NUMBER or VARNUM of `EXEC SQL VAR`, which need all its digits, and into the hexadecimal COMP-1 and COMP-2 of the IBM dialects, not yet: the program ends with `not supported yet: the number ... of 40 digits into :H`. In the query, `ROUND(x, 10)` gives a number for NUMBER and VARNUM, and `TO_CHAR(x, 'FM0.9999999999')` a text for the others.
  - An answer for another SQL than that of Oracle, and a database through ODBC, have at most 38 digits.
  - Tests: tests/oracle-refused/long-*, `a_number_of_40_digits_is_refused_where_its_digits_are_needed_4_5_4_8_8_0_5_4_13`, `a_number_of_40_digits_is_of_oracle_only_sql_2_10`.

A number between -1 and 1 has no 0 before its point as characters: .5 and -.5 (measured with Oracle Database Free 23.26.4; the guides do not say it). `TO_CHAR(x, 'FM0.99')` in the query writes one. Tests: tests/oracle/hosttext, `numbers_into_character_host_variables`.

What the guides do not show is refused for a number as characters: whether the digits left out are rounded or cut where that makes a difference, an exponent of three digits, a host variable shorter than the form `d.dEdd` of the example, and CHARZ and STRING, whose terminator may count.

## Texts and NULL in host variables

What a host variable of characters gets depends on its datatype (Table 4-6 on 4-12): that of `EXEC SQL VAR`, or for a `PIC X` that of `PICX`, CHARF by default.

| Datatype | NULL, with an indicator | A shorter text |
| --- | --- | --- |
| `PIC X` with PICX=CHARF, `VAR ... IS CHARF`, `LONG` | keeps what it has (4-4) | blanks behind it |
| `PIC X` with PICX=VARCHAR2, `VAR ... IS VARCHAR2` | blanks (4-8) | blanks behind it |
| `VAR ... IS CHAR` | as CHARF or VARCHAR2, by PICX (4-4) | blanks behind it |
| `VAR ... IS STRING`, `CHARZ` | keeps what it has | X'00' right behind it, and the rest of the item stays (measured with Oracle Database Free 23.26.4) |

- It is so for a query, a block and CALL. A block returns no NULL for a host variable which it only reads, or gives to a parameter IN: one sent as NULL, with -1 in its indicator, keeps its text (tests/oracle/hostnull-in). So does an empty text, which PL/SQL takes as NULL: it is SQLCODE 0 without an indicator, and an indicator of 0 stays 0. With a database, the interpreter of PL/SQL and in Java, in a prepared `CALL` too (tests/oracle/precall). An element of a host table sent as NULL keeps its text where the block only reads the table, or gives the table or its elements only to parameters IN; where one place in the block writes the table, all its elements sent as NULL get blanks (tests/oracle/hostnull-in-tab).
- After a FETCH of NULL, test the indicator, not the text: with CHARF the item still has the text of the row before.
- A program which reads a STRING or CHARZ item looks for the first X'00', as with `INSPECT H TALLYING N FOR CHARACTERS BEFORE LOW-VALUE`; what is behind it has no meaning.
- An item with `JUSTIFIED` is a host variable from release 12.1 on (release notes of 12.1, bug 9266470). The text is at the left, with blanks behind it: no page tells its place for such an item, it is inferred from 4-4 and 4-24. From 8.0.5 to 11.2 Pro\*COBOL refuses the item with PCB-00214, and so does Cobaltite with `--sql oracle:8.0.5` to `oracle:11.2`: [what to do](#justified-host-variables). There the text of an item can be put at the right too; in a group which is described again, and in a `VARCHAR`, it is at the left as in 12.1.
- A `PIC N` of blanks only sends one blank (4-30), not NULL.
- In a buffer of an SQLDA the datatype VARCHAR2 (1) gets blanks for NULL too (4-8, 11-12).
- Tests: tests/oracle/hostnull-picx, hostnull-var, hostnull-in, hostnull-in-tab, hoststring, hostjust and hostpicn-blank, `texts_in_and_out_of_a_host_variable_4_4_4_7_4_8_4_24_4_30`, `oracle_method_4_cut_text_warns_8_8_8_9_4_20`.

<a id="justified-host-variables"></a>

### Host variables with JUSTIFIED

**With `--sql oracle:8.0.5` to `oracle:11.2`, or that version of `pro-cobol` in the project, a program whose SQL uses an item with `JUSTIFIED` stops before it runs.** It ran before. Without a version, with 1.8, and from 12.1 on, nothing changes. If the program is precompiled with 12.1 or later, give that version: `--sql oracle:12.1`. An item in a group counts too, if the SQL names the group, unless the group is one value (`PIC X(n) VARYING`, or a group with a type of `EXEC SQL VAR`), the item is not described with `JUSTIFIED` in its own entry (an item or group of a type, or one with `SAME AS`), or it redefines another.

```cobol
       01 A PIC X(5) JUSTIFIED RIGHT.
...
           EXEC SQL SELECT ENAME INTO :A FROM EMP END-EXEC.
```

```
A cannot be a host variable of Pro*COBOL 11.2 in SELECT, as it is described with JUSTIFIED (PCB-00214, Database Error Messages 11.2; allowed from 12.1 on): use an item of its own without the clause in the SQL statement; MOVE A to it before a statement which reads it, and after one which fills it MOVE its text to A, if there is a row and no NULL (docs/using/input/sqlca.md#justified-host-variables)
```

Keep the indicators as they are: use yours with the new item, and add none where there was none.

**The SQL reads the item** (`VALUES`, `WHERE`, `IN`, `USING`, `PREPARE FROM`, `CONNECT`, also a block or `CALL` which only reads it): move it to an item without the clause first, for a cursor before its `OPEN`. The statement gets the same characters as before.

```cobol
       01 A-SQL PIC X(5).
...
           MOVE A TO A-SQL.
           EXEC SQL INSERT INTO EMP VALUES (:A-SQL) END-EXEC.
```

**The SQL fills the item** (`INTO` of `SELECT` and `FETCH`): take the text with its length, and move it back.

```cobol
       01 A     PIC X(5) JUSTIFIED RIGHT.
       01 A-SQL PIC X(5) VARYING.
       01 A-IND PIC S9(4) COMP.
...
           EXEC SQL SELECT ENAME INTO :A-SQL:A-IND FROM EMP
           END-EXEC.
           IF SQLCODE = 0
               MOVE SPACES TO A
               IF A-IND NOT < 0 AND A-SQL-LEN > 0
                   MOVE A-SQL-ARR (1:A-SQL-LEN) TO A
               END-IF
           END-IF.
```

- `A` has `   AB` for "AB", and spaces for an empty text and for NULL. Without a row and after an error it keeps what it had.
- Without an indicator leave out `A-IND NOT < 0 AND`. A NULL is SQLCODE -1405 then, as before, and `A` keeps what it had.
- With an indicator, `A` itself kept its text at a NULL (with `PICX=CHARF`, the default). If your program needs that, write `IF SQLCODE = 0 AND A-IND NOT < 0` in the first line.
- A `CHAR` column comes with its blanks, so its text stays at the left: select `RTRIM(ENAME)`.
- Leave none of the tests out: without them the `MOVE` stops the program at a NULL, an empty text or without a row, or moves the text of the row before.
- `MOVE A-SQL TO A` of a plain `PIC X(5)` is no help: it moves the blanks too, and the text stays at the left.

**A PL/SQL block or `CALL` fills the item**, or it is an `IN OUT` parameter: the length has to be there before it starts (11.2, 6-1). Put this in front, and the same `IF` behind it. Do not use it for a block which only reads the item: a `VARCHAR` is compared with a `CHAR` column without padding.

```cobol
           MOVE A TO A-SQL-ARR.
           MOVE 5 TO A-SQL-LEN.
```

- **Read in one place and filled in another** of the same statement: use one item for each.
- **A group:** [describe it again](#justified-groups), and nothing has to be moved; its texts are at the left. For a text at the right describe a second group with storage of its own, with such an item in the place of `A`, and move item by item, before the statement too, so that an item which gets a NULL keeps its value. A `VARCHAR` in it is moved as one group, and a number needs a value before it is moved.
- **`EXEC SQL VAR`, `ARRAYLEN` and a Declare Section** which name `A` have to name the new item.

**A host table:** give it a table without the clause, and do the same for each element of the rows which came. The last rows come with SQLCODE 1403, so the test in front of the loop is `IF SQLCODE = 0 OR 1403`: with `IF SQLCODE = 0` they are lost without a word.

```cobol
       01 T.
         05 A     PIC X(5) JUSTIFIED RIGHT OCCURS 2.
       01 T-SQL.
         05 A-SQL PIC X(5) VARYING OCCURS 2.
       01 T-IND.
         05 A-IND PIC S9(4) COMP OCCURS 2.
       01 I         PIC S9(9) COMP.
       01 BEFORE-IT PIC S9(9) COMP VALUE 0.
       01 GOT       PIC S9(9) COMP.
...
           EXEC SQL FETCH C INTO :A-SQL:A-IND END-EXEC.
           IF SQLCODE = 0 OR 1403
               COMPUTE GOT = SQLERRD (3) - BEFORE-IT
               MOVE SQLERRD (3) TO BEFORE-IT
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > GOT
                   MOVE SPACES TO A (I)
                   IF A-IND (I) NOT < 0 AND A-SQL-LEN (I) > 0
                       MOVE A-SQL-ARR (I) (1:A-SQL-LEN (I)) TO A (I)
                   END-IF
               END-PERFORM
           END-IF.
```

- After a `FETCH` the number of rows is `SQLERRD(3)` less its value after the last `FETCH` of the same cursor, as it counts all rows of that cursor so far (7-6). Move 0 to `BEFORE-IT` after each `OPEN`.
- After a `SELECT` it is `SQLERRD(3)` itself.
- A table which the SQL reads gets each element with `MOVE A (I) TO A-SQL (I)` before the statement, without `VARYING`.

<a id="justified-groups"></a>

**A group which the SQL names, and a `VARCHAR` of two items of level 49** (`VARCHAR=YES`): describe its storage a second time, the same without the clause, and use that group in the SQL. For a group without `OCCURS`, `REDEFINES` right behind it does that:

```cobol
       01 G.
         05 NUM         PIC X(3).
         05 A.
           49 A-LEN     PIC S9(4) COMP.
           49 A-TXT     PIC X(5) JUSTIFIED RIGHT.
       01 G-SQL REDEFINES G.
         05 NUM-SQL     PIC X(3).
         05 A-SQL.
           49 A-SQL-LEN PIC S9(4) COMP.
           49 A-SQL-TXT PIC X(5).
...
           EXEC SQL SELECT ENO, ENAME INTO :G-SQL FROM EMP
           END-EXEC.
```

- Both are one storage, so nothing is moved. `G` has what 12.1 gives it: each text at the left, the length of a `VARCHAR` in `A-LEN`, and without a row, after an error and, with `PICX=CHARF`, the default, after NULL what it had.
- Describe again the group which the SQL names: `A` for `:A`, `G` for `:G`. The second one has the same level number and stands right behind the first. `VALUE`, `EXTERNAL` and `INDEXED BY` stay with the first alone; `GLOBAL` is written for each. If the group redefines another itself, the second one redefines that other one too.
- Three groups need another way, as COBOL does not let every entry be redefined:

| The SQL names | What to write | Why |
| --- | --- | --- |
| a table: a group with `OCCURS` | redefine the group around it: `01 T-SQL REDEFINES T.` with `05 A-SQL OCCURS 3.` for `05 A OCCURS 3.` in `01 T.` | what is redefined has no `OCCURS` itself (Enterprise COBOL 6.4 Language Reference, p. 225; Micro Focus HRLHLHPDF40K, where it is an extension) |
| a record of level 01 in the `FILE SECTION`, or a table in one | a second record of level 01 behind it, without `REDEFINES`: `01 A-SQL.` | the records of a file are one storage, and `REDEFINES` is not for them (p. 226; HRLHLHPDF40K, where it is an extension) |
| a table of level 01, or in a group without a name | first put the table into a group with a name, as `05 A OCCURS 3.` in `01 T.`, then as for a table. The rest of the program stays | `OCCURS` is not for level 01 (p. 201; HRLHLHPDF40F, where it is an extension), and `FILLER` cannot be redefined |

- With a type of `EXEC SQL VAR` for `A`, a `VARCHAR` with the clause is not supported yet, in any version.

## Programs whose numbers and texts change

In earlier versions these programs had another result, by `run`, compiled and in Java. It came without a word, except where the table says that the program stopped.

| A program which | Old result | New result | What to do |
| --- | --- | --- | --- |
| fetches a number into COMP-2 or COMP-1, by a query, a block or CALL | the binary number at or below it, or one next to that of Oracle: 1.9 moved to `PIC S9(5)V99` gives 1.89 | the number of the client of Oracle: 1.90 | Declare the item COMP-3; compare a COMP-2 with a range, not with `=` |
| fetches a number too large for its item, or one below 0 into a DISPLAY item without a sign, from a database | it stopped with `does not fit into` | SQLCODE -1455, -1457, -24353, -1426 or -24355 ([numbers](#numbers)), and WHENEVER SQLERROR acts; it stops at the next `FETCH` of the cursor (`USQ117`) | Test SQLCODE after the statement, and `CLOSE` and `OPEN` the cursor after such an error |
| selects more columns than it has host variables, from a database | it stopped | the first columns, with "W" in SQLWARN0 and SQLWARN3; `WHENEVER SQLWARNING` acts | Name only the columns which the host variables take |
| fetches a CHAR, VARCHAR2, NCHAR or NVARCHAR2 into a number | it stopped with `needs a number, not a text` | the number of the text, or SQLCODE -3400; it still stops for a text such as '1E126', at the next `FETCH` after -3400 (`USQ117`), and for each text which is no number from a release before 23 | Test SQLCODE after the statement, and `CLOSE` and `OPEN` the cursor after -3400; or use `TO_NUMBER(x)` in the query |
| fetches a DATE, TIMESTAMP, INTERVAL, RAW, BLOB, CLOB, NCLOB or BFILE into a number | it stopped with that message; with a NULL the indicator was -1 or SQLCODE -1405, and without a row SQLCODE was 1403 | SQLCODE -932 in each of these cases, by each `FETCH` again; it stops from a release before 23 | Convert the column in the query, as with `TO_NUMBER(TO_CHAR(D, 'YYYYMMDD'))` |
| fetches a ROWID, UROWID or LONG into a number | it stopped with that message at a value; with a NULL or without a row it went on | it stops at the statement | Fetch it into a `PIC X` |
| is compiled, and gets a NULL without an indicator with UNSAFE_NULL=YES, or ORA-01405 from a block | it stopped at the statement | it goes on, and stops where it looks at the item, or at another host variable of the block | Use an indicator, or `NVL` in the query |
| ends the first program with `GOBACK RETURNING` or `GIVING` of an item which got a NULL without an indicator with UNSAFE_NULL=YES, with `run` | the exit status was the value which the item had before | the run ends there with a message, and the status is 3 | Use an indicator, or `NVL` in the query, or give the item a value |
| passes RETURN-CODE to a program which gets such a NULL into it, by a CALL with RETURNING, and then ends or comes back without an item | with `run`: in the first program, and in a called program with a system area (Micro Focus), the value which RETURN-CODE had before was given back; a called program without a system area already stopped there with the message. Compiled: the first program already stopped there with the message; a called program gave the old value back, without a word | the run ends there with a message, and the status is 3; Java stops earlier, when the program called comes back | Move a value to RETURN-CODE after the CALL |
| is compiled, and has such an item, or an SQLERRD which is not known, as LINE, COLUMN, SIZE, colour or TIME-OUT of the screen | the old value was used | it ends there | The same |
| passes RETURN-CODE by reference to a program which gets such a NULL into it, and then looks at RETURN-CODE or ends, with `run` or compiled | it stopped | RETURN-CODE has the code of the program called, as it is given back after the CALL | Nothing |
| sends a COMP-1 | the shortest number which gives it back, .1 | its binary value, .100000001490116, as Oracle has it: `WHERE V = :C1` finds no row with .1 in a NUMBER | Use COMP-3 or COMP-2, or compare with `ROUND(:C1, 6)` |
| sends a COMP-2 of more than 15 digits | all its digits | 15 digits, as Oracle has it | Use COMP-3 for more digits |
| fetches a number below 1.18E-38, as 1E-38, into COMP-1 | a number with fewer digits, or 0 | SQLCODE -1426 | Declare the item COMP-2 |
| gets NULL, with an indicator, into a VARCHAR2: `PIC X` with PICX=VARCHAR2, `VAR ... IS VARCHAR2`, or type 1 of an SQLDA; by a query, a block or CALL, also into an element of a host table which was sent as NULL to a parameter IN OUT | the item kept its text | blanks | Test the indicator before the text is used |
| gets a text into `VAR ... IS STRING` or CHARZ | blanks behind the text, X'00' at the end of the item | X'00' right behind the text, and the rest of the item stays | Look for the first X'00' |
| gets a text into a `JUSTIFIED` item | the text at the right | the text at the left | [Take the text with its length](#justified-host-variables) |
| sends `VAR ... IS CHAR` with PICX=VARCHAR2 | with its blanks at the end | without them | Declare it `VAR ... IS CHARF` to keep them |
| sends a `PIC N` of blanks | an empty text, which is NULL | one blank | Send NULL by the indicator, -1 |
| uses `FETCH LAST` where the database has an error, as after the `COMMIT` of a cursor FOR UPDATE | SQLCODE of no row | the error of the database, as -1002 | Test `SQLCODE < 0` too |
| gives a NULL VARCHAR2, with -1 in its indicator, to a parameter IN of a block or `CALL`, with the interpreter of PL/SQL | blanks | the item keeps its text | Nothing; test the indicator |
| gives an empty text without an indicator to a parameter IN, with the interpreter: blanks with PICX=VARCHAR2, or a VARYING, `VAR ... IS STRING`, CHARZ, VARCHAR or LONG VARCHAR of no characters | SQLCODE -1405 after the block had run | 0, as with a database | Nothing; a test for -1405 there finds nothing |
| does so with an indicator of 0 | the indicator was -1 | it stays 0, as with a database | Test the item, not the indicator |
| gives a `VARRAW` whose length field is less than its data to a parameter IN, with the interpreter | it stopped where the rest of the data was used, `USQ078`; compiled at the statement | the data stay | Nothing |
| gives one item of `USING` for a parameter IN and one OUT of a prepared block, with the interpreter | it stopped after the block, `USQ125` | the value of the one OUT, as with a database | Nothing |
| gives a `VAR ... IS VARRAW`, whose length field is less than its data, to a parameter IN of a procedure, in a block which has a host table too | it stopped after the block, with `USQ078`, in Java with a length of 0 with another message | it goes on, and the item keeps its data ([RAW in a block](sql.md#exec-sql-var-and-arraylen-of-procobol)) | Nothing |
| runs with `--dialect ibm`, and only SQL statements give its COMP-1 and COMP-2 items numbers | the message "What the program does may depend on rules which are only assumed: run.moved-floats" on the error output | no such message, as these numbers are those of the client of Oracle; it stays where a `MOVE` or `VALUE` gives such an item a number other than 0 | Nothing; correct a script which expects the message |

With these items

```cobol
       01 RATE COMP-2.
       01 AMOUNT PIC S9(5)V99 COMP-3.
       01 SHOWN PIC -(5)9.99.
```

and 1.9 in the column, this program

```cobol
           EXEC SQL SELECT RATE INTO :RATE FROM CBL_PAY
             END-EXEC.
           MOVE RATE TO AMOUNT.
           MOVE AMOUNT TO SHOWN.
           DISPLAY SHOWN.
```

displays

```text
     1.90
```

where it displayed 1.89. It is run by:

```sh
cobaltite run --dialect mf --sql oracle --preprocess --input input.toml PROG.cbl
```

Tests: `the_example_of_a_number_in_comp_2_4_5`, `a_number_into_floating_point_is_that_of_the_client_4_5`, `a_number_of_40_digits_into_floating_point_4_5`, `the_sign_of_a_number_cut_to_0_and_the_limits_of_comp_1_4_5`, `blocks_which_give_back_null`, `texts_in_and_out_of_a_host_variable_4_4_4_7_4_8_4_24_4_30`, `a_cursor_for_update_is_answered_by_the_database_3_16`, `a_raw_in_a_block_or_call_t0526` (the VARRAW), `samples_of_the_guide` (sample9, without the message), `moved_floats_are_told_where_a_program_has_them`, tests/oracle/hostfloat-sent, hostnull-picx, hostnull-in-tab, hoststring, hostjust and hostpicn-blank.

## Character sets

Pro*COBOL takes the text of host variables in the character set of NLS_LANG, and that of `PIC N` in the one of NLS_NCHAR, or of NLS_LANG when NLS_NCHAR is not set (12.2, 4.9.7, 4-33 and 4-34).

- The description gives them in `environment`, such as `environment = { NLS_LANG = "JAPANESE_JAPAN.JA16SJIS" }`, and `NLS_LANG = false` for one which is not set, which is then AMERICAN_AMERICA.US7ASCII (Database Globalization Support Guide 19 and 23, "Choosing a Locale with the NLS_LANG Environment Variable").
- The bytes of host variables are read and written in that character set, whatever the encoding of the source; text which is only ASCII needs neither.
- The character sets are US7ASCII, AL32UTF8, UTF8 (characters beyond U+FFFF refused), JA16SJIS, JA16SJISTILDE, JA16EUC, JA16EUCTILDE and, for NLS_NCHAR, AL16UTF16. NLS_LANG must name its character set, as the default one of each language is not used.
- `PIC N` holds UTF-16 here, so its character set must be AL16UTF16; another is refused.

A `PIC N` host variable goes to the database as an NVARCHAR2, a national text, which the database converts to its national character set. CHARSET_PICN=NCHAR_CHARSET, the default and the only value taken, converts "the PIC N bind or define buffer ... according to server-side National Character Set" (Developer's Guide 26, 14.8.5; 12.2, 4.9.6.2 on 4-34).

- So each of its characters reaches the database, also one which the set of NLS_LANG does not have, such as é or U+1F600 with JA16SJIS. What a block of PL/SQL gives back to it comes back whole.
- The same with the interpreter of PL/SQL (the bind variable is an NVARCHAR2 there, also in the SQL of the block, such as `INSERT ... VALUES (:K)`), in compiled programs, and in Java (`setNString`).
- The log of COBALTITE_DATABASE_LOG writes its value as the bytes of its AL16UTF16, `["bytes","00E9"]`, with the kind `National`.
- Refused: a host table of `PIC N` in a block of PL/SQL, as a PL/SQL table of national texts is not bound yet; a `PIC N` item as the DATA of an item of a descriptor, whatever its TYPE, as Table 11-2 on 11-12 (10.2) gives no Oracle type for `PIC N`: the character types are for `PIC X(n)` and NUMBER (2) is for `PIC X(n)` which holds its bytes.
- Only a bind variable takes a `PIC N` item, so no character of it is used as one of the set of NLS_LANG: the precompiler refuses `PIC N` for the DIRECTORY and FILENAME of LOB FILE SET (13-7, 13-15), for CHARACTER_SET_NAME of SET DESCRIPTOR (10-12, 10-13) and for VAR, so for VAR ... IS BOOLEAN (4-34).
- Tests: `national_texts_are_al16utf16_4_32` and `texts_are_bytes_of_the_connection_guid_372a5104` (sql/database.rs), `texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104` and `pic_n_is_refused_where_no_bind_takes_it_14_8_5` (cobaltite-interp tests/sql/cases.rs), and with Oracle Database Free `pic_n_goes_as_nvarchar2_14_8_5` (sql/oracle.rs, connected in JA16SJIS), tests/oracle/picn-nvarchar2.cbl (run, compiled, with the interpreter of PL/SQL beside the database, and in Java) and tests/oracle-refused/picn-table-block.cbl and picn-descriptor-number.cbl.

What the database gives into a `PIC N` host variable comes in the national character set too, as CHARSET_PICN=NCHAR_CHARSET defines the PIC N buffer by it (26, 14.8.5; 12.2, 4.9.6.2 on 4-34). So é or U+1F600 of a VARCHAR2 comes whole, where the set of NLS_LANG would put another character (JA16SJIS makes é `e` and U+1F600 X'8148').

- SELECT INTO and FETCH: each column which goes into `PIC N` is defined as an NVARCHAR2, so the database converts it to the national character set; also a DATE, RAW or BINARY_FLOAT, which the database makes characters. For a cursor, OPEN defines the columns which any FETCH of the program puts into `PIC N`.
- The size of that NVARCHAR2 is in characters, as many as the column has bytes (Java: those of a text bind), so a VARCHAR2(2 CHAR) with é and U+1F600, three UTF-16 codes, is not cut.
- A cursor variable, which a block of PL/SQL or a stored procedure opens, is fetched "as you would from a static cursor" (10.2, 6-25). The block defined its columns, so its first FETCH defines again those which it puts into `PIC N`, before it fetches a row; opened again, it starts anew.
  - Rust: `ResultSet::define` of the patched `oracle` crate (vendor/oracle/README.cobaltite.md).
  - Java: the driver gives CHAR data as Unicode characters, which the database converted, and `getNString` takes them. The driver does not define the columns of a cursor variable again ("ORA-17028: Cannot do new defines until the current ResultSet is closed", measured with ojdbc11 23.26.4), so a DATE, BINARY_FLOAT or BINARY_DOUBLE goes back to the database as it is, which converts it with CAST to an NVARCHAR2, and RAW becomes hexadecimal digits in Java (`CobolDatabase.convertedCell`, [java.md](../../translation/java.md)).
  - The log of COBALTITE_DATABASE_LOG writes `nationals` with the cursor and the list of those columns.
- RETURNING ... INTO `PIC N`: an NVARCHAR2 bind variable. Java registers a VARCHAR of the national form of use (`setFormOfUse`) and reads it with `getNString`, as the JDBC driver refuses NVARCHAR there (ORA-17068, measured with ojdbc11 23.26.4); so an NVARCHAR2 column keeps é at a database in JA16SJIS, as with `run`.
- The same with the interpreter of PL/SQL beside the database, in compiled programs, and in Java (`defineColumnType` with the national form of use, `getNString`). Bytes which are no character of the database come as Oracle converts them: X'FF' of AL32UTF8 is U+FFFD (measured on Oracle Database Free 23.26.4). The log of COBALTITE_DATABASE_LOG adds to `open` the list of those columns, where there are some, and writes `National` for such a column of `returning`.
- Refused, before anything is fetched:
  - a LONG, a LONG RAW or a CLOB into `PIC N`, which is not defined as national and would come in the set of NLS_LANG (TO_NCHAR makes it national), with the same message in Rust and Java;
  - a FETCH into `PIC X` of a column which another FETCH of the same cursor puts into `PIC N`, as OPEN got it as national characters, not as the bytes of NLS_LANG;
  - a FETCH into an ANSI descriptor or an SQLDA of a cursor which another FETCH puts into `PIC N`, for the same reason;
  - a later FETCH of a cursor variable into `PIC X` of a column which its first FETCH put into `PIC N`, as with a cursor;
  - a later FETCH of a cursor variable into `PIC N` of a column which its first FETCH did not put into `PIC N`, where the set of NLS_LANG lacks characters of the database (neither Unicode nor the set of the database), as that column was not defined as national and comes in the set of NLS_LANG.
- Refused when it comes: CHAR data of an ANSI descriptor which GET DESCRIPTOR puts into `PIC N`, where the set of NLS_LANG lacks characters of the database. The descriptor got it in that set, as its TYPE says (10.2, 10-4), so Oracle has already replaced those characters. The same in Java, which marks the texts of CHAR data that the driver gives in the set of NLS_LANG.
- Not a case: Method 4 writes the bytes of the external datatype which SELDVTYP names into the item of SELDV (11-12, Table 11-2), and no code of that table is national, so nothing there is received as a `PIC N` host variable.
- Tests: `pic_n_is_fetched_in_the_national_character_set_14_8_5` (sql/oracle.rs, connected in JA16SJIS), tests/oracle/picn-receive.cbl (SELECT INTO, FETCH and RETURNING; run, compiled, with the interpreter of PL/SQL beside the database, and in Java), tests/oracle/picn-curvar.cbl (cursor variables of a block and of a stored procedure, two FETCHes, opened again; run, compiled and Java) and picn-curvar-date.cbl, picn-curvar-raw.cbl, picn-curvar-bfloat.cbl and picn-curvar-bdouble.cbl (a DATE in the NLS format, RAW as hexadecimal digits, BINARY_FLOAT and BINARY_DOUBLE as 1.5E+000; the same in Java), picn-binary.cbl (BINARY_FLOAT and BINARY_DOUBLE of a cursor and of SELECT INTO, and NULL), tests/oracle-refused/picn-clob.cbl, picn-longraw.cbl, picn-fetch-mixed.cbl, picn-descriptor-mixed.cbl, picn-descriptor-char.cbl, picn-variable.cbl, picn-variable-mixed.cbl and picn-variable-clob.cbl (also in Java), and at a database in JA16SJIS tests/oracle-sjis/picn-8790.cbl (X'8790' of a VARCHAR2 into `PIC N` is U+2252, which the bytes of NLS_LANG would not tell from X'81E0') picn-variable-8790.cbl (the same through a cursor variable) and picn-returning.cbl (RETURNING of an NVARCHAR2 with é), run, compiled and Java.
- Text cut for a host variable is cut before a character of the client character set, and the indicator gets its length in bytes of it, as real Oracle does (tests/oracle/nls.cbl).
- SQLERRMC has the start of the message of an error and SQLERRML its length in bytes of that character set, cut before a character, and so do MSG-TEXT and MSG-LENGTH of `CALL "SQLGLM"` (19, 8.3.4.4, 8-11; 10.2, 8-9, 8-10). A message which is not ASCII needs NLS_LANG in the description (test `sqlerrmc_and_sqlglm_in_bytes_of_nls_lang`).
- For the other precompilers, text which is not ASCII is refused with an encoding other than UTF-8.

The Globalization Support Guide does not give the mappings of the Japanese sets, only that JA16SJISTILDE and JA16EUCTILDE differ from JA16SJIS and JA16EUC in the wave dash and the tilde (19 and 23, Table A-4, GUID-9529D1B5); the guide 19 says that Oracle "does not document individual code page layouts" (GUID-344E34CA). So they are those of Oracle AI Database 26ai Free 23.26.4.0.0, taken for every code and every character of the BMP (UTL_I18N, and SQL*Plus with NLS_LANG for some):

- JA16SJISTILDE is Shift_JIS as Windows has it, with the NEC and IBM extensions and the characters of users (X'F040' to X'F9FC', U+E000 to U+E757), and JA16SJIS the same with X'8160' U+301C instead of U+FF5E.
- JA16EUC has JIS X 0208, half-width katakana and JIS X 0212, with X'A1C1' U+301C (U+FF5E in JA16EUCTILDE), X'A1C2' U+2016 and X'A1DD' U+2212, and not the rows of NEC and IBM.
- A character goes to its code, some more to the code of one like them as Oracle does (U+FF5E and U+301C both to X'8160', U+2016 to X'8161', U+00A5 to X'5C', U+00C0 to X'41'), and any other to the replacement character X'8148' or X'A1A9'; bytes which are no character are U+FFFD.
- Refused: X'EAA5' to X'EAFC' of Shift_JIS, for some of which Oracle Free gives characters which are no mapping, and the characters which it puts as those (such as U+00EA); and bytes of JA16EUC which are not one code, which were not measured, as Oracle does not document the layout of its sets (GUID-344E34CA).
- A first byte of JA16SJIS without its second is taken as Oracle converts it, measured through OCI with NLS_LANG in JA16SJIS at a database in AL32UTF8 for each of the 55 first bytes, as the server converts it to UTF-8 for JDBC too (GUID-B53EF51C). This is what the interpreter of PL/SQL and the answers of the description get, and what Java sends as characters (`CobolSql.sjisLeadWithoutTrail`), which refuses one alone also at a database of another set, where Oracle makes it NULL (tests/oracle `sjiscut`); at a database of the set of NLS_LANG the bytes stay, so there such a text is refused with the interpreter of PL/SQL (GUID-372A5104).
  - Before a byte which cannot follow it (X'00' to X'3F', X'7F', X'FD' to X'FF'), both bytes are one U+FFFD: X'822041' is U+FFFD A.
  - At the end of the text it is dropped: X'4182' is A.
  - Before the blanks at the end of a `PIC X` with PICX=VARCHAR2, and of VARCHAR2 and STRING of `EXEC SQL VAR`, it is at the end, so it is dropped: Cobaltite takes the blanks away from the bytes before it reads their characters, as Pro\*COBOL takes them away before it sends them (PICX=VARCHAR2, 10.2, 4-23, 14-25). X'82A08220' of `PIC X(4)` is あ; X'8220' of `PIC X(2)` is X'82' alone.
  - Before the blanks which are sent, those of a `PIC X` with PICX=CHARF, the default, of CHARF of `EXEC SQL VAR`, and of a VARCHAR as far as its length goes (4-23), it is one U+FFFD with the first blank, as before any other byte which cannot follow it: Oracle stores X'8220' of `PIC X(2)` as X'EFBFBD' and X'41822020' of `PIC X(4)` as X'41EFBFBD20' at a database in AL32UTF8 (tests/oracle `sjiscut`). A database of the set of NLS_LANG keeps the bytes, which Cobaltite sends to it as they are. The interpreter of PL/SQL refuses such a text at any database, as it refuses every U+FFFD of JA16SJIS; beside a database of the set of NLS_LANG the statement is refused before that, as U+FFFD would be stored as X'8148' (`as_they_are`, GUID-372A5104). Cobaltite reads the bytes which go as they go (`decode_sent` of sql/nls.rs, `decodeSent` of CobolSql.java).
  - Refused: one alone, which Oracle makes NULL, but a database of the set of NLS_LANG keeps; and one before blanks at the end of a text whose blanks are not known to go, such as the name of a descriptor in a host variable, which SQLLIB keeps itself (10.2, 10-12). The text of a statement of dynamic SQL in a host variable is refused for any first byte without its second, blanks after it or not, as its codes go with it, so whether SQLLIB takes its blanks away (12.2, 9-5 says only to blank-pad it) does not count there.
  - With the interpreter of PL/SQL, one before a byte which cannot follow it is refused too: X'822041' is U+FFFD A, which Oracle stores as X'EFBFBD41' at a database in AL32UTF8 (tests/oracle `sjiscut`), but a database of the set of NLS_LANG keeps as X'822041', and the interpreter, which has characters, does not know these bytes. Tests: tests/oracle-refused `sjiscut-fffd-interpreter` and `sjiscut-fffd-block-interpreter`.
  - Tests: `a_first_byte_without_its_second_t0335` (sql/nls.rs), `blanks_go_before_the_characters_are_read_14_25` (interpreter and Java), tests/oracle `sjisend` and `sjispad` (also with the interpreter of PL/SQL), `sjislead` and `sjiscut` (X'8220' of `PIC X(2)` and X'41822020' of `PIC X(4)` with PICX=CHARF have U+FFFD), `a_first_byte_before_blanks_not_known_to_go_10_12` (interpreter and Java), `a_first_byte_before_sent_blanks_for_the_interpreter_4_23` (cobaltite-interp), `a_first_byte_before_sent_blanks_with_the_interpreter_t0453` (tests/oracle_sjis.rs) ([evidence](../../evidence/sql.md#ja16sjis-first-byte)).
- At a database in JA16SJIS with NLS_LANG in JA16SJIS, the codes where tables of Shift-JIS differ (X'8160', X'815F', X'817C', X'8191', X'8192', X'81CA'), the characters of users X'F040' and X'F9FC', and bytes which are no character keep their bytes, put in by SQL or from a host variable and fetched, in `run` and compiled programs, as the database keeps them (GUID-372A5104). Java gets them as they are from the CHAR and VARCHAR2 columns of queries, which it takes from the server (UTL_RAW.CAST_TO_RAW, GUID-E837A246), and sends those of a host variable as a RAW in UTL_RAW.CAST_TO_VARCHAR2 in SQL statements; by RETURNING, from blocks and from LONG columns it still gets characters, where it does not yet see a first byte at the end of a text, which the server drops when it converts to UTF-8 for the JDBC driver (GUID-B53EF51C). Tests: tests/oracle-sjis `round-*`, `invalid-*` and `raw-*`, `jdbc_gets_what_the_server_converts_guid_b53ef51c` ([evidence](../../evidence/sql.md#ja16sjis-round-trip)).

## The language and territory of the session

With a database each session gets the language and territory of NLS_LANG of the description after CONNECT, or those of the instance without it, in Rust and in Java alike. Neither the environment of the process, which OCI reads, nor the locale of the JVM, which the JDBC driver takes, decides them. One block after CONNECT sets them (`ALTER SESSION SET NLS_LANGUAGE = ... NLS_TERRITORY = ...`) and asks for the character set of the database.

- They set the language of the messages of the database, the names of days and months, and the default formats of dates and numbers (Database Globalization Support Guide 19, "Choosing a Locale with the NLS_LANG Environment Variable", GUID-86A29834; "Overriding Default Values for NLS_LANGUAGE and NLS_TERRITORY During a Session", GUID-7ADAF88C).
- NLS_TERRITORY also sets NLS_DATE_FORMAT, NLS_NUMERIC_CHARACTERS and NLS_CURRENCY, so dates as text and conversions between text and numbers in SQL follow the territory of the description. Host variables of numbers are sent as NUMBER, which no territory changes.
- Without the language (`_JAPAN.JA16SJIS`) it is AMERICAN, as the guide says; with only the character set (`.JA16SJIS`) AMERICAN_AMERICA (NLS_LANG FAQ of Oracle, item 5; SQL*Plus User's Guide 19, 11.2).
- NLS_LANG not set (`false`), or not in the description: those of the instance, NLS_LANGUAGE and NLS_TERRITORY of NLS_INSTANCE_PARAMETERS. The client takes them over only "if the client is OCI-based and the NLS_LANG client setting (environment variable) is defined" (Database Reference 19, NLS_LANGUAGE GUID-0DD64F19, NLS_TERRITORY GUID-161ABCAF; "Overriding Language and Territory Specifications", GUID-1344B558). The JDBC driver would take the locale of the JVM instead (Installation Guide 19, GUID-78A71337).
- Without the territory (`JAPANESE.JA16SJIS`, `JAPANESE_.JA16SJIS`) it is refused: the guide says that it "is derived from the language value", but no guide says which territory that is ([evidence.md](../../evidence/sql.md#procobol-the-language-and-territory-of-the-session-t0249-2026-12-23)).
- The names of Tables A-1 and A-3 of the guide have letters and blanks; one with a quote or a period is refused.
- Tests: `session_language_and_territory_from_nls_lang_guid_86a29834` (crates/cobaltite-description), and with Oracle Database Free apps/cobaltite-cli/tests/oracle/nlssession.cbl.

## The same character set as the database

Cobaltite connects to Oracle Database in the character set of NLS_LANG, as OCI does for Pro\*COBOL, and sends and gets the bytes of host variables as they are. Where that is the character set of the database, Oracle converts nothing: it stores the bytes as they are and gives back those which the database has (Database Globalization Support Guide 19, "Should the NLS_LANG Setting Match the Database Character Set?", GUID-372A5104). Where it is another, the database converts.

- In that set go: the text of statements; the values of CHAR, VARCHAR2, LONG and CLOB data (bind variables, elements of host tables bound to PL/SQL tables, rows, what blocks and RETURNING give back, the pieces of LOB READ and WRITE); the names of columns of DESCRIBE, which go into the SQLDA of Method 4 in this set too (11-9); and the messages of errors (ODPI-C `dpiCommonCreateParams.encoding`; [vendor/oracle/README.cobaltite.md](../../../vendor/oracle/README.cobaltite.md)). NCHAR, NVARCHAR2 and NCLOB data, and `PIC N` host variables, which go as NVARCHAR2 (see [Character sets](#character-sets)), stay in UTF-8.
- Codes which would not come back as they are from their characters reach the database as they are: X'8790' of the NEC row 13 (U+2252, which X'81E0' is too), X'ED40' (U+7E8A, also X'FA5C'), and bytes which are no character. The values of host variables, and the pieces of LOB WRITE, go as the bytes of the item; LOB WRITE sends the bytes of the AMOUNT characters (10.2, 13-17). Tests: `lob_write_from_a_varchar_in_the_bytes_of_nls_lang_4_33` (cobaltite-interp tests/sql/cases.rs), `the_bytes_of_the_first_characters_13_17` (sql/nls.rs), and with Oracle Database Free tests/oracle/lobvarchar.cbl (AL32UTF8: AMOUNT 1 of a VARCHAR stores the three bytes of あ, LENGTH 1, shown by DUMP).
- The characters of such bytes, which the AMOUNT of LOB WRITE into a CLOB counts (10.2, 13-17), are those which the set reads them as (`run`; the Java runtime reads them so too): X'4182' of JA16SJIS is the one character A, as Oracle drops a first byte at the end of a text (measured on Oracle Database Free, `tests/oracle_sjis.rs`). So AMOUNT 1 writes A, and AMOUNT 2 is refused as more than the buffer has. Only where the set refuses the bytes is each of their codes one U+FFFD, which Java refuses for a CLOB (`samecharset-lobwrite.cbl`). Test with Oracle Database Free: tests/oracle-sjis/lobwrite-4182.cbl (`run` and compiled; Java refuses the WRITE there, as the JDBC driver takes a CLOB only as characters, in which X'4182' would not go as it is).
  - X'822041' is the two characters U+FFFD A, so AMOUNT 2 sends all three bytes: the database in JA16SJIS gives ORA-22921 (the input buffer is shorter than the amount) and stores nothing (measured on Oracle Database Free 23.26.4). That is the SQLCODE; Java refuses the WRITE, as it would send X'8220' as U+FFFD. Test: tests/oracle-sjis/lobwrite-822041.cbl.
- What the database gives back stays bytes too: CHAR data of rows and of FETCH, what blocks and RETURNING give back, the pieces of LOB READ, the names of columns of DESCRIBE, and the messages of errors in SQLERRMC and CALL "SQLGLM" (12.2, 4-33; 10.2, 8-9).
  - A `PIC X` or VARCHAR host variable, and the external datatypes of characters, get those bytes as they are, cut before a character, never inside one, as the set reads its codes (4-19); the indicator and SQLERRML count the bytes. With a database in JA16SJIS, which keeps the bytes, X'8790' comes back as X'8790'; an AL32UTF8 database stored U+2252, which comes back as X'81E0' (`texts_go_as_bytes_guid_372a5104`).
  - A number, and NUMBER, VARNUM and DATE of EXEC SQL VAR get the characters, read strictly: bytes which are no character, or a code which is not the only one of its character, are refused, as the character is not known.
  - No character stands for bytes inside Cobaltite any more: a character of the private use planes 15 and 16 is an ordinary character, which a set that lacks it puts as its replacement character, as Oracle converts it (X'8148' of JA16SJIS). Measured on Oracle Database Free 23.26.4 for U+100041, U+F0000, U+1F600 and U+0E01, by UTL_I18N.STRING_TO_RAW and by the connection in JA16SJIS ([evidence](../../evidence/sql.md#plane16-ja16sjis)); test `characters_which_ja16sjis_does_not_have_are_x8148_guid_372a5104` (sql/oracle.rs).
  - With CHARSET"EBCDIC" a text of the database which is ASCII is converted to EBCDIC, as a text of the description is; another is refused. Test: `texts_of_a_database_with_charset_ebcdic_hrcdrhcdir1t` (given.rs).
  - The elements of a host table bound to a PL/SQL table, which a block gives back, are bytes too, as OCI gives them (10.2, 6-10 to 6-13). Test with Oracle Database Free: tests/oracle/samecharset-table.cbl (AL32UTF8, PICX=VARCHAR2: X'E38182FF' of a VARCHAR2 column comes into an element as it is, and an element sent as あい comes back as it went; `run` and compiled). Refused there: in Java, as the JDBC driver gives the elements as characters (`tableTexts`), and with the interpreter of PL/SQL beside the database, which works in characters (tests/oracle-refused/samecharset-table-interpreter.cbl).
  - Tests: `bytes_as_they_are_guid_372a5104` (sql/nls.rs), `pic_n_with_the_bytes_of_nls_lang_4_33` and `messages_in_the_bytes_of_nls_lang_8_9` (sql.rs), `texts_go_as_bytes_guid_372a5104` (sql/oracle.rs), and with Oracle Database Free tests/oracle/nchar-plane16-picx.cbl and nchar-plane16-picn.cbl (U+100041 of NVARCHAR2 into `PIC X` is X'8148', into `PIC N` its UTF-16).
- Without NLS_LANG, or with one which is not supported, the connection is in UTF-8: CHAR data and the messages of errors come as characters, and one which is not ASCII is refused, as the bytes which Pro\*COBOL gives are not told. Tests with Oracle Database Free: tests/oracle-refused/nls-not-told-char.cbl (SELECT UNISTR('\3042') INTO a `PIC X`) and nls-not-told-message.cbl (SQLERRMC).
- A host variable of EXEC SQL VAR ... IS ROWID holds the text of a ROWID, which is ASCII (SQL Language Reference 23, "ROWID Pseudocolumn"): another byte in it is refused, named. Test: `var_rowid_of_pro_cobol_is_ascii_4_7` (cobaltite-interp tests/sql/cases.rs).
- The text of a static statement is not converted from the encoding of the source. Pro\*COBOL sends the bytes of the source, which Oracle takes as bytes of the character set of NLS_LANG (Database Globalization Support Guide 19, GUID-50BE1BB8; for Pro\*C/C++, GUID-302CBDBC), while Cobaltite has the characters. So a text which goes to the database with a character other than ASCII runs only where NLS_LANG has the bytes of the source.
  - Runs: JA16SJIS or JA16SJISTILDE with a source in Shift_JIS, JA16EUC or JA16EUCTILDE with one in EUC-JP, and text in ASCII with any set.
  - Refused with UTF8 or AL32UTF8, for any source, UTF-8 too: "Pro*COBOL does not support source code written with Unicode" (Programmer's Guide 19, 4.9, GUID-E8EED541).
  - Refused with any other set, US7ASCII too, as no page tells what becomes of the bytes then ([evidence](../../evidence/sql.md#procobol-sql-text-not-nls)).
  - Refused without NLS_LANG in the description, also without a database, as the set is not known.
  - The texts checked are those which go to the database: the static text, CALL included, without its host variables and INTO, the query of the cursor of OPEN, and the literal of PREPARE and EXECUTE IMMEDIATE. The text of dynamic SQL in a host variable and the values of host variables are bytes of the set of NLS_LANG (GUID-50BE1BB8, GUID-1AEFC772); they are not refused for the source.
  - Tests: `static_text_not_converted_to_nls_lang_guid_e8eed541_guid_302cbdbc_guid_50be1bb8` (cobaltite-interp tests/sql/cases.rs, also in Java), and with Oracle Database Free tests/oracle-refused/twocodes.cbl (Shift_JIS, AL32UTF8) and sqltext-other-set.cbl (Shift_JIS, JA16EUC), with `run`, compiled and in Java.
- The text of a static statement, and the query of the cursor which OPEN opens, go with the codes which the source has for characters which its encoding has at more than one code (`Sql::codes`). The reader records the code of each such character, and the lowering keeps those which are not the one the character set gives: X'8790' of the NEC row 13 reaches the database as X'8790', X'81E0' as itself.
  - Tests: `static_text_with_the_codes_of_the_source_guid_372a5104` (cobaltite-interp tests/sql/cases.rs, also in Java with the answers), and with Oracle Database Free `static_text_with_the_codes_of_the_source_guid_372a5104` (cobaltite-cli tests/oracle.rs: INSERT, SELECT and the query of OPEN, logged as X'8790'; run with the database and with the interpreter beside it).
- Refused where the database has the character set of NLS_LANG: a statement whose codes in the source are not known. That is a text not read from a file in the encoding of the source (as an editor gives it), and one character with two codes in one statement (X'8790' and X'81E0', or X'ED40' and X'FA5C'), which only such a database keeps apart; elsewhere such a character goes as the character, as in a text of dynamic SQL. The message names the character and its codes.
  - Pro\*COBOL sends the text with the bytes of the source, which such a database keeps. Cobaltite has only the characters: ≒ (U+2252) is X'81E0' of JIS X 0208 or X'8790' of the NEC row 13 in Shift_JIS, 纊 (U+7E8A) X'ED40' or X'FA5C'.
  - Executed where the database has another character set than NLS_LANG, while NLS_LANG has the bytes of the source (JA16SJIS or JA16SJISTILDE for Shift_JIS, JA16EUC or JA16EUCTILDE for EUC-JP), as the database converts either code to the same character; also with the answers of the description, which are for the characters. Where NLS_LANG does not have the bytes of the source, the rule above refuses the text first: a source in Shift_JIS with ≒, NLS_LANG AL32UTF8 and a database in JA16SJIS is refused.
  - Tests: `statement_text_with_two_codes_guid_372a5104` (cobaltite-interp tests/sql/cases.rs, also in Java), and with Oracle Database Free tests/oracle-refused/twocodes2.cbl (X'8790' and X'81E0' in one statement, AL32UTF8 on both sides; `run`, compiled and in Java).
- Refused wherever it is executed: bytes which are no character of the encoding of the source in the text of a static statement or the query which OPEN sends, as in a text of dynamic SQL. Test: `statement_text_with_two_codes_guid_372a5104`.
- Refused with a database: a code of the source which is no code of its character in the character set of NLS_LANG, in which Pro\*COBOL would send those bytes (`nls::encode_coded`). In static text the rule above refuses such a text first: a source in Shift_JIS with NLS_LANG AL32UTF8 is refused for its characters other than ASCII (tests/oracle-refused/twocodes.cbl).
- The text of dynamic SQL in a host variable (PREPARE, EXECUTE IMMEDIATE) goes to the database with the bytes of the host variable. Cobaltite reads it as characters and keeps, for each character which the set has at more than one code, the code which the text has; the text goes with those codes.
  - X'8790' of the NEC row 13 reaches the database as X'8790', not as X'81E0'. The AL32UTF8 database of the tests converts it to U+2252, which comes back as X'81E0'.
  - The text of a static statement goes the same way with the codes which the source has (above). A prepared statement keeps its codes until EXECUTE or OPEN sends it.
  - Refused: bytes which are no character of the set (a lone X'85'), and a code which is not one of its character in the set of NLS_LANG.
  - Two codes of one character in one text (X'8790' and X'81E0') are refused only where the database has the character set of NLS_LANG, which would keep them apart. Elsewhere the database converts both to the same character, and the answers of the description are for the characters, so the characters go.
  - The answers of the description are for the characters. The interpreter of PL/SQL has the character: a text with such a code is executed where the database has another character set, and refused where it has that of NLS_LANG, which would keep the bytes.
  - Java keeps the codes too, static and dynamic, with the same refusals, but gives JDBC the characters of the text. Where the database has another character set it converts each code to its character, so Java executes the text as `run` does. Where it has that of NLS_LANG, which would keep the code, Java refuses a text with such a code ("not supported in Java"), as the JDBC driver takes the text of a statement only as a `java.lang.String`, while it keeps bytes only of bind values ([evidence](../../evidence/sql.md#jdbc-bytes)).
    - Tests: `dynamic_text_with_its_codes_guid_372a5104` and `static_text_with_the_codes_of_the_source_guid_372a5104` (cobaltite-interp tests/sql/cases.rs, also in Java with the answers); with Oracle Database Free `dynamic_text_with_other_codes_in_java_guid_372a5104` (cobaltite-cli tests/oracle.rs, AL32UTF8 database).
    - At a database in JA16SJIS: tests/oracle-sjis/static-8790.cbl and dynamic-8790.cbl store X'8790' with `run` and compiled, and are refused in Java; dynamic-two.cbl (X'8790' and X'81E0' in one text) is refused in all three.
  - `CALL "SQLGLS"` gives the text with these codes (see the SQLLIB routines above).
  - Tests: `statement_texts_with_their_codes_guid_372a5104` (sql/nls.rs, also every code of JA16SJIS, JA16EUC and their TILDE sets); `dynamic_text_with_its_codes_guid_372a5104` and `dynamic_text_with_its_codes_by_the_interpreter_guid_372a5104` (cobaltite-interp tests/sql/cases.rs); with Oracle Database Free `dynamic_text_with_its_codes_guid_372a5104` (cobaltite-cli tests/oracle.rs, run with the database and with the interpreter beside it).
- A `PIC N` host variable gets national characters instead ([character sets](#character-sets)); refused: a user name or password which is not ASCII.
- The statement cache of ODPI-C is off. The same text prepared once with and once without locators of LOBs got the statement of the other, and the server answered ORA-03106 (measured on Oracle Database Free 23.26.4).
- With the interpreter of PL/SQL (`plsql = "interpreter"`), which has characters, not bytes, Cobaltite connects in UTF-8, as before. Then it refuses what would not stay the same bytes where the database has the character set of NLS_LANG. Going in: bytes which do not come back from their characters. Coming back: a character which more than one code of the set is read as (U+7E8A, at X'ED40' and X'FA5C'), and U+FFFD. This is only for values which the database gives into host variables, not for the text of the program, such as that of the ORACA. Test with Oracle Database Free: tests/oracle-refused/samecharset-fffd-interpreter.cbl (U+FFFD at AL32UTF8 with the interpreter).
- The interpreter of PL/SQL takes the texts of the program as Oracle does: as bytes of the character set of NLS_LANG, which it reads strictly. Characters which no item holds as such bytes, those of the text of a statement, are encoded in that set as Oracle converts them (a `PIC N` value is an NVARCHAR2, with all its characters), and refused where the set refuses them. Bytes which are no character of the set are refused. U+FFFD of its own bytes in AL32UTF8 (X'EFBFBD') is a character, and passes.
  - With JA16SJIS, é becomes e and ā becomes X'8148' (？), as Oracle Database Free 23.26.4 converts them; with US7ASCII (`NLS_LANG = false`) é is refused.
  - Tests: `texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104` (cobaltite-interp tests/sql/cases.rs), `the_interpreter_takes_the_bytes_of_nls_lang_guid_372a5104` (sql/interpreted.rs).
- The message of an error of the database loses the white space at its end, as characters of the set of NLS_LANG (U+3000 is X'8140' of JA16SJIS; test `messages_without_the_white_space_at_their_end` in sql/nls.rs).
- Java sends and gets the bytes as they are at such a database in AL32UTF8 too (not in JA16SJIS, below). Its guide says that the JDBC driver handles all character data in UCS2 (JDBC Developer's Guide 19, 4.4.3, GUID-CFA6BCB6), but the driver sends an `oracle.sql.CHAR` in the set of the database with its bytes and gives those of a column by `getBytes` (measured, [evidence](../../evidence/sql.md#jdbc-bytes)).
  - Going in: the bytes of host variables, as `run` sends them, also bytes which are no character of the set, such as X'E38182FF' in AL32UTF8 (tests/oracle/samecharset-bytes.cbl); in blocks of PL/SQL they stay refused where they would change or are no characters.
  - Coming back: CHAR, VARCHAR2 and LONG columns of rows and of FETCH, what RETURNING gives, and what a block or CALL gives back in a bind variable, into the same host variables as with `run`, and refused into the same ones (PIC N).
  - Still refused where the bytes are not known: a CLOB, of a row or by LOB READ, and the elements of host tables which a block gives back, both of which the driver gives as characters, and the codes in the text of a statement (above).
  - Tests with Oracle Database Free, `run`, compiled and in Java: tests/oracle/samecharset-bytes.cbl (X'E38182FF' at AL32UTF8 through SELECT, FETCH, RETURNING, a block, a VARCHAR and a cut), samecharset-paths.cbl (WHERE CURRENT OF, CHARF and STRING of EXEC SQL VAR, Method 4, a CLOB of characters), samecharset-ansi.cbl (an ANSI descriptor), samecharset-fffd.cbl and samecharset-bytes-picn.cbl (into `PIC N`, in the national character set: X'FF' is U+FFFD, as Oracle converts it), and samecharset-number.cbl (into a number: SQLCODE -3400); samecharset-clob.cbl and samecharset-lobread.cbl (a CLOB with U+FFFD) are refused in Java only.
- The character set of the database is NLS_CHARACTERSET of NLS_DATABASE_PARAMETERS, asked at each CONNECT in the block which sets the session.
- Tests: `bytes_as_they_are_guid_372a5104` and `codes_which_do_not_come_back_as_they_are_guid_372a5104` (sql/nls.rs), `pic_n_with_the_bytes_of_nls_lang_4_33` (sql.rs), `the_connection_is_in_the_character_set_of_nls_lang_guid_372a5104` (sql/database.rs), `a_user_name_or_password_which_is_not_ascii_dpi_common_create_params` (sql/oracle.rs), and the name of JA16SJIS in `oracle_method_4` (cobaltite-interp tests/sql/cases.rs). With Oracle Database Free, which is AL32UTF8: `texts_go_as_bytes_guid_372a5104` and `clobs_and_the_statement_cache` (sql/oracle.rs, connected in JA16SJIS, so the database converts), tests/oracle/nls.cbl, samecharset-fffd.cbl (AL32UTF8 on both sides, U+FFFD comes as its bytes), lobvarchar.cbl, and nchar-plane16-picx.cbl and nchar-plane16-picn.cbl (U+100041 of NVARCHAR2).
- Tests with a database in JA16SJIS, which converts nothing (`COBALTITE_ORACLE_CHARSET=JA16SJIS bash tools/oracle-db.sh`): tests/oracle-sjis (tests/oracle_sjis.rs), with `run`, compiled and in Java. `run` and compiled keep the bytes, although JA16SJIS reads X'8790' and X'81E0' as one character, and X'ED40' and X'FA5C' too:
  - X'8790', X'81E0', X'ED40' and X'FA5C' from host variables, from a host table, back by RETURNING, and stored by SQL, are stored and fetched with their bytes.
  - A message of the database (SQLERRMC, `CALL "SQLGLM"`) and the name of a column in an ANSI descriptor have X'8790' as it is.
  - A block of PL/SQL gets the bytes of its host variables; with the interpreter of PL/SQL it is refused, naming the first host variable which would change.
  - A CLOB column is the exception: X'8790' comes back as X'81E0' with `run` and compiled, as the database converts it, and Java refuses to fetch it (measured; the Globalization Support Guide 19, "Programming with Unicode", says of NCLOB that it is kept in a form compatible with UCS-2).
  - Java cannot keep these bytes: the JDBC driver converts them at a database in JA16SJIS and gives columns in UTF-8 ([evidence](../../evidence/sql.md#jdbc-bytes)). So there Java sends and gets texts as characters, with orai18n.jar or without, and refuses what would differ from `run`:
    - X'8790' and X'ED40' from a host variable or host table of a block of PL/SQL or a CALL, which would be stored as X'81E0' and X'FA5C'; in SQL statements they go as RAWs in UTL_RAW.CAST_TO_VARCHAR2, up to 2000 bytes, and are stored as in `run` (bind-8790, table-8790);
    - ≒ and 纊, characters of two codes, in the part of the message of an error which SQLERRMC or MSG-TEXT holds, and in the name of a column;
    - any text of a host table which a block gives back and of a CALL, of a LONG column of more than 32767 bytes or of a scrollable cursor or beside a column of another type than CHAR, VARCHAR2, LONG and NUMBER, and of a cursor variable with such a column, which the driver gives only as characters, so that a first byte at the end would be lost without a sign (GUID-B53EF51C); RETURNING and what a block gives back in a host variable come as their bytes (returning-4182, block-4182), and other LONG columns and cursor variables through DBMS_SQL (longcolumn-4182, curvar-4182, dbms-4182).
  - In Java X'81E0' and X'FA5C' from host variables are stored as in `run`, and a CLOB or NVARCHAR2 which holds U+2252 comes back as X'81E0', Oracle's one code of it, as in `run` (held-8790). Each program of tests/oracle-sjis does in Java what `run` does or is refused (`<name>.java.out`).
