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

- For finding dynamic SQL, their tool joins the `VALUE` of the items of a group, replaces `:name`, and drops
  `@` with the name of a database link, for each item over all its assignments, without the flow of control.
  `cobaltite sql` follows the flow by executing, and tells the database link apart (see input.md).
- Statements of which only a part is known: done for MOVE, see "Parameters" in input.md. Still to do: STRING,
  INSPECT, UNSTRING and functions such as TRIM over bytes which are not known stop the program, though
  STRING of characters could move them on as MOVE does; the GUI and the API do not show that a table was
  found from part of a text (`Transfer::partial`).

## Pro*COBOL

Checked on 2026-12-16 against the Pro*COBOL 10.2 Programmer's Guide ("G", pages as in its footers), with the 10.1 Guide,
the Pro*COBOL 1.8 Supplement and the Precompilers 1.8 Programmer's Guide where they say more. Kinds: **parse**, the
statement is not understood, so the program is refused and its tables are not found; **run**, it is understood but
refused or wrong when executed; **find**, tables are missed. "Checked" means a test showed it; the others are from
reading the code.

Precompiler options:

1. Done in part: MODE, END_OF_FETCH, CLOSE_ON_COMMIT, DECLARE_SECTION, DYNAMIC, TYPE_CODE, UNSAFE_NULL and VARCHAR
   are taken from `--precompiler-option` and `precompiler-options` (see input.md), by the precedence of G 14-3, with
   the status variables of MODE=ANSI and ANSI14 as Table 8-5 has them (G 8-28); VARCHAR makes a group of two items
   at level 49 a VARCHAR (14-31, 4-21; see 5), and cannot be given inline. Not yet: PICX (14-25),
   SELECT_ERROR (14-27), NESTED (14-23), DBMS (14-13), ASSUME_SQLCODE (14-9, Table 8-6), DEFINE (14-14),
   COMMON_PARSER (11.1 and later); they are refused. With MODE=ANSI14 the manual says on 3-11 and 3-12 that COMMIT
   and ROLLBACK close all cursors, but Table 14-1 that CLOSE_ON_COMMIT is NO: they may be closed. With ANSI14, 8-2
   says that SQLSTATE is not supported, Table 8-5 that it is a status variable: refused. What OPEN of an open
   cursor does with MODE=ANSI is not told (5-11): refused. A compiled program refuses what would not be known, as
   a NULL with UNSAFE_NULL=YES (5-4). **run**
2. Done: `EXEC ORACLE OPTION` is left out where it only tells how the precompiler works, and refuses the program
   where it changes what the program does, in any division (G 14-5 to 14-7). The latter can be followed as 13 to 18
   are done.
3. Done: `EXEC ORACLE DEFINE`, `IFDEF`, `IFNDEF`, `ELSE` and `ENDIF` on a line of their own are directives (G 2-18).
   CMS, MVS, UNIX and VMS, which Pro*COBOL may define itself, refuse the program unless defined; other symbols
   count as not defined, with a remark. Which symbols a Pro*COBOL defines is not known beyond these four.

Declarations and host variables:

4. Done: `PIC X(n) VARYING` is a VARCHAR, also as the text of a dynamic statement.
5. Done: a group of two items at level 49 is a VARCHAR only with VARCHAR=YES; with the default VARCHAR=NO of
   Pro*COBOL it is a group of two host variables (G 4-21, 14-31). A VARCHAR of `PIC N` or `PIC G` is refused.
6. `SQL-CURSOR`, `SQL-CONTEXT`, `SQL-ROWID`, `SQL-BLOB`, `SQL-CLOB`, `SQL-NCLOB`, `SQL-BFILE` are not usages
   (checked for SQL-CURSOR; G Table 4-6, 4-27, 6-23, 12-6, 13-5). **parse**
7. Done in part: `EXEC SQL VAR x IS type` and `EXEC SQL ARRAYLEN` are understood (G 4-34 to 4-36, E-66, 6-12,
   6-13). VAR changes how the item is converted: text which keeps or strips blanks, LOW-VALUE at the end of
   `STRING` and `CHARZ`, raw bytes, the length field of `VARCHAR`/`VARRAW`/`LONG VARCHAR`/`LONG VARRAW`, the
   scale of `DECIMAL` and `DISPLAY`, and the type code and length of ANSI dynamic SQL; ARRAYLEN sets how many
   elements of a host table a statement uses. What is not there: a host table in a PL/SQL block, which is
   what the manual has for ARRAYLEN (6-12, 6-13), is still refused (see 25); the check of all tables of
   `EXECUTE ... USING` when one has `ARRAYLEN ... EXECUTE` (6-13) is not done; `DATE`, `NUMBER`, `VARNUM`
   and `ROWID` keep the bytes as they are, as the description of the input has no such values (their internal
   formats are in Table 4-3 on 4-4 and Table 4-13 on 4-38); `CONVBUFSZ` has no effect, as there is no
   conversion between character sets. **run**
8. Done: an indicator which is a group for a host group, one elementary indicator table for a table of groups,
   and fewer indicators than the items of a group (G 4-20, 7-15); a shorter elementary indicator table for an
   elementary host table is still refused.
9. Done in part: a text longer than its host variable of characters is cut, with its length in the indicator, and
   `SQLWARN0` and `SQLWARN1` are 'W' (G 4-4, 4-19, 8-9). Without an indicator the program is refused when it happens: the
   manual says on 4-20 that this is an error with MODE=ORACLE, on 5-5 that there is no error but a warning, and on 7-4
   that it is no error with DBMS=V7 or V8. With MODE=ANSI, ANSI14 and ANSI13 it is cut without an error, and
   SQLSTATE is 01004 (G 5-5, Table 8-4 on 8-23). A number too large, and a text for `PIC N`, are still errors of the
   description. No answer can set `SQLWARN` (G 8-8). **run**
10. Done: NULL without an indicator gives SQLCODE -1405 and SQLSTATE 22002 and stops putting rows (G 14-30, 7-4, 7-7,
    UNSAFE_NULL=NO). A program which uses SQLERRM or SQLERRD is refused then: the manual has neither the text of
    ORA-01405 nor whether SQLERRD(3) counts the row with the NULL.
