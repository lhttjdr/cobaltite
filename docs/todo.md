# To do

## Find dynamic SQL by executing the program

The picture of the data flow finds the tables of dynamic SQL from the program
text alone (`crates/koopa-semantics/src/texts.rs`): from literals, MOVE, STRING
and groups. What comes from elsewhere stays a `?`, so a table of which the name
is read from a file or a table is not known.

With given input the program could be executed up to each PREPARE and EXECUTE
IMMEDIATE, where the whole text is in the variable.

The interpreter (`koopa-interp`) already supports STRING, reading files, and
CALL between the programs of a project. What is still needed, in this order:

1. A description of the input: what ACCEPT gets, files, the parameters of the
   program (PARM, COMMAREA), date and time, and what programs which are not
   there return.
2. EXEC SQL: record the statement, and return rows and SQLCODE from the
   description. Often the name of a table is itself read from a table, so
   without these rows the program does not get any further.
3. In the picture, mark what was found this way, with the input which led to
   it. It only holds for that input: another one can take another branch. The
   results of several inputs can be put together, but are still not all there
   can be.

## Versions of dialects

How it works and the sources are in [dialect-versions.md](dialect-versions.md).
Open:

1. Micro Focus: the words which came with levels 13, 14 and 17 to 21. They are in
   the documentation of Visual COBOL, which has to be read with a browser.
2. NetCOBOL: reserved words after V10.2, and what V13 added. Needs a later
   COBOL文法書.
3. ISO 2023: reserved words, and checking the marks; needs the standard.
4. Words such as `FORMAT`, `COLUMNS` and `SCREEN` are not parsed as names of data
   items, although IBM does not reserve them. The same for `DEFAULT`, which it only
   reserves since 6.1.
5. Not checked for the standards: `OCCURS` at level 01, and debugging lines, which
   2014 may have removed.
6. A warning about a reserved word with digits shows only its first token, such as
   `POINTER-` for `POINTER-32`.
7. 21 of the 510 files of the NIST suite are not parsed completely. Look into why.
8. Run the NIST suite again with `--strict --dialect MF:12`: nothing should be left.
9. ILE, ACUCOBOL-GT, RM/COBOL, COBOL2002, NonStop and GnuCOBOL have no versions yet.
