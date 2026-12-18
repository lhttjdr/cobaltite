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

- A1. A first line with a tab is refused (`program_area.rs`). Better: honour `SOURCETABSTOP` (see the directives).
  Second check (2026-12-19): the manuals are silent, so the refusal stays. A control character below the space in
  column 1 makes a comment line (HRLHLHINTR01U905, with MFCOMMENT), and a tab is X'09'. SOURCETABSTOP
  (HRCDRHCDIRCE, the same text in Visual COBOL and Enterprise Developer 5.0 to 12.0, Japanese and English) only
  says that tabs go to their stops, and NO-SOURCETABSTOP that a tab stays one character. No page says whether the
  tabs are expanded before column 1 is looked at. Checked as well: Fixed Format and Free Format
  (HRLHLHINTR01U904, U008), SOURCEFORMAT (HRCDRHCDIR63), MFCOMMENT, the compatibility guides of Server Express
  4.0 SP2 (cgrmsc: "change any tab characters to spaces before submitting"; cgdgsc) and of COBOL for UNIX 5.0,
  and Object COBOL 4.1, Net Express 3.0 to 5.1 and Server Express, where TAB is only a reserved word. Tabs in
  other columns already follow SOURCETABSTOP.
- A2. `--encoding` for the CLI, so that literals which are not ASCII are encoded by it, not guessed.
- A3. `PIC N` as Shift_JIS DBCS under MF with `--encoding Shift_JIS`: padding and filling with the full-width space
  X'8140', comparison padded with it, `N'...'` and `G'...'` literals, `VALUE N'...'`, and MOVE between alphanumeric
  and DBCS by bytes. Their assumptions, not from a manual: X'8140' as the DBCS space of MF, and the bytewise MOVE.
  Still refused there: ACCEPT into `PIC N`, class conditions of `PIC N`, sorting by `PIC N`, and a comparison of DBCS
  with other classes (8 programs).
  Second check (2026-12-19), against the LRM of Enterprise Developer 2.1 (en) and 11.0 (ja) and the directives of
  Visual COBOL 11.0 (ja). The bytewise MOVE holds only without NCHAR. Two chapters apply, chosen by directives:
  - NCHAR or JAPANESE (HRCDRHCDIR4J, HRCDRHCDIR8V; default NONCHAR; NCHAR and DBCS exclude each other) turns on
    the chapter "Micro Focus Extensions for Double-Byte Character Support" (HRLHLHEDBC01). There `PIC N` is class
    NCHAR (HRLHLHEDBC0O). MOVE from alphanumeric to NCHAR converts each single-byte character into the matching
    double-byte one and keeps double-byte characters (HRLHLHEDBC0Y, G1). No page gives the table, and the
    directive page adds that with NCHAR"2" each X'20' becomes one DBCS space, with NCHAR"1" each X'2020'. MOVE
    from NCHAR to alphanumeric is bytewise, padded with SBCS spaces (G2). The DBCS space is X'8140' in Shift JIS
    and X'A1A1' in EUC (insertion character B, HRLHLHEDBC0N). NCHAR"2" sets DBSPACE.
  - DBCS (HRCDRHCDIR2I; DBCS"3" allows `PIC N`, `PIC G` and N literals; default DBCS"3" on Windows, NODBCS
    on UNIX) gives the chapter "Double-Byte Character Set Support" (HRLHLHDBCS01). There `PIC N` is class DBCS,
    with DISPLAY-1 optional (HRLHLHDBCS0T, HRLHLHDBCS0W). NSYMBOL"DBCS", the default, also makes `PIC N` without
    USAGE DISPLAY-1, while NSYMBOL"NATIONAL" makes it national (HRCDRHCDIR8A). As an MF extension, DBCS,
    alphanumeric and alphabetic items mix in MOVE with no conversion, padded with DBCS spaces (HRLHLHDBCS16). The
    DBCS space is "the one the system provides" with DBSPACE (the default from MF"8" on) and X'2020' with
    NODBSPACE (HRCDRHCDIR2J). So X'8140' holds for Shift JIS, from HRLHLHEDBC0N.
  - Comparisons: in both chapters, binary by the bit patterns, PROGRAM COLLATING SEQUENCE ignored, and the shorter
    operand padded with DBCS spaces (HRLHLHEDBC0T, HRLHLHDBCS0ZU902). The DBCS chapter requires each operand to be
    a group or of class DBCS, with no MF relaxation (11.0 too), so DBCS against an elementary alphanumeric item is
    not allowed there. The NCHAR page leaves that sentence out but says nothing else about other classes:
    silent, and the refusal holds.
  - SORT and MERGE keys are compared by the rules of relation conditions (HRLHLHPDFC04), so a `PIC N` key is
    defined: bytes in binary order. The refusal (`sorting.rs`, "a key cannot have DBCS characters") is not
    required by the manual, once the items themselves are supported.
  - Class conditions: under NCHAR only JAPANESE, true for double-byte Japanese or half-width katakana
    (HRLHLHEDBC0U; 2.1 adds all spaces). Under DBCS: DBCS, KANJI and JAPANESE. With CHARSET"ASCII", DBCS and KANJI
    "use an OS call" (HRLHLHDBCS0ZU903, 11.0; in 2.1 "not supported"), and with NSYMBOL"NATIONAL" they are an
    error. Which characters are valid is the OS's, so the refusal holds.
  - ACCEPT (Format 1): under NCHAR, single-byte characters are not converted (HRLHLHEDBC0V); under DBCS, DBCS data
    can be entered only into a DBCS item (HRLHLHDBCS11). Neither page says how a short line is padded, so the
    refusal holds.
  - Cobaltite now refuses all of these for MF, whatever the directives: `PIC N`, `PIC G`, DISPLAY-1, NCHAR and
    JAPANESE (`national.rs` `needs_national`, `lower.rs`), and N and G literals. The reason given in
    compatibility.md ("National and DBCS items of Micro Focus": the manuals "do not tell how they are ... compared or
    converted from other classes") is out of date. What is really missing is the code page (that of the locale,
    unless `--encoding` gives it), the NCHAR conversion table, and the directives the programs were compiled with.
    Under DBCS without NCHAR, with Shift JIS given, MOVE, comparison and SORT are defined by the pages above.