11. The built-in SQLCA and ORACA are not GLOBAL, so a nested program without its own has no SQLCODE (G 2-17, 2-18,
    NESTED=YES); `INCLUDE SQLCA.ANX` gives an SQLCA which is not EXTERNAL (G 2-20). The ORACA is never filled
    (G 8-17). `PIC N` values of input are read as UTF-8 (to check). With MODE=ORACLE an SQLCODE of its own,
    without the SQLCA, is taken as the status variable, which the manual does not say: with MODE=ORACLE "you use
    SQLCODE, declared by including SQLCA" (G 2-8). **run**

Statements:

12. Not understood (checked for each): cursor variables `ALLOCATE`, `FREE`, `FETCH` and `CLOSE` of `:cv` (6-23 to
    6-26, E-7, E-37); `CONTEXT ALLOCATE`, `USE`, `FREE` and `ENABLE THREADS` (E-14 to E-16, E-27); all `LOB`
    statements (E-42 to E-50, 13-8 to 13-18). **parse**
    - In a block of PL/SQL (E-28, ch. 6) only the statements of SQL are known, and its host variables: the PL/SQL
      itself is not parsed. **parse**
    - The tables of `EXECUTE IMMEDIATE` in a block of PL/SQL are not found, nor shown as SQL which is not known.
      **find**
    - `WHENEVER ... DO CALL` of a name without quotes is refused. The manual says only that the name "may have to be
      in double quotes" (8-13), and its example has them. Looked for more in the Programmer's Guide of 8.1.5 to 26
      (the same sentence in each), in the Release Notes of 12.1 to 23 and the Getting Started guides (not mentioned),
      in the Precompilers 1.8 Programmer's Guide (where DO CALL is for FORTRAN) and in the Pro*COBOL 1.8 Supplement
      (not mentioned): none says what a name without quotes is. **run**
    - Tables of host variables in `RETURNING ... INTO` are refused. The manual of Pro*COBOL does not tell how they
      are used (5-7, E-23, E-40, E-64); the same in its versions of 8.1.5 to 26 and in the FOR clause (7-12). The
      SQL Language Reference of 19, 23 and 26 says only that with several rows the values go "in bind arrays".
      **run**
    - `FOR :n OPEN` is refused without tables in `USING`, and with both tables and scalars there. The manual tells
      only that `FOR` sets the number of table elements (7-12). That host variables are all scalars or all arrays it
      says for INSERT, UPDATE, DELETE and SELECT INTO (Table 7-1, 7-13); for `OPEN ... USING` it says nothing, in
      10.2, in the other versions, nor in the Precompilers 1.8 Programmer's Guide. **run**
    - Cursor variables (`ALLOCATE`, `FREE`, `FETCH` and `CLOSE` of `:cv`), `CONTEXT ALLOCATE`, `USE` and `FREE`, and
      the `LOB` statements stay refused, and not only because they are not parsed: each needs a host variable of a
      pseudotype, SQL-CURSOR, SQL-CONTEXT, SQL-ROWID, SQL-BLOB, SQL-CLOB, SQL-NCLOB or SQL-BFILE (E-7, E-37, 6-22,
      12-6, 4-25), and no manual tells what the precompiler replaces it with. Looked for in the Programmer's Guide of
      8.0.5 to 26, the Release Notes of 12.1 to 23, the Precompilers 1.8 Programmer's Guide and the Pro*COBOL 1.8
      Supplement: they say only that a SQL-CURSOR variable "is implemented as a COBOL group item in the code that
      Pro*COBOL generates" (6-22). `ENABLE THREADS` needs THREADS=YES (E-27), which is not among the options.
      **parse, run**
    - Done: `COMMIT` with `RELEASE` and with `COMMENT` or `FORCE`. The syntax diagram of E-11 (checked in
      the 26 guide, `img/commit.png`, whose diagram is the same shape as the text of 10.2) is
      `COMMIT [WORK] [COMMENT 'text' [RELEASE] | FORCE 'text' [, integer] | RELEASE]`: COMMENT and FORCE are
      alternatives, and RELEASE follows COMMENT, not FORCE. `COMMIT COMMENT 'x' FORCE 'y'` and
      `COMMIT FORCE 'x' RELEASE` are refused.
    - A subquery as the table of INSERT, UPDATE and DELETE is refused where it has more than names of columns, one
      table and a WHERE clause. The manual does not allow a view with a set operator, DISTINCT, an aggregate or
      analytic function, a GROUP BY, ORDER BY, MODEL, CONNECT BY or START WITH clause, an expression or a subquery in
      its list of columns, or a join, to be changed unless it has INSTEAD OF triggers; a join can also be updatable
      where a table is key-preserved, which is not known here (SQL Language Reference 23, CREATE VIEW). **run**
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
19. The routines SQLGLM and SQLGLS are not there, so a CALL of them needs a description (G 8-9, 8-16). **run**
20. Done: a WHENEVER holds to the end of the source file, also for the SQL statements of the program units after
    it (G E-69, 8-15). Its action goes at the statement, so the paragraph it names is one of the program with the
    statement; with none of that name there, it is not defined.
21. Not refused: what words of Pro*COBOL as names are is not clear, as the manual contradicts itself. Appendix B (on
    B-1 to B-3; 256 words, the same in 10.1, 10.2 and 11.2) says that "Like COBOL keywords, you cannot use
    Pro*COBOL keywords as variables in your program(s). Otherwise, an error will be generated", and the note on host
    variables (4-18) points to it. But 2-5 says "Any valid COBOL identifier can be used as a host variable
    identifier, including those beginning with digits", and the manual's own programs and examples have variables
    with these names, and use them in SQL: `CONTEXT`, a host variable of `EXEC SQL CONTEXT ALLOCATE :CONTEXT` in
    the Sample Program ORACON (chapter 12 of 10.1, 10.2, 11.2 and 26); `PRECISION` and `SCALE` in Sample Program
    10 (11-33, not used in SQL); `FILENAME` and `DIRECTORY` in `DESCRIBE ... INTO :DIRECTORY:D-IND, :FILENAME:F-IND`
    (13-6, 13-19); `DATA` in `SET DESCRIPTOR ... DATA = :DATA` (10-15); `HOUR` and `MINUTE` in a group of chapter 4
    (4-17). To
    refuse these names would refuse the programs of the manual, so none is refused. Whether Oracle's precompiler
    refuses some of them anyway is not told; "An error may result if they are used as the name of a database object
    such as a column" (B-1) is the database, which is not here.

Dynamic SQL:

22. Done in part: Oracle dynamic SQL Method 4 (G ch. 11). The grammar takes `DESCRIBE BIND VARIABLES FOR statement
    INTO bind-descriptor` and `DESCRIBE SELECT LIST FOR statement INTO select-descriptor` (G 11-17, 11-22 to 11-25),
    and `DESCRIBE statement INTO select-descriptor`. `INTO descriptor` of DESCRIBE, and `USING DESCRIPTOR` of OPEN,
    EXECUTE and FETCH, name an SQLDA of the program when it is a group name without a colon or quotes (G 11-22), and
    one of ANSI dynamic SQL when it is a literal or a host variable. The SQLDA which the program declares (G 11-4 to
    11-10) has SQLDNUM, SQLDFND, and a table which OCCURS (SELDVAR or BNDDVAR) whose fields are SELD*/BNDD*: V, FMT,
    VLN, FMTL, VTYP, I, H-VNAME, H-MAX-VNAMEL, H-CUR-VNAMEL, and optionally I-VNAME, I-MAX-VNAMEL and I-CUR-VNAMEL.
    SELDFCLP/BNDDFCLP and SELDFCRCP/BNDDFCRCP (reserved, zero, 11-10) and the rest of the layout are not looked at;
    the fields are found by those names, not by the layout.
    In the interpreter `CALL "SQLADR"` stores the address of BUFFER in ADDRESS (11-10); `CALL "SQLPRC"` and
    `CALL "SQLPR2"` extract the precision and scale from the low and next-higher bytes of the length (11-14, 11-15,
    Table 11-4); `CALL "SQLNUL"` clears the high bit of the datatype code and gives the NULL status (11-15).
    DESCRIBE BIND VARIABLES FOR sets SQLDFND (negative when more than SQLDNUM, 11-5), puts the placeholder names and
    their lengths into the buffers of BNDDH-VNAME and BNDDH-CUR-VNAMEL (and the names of indicators, written
    `:NAME:IND`, into BNDDI-*), and sets the datatype codes to zero (11-11). DESCRIBE SELECT LIST FOR sets SQLDFND,
    the names, the internal datatype codes of Table 11-1 (11-11) with the high bit set when the column allows NULL
    (11-8, 11-15), and SELDVLN: `oracle-length`, or for NUMBER the precision in the next-higher byte and the scale in
    the low byte (11-7, 11-14). OPEN and EXECUTE ... USING DESCRIPTOR read the bind values from the buffers by the
    external datatypes of Table 11-2 (11-11, 11-12), and an answer matches them by the names of the placeholders of
    the statement. FETCH ... USING DESCRIPTOR puts the rows into the buffers by SELDVTYP and SELDVLN, left-justifying
    characters and right-justifying numbers (11-28), and sets the indicator to -1 for a NULL, 0, or a positive
    number when truncated (11-8). `FOR :n` of EXECUTE and FETCH is for host tables: the element for the next row
    of item j is SELDVLN(j)/BNDDVLN(j) bytes after the one before it (11-29). A `columns` entry of the description
    needs `nullable`, and `precision` and `scale` for a NUMBER column (see input.md). What is not there:
    - the compiled path: it has none of SQLADR, SQLPRC, SQLPR2 and SQLNUL, nor the SQLDA of Method 4;
    - the external datatypes other than VARCHAR2 (1), LONG (8), CHARF (96) and INTEGER (3): Table 11-2 (11-11,
      11-12) lists NUMBER (2), FLOAT (4), STRING (5), VARNUM (6), DECIMAL (7), VARCHAR (9), ROWID (11), DATE (12),
      VARRAW and RAW (15, 23, 24, 94, 95), UNSIGNED (68), DISPLAY (91), CHARZ (97), CURSOR (102) and MLSLABEL (106),
      but not the bytes which each buffer has; they are refused when used;
    - a select-list item or bind variable of the internal type NUMBER (2) which is not coerced before OPEN or FETCH
      (the internal Oracle format, 11-14);
    - the conversion format strings SELDFMT/BNDDFMT and their lengths SELDFMTL/BNDDFMTL (11-6, 11-7): nothing is
      done with them;
    - a name longer than MAX-VNAMEL when DESCRIBE puts it in (the manual does not tell what Oracle writes then, 11-9):
      refused; the name of a `?` placeholder (not told) is written as `?`;
    - a NUMBER given in the rows of the description is put into a character buffer as it is written there: the rows
      do not tell the scale of the column, so 482.50 in a NUMBER(7,2) column, written `482.50` in the description,
      is in the description as 482.5 (its digits as the description has them) and right-justified as such;
    - the description of the input does not tell what OPEN or EXECUTE does when the number of placeholders is not
      SQLDNUM: refused.
    What the manual leaves open:
    - the two bytes of the precision and scale of NUMBER in SELDVLN: the manual says only "the low and next-higher
      bytes" (11-7, 11-14) and not how a negative scale is written. Here the low byte is a signed byte of two's
      complement and the next-higher byte is the precision. Checked in the Programmer's Guide 10.1, 10.2, 11.1,
      11.2, 12.1, 12.2, 18, 19, 20, 21, 23 and 26, the Pro*COBOL Supplement 1.8 and the Pro*C/C++ Programmer's Guide
      1.8, and it is not told there either;
    - which datatypes SQLPRC gives zero for: the manual says "certain SQL datatypes" (11-15). A scale of -127, which
      Table 11-4 on 11-15 has for FLOAT, FLOAT(n), REAL and DOUBLE PRECISION, is taken to be what SQLPRC puts to
      zero and what SQLPR2 gives back;
    - the size of the buffer whose address is in SELDI/BNDDI: Figure 11-1 (11-4) declares PIC S9(4) COMP and the
      examples on 11-18 and 11-26 PIC S9(9) COMP. A fullword of 4 bytes is written (and an indicator of a table is
      taken to have 4 bytes between its elements, which is not told either);
    - what DESCRIBE BIND VARIABLES does with a statement which has RETURNING ... INTO (Method 4 does not support DML
      RETURNING, 11-1): refused;
    - the names SELLN, SELTYP, SELPREC, SELSCL, SELNUL and SELNAM which a short list of the fields of Method 4 had:
      the SQLDA of Method 4 has none of them in any version checked. SELTYP, SELPREC, SELLEN and SELNAME are items
      of ANSI dynamic SQL (GET/SET DESCRIPTOR, 10-6), and SELSCL and SELNUL do not occur in the Programmer's Guide
      8.0.5 to 26 at all; the precision and scale of a NUMBER are in SELDVLN, and its NULL status in the high bit
      of SELDVTYP.