- A4. `EXEC ORACLE OPTION (PREFETCH=n)` ignored instead of refused: Pro*COBOL 5.4.9 and 5.5.3 say PREFETCH only
  saves round trips (0 to 9999, default 1). Check whether a FETCH error can come at another time with it.
- A5. `ASSIGN TO EXTERNAL name`: how the name maps to the environment (`DD_name`, `dd_name`); the LRM only says
  "for possible further mapping". They have no run script yet; unverified.
  Holds, and Cobaltite differs (check of 2026-12-19, no code changed):
  - What MF does. Server Express 4.0 SP2 mgfile.htm ("Filename Mapping", Example 1, ASSIGN TO EXTERNAL
    DATFILE1) looks up `dd_DATFILE1`, then `DD_DATFILE1`, then `DATFILE1`. If none is set, the name itself is used.
    The bare name is looked up only for EXTERNAL or a name starting with `$` (Method 1; Example 2, dynamic: only
    `dd_`/`DD_`). Only the first element is mapped: the text before the first `/` (`\` on Windows), after
    dropping a leading `$`. Its value replaces that element and the rest is kept (SX 2.0 fhname.htm 3.3, steps
    1 to 3; NX 3.1 fhname.htm 3.3 the same with `\`). A `$` name that has a slash but no mapping loses `$first/`
    (SX 2.0 3.3 step 3); OC 4.1 gave "file not found" instead (fhname.htm 2.3.5). Of an external-file-reference
    with hyphens, only the part after the last hyphen counts (SX 2.0 3.2.3; VC 11.0 ja HRLHLHPDF209; VC 8.0 ja
    BKFHFHNAMES006). Also in the manuals:
    - `.` written as `_` in the variable name (OC 4.1 2.3);
    - `;` lists of paths (2.3.1);
    - pipes `<`, `>`, `|` (2.3.6);
    - COBDATA (2.3.7; VC 4.0 ja HRENRHENVV01);
    - Mfextmap, which is Windows only (OC 4.1 2.2.3.2; NX 3.1 3.5).
    The 11.0 page "Filename Mapping" (VC 11.0 en xyn1742952235418, ED 11.0 ja BKFHFHNAMEU002) is in the TOC but
    not downloaded.
  - What Cobaltite does (`assigned_path`, cobaltite-runtime/src/files.rs:1359-1387): it looks up `DD_<whole
    name>`, then `<whole name>`, for every kind of assignment. It never looks up `dd_`, which on UNIX misses a
    user's `dd_X` (outside.rs folds case only on Windows). It does not map a name with `/` or `\` at all, has no
    first-element mapping and no `$` handling. The test `variables_hold_paths_for_micro_focus` (cobaltite-interp/
    tests/micro_focus.rs:2722) maps a static literal by the bare variable, which SX 4.0 SP2 Method 1 does not do.
    `SELECT ... ASSIGN TO EXTERNAL name` (and `DYNAMIC`) is refused as not supported when the program is lowered
    (cobaltite-ir/src/files.rs:502-503); only `$SET ASSIGN"EXTERNAL"` works, with the after-last-hyphen name.
- A6. `PROCESS SECTION.` (a section named PROCESS) taken for the `CBL`/`PROCESS` card of IBM. In MF it is a name.
  Holds: `def process` in Directives.kg is not restricted to IBM, and its own TODO says it is easily mistaken.

Gaps they found (B):

- B1. SQLERRMC stays blank for "no data found" with `[database]` and with answers: Pro*COBOL MODE=ORACLE gives
  `ORA-01403: no data found`, which programs copy into error logs. `sql/lob.rs` already sets it; the other
  `not_found` endings (`sql.rs`, `sql/variables.rs`) build an Ending without a message. Also SQLERRML.
  Holds: the guide (12.2, error handling, SQLERRMC) says it has the text of the code in SQLCODE; `tell` in
  sql.rs writes `ending.message`, which these endings leave empty. The text itself is from the Error Messages manual.
- B2. A NUMBER into a `PIC X` host variable (`SELECT COUNT(1) INTO :X5`) is refused at run time. The Pro*COBOL 12.2
  guide ("Datatypes and host variables") converts NUMBER to a character string by the host variable's length,
  left-justified and padded, scientific notation when too short (123456789 into length 6 gives 1.2E08), an
  error when shorter still. Also: a NUMBER with more digits or an exponent than Decimal takes is refused (`oracle.rs`).
  Holds: the 12.2 guide (ja), datatypes-and-host-variables, has this text and the 1.2E08 example.
- B3. A NULL into a host variable without an indicator (ORA-01405) is refused when the program uses SQLERRM, as its
  text is not in the manual. They recall `ORA-01405: fetched column value is NULL` from the Oracle Database Error
  Messages, unverified; SQLERRD(3) then is not known either (see #37). The guide names ORA-01405 (UNSAFE_NULL,
  error handling) but not its text: the Oracle Database Error Messages manual is to be downloaded first.
- B4. Six programs refused by the front end, which the vendor's compiler accepts:
  a numeric DISPLAY item as the target of STRING; `h'8AE9'` in VALUE of a COMP-5 item; `(A OF REC) NOT = (B OF X)`
  with alphanumeric items in parentheses; `VALUES (:N1, :N2, ...)` with names defined in three records (how
  Pro*COBOL resolves unqualified host names); NUL followed by X'1A' (Ctrl-Z) at the end of the source.
  Check of 2026-12-19, in all versions under reference/micro-focus:
  - STRING into a numeric DISPLAY item: does not hold by the manuals. Every version says identifier-3 "must
    represent an elementary alphanumeric data item without editing symbols or the JUSTIFIED clause", with no
    icon. Where it is: LEVEL II COBOL Feb 1984 p. 3-97 and May 1985 p. 3-113 (as identifier-7); lrpdfc.htm of
    OC 4.1, NX 3.0 to 4.0 and SX 1.0 to 2.2; lhpdfc07.htm of NX 5.0, SX 4.0 SP1 and 5.0; HRLHLHPDFC07 of ED 2.1 en
    and of ED/VC 3.0 to 11.0 ja; VC 11.0 en 5Zs5YF7AJpmroA3MZnRVTg and VC 12.0 en hTLo1dF188xJCHq_aJW34Q.
    The only icons on the receiving item are [ANS85] for no reference modification, [MF][OS390] for reference
    modification, and [MF][ENT] in VC 11/12 en for NATIONAL or UTF-8 when all three match. No icon allows a
    numeric item, and no directive page covers this. The vendor's compiler accepting it is not in the manuals,
    so it stays refused.
  - `(A OF REC) NOT = (B OF X)` with alphanumeric items: does not hold. Relation Condition (HRLHLHPDF60A, from
    ED 2.1; lrpdf6.htm and lhpdf60a.htm before it, from OC 4.1) allows "A nonnumeric literal can be enclosed in
    parentheses" only under [OSVS][VSC2], never [MF]; the same page marks "THEN may be used instead of THAN"
    [MF][OSVS]. An identifier in parentheses is an arithmetic expression, whose identifiers "must represent
    either numeric elementary items or numeric literals" (HRLHLPDF603). Separators (HRLHLHCLANU904) allow
    parentheses only around subscripts, function arguments, reference modifiers, arithmetic expressions and
    conditions. LEVEL II COBOL (Feb 1984 pp. 3-37, 3-39) has no rule for literals in parentheses. So no version
    allows an alphanumeric identifier in parentheses, and it stays refused.
  - NUL then X'1A' at the end of the source: a defect by the manuals (to be fixed after review; nothing changed
    yet). EOF-1A (VC 11.0 ja GUID-F58A04C3, in the TOCs from ED/VC 5.0 ja to 12.0 en; the pages of ED 2.x to 4.0
    and VC 3.0/4.0 hold no directives, so "from ED 2.3" cannot be checked here): 0x1A in the source is the end of
    the file, by default EOF-1A on Windows and NOEOF-1A on UNIX. NULL-ESCAPE (GUID-4B78F3D5) applies to source
    files: 0x00 escapes another character which cannot be printed. It replaces COBSW=-N, the N switch of line
    sequential files (OC 4.1 fhmisc.htm 12.2.3). For those files OC 4.1 fhfile.htm 30.2.1.1 says x"1A" is "an
    unconditional file terminator (except when preceded by a null character)". The manuals do not mention a NUL
    at the end of a line, or NUL and X'1A' together in source; by that rule a NUL before X'1A' escapes it.
    Cobaltite instead cuts the final X'1A' in `read_source_file` (cobaltite-core/src/util.rs, `end_of_text`)
    before NULL-ESCAPE (cobaltite-cobol/src/sources/source_characters.rs:107-140), whatever EOF-1A is. That
    leaves a lone NUL, which is refused as "a NUL character before the end of a line" when executing. Fix to
    look at: keep an X'1A' that follows a NUL, so that NUL and X'1A' are one escaped character. Separately, MF
    starts with NOEOF-1A on every platform (cobaltite-grammars/src/dialects.rs:825-835), not EOF-1A on Windows.
- B5. Lower priority: `WHENEVER SQLERROR DO PERFORM SEC-X` with SEC-X not defined stops the run (an option to warn);
  an environment variable missing from the input description stops the run, and that `NAME = false` writes "not
  set" is hard to find (a line in input.md).

From a comparison with their own tools (C), to look at:

- C1. Oracle: DELETE with a table alias (`DELETE FROM T T1 WHERE T1.C = :X`), which `deleteStatement` lacks
  (UPDATE has it); optimizer hints `/*+ ... */` after SELECT, INSERT, UPDATE and DELETE (9 programs), also in
  subqueries; host variables without a colon (`INTO CNT-01`, 5 programs), which may depend on MODE or other options.
  Alias and hints hold: the 12.2 guide has `alias` for DELETE ("used in DELETE for correlated queries") and
  hints in comments for SELECT and DELETE (C.5.1). The missing colon does not: SQL statements need the colon
  before a host variable (12.2, embedded SQL); keep refusing unless an older guide (1.8) says otherwise.
- C2. MF `REPLACING` with pseudo-text `==(AX1090)==` and words like `DZACAG1-YMOTO-PGM` split as MF does.
- C3. The search order of copybooks for `EXEC SQL INCLUDE` (their tool: the own include folders up three parents,
  then all copybook folders): whether ours is the same is not checked.
- C4. CLI output of a whole repository as CSV (calls, call graph, externals, missing copybooks, copybook uses and
  reverse), an incremental index by content hash, and queries (callers, callees, path, table, copy).
- C5. Candidates for the target of a dynamic CALL (VALUE, MOVE literal TO, MOVE item TO item) and a list of
  those not resolved.
- C6. Speed: parsing one file took 3 to 17 s, a 443 KB file over 120 s (see "Speed of parsing").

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

The cells of Pro*COBOL in the version table of compatibility.md which are not ✔:

35. Strict mode by version (◐, note ¹⁵), what is left: the syntax of SQL99 other than joins, which the
    11.1 guide leaves to "all SQL99 features that are supported by Oracle database" (2-8), and
    COMMON_PARSER=YES, which it needs from 11.1 on (14-13), as strict mode does not see the options of
    Pro\*COBOL; and the rest of the SQL of the database itself (the column types of `DECLARE TABLE` are
    checked, note 18), as the datetime literals of 9.0 (A-2 of its guide: OCIInterval and OCIDateTime, no
    syntax of Pro\*COBOL) and the JSON of 26 (4.1.3: it "cannot" be used "directly", only as text or a
    CLOB). The length of names is not checked for a name in
    double quotes in the list of a SELECT, which the grammar does not take as a name.
36. Reserved words (◐, note ¹⁶), what is left: SQLCHECK=NONE, with
    which 1.8 and 8.0.5 take them (7-35 of 8.0.5), as strict mode does not see the options; and the end
    of the list of PL/SQL 9.0.1 (appendix F of its User's Guide and Reference, A89856-01), which stops
    after TYPE in its HTML, its PDF and the copy of the Wayback Machine.
37. Running (◐, note ¹⁷): PL/SQL runs by its answer only. Three statements stay refused,
    as no manual says what they do (input.md#statements-of-procobol-which-are-refused): `WHENEVER ... DO
    CALL` of a name without quotes (checked: the Programmer's Guides of 8.1.5 to 26, the Release Notes of
    12.1 to 23, the Getting Started guides, the Pro*COBOL 1.8 Supplement, the Precompilers 1.8 Programmer's
    Guide); tables of host variables in `RETURNING ... INTO` (the guides of 8.1.5 to 26, the SQL Language
    Reference of 19, 23 and 26); a subquery as the table of INSERT, UPDATE and DELETE beyond one table,
    names of columns and WHERE (the SQL Language Reference 23, CREATE VIEW: it depends on the keys of the
    database).
    With a database (decided 2026-12-18; [input.md](input.md#a-database-for-procobol)): the statements it still refuses;
    then Java with JDBC; then, as the second step, an interpreter of PL/SQL of our own by the PL/SQL Language Reference of
    each version, which gives its SQL to the same `Database` and is checked against Oracle Database Free (a
    difference is its defect, settled by the manual page). IvorySQL PL/iSQL and orafce only for its structure, not as
    evidence of what PL/SQL does.

38. PL/SQL blocks by version: the grammar follows the diagrams of chapter 14 of the PL/SQL Language
    Reference 26 (tests/plsql.rs), but strict mode does not yet report, with `--sql oracle:V`, what each
    release added (iterators of 21, SQL_MACRO, ACCESSIBLE BY, ...). Left: compare the diagram texts of
    9.2, 10.1, 11.1, 11.2, 12.1, 12.2, 18, 19, 21 and 26 (img_text on docs.oracle.com; 10.2 not found yet)
    and the User's Guides of 8.0.5 to 9.0 (PDFs in reference/oracle), then add `later_plsql` next to
    `later_sql` in crates/cobaltite-grammars/src/pro_cobol.rs, each with a test naming its page.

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

## Calls

- Hitachi: `COBOL2002 言語 標準仕様編` 10.8.4 `CALL` is not among the manuals here. Looked up were 16.3.2
  of `COBOL2002 言語 拡張仕様編`, in the four editions which are here and in the page of the 2017 edition in
  HTML, and 17.1.3 of `COBOL2002 ユーザーズガイド` in HTML: a constant is only in the `BY VALUE` phrase; a
  numeric one has 9 digits at most and no decimal point, and is passed as 4 bytes in binary.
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

- Strict mode (◐ before 3.0 and for 12.0, note ⁴): the diagrams of 3.0 to 11.0 check each level; before 3.0
  Language References are missing, and 12.0 has release notes only. Search the other manuals for them.
- Syntax of Object COBOL 4.1 and before (◐ "in part", note ³): Language References which are missing.
- Syntax diagrams of 12.0, which `MF` is now: its English Language Reference (`reference/micro-focus/visual-cobol-12.0-en`)
  has 571 diagram images, embedded with their file names and a `data-hash`. About 41 have names which 11.0 does not have,
  some of them new syntax: SET formats 24 and 25, the control literal, concat-expression-2, ENTRY format 2, method
  definition format 2, qualification format 6, group usage, phrases of JSON PARSE. The Japanese images of 11.0 differ in
  bytes from all of them, so the English Language Reference of 11.0 of the same site (docs.rocketsoftware.com, map
  `OVpiPhSQG8bK1nXYQiBpzg`, 939 topics, 2026-12-18) is in `reference/micro-focus/visual-cobol-11.0-en`, with
  `toc-language-reference.tsv`; README and SHA256SUMS are still to be updated. Compare the `data-hash` of each image
  of 12.0 with that of 11.0; then put 12.0 in the versions of the book, write the specs of the new and changed
  diagrams, make the counts of the test say so, and give 12.0 its Strict cell (note ⁴, which still says that 12.0
  has release notes only).
- OpenESQL (Visual COBOL 11.0, the table of precompilers of compatibility.md): Strict mode and Reserved words are ✘.
  Done: with `--strict` and `--sql openesql` its keywords (HRDBRHESQL14: 130 of OpenESQL, 239 of ODBC; BKDBDBESQLS010)
  are reported as names of cursors, of statements of PREPARE and EXECUTE, and of database objects, not as host
  variables (`crates/cobaltite-grammars/src/open_esql.rs`, test `reserved_words_of_open_esql`). Open:
  - The name of DESCRIBE s INTO, a token of `describeStatement` (the private rule cobolWord), is not reported yet.
  - Strict mode: report what the grammar takes in the statements which OpenESQL processes itself beyond the formats
    of their pages (COBES0105), as FETCH with SENSITIVE, ABSOLUTE, RELATIVE, ROWSET or FROM, and DECLARE CURSOR with
    ASENSITIVE, NO SCROLL or WITH RETURN (HRDBRHESQL0I, HRDBRHESQL08); the syntax of each page is to be compared with
    SQL.kg, statement by statement. Other SQL is not checked: it goes to the ODBC driver (HRDBRHESQL0K,
    HRDBRHESQL11), and only SQL(CHECK) sends it to the database when compiling (HRDBRHSQLO09; NOCHECK is the default).
  - Then the docs (compatibility.md, note ¹⁹, en, zh, ja) and the two cells.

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
   [compatibility.md](compatibility.md)). Open: the functions of Micro Focus levels 13 to 15 (Net Express 5.1 WS2 to 6.0 SP1, Visual COBOL R1), taken to be the 56 of levels 12 and 16, with those which came later refused as not known, as their books are not here (searched 2026-12-18: Net Express 6.0 here has only lhpdf790.htm, microfocus.com gives 404 for nx60, nx60sp1, nx51ws02 and nx51ws05, and the Wayback Machine was offline: try its CDX for `supportline.microfocus.com/documentation/books/nx60/lhpdf7*` and `nx51ws02`); the standard functions of Hitachi COBOL2002, in "COBOL2002 言語 標準仕様編", which is only on CD-ROM (all seven Hitachi manuals here searched again on 2026-12-18, the older editions of 拡張仕様編 among them: no other name); those of ISO/IEC 1989:2023, of which only the contents are here; COBOL 1985 with its amendment, 2002 and 2014 by the published standards, as only drafts are here (FCD 2001, CD 1.2 of 2009; a refusal names the draft).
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