23. Done in part: ANSI dynamic SQL (G ch. 10, appendix E). With DYNAMIC=ANSI `ALLOCATE`, `DEALLOCATE`, `SET` and `GET
    DESCRIPTOR`, `DESCRIBE INPUT | OUTPUT ... USING [SQL] DESCRIPTOR`, and `USING` or `INTO [SQL] DESCRIPTOR` of
    EXECUTE, OPEN and FETCH are understood and executed, with `GLOBAL` or `LOCAL` and a name in a literal or a host
    variable; `FOR n` is understood. Without DYNAMIC=ANSI they are refused. TYPE_CODE=ORACLE takes the codes of Table
    11-2 (11-12), TYPE_CODE=ANSI those of Table 10-1 (10-3) and the negative of an Oracle code. A column of `columns`
    has `oracle-type` and `oracle-length` for DESCRIBE OUTPUT (see input.md). What is not there:
    - the Oracle types NUMBER (2), VARNUM (6), DATE (12), VARCHAR (9), RAW (23), LONG RAW (24) and the like for the
      DATA of an item, and the ANSI types NUMERIC, SMALLINT, REAL, DOUBLE PRECISION, DATE and CHARACTER VARYING: the
      manual does not say which COBOL datatype the ANSI types are for, and Table 11-2 has the others as formats which
      no COBOL datatype has (4-4 to 4-8);
    - LENGTH without a value when TYPE_CODE=ANSI (the default lengths are not in the manual), RETURNED_LENGTH for
      anything but VARCHAR2 (1) and LONG (8) ("undefined for fixed-length character types", 10-12, 10-19), and
      RETURNED_LENGTH in PIC S9(9) COMP, which 10-4 does not allow and the example on 10-6 has;
    - what the runtime errors are: ALLOCATE of a descriptor which is allocated, DEALLOCATE of one which is not
      (10-10, 10-11), SET VALUE n with n above COUNT, OPEN or EXECUTE with a descriptor whose COUNT is not the number
      of the bind variables, OPEN without USING for a statement which has them (10-18), and an `item_number` which is
      not above 0 (10-11). Looked for in the Programmer's Guide 8.1.5, 8.1.6, 9.0, 9.2, 10.1, 10.2, 11.1, 11.2, 12.1,
      12.2, 18, 19, 20, 21, 23 and 26 (chapter 10, appendix E, Table 8-4), the Release Notes 12.1 to 23, Getting
      Started 8.1.6 to 10.2, the Pro*COBOL Supplement and the Pro*C/C++ Programmer's Guide 1.8, and the SQL Language
      Reference 19, 23 and 26. Table 8-4 has "07008 invalid descriptor count" and "07009 invalid descriptor index",
      but not which statements give them; in the text of the PDF their Oracle errors are not aligned with their rows.
    - the names of bind variables which DESCRIBE INPUT gives are those of the text of the statement, as it is written.
    What the manual leaves open:
    - INTO DESCRIPTOR of EXECUTE and OPEN is refused: the manual says that it is for the DML returning clause (10-17,
      10-18), but not which descriptor the host variables of RETURNING belong to. Looked for in the Programmer's
      Guide 8.0.5 to 26 (chapter 10, appendix E, the sample programs), the SQL Language Reference 19, 23 and 26
      ("output bind variables" is only in the example "Inserting Using Bind Variables", without a definition or
      descriptors), and the Pro*C/C++ Programmer's Guide 19 (ANSI Dynamic SQL, "The DML Returning Clause", Method 4):
      they say that EXECUTE has two descriptors "to support DML RETURNING", that the INTO clause "implements" it,
      and that returning clauses are not supported with value semantics, but none says which descriptor the host
      variables are in, and none has an example with RETURNING and a descriptor. The Pro*C/C++ guide says that a
      returning clause which affects more than a single row is not supported by ANSI dynamic SQL.
    - FETCH ... USING DESCRIPTOR is taken as INTO DESCRIPTOR: the example on 10-7 writes USING, the syntax on 10-19
      INTO.
24. Done: `EXECUTE IMMEDIATE` with its text not in quotes (G E-32) or a host variable without its colon (G 10-17).
25. A PL/SQL block of method 2 cannot give values back through USING (G 9-22), and the tables in a block of dynamic
    SQL are not found, as only one SQL statement is parsed (G 9-22). **run, find**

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
33. Done: `EXPLAIN PLAN`, `AUDIT`, `NOAUDIT`, `ANALYZE` and `COMMENT ON`, whose syntax is that of the SQL Language
    Reference 23 (the Pro*COBOL Programmer's Guide only names them, Table 2-1); AUDIT, NOAUDIT, ANALYZE and COMMENT
    are data definition statements which commit, and EXPLAIN PLAN is not (SQL Language Reference 23, chapter 10).

Names of tables:

34. Done: a database link after a table or a procedure is told apart from its name (see input.md).

## Versions of dialects

How it works and the sources are in [dialect-versions.md](dialect-versions.md).
Open:

1. NetCOBOL: whether V13 added reserved words, and marks in the grammar for its syntax
   (listed in dialect-versions.md). Needs the Language Reference (COBOL文法書, `cobwr32.pdf`)
   of V13, which was not found online.
2. ISO 2023: reserved words, and checking the marks; needs the standard.
3. Words which the dialect does not reserve can be names of data and files, but not of
   paragraphs and sections if they start a statement elsewhere, such as `ERASE`. Not
   in dialects whose reserved words we do not know either. And `DEFAULT` is not
   understood in `INITIALIZE DEFAULT OF G`.
   For GnuCOBOL, of the 22 words which cobc 3.2 does not reserve but has in `DISPLAY` and
   `ACCEPT`, only `AUTO` still differs: cobc also refuses it as an argument of `CALL`, which
   is not followed here. That these words are names where cobc takes them for names was
   only measured in 23 statements (`tests/gnucobol_words.rs` of `cobaltite-parser`); not,
   for instance, after `AT` in `ACCEPT`. And `EXEC`, `EXECUTE` and `END-EXEC` are names
   everywhere for cobc, which has no `EXEC` itself, but are kept as keywords for `EXEC SQL`
   of precompilers.
4. Not checked for the standards: `OCCURS` at level 01, and debugging lines, which
   2014 may have removed.
5. Versions which are newer than those we know: Enterprise COBOL 6.5 (2025) and Visual COBOL 12.0
   (October 2026). What they added has not been looked up.
6. ILE, ACUCOBOL-GT, RM/COBOL, COBOL2002, NonStop and GnuCOBOL have no versions yet.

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

- Micro Focus: what a numeric literal which is passed `BY REFERENCE` or `BY CONTENT` is with 64 bits is
  in no manual here. HRLHLHPDF804 of Visual COBOL 6.0, 7.0, 10.0 and 11.0 and of Enterprise Developer 6.0
  and 11.0 has the same sentence, which tells of 32 bits. Visual COBOL 5.0, Object COBOL 4.1, Net Express
  3.0 to 4.0 and Server Express 2.0 have no such sentence, and the last three say that the literals there
  must be nonnumeric. It is refused with rules which have addresses of 8 bytes.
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

- Embedded SQL with nested subqueries takes time in proportion to the number of tokens
  times how deep they are nested, though programs take time in proportion to their size
  (`parse_speed time sql`). Each `WHERE`, search condition and term in parentheses in
  `SQL.kg` has its own `%upto` (`whereBoundary`, `or`, `and`, `%notnested ')'`) and its
  own `%balancing`. As `%notnested` looks at the balancer of its own level, every level
  tests its boundary at every token within it, and the answers of the levels may differ.
  How often a limiter was tried, for subqueries nested 1 to 6 deep: 872, 2,056, 3,678,
  5,748, 8,301 and 11,267. It could be one `%balancing` for the whole statement, with
  the boundaries of the levels told apart by how deep the parentheses are, or the
  operands of `AND` and `OR` found by one pass over the tokens. Either may change the
  trees, which are now those of Koopa.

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
- `GOBACK` and `EXIT PROGRAM` with `GIVING`, which only Micro Focus has (`crates/cobaltite-java/src/statements.rs`), and `CALL ...
  RETURNING` of a program in another one which has no `RETURNING` in its header, are refused
  (`crates/cobaltite-java/src/calls.rs`). The system area of Micro Focus could be a field of each program.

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

Seen in programs, and not parsed yet:

- `DISPLAY (1, 1) SPACES WITH BACK 1 FORE 7` is accepted as colours, by one program. A search of the web
  did not find the short names either, nor does the manual of Visual COBOL 8.0: its ACCEPT and DISPLAY of the
  directive MS have only `BACKGROUND-COLOR` and `FOREGROUND-COLOR` (HRLHLHDMSO01U909, U910). `BCOLOR` and `FCOLOR`
  are no syntax: they are words in the value of the item of a CONTROL clause, read when the program runs
  (HRLHLHPDF509), as `BCOLOR=3` or `BCOLOR IS BLUE`.
- `BACK` and `FORE` are in no manual we have: U908 to U911 are the same in all versions of Visual COBOL and
  Enterprise Developer from 3.0 to 11.0, and the old English manuals leave the syntax of MS to a book which is
  not here ("Language Reference – Additional Topics", lrasyn of Net Express 3.0). So no dialect has them.

Parsed, but not executed, and partly not checked:

- Parameterized sections of Visual COBOL 9.0 (GUID-5F718DAC, format 4 of PERFORM in GUID-FF194F09):
  not executed. Their parameters and RETURNING item have their types in the section, as do locals of
  DECLARE: binary-* (binary-long, binary-double etc.), pointer or typedef-name (HRLHLHPDF601), and a local
  cannot have a group TYPEDEF (GUID-A509BE56). PERFORM and the function form check the number of arguments,
  that each fits its parameter type (MOVE), that BY CONTENT has a BY REFERENCE parameter, that BY REFERENCE
  has the same TYPEDEF or definition (one byte of PIC X excepted), and that RETURNING fits its item
  (GUID-7241BE36, GUID-FF194F09). Still open: no manual here says what type a parameter or RETURNING item
  has when `AS type-name` is left out; GUID-7241BE36 says BY VALUE/BY REFERENCE must be the same, while
  PERFORM format 4 says the section mode is used when they differ, and its rule for constant arguments is
  not clear; some pointer cases are not checked. Visual COBOL and Enterprise Developer 10.0 and 11.0 have no
  parameterized section pages and no format 4 of PERFORM. What `DECLARE` declares is known to the end of the
  paragraph or section; whether a statement such as `IF` is a block of its own is not told in 9.0 to 11.0
  (GUID-E7356F19).
- Concatenation expressions of managed COBOL with other operands than literals (`DISPLAY C(I) & ": "`).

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
  Formats 2 to 4 of `COPY`, of Hitachi and Fujitsu, have no icon, so it is not known who has them. In the
  procedure division these are left: a split key in `READ` and `START`; a
  procedure pointer in `CALL`, which only the data division tells from an identifier; `WRITE` format 3, whose
  `NOT INVALID KEY` and `END-WRITE` are Micro Focus but the same words as in format 4; leaving out the header of
  the procedure division (HRLHLHPDF601), which only methods can do here. Other dialects of FLAG as errors are
  refused, as what they lack is not known.
- In the identification division, functions, subscripts and the report writer these are left (HRLHLHCLANU045F002,
  HRLHLHRWRI0G of Enterprise Developer 11.0):
  - An arithmetic expression as a subscript, `T(I * 2)`: it is parsed as a function without the keyword
    `FUNCTION`, as a name followed by a parenthesis is a function where the name is one, by the definition of
    the function, and a subscripted table otherwise (HRLHLHCLANU045F004); which it is needs a symbol table.
    `T(I * 2)` is not flagged, though `FLAG"OSVS"`, `"DOSVS"` and `"VSC2"` do not take it. No rule by the
    form of what is in the parentheses is told: the manual says so in all 18 versions of HRLHLHCLANU045F004.
    With `FLAG"OSVS"`, `"DOSVS"` and `"VSC2"` no function can be defined (the REPOSITORY paragraph, the
    prototypes and the definitions are flagged for them), so there the parentheses are those of a subscript.
  - A data name after `+` or `-` of an index name: it is parsed as an integer, which a word can be, so
    whether it is flagged needs to know whether the word is a constant.
  - A comment entry after the program name, `PROGRAM-ID. P. THIS IS A COMMENT.`, which is Micro Focus
    (HRLHLHPDFX02): where it ends is not told, and what may follow the program name in area A is not limited
    to what ends the other comment entries: `REPLACE OFF.` of SM208A is a statement there, which a comment
    entry took when it was tried.
  - The functions `NUMVAL-F`, `TEST-NUMVAL` and `TEST-NUMVAL-C` are flagged for `OSVS`, `DOSVS` and `VSC2`,
    but their syntax diagrams have no box (GUID-966A7D65, GUID-C1E6F5C5, GUID-2F3635EB of Enterprise Developer
    11.0, the same in the 12 versions which have them), as little as that of `TEST-NUMVAL-F`, which is not
    flagged. Whether they are to be flagged is not told.
  A relative subscript of a data name is found by the names of indexes in the program, not by the grammar.
  Looked up, and not left: `TEST-NUMVAL-F` has a page of its own without a box (GUID-65449310 of Enterprise
  Developer 10.0 and 11.0); data names in the `LABEL` clause of the file description of a report are flagged
  for `VSC2`, as the icon `OSVS` is on their box in HRLHLHRWRI01IMG, which is the same in the 18 versions of
  Visual COBOL and Enterprise Developer here; no other manual here has that diagram.
- What is left out is reported at the word before it, as a missing period, or at the first word of the source.
  A header of the identification division, data division or file section, or `FILE-CONTROL.`, which is left out
  before a `COPY` is not reported: the copybook may hold it.
- Of the limits of `VSC2"1"` and `"2"` (HRCDRHCDIR76), the scope terminator of a statement which can have
  conditional phrases but has none is reported, but not those of `IF`, `EVALUATE`, `PERFORM` and `SEARCH`: whether
  their conditions or `WHEN` count as conditional phrases is not told. The levels 3 and 4 are not told apart.
- The icons of single rules in the text of the manual are not used for `FLAG`, only the boxes of the syntax
  diagrams and the icons of whole formats.
- These boxes of Enterprise Developer 11.0 could not be read with certainty, so what they box has no `FLAG` term:
  how far the brackets go which let `SEARCH` do without a statement after `WHEN` (HRLHLHPDFC01); `ROUNDED` in
  `COMPUTE` (HRLHLHPDF809); the icons of `GOBACK` (HRLHLHPDF908); the second alternative of `GO TO` format 1
  (HRLHLHPDF909); how far the box of the configuration section goes (HRLHLHPDF202); where `ANS85` is on the file
  description of line sequential files (HRLHLHPDF401); `data-name` or `FILLER` (HRLHLHPDF402); `EXTERNAL AS` and
  `BY` (HRLHLHPDF409); `USAGE COMP-5` (HRLHLHPDF40Q); two boxes of the file description of the report writer
  (HRLHLHRWRI0G) and one of `CODE` (HRLHLHRWRI0M); `RETURNING` in the header of the procedure division, whose icons
  read `RM`, `ENTCOBOL`, `VSC2`, `OSVS`, `OS390` and `MVS` (HRLHLHDPF602). The icon on `END-STRING` is cut off
  (HRLHLHPDFC07); it has `FLAGOSVS FLAGDOSVS` as all the other scope terminators of the standard of 1985.
- The words of the levels 23 and 24 of `MF` (`LANGLEVEL` since 11.0) are not known, so these levels change
  nothing. The page of the directive names them (HRCDRHCDIR4E of Visual COBOL 11.0: 23 is 10.0, the default
  is 24), but the tables of reserved words (HRLHLHARES01U005) of 8.0, 10.0 and 11.0, of Visual COBOL and
  Enterprise Developer, are the same, no word in them has `MF23` or `MF24`, and no release notes name new
  reserved words. Whether these levels add none is not told.
- `DIALECT` with dialects other than `MF`, `ANS85`,
  `OSVS`, `DOSVS` and `VSC21` to `VSC24` changes nothing, as the words of their columns (`ENT`, `C370`, `MVS`,
  `OS390`, `I2`, `BS`) are not kept; neither are those of `COBOL370`, `ENTCOBOL`, `MVS`, `OS390`, `XOPEN` and
  `ISO2002`.
- Keywords in `EXEC ... END-EXEC` are not checked: what the preprocessors of SQL and CICS need is not told.
- A mnemonic name which is the name of a device, as `SYSOUT IS PRINTER`, is not reported if it is a reserved word:
  whether it is a name there is not known. The manuals do not agree: a mnemonic name is a user-defined word, a
  function name such as `PRINTER` can be used in its place (lhpdf205 of Server Express 5.0, lrpdf2 of Object
  COBOL 4.1), and reserved words are apart from function names (lrclan of Object COBOL 4.1), but the table of
  reserved words has `PRINTER` (MF3), `CONSOLE` (MF1) and, with `OSVS`, `SYSOUT` (HRLHLHARES01U005). Looked up
  in Visual COBOL 11.0, Server Express 5.0 and Object COBOL 4.1 without more: there `PRINTER` is a function
  name (HRLHLHPDF205, which lets a function name be used where a mnemonic name can, which is not defining
  one), an implementor name of BS2000 (HRLHLHDSNI01U946) and a device of `ASSIGN` (HRLHLHPDF209); no page has
  `SYSOUT IS PRINTER` or another reserved word as a mnemonic name.
- Of the directives Micro Focus gets from outside the source (GUID-BC811861 of Visual COBOL 8.0), `cobol.dir`,
  `$COBDIR/etc/cobopt` and `COBOPT` (on UNIX alone, as the manual has it), `--directives` and the files
  `DIRECTIVES` or `USE` name are read; `DIALECT` and the other settings of a project of the IDE are not. Of the
  options of `cob` only `-C` is taken, whose text is as after `$SET` (HRCDRHCDIR13 of Visual COBOL 11.0): what
  else in them sets directives is not told. Looked up in all the manuals here, and in those of the worktree
  `mf-rules` (Server Express 2.0), which ways to write `-C` are shown: in single quotes (`cob -C 'addsyn "low"
  == "lowlight"' a.cbl`, HRCDRHCDIR13, 4C and 50 of Visual COBOL 11.0, cyadir of Server Express 2.0), in double
  quotes (`cob filename -C "[ directives ] preprocess( preproc ) [ preproc-params ]"`, prprep of Server Express
  2.0) and without quotes (`cob class1.cbl -C jvmgen -C ilref(class2)`, HRCDRHCDIRBT of Visual COBOL 11.0,
  GUID-5A026D58 of Visual COBOL 8.0). No manual shows `-C` joined to its text, as `-CNOMF`, which is therefore
  not taken. The pages about `cobopt` and `COBOPT` apart from GUID-BC811861 (BKCYCYAENV of Enterprise Developer
  3.0 and Visual COBOL 3.0, fhname of Net Express 3.0) tell no more.
- `FILE-LIMIT`, `TRACK-AREA`, `TRACK-LIMIT`, `ACTUAL KEY` and `TOTALING` are reserved by `OSVS`, but the manual
  of Micro Focus has no syntax with them, so they are still `%except(MF)` or `%only(GC)`. None of the manuals here has such
  syntax; prlimi of Object COBOL 4.1 says that `NOMINAL KEY` is not supported. Searched all the manuals here,
  from Object COBOL 4.1 to Visual COBOL and Enterprise Developer 11.0: these words are only in the tables of
  reserved words (lrares, HRLHLHARES01U005), and `ACTUAL` only in `ACTUAL-PARAMS`.
- NOTE in free format only comments up to the period, also as the first sentence of a paragraph, as there is
  no area A. The manuals do not tell of free format here (HRLHLHPDFA05, lrpdfa of Object COBOL 4.1). Looked up in
  all the manuals here and in those of the worktree `mf-rules`: the pages which have both NOTE and free format
  are only tables of contents; the sections "Free Format" (lrintr of Net Express 3.0, 3.1 and 4.0, Server Express
  2.0 and Object COBOL 4.1, which lrcpro refers to) say that there is no distinction between area A and area B,
  and nothing of NOTE.
- A quote in the text of NOTE, as in `NOTE DON'T.`, starts no literal only where the dialect of the sources is
  given and reserves NOTE at that point (Micro Focus with `OSVS`, `DOSVS` or `VSC2` 1 or 2, Fujitsu): the
  literals are split up again after COPY and REPLACE, which still see them, so a `COPY` which follows such a
  note on its line, as in `NOTE DON'T. COPY A.`, is not seen.

`ADDRSV`, `ADDSYN`, `MAKESYN` and `OVERRIDE` in `$SET` of Micro Focus are refused by `options.rs`, as they are in
no list there, although their pages say that they only change the reserved words (Server Express 2.0 `cyadir.htm`,
the same in Object COBOL 4.1 and Server Express 1.0: syntax check, `$SET` Initial, and `=` surrounded by spaces in
`ADDSYN`, `MAKESYN` and `OVERRIDE`). They cannot be taken off that list by themselves, as the change of the words
is made for GnuCOBOL only. What is in the way:
- `micro_focus()` has no arm for them; the GnuCOBOL one returns `Effect::None` because the parser does them, but
  for Micro Focus nothing does. `check --dialect MF` reports each as `uncertain: not supported: the option ...` and
  the program is otherwise taken as if the directive were not there.
- `WordDirectives` is a `Copy` record of flags (`no_mf`, `no_ans85`, `osvs`, `dosvs`, `vsc2`, `mf_level`, `flag`,
  `flag_as`) with no place for words which are reserved or not, nor for synonyms, and `WordDirectives::set` has no
  arm for them. `Dialect::with_directives` goes by it for Micro Focus, and `Dialect::reserves` asks
  `word_directives.reserves`, which reads only the lists of words.
- The words which `ADDRSV` adds, those which `OVERRIDE` takes away, and the synonyms of `ADDSYN` and `MAKESYN`
  are in `Dialect::set_words` and the rewrite of `ReservedWords::nxt2`, which run only when the dialect is `GC`
  (`reserved.rs`), and `self.words` is filled only from `Dialect::words`, which `Dialect::with_words` sets only for
  GnuCOBOL (`only_gnucobol("[names.words]")`).
- The grammar of `$SET` has `setting: name [parameter ['=' parameter]]`, one parameter, while the page of
  `ADDRSV` has one or more quoted words: `$SET ADDRSV "FOO" "BAR"` is not taken as an option at all (`check
  --dialect MF` says nothing of it).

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

**Micro Focus comes first.** 4 of the rules for executing programs are not known for Micro Focus, and one
only in part, see [MF-run](../crates/cobaltite-rules/rules/MF-run.toml), which tells which manuals were searched
(all Japanese Language References of Visual COBOL and Enterprise Developer 3.0 to 11.0, Net Express 3.0,
Object COBOL 4.1, Server Express 2.0 and 5.0, COBOL for UNIX on HP MPE/iX 5.0). Not found: `sort.sort-return`,
`files.declaratives-after-close`. `objects` is not a value
we have: the classes of Micro Focus are not those of IBM.
`files.first-declarative` is only told for `USE BEFORE REPORTING` (HRLHLHRWRI1C), as `innermost`; it does not matter
until `files.declaratives-after-close` is known, as every declarative for a mode needs that.
`files.advancing-names` was found on 2026-12-16 in the Programmer's Guide of Object COBOL 4.1 (`prdevc.htm`,
Function Names and Printer Channels), which the earlier search did not read: on DOS, Windows and OS/2 a `WRITE`
which references `C01` to `C12`, `S01` to `S05` or `CSP` acts as if the `AFTER 1` phrase had been specified.
[MF-run](../crates/cobaltite-rules/rules/MF-run.toml) has `advancing-names = "as-after-1"`. The same guide of
Server Express 2.0 tells only of UNIX, where the channels are lines of the form which `COBLPFORM` sets.
The most important is how `DISPLAY` shows `COMP-3` with a sign, `SIGN LEADING` which is not separate, and
`COMP-X`: nothing was found but that they get a separate sign (HRLHLHPDF80D). A positive `COMP-5` has a `+` in front,
as an example of the manual shows (BINARY-LONG in GUID-B798A606 of 9.0). That positive numbers of USAGE `DISPLAY`
have a `+` at the end is still only concluded. For these the manuals are not clear either, and programs are refused:
computing with `COMP-1` and `COMP-2`, exponents which are not integers, and functions such as `SQRT`. The manuals
only tell that floating point results are not exact and depend on the platform (HRLHLPDF603S005), and that `SQRT`
gives floating point if the result is not an integer (HRLHLHPDF71D), not with which precision.

Searched again on 2026-12-16 in the older manuals, which are now under `C:\Users\lhttjdr\.cobaltite\manuals\micro-focus\`
(Net Express 3.0 and 3.1, Server Express 1.0 and 2.0, Object COBOL 4.1 and 4.1.20 for UNIX): no more than
above. Server Express 2.0, 12.1.13 `The DISPLAY Statement` (`lrpdf8.htm`, general rule 1) has the same rule
as HRLHLHPDF80D (USAGE other than DISPLAY or included signs become USAGE DISPLAY with separate sign; the
size is that after conversion), and the formats of COMP-1 and COMP-2 (`-.9(8)E-99`, `-.9(18)E-99`). It says
nothing of where the separate sign goes, nor of COMP-X. `SORT-RETURN` there is only `S9(4) COMP` and ends
SORT or MERGE (`lrclan.htm`, `lrpdfa.htm` 14.1.1), not whether another program has its own; Object COBOL 4.1
`cyadir.htm` tells `RETURN-CODE` of a called program, not `SORT-RETURN`. `C01` to `C12` are in the
table of function names of SPECIAL-NAMES (`lrpdf2.htm` Table 6-1), which does not tell what `ADVANCING C01`
does; the `WRITE` rule (`lrpdfc.htm`) tells channels by the integers 1 to 9 and A, B, C, not C01 to C12.
The Programmer's Guide of the same book (`prdevc.htm`) tells it: that of Object COBOL 4.1 for DOS, Windows and
OS/2 (they act as `AFTER 1`, see above), and that of Server Express 2.0 for UNIX, where they are emulated by line
feeds and form feeds at the lines which `COBLPFORM` gives.
The `USE` statement there tells no more of the files of a declarative for a mode than HRLHLHPDFC0C did.
Object COBOL 4.1 and 4.1.20 for UNIX here have the Programmer's Guide, not the Language Reference.

What `cobaltite run` does not support is in the table of
[compatibility.md](compatibility.md#executing-programs), and is refused when the
program is lowered (`crates/cobaltite-ir`). Next could be, in this order:

1. Intrinsic functions are executed in every dialect, also in those which do not have them, except for
   IBM: there only those which the Language Reference of its version has (`OF_IBM` in
   `crates/cobaltite-ir/src/functions.rs`). Without `--strict` the parser takes the functions of all
   dialects, so the marks of the grammar do not help there. The version of IBM is that of `syntax` in the
   rules (`syntax = "IBM:6.2"`): `--dialect IBM:6.2` with `--rules` does not change it.

Calls of Micro Focus (`BY VALUE` and `GIVING`, manual HRLHLHPDF804, 907 and 908; test `by_value_and_giving`
in `crates/cobaltite-interp/tests/micro_focus.rs`):

- `GOBACK GIVING` of an item smaller than the system area is refused: 804 says the value can be smaller than
  the area, but no page tells what the rest of the area then has, which `RETURN-CODE` of the caller would get.
  The compiled programs were only tested with addresses of 4 bytes (test `system_area_of_addresses` has 8).
  The page of RTNCODE-SIZE (HRCDRHCDIR5S) says that when the caller's `RETURN-CODE` is the larger one, the bytes
  beyond the value are undefined; 907 and 908 want the item to have just the size of the area.
- No page tells more of the item after `CALL ... GIVING` than its size, type and usage (804, lrpdf8 of Net
  Express 3.0); `DIALECT"RM"` allows any type there (GUID-FFB75D4D), but what the default does not allow is
  not told.
- The type and usage of the item after `CALL ... GIVING` are checked by usage only for numbers (not their
  sign or digits), as 804 names only "type and usage". `COMP-5` and `COMP-X` are told apart by the order of
  their bytes, so not on a machine with the highest byte first.

Pointers of Micro Focus (HRLHLHPDF40Q, HRLHLHPDF90B; tests `pointers` and `initialize_of_micro_focus` in `crates/cobaltite-interp/tests/micro_focus.rs`):

- No page tells the size of `FUNCTION-POINTER`, so the rules of MF do not have it, and such items are refused.
  It is only in the table of reserved words (MF12) and the lists of JSON and XML GENERATE, in all versions
  here; an example of JSON GENERATE redefines a `PIC S9(9) COMP-5` with one (GUID-7D25F3CC), which is no rule.
- `FASTINIT` with `OCCURS DEPENDING ON`: 90B does not tell, and the page of the directive FASTINIT
  (GUID-4ADDAE29) is not here, though `toc.tsv` lists it.
- Object references are not executed for Micro Focus, so `INITIALIZE` of them (made `NULL` from the level MF15
  on, as pointers are, or copied by `FASTINIT`) and `REPLACING OBJECT-REFERENCE` are refused. They need classes
  of Micro Focus first.
- `FASTINIT` is refused after a table with `OCCURS DEPENDING ON` and in an item of variable length, where the
  elements are not at fixed places.

National items are there only for IBM. For others it has to be found out first what they do, and for DBCS items and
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

Of the [XML and JSON statements](compatibility.md#xml-and-json), DBCS characters are missing for IBM. For documents which are not well formed, the
codes of IBM are missing, which are in the manual of z/OS XML System Services. With Micro Focus nothing of it is executed.
Never give cobc 3.2 a `SUPPRESS … WHEN` together with `TYPE … ATTRIBUTE` without a limit for the
size of files: it can write to its temporary file without end.

These [options in the source](compatibility.md#options-in-the-source) change what a program does and are refused:

- IBM: `NUMCHECK` with `ABD` for binary items, and floating point with `ARITH(EXTEND)`, as the manuals do not tell
  enough, see [compatibility.md](compatibility.md#options-in-the-source). Reference modification with
  `SSRANGE(ZLEN)` in Java.
- Micro Focus: `DIALECT` with another value than `MF` and `ANS85`, `CHARSET` and `SIGN` with `EBCDIC`, `MS`, `COMS85`, `FDCLEAR` and
  others which are not in its lists in `options.rs`. `DIALECT` is refused with the first directive of the page of its dialect
  which is not supported (HRCDRHCDIR2P). `DIALECT"ISO2002"` is refused for `NOANS85`, which the page of `ANS85` (HRCDRHCDIR18)
  does not tell enough about, and for the file statuses which ISO 2002 adds. `DIALECT"BS2000"`, `"COBOL370"` to `"COBOL372"`,
  `"DOSVS"`, `"ENTCOBOL"`, `"MVS"`, `"OS390"`, `"OSVS"` and `"VSC21"` to `"VSC24"` are refused, as they set `CHARSET"EBCDIC"`
  or `SIGN"EBCDIC"`, for which the manuals we have do not tell what the compiler does. `DIALECT"RM"` is refused, as its page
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
