# Search records: Pro*COBOL, OpenESQL, COBSQL and T-SQL

English · [简体中文](../zh/evidence/sql.md) · [日本語](../ja/evidence/sql.md)

Part of [Search records](README.md). Related: [all docs](../README.md)

<a id="mf-cobsql"></a>

## Micro Focus: COBSQL, the precompilers which the compiler runs

The manuals tell what `PREPROCESS(cobsql)` does with Pro\*COBOL; a few points they leave open. Searched on 2026-12-21 and 2026-12-22. Conclusion: [compatibility.md](../dialects/compatibility/README.md#cobsql-of-micro-focus).

Where:

- `reference/micro-focus/`: COBSQL pages are in all versions of Visual COBOL and Enterprise Developer (3.0 to 12.0, in Japanese and in English), Enterprise Developer 2.1 to 2.3 in Japanese, Net Express 3.0 to 5.1, Server Express 2.0 to 5.1 and Object COBOL 4.1. The English pages of the reference node (PREPROCESS(cobsql), the COBSQL options, the CSQL messages) were there already.
- The whole COBSQL chapter in one page (`BKDBDBCSQL`) only in the Japanese Enterprise Developer 2.1 to 2.3. From 3.0 on, the chapter is split into pages, and these were not downloaded.
- docs-be.rocketsoftware.com, bundle `visualcobolvs_ug_120` (Visual COBOL 12.0 for Visual Studio): 13 pages of the chapter fetched through `/api/bundle/<bundle>/page/<page>` on 2026-12-22 and saved in `reference/micro-focus/visual-cobol-12.0-en/` (`sources.tsv`). The pages: COBSQL (Known Issues), COBSQL, Setting the COBSQL Preprocessor and Compiler Directive Options, Building COBSQL Applications, Troubleshooting, Using the CP Preprocessor, Oracle Considerations, Migration and Development, Oracle 8 and Rocket COBOL, Database Access Preprocessors, Migrating Pro\*COBOL Applications to OpenESQL with ADO.NET, and the two SQLCA pages for COBSQL.
- Oracle: Pro\*COBOL Developer's Guide 26ai (G44201-03, appendix F.1.4, "The COBSQL Command"), Pro\*COBOL Getting Started, Releases 9.2 and 1.8.77 for Windows (A96113-04, 2-3 and 2-4), Programmer's Guide 10.2 (3-12) and 26ai (3.5, a failed program's transaction is rolled back).
- History: Object COBOL 4.1 (1996, `fhorac.htm`, "Interface to Oracle DBMS") already points to COBSQL. Server Express 2.0 has COBSQLTYPE ORACLE, SYBASE and INFORMIX-NEW, and Server Express 4.0 SP2 adds ORACLE8.
- GnuCOBOL (cobc 3.2, measured 2026-12-22): `$SET X=1` and `$SET CSQLT=ORA NOSEG` fail with "syntax error, unexpected =" under `-std=default` and `-std=mf`, and nothing is compiled. So `NAME=value` in a `$SET` is refused for GnuCOBOL too.

What they leave open:

- Whether a `$SET` may have the `==` of the UNIX examples (`cob -C "p(cobsql) csqlt==ora …"`). The pages show `==` only in `cob` command lines. Refused for now.
- The order of Pro\*COBOL options of a `$SET` against those of the command line and of `pcbcfg.cfg`: no page compares them.
- Whether the default conversion of COMP to COMP-5 depends on the Pro\*COBOL option COMP5. The page of MAKESYN does not say; that of KEEPCOMP names `COMP5=yes`; the CP page says that with `comp5=yes` MAKESYN converts the SQLCA. It also depends on DECLARE_SECTION and MODE=ANSI, which limit the conversion to the Declare Section (wsr1742952511382), and with `comp5=yes` BINARY items are converted too (znh1742952511316). Oracle's guide says that with COBSQL MAKESYN "is provided automatically" (Pro\*COBOL 26ai, F.1), against the default of neither MAKESYN nor NOMAKESYN on the page of MAKESYN (fcx1742952535182). COMP5 itself: [below](#procobol-comp5-format).
- Nested programs: the Known Issues page refuses them, but Migration and Development, of the same version, tells how to move them to Pro\*COBOL 8.
- What the Micro Focus run time does at an abnormal end without CSTOP: not stated (searched: the page of CSTOP, kzt1742952534548, the same in Visual COBOL 11.0 and 12.0 and Enterprise Developer 11.0 and 12.0; those of CSTART, ozg1742952534466, and Building COBSQL Applications, zir1742952510930). It does not matter here: Oracle rolls back what a program that "terminates unusually" did not commit (Pro\*COBOL Developer's Guide 26, 3.5, 3.6, 3.9), and every way of running a program here ends so, with CSTOP and without. So CSTOP is taken on Windows and changes nothing there (test `cstop_abnormal_end_rolls_back_kzt1742952534548`, [compatibility](../dialects/compatibility/README.md#cobsql-of-micro-focus)). The Comments section of the CSTOP page says "This directive is not available on UNIX" and does not tell what COBSQL does with it there, so it is refused on UNIX, and where the rules do not tell the platform.
- CSTART (ozg1742952534466) has the same Comments, "This directive is not available on UNIX", in Visual COBOL 11.0 and 12.0 and Enterprise Developer 11.0 and 12.0, so it is refused on UNIX and without a platform as CSTOP is. The pages of the other COBSQL options (vso1742952352784 and each option's page, the same four editions; SQLBGP only in Enterprise Developer) say nothing of UNIX.
- What "Constants in a Value clause" means among the items that Pro\*COBOL 8 and later reject (Oracle 8 and Rocket COBOL, usv1742952511467, Visual COBOL 12.0): no manual says, after the search of T0448 ([search record](README.md#cobsql-constants-in-a-value-clause-t0448-2026-12-25)). Decision (PM, 2026-12-25): every refusal of that page stays, the level-78 definitions and the names of constants in VALUE clauses included, outside copybooks (test `cobsql_constant_in_value_refused` of cobaltite-interp).
  - Literals and figurative constants are not meant: Oracle's guide initializes host variables with `VALUE "SCOTT"` and `VALUE ZERO` (Pro\*COBOL Programmer's Guide 8.0.5, 3-18 and 2-17).
  - Read with Micro Focus's terms, the item fits level-78 entries ("The VALUE clause defines the value of constants", t62PrCl8FDmbM3_1MLt2iA) and constant-names used for literals (sCuf~87RxfV~V5EqX8y_MQ). No page confirms either reading.
  - Oracle's sample `orathrd2.pco` has a level-78 entry, pointers, EXTERNAL items and a Thread-Local-Storage Section (Pro\*COBOL Programmer's Guide 8.1.6, 12-15; 19 and 26, 12.5, 12-12). It is precompiled by procob directly, while the Micro Focus list is about what passes through COBSQL, so it does not lift the refusals. The user may still decide otherwise.

## Pro*COBOL: the refused statements in the manuals on docs.oracle.com

Checked on 2026-12-21 for the three statements of [input.md](../using/input/sql.md#statements-of-procobol-which-are-refused) which are refused, and for a subquery over more than one table as the table of DML. All are the pages of Oracle on docs.oracle.com, the official manuals; no other site is used.

- **`WHENEVER ... DO CALL` of an unquoted name.**
  - Pro\*COBOL Programmer's Guide 26ai, Error Handling and Diagnostics, WHENEVER Directive: `EXEC SQL WHENEVER <condition> DO CALL <subprogram_name> [USING <param1> ...] END-EXEC`, "The action subprogram name may have to be in double quotes in the DO CALL clause of the WHENEVER directive", example `WHENEVER SQLERROR DO CALL "SQL-ERROR"`. https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/error-handling-and-diagnostics.html
  - Pro\*COBOL Programmer's Guide 26ai, Embedded SQL Statements and Precompiler Directives, WHENEVER, `subprogram_name`: "The subprogram to be executed. It may have to be inside quotes".
  - The same sentence in the guides of 21c, 19c (E96466-02), 12c (https://docs.oracle.com/database/121/LNPCB/pco08err.htm), 11.2 (e10826), 9.2 (A97385_01/a96109.pdf).
  - Pro\*FORTRAN Supplement 21c, Error Handling and Diagnostics, WHENEVER: `EXEC SQL WHENEVER <condition> DO CALL <subroutine_name>`, example `DO CALL INSERR`; the name is a FORTRAN subroutine. https://docs.oracle.com/en/database/oracle/oracle-database/21/zzfor/error-handling-and-diagnostics.html
  - Pro\*C/C++ has no DO CALL (its WHENEVER uses DO with a C function call).
  - None says what a name without quotes is in COBOL.
- **Host tables in `RETURNING ... INTO`.**
  - Pro\*COBOL Programmer's Guide 26ai, Embedded SQL, DML Returning Clause: `{RETURNING | RETURN} {expr [,expr]} INTO {:hv [[INDICATOR]:iv] [, :hv [[INDICATOR]:iv]]}`; "The returning_clause is not allowed with a subquery. It is only allowed after the VALUES clause." No word of host tables or several rows. https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/embedded-SQL.html
  - Pro\*COBOL Programmer's Guide 26ai, Host Tables: "You can use host tables as input variables in the INSERT, UPDATE, and DELETE statements and as output variables in the INTO clause of SELECT and FETCH statements"; "Mixing scalar host variables with host tables in the VALUES, SET, INTO, or WHERE clause is not allowed." No word of RETURNING. https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/host-tables.html
  - Pro\*C/C++ Programmer's Guide 26ai, Host Arrays: the same sentence of INSERT, UPDATE, DELETE and SELECT, FETCH INTO, and of mixing; no word of RETURNING. https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcc/host-arrays.html
  - Pro\*C/C++ Programmer's Guide 26ai, Embedded SQL, DML Returning Clause: "Oracle Dynamic SQL Method 4 does not support the DML returning clause; but ANSI Dynamic SQL Method 4 does. Support for DML statements with a DML returning clause that affects more than a single row is not supported by ANSI DYNAMIC SQL." https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcc/embedded-SQL.html
  - SQL Language Reference 26ai, INSERT, returning_clause: "When operating on multiple rows, a DML statement with the returning_clause stores values from expressions, rowids, and REFs involving the affected rows in bind arrays." https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/INSERT.html (UPDATE and DELETE the same).
  - Oracle Call Interface Programmer's Guide, Binding and Defining in OCI, "Array Interface for DML RETURNING Statements in OCI": an interface of OCI, not of Pro\*COBOL.
  - None tells how host tables are used in `RETURNING ... INTO`.
- **A subquery over more than one table as the table of INSERT, UPDATE and DELETE.**
  - SQL Language Reference 26ai, Using Subqueries: "You may use subqueries in place of tables in this way as well in INSERT, UPDATE, and DELETE statements." https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/Using-Subqueries.html
  - SQL Language Reference 26ai, CREATE VIEW, Notes on Updatable Views (key-preserved tables); DELETE: a DELETE of a join view uses the first key-preserved table, ORA-01752 if none. https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/CREATE-VIEW.html https://docs.oracle.com/en/database/oracle/oracle-database/26/sqlrf/DELETE.html
  - Oracle Database Administrator's Guide 19c, 24.1.5 DML Statements and Join Views (24.1.5.1 rules: one base table, UPDATE rule with ORA-01779 in 24.1.5.3.1, DELETE rule, INSERT rule with ORA-01776 in 24.1.5.3.3; 24.1.5.2 Key-Preserved Tables). https://docs.oracle.com/en/database/oracle/oracle-database/19/admin/managing-views-sequences-and-synonyms.html
  - These rules depend on the keys of the database, so the statement is not refused: its answer or the database decides (crates/cobaltite-ir/src/sql.rs, not_updatable; tests/oracle/subquery.cbl).

<a id="procobol-comp5-format"></a>
## Pro*COBOL: the options COMP5 and FORMAT

Checked on 2026-12-21 and 2026-12-22 for [input.md](../using/input/procobol-options.md#comp5-and-format) (ledger T0069).

- **Local manuals, `reference/oracle/`, searched for COMP5, COMP-5, FORMAT=, TERMINAL, VARIABLE, pcbcfg.**
  - Programmer's Guides 8.0.5, 8.1.5, 8.1.6, 9.0 (A89865-01), 9.2 (A96109-01), 10.1, 10.2, 11.1, 11.2, 12.1, 12.2, 18, 19, 20, 21, 23 and 26 (PDF), and the Japanese HTML of 26: COMP5 is never in a table of options. The guides only have the note on byte-swapped platforms (14-7 of 10.2), "Byte-Order of Binary Data" (A-2 of 10.2; A.1.7 of 26, GUID-1DC74BAF), COMP5 for the SQLDA and for INTEGER buffers on byte-swapped platforms (11-3 and Table 11-2 of 10.2; GUID-BD97527B and GUID-55C667BD of 26), and from 26 on "not supported on SPARC Solaris 64 bit" (GUID-AFBB4EE2) and "not available on SPARC Solaris 64 bit" (GUID-2A80FF01).
  - FORMAT: `{ANSI | TERMINAL}` in 8.0.5 to 10.2; TERMINAL "columns 1 through 6 are omitted, making column 7 the left-most column" in 8.0.5 (3-2), "can begin in column 1 (the left-most column), or column one can be the indicator area" from 8.1.5 on (8.1.5, 2-12; 9.0, 9.2 and 10.2 the same); `{ANSI | TERMINAL | VARIABLE}` from 11.1 on (11.1, 14-17; 26, GUID-B054DAC4); "Flexible B Area Length" from 11.1 on (11.1, 5-16; 26, GUID-B871F7A4).
  - Getting Started for Windows 8.1.6 (A73024-01, 2-3), 9.0.1 (A90168-01, 2-3), 9.2 (A96113-01, 2-3), 10.1 (A96113-03), 10.2 (A96113-04, 2-2) and the Japanese of 10.1 (B13655-01) and 10.2 (E05651-01, `build.htm#sthref64`): the only description of the option, `COMP-5= yes | no` in `pcbcfg.cfg`, with what YES and NO do. 8.1.6 has it for Fujitsu COBOL too ("comp5 must be set to yes").
  - Pro\*COBOL Supplement 1.8 (A42524-1, chapter 1 Coding Area; chapter 4, SQLDA): TERMINAL drops columns 1 to 6; COMP5 for the SQLDA on byte-swapped platforms. Programmer's Guide to the Oracle Precompilers 1.8 (A42525-1, chapter 6): COMP5 "on byte-swapped platforms that use MicroFocus COBOL"; `FORMAT={ANSI|TERMINAL}`.
  - Release Notes 12.1 to 23: "Pro*COBOL no longer creates over 72 columns when a variable is modified by varying with comp5=yes (14708769)" (12.2 and 23, fixed bugs). README of 11.1 (Japanese, E05740-04), fixed bugs: 453141, comp5=yes did not change COMP-4 into COMP-5 (so COMP-4 is converted too); 470161, COMP5 was generated instead of COMP-5 on some platforms; 707568, a line starting in column 1 with FORMAT=TERMINAL gave a precompiler error; 804021, with format=terminal the generated sql-runtime-vars were put in column 7, not 0. None tells which items are converted.
  - IRECLEN, 2026-12-22: `IRECLEN=integer`, default 80, "Cannot be entered inline", "should not exceed the value of ORECLEN", maximum "system-dependent", in every release: Precompilers 1.8 (A42525-1, chapter 6), 8.0.5 (7-25), 9.2 (14-25), 10.2 (14-19), 11.1 (14-20), 26 (14.8.25, GUID-251BA944); ORECLEN default 80 (26, GUID-0CB1B401). No page tells what happens to text after column IRECLEN.
- **Web, 2026-12-22.**
  - Pro\*COBOL Precompiler for Windows NT and Windows 95/98, Getting Started, 8.1.5 (A67993-01), chapter 2, https://docs.oracle.com/cd/A69464_01/nt_815/server.815/a67993/Output/ch2.htm: the same table for Fujitsu and Micro Focus; the configuration file of 8.1.5 "has the following option: comp5=yes". No default for the option itself.
  - Searches for an Administrator's Reference for Linux and UNIX with COMP5: none found. A search result names My Oracle Support note 412258.1: on Linux x86-64 and Solaris x86-64, 10.2.0.1 to 10.2.0.4, precompiling with COMP5 gives "PCB-S-0001: CMD-LINE: Option does not exist: comp5". The note needs a login and was not read.
  - The mirror of the Getting Started 8.0.4 (a55974) at www.bnl.gov redirects to another host and was not followed: it is not a site of Oracle.
- **Columns 73 to 80 with FORMAT=ANSI, 2026-12-22.** Only 8.0.5 speaks of them: "You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)" (Programmer's Guide 8.0.5, 3-2). The guides 8.1.5, 9.2, 10.2, 11.2, 12.2, 19, 23 and 26 only give area B, columns 12 to 72 (10.2, 2-8; 26, GUID-776F3ADD), and are silent on columns 73 to 80. Cobaltite follows 8.0.5 and ignores them without a remark.
- **Which items are "potential host variables":** each declaration with DECLARE_SECTION=NO, those in a Declare Section with YES.
  - DECLARE_SECTION "specifies whether or not only declarations in a Declare Section are allowed as host variables" (Programmer's Guide 26, 14.8.12, and 2.3.2; 10.2, 14-13 and 2-14).
  - Micro Focus says the same of this conversion (Visual COBOL 12.0, wsr1742952511382), and that it takes BINARY too (znh1742952511316).
  - The SQLCA, ORACA, SQLDA and SQLCODE: the pages do not settle whether YES converts them, with either DECLARE_SECTION. It is the point `UDT053`; with COBSQL the page of CP settles that YES leaves them COMP. Searched for SQLCA, SQLDA, ORACA, COMP5 and `sqlca5`: the Programmer's Guides 10.2 and 26, the Getting Started for Windows 8.1.6 to 10.2, and the COBSQL pages of Net Express 3.0 to 5.1, Enterprise Developer 2.1 to 2.3 Update 1 (Japanese) and Visual COBOL 12.0. Found:
    - for: "All COMP data items (if they are potential host variables)" (Getting Started 10.2, 2-2) and, with DECLARE_SECTION=NO, "all COMP, BINARY or COMP-4 data items" (wsr1742952511382);
    - for: "Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)" (19c, F.1.2, GUID-5EBBE48C);
    - "The SQLCA must be declared outside the Declare Section" (10.2, 8-5; 26, 8.3.2);
    - `sqlca5.cob`, `oraca5.cob` and `sqlda5.cob` are the COMP-5 versions of the files (Getting Started 10.2, Table 1-2; 26, 1.7.1);
    - "For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA" (10.2, 11-3; 26, GUID-55C667BD);
    - "If you are using the comp5=yes Oracle directive, you must set the COBSQL directive MAKESYN to convert the COMP items in the SQLCA to COMP-5" (against: Visual COBOL 12.0, cpe1742952510998; Net Express 3.0 to 5.1, `dbcsql.htm`; Enterprise Developer 2.1 to 2.3 Update 1, `BKDBDBCSQL.html`). CP expands the SQLCA before Pro\*COBOL reads the source.
  - Items in a copybook of COPY are not converted, as "Copy statements are not parsed by Pro*COBOL" (26, 2.2.8, GUID-0499C071).
- **Scaled binary items:** the pages do not agree. "Scaled binary numbers are not supported" as host variables (10.2, note 6 of Table 4-6, 4-13), but wsr1742952511382 converts all items.
- **What none of them says:** what NO does with a COMP-5 host variable, what holds where the option is not given, whether COMP5 can be entered inline, and what happens to text after column IRECLEN.

<a id="procobol-var-length-field-byte-order"></a>

## Pro\*COBOL: the byte order of the length fields of EXEC SQL VAR (T0445, 2026-12-25)

Searched for [sql.md](../using/input/sql.md#exec-sql-var-and-arraylen-of-procobol). The length field of VARCHAR, VARRAW, LONG VARCHAR and LONG VARRAW is in the order of the machine; whether the precompiler converts a COMP item which holds it without COMP5=YES is not told (the point USQ053); how it takes a group of another shape is not told either (the point USQ054).

- **Local manuals, `reference/oracle/`, searched for "Little Endian", "byte-swapped", MAKESYN, COMP-5 and "length field".**
  - Programmer's Guide 19c, F.1.2 (GUID-5EBBE48C): "MERANT Micro Focus COBOL stores binary numbers in Big Endian format. Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)". F.1.1 and F.1.3 (GUID-68A666E6, GUID-33EAECC5) build the programs with `MAKESYN "COMP-5" = "COMP"`. The guides 23 and 26 have the same; so does the Getting Started for Windows 10.2 (2-2, 2-3). The Programmer's Guide 10.2 has no such appendix.
  - 19c, 4.1.2.11 (GUID-98DB158D), 4.1.2.12 (GUID-E2CC1BD7), 4.1.2.19 (GUID-967EC0BE), 4.1.2.22 (GUID-2B8C56B9) and VAR (4-38, 4-39): a length field of 2 or 4 bytes, which the length of VAR does not include; the example of a LONG VARCHAR group with `05 UC-LEN PIC S9(9) COMP`. None gives the byte order of the length field.
  - 19c, 4.1.2.8 INTEGER (GUID-282854D2): "The order of the bytes in a word is platform-dependent."
  - Getting Started for Windows 10.2, 2-2: with `COMP-5=yes` "All COMP data items (if they are potential host variables) are converted to COMP-5"; which items those are is told [above](#procobol-comp5-format).
- **Other shapes of groups (the point USQ054).** The same pages, and 10.2 4-35, describe a VARCHAR group as a length field followed by a text field; none tells how SQLLIB takes a group of one item, of three or more, or with a first item which is not a binary item of the size of the length field.
- **Other platforms.** F.1.2 is in the appendix for Windows (Net Express). Searched the guides 10.2, 19c, 23 and 26 for "Endian", "byte order", Linux and Solaris: only 23, 4.14 "Platform Endianness Support", names Linux and Windows little-endian and Solaris big-endian, and only for PIC N (the option PICN_ENDIAN). That SQLLIB reads the length field in the order of the machine on Linux too is an inference from "machine format".
- **ANSI dynamic SQL and the buffers of `CALL "SQLADR"` (T0500, 2026-12-25).** F.1.2 read whole again, with F.1.1, F.1.3 and F.1.4: it speaks of binary numbers which SQLLIB reads, not of EXEC SQL VAR only, so the length field of the DATA of a `PIC X(n)` of TYPE 9, 15, 94 or 95 is taken in the same order. Searched the guides 10.2 and 19c again for "endian", "byte order" and "length field": they give the length field (10.2, 4-21 and the datatypes of chapter 4, which Table 11-2 on 11-12 refers to, its note 2 "Include the n-byte length field"), not its byte order; only 19c 4.13 "Platform Endianness Support" speaks of byte order, for PIC N. A buffer of `CALL "SQLADR"` which begins with a COMP item has the same open question as EXEC SQL VAR, so it is the point USQ053 too.
- **The indicators of Method 4 (T0632, 2026-12-26).** 10.2, 11-3: "For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA"; the 64-bit figure of 21 has SEL-DI and BND-DI in COMP-5. No page tells what a COMP one gets there, nor whether the precompiler converts it: the same question as for the length field, so the same point, USQ053.
- **What none of them says:** whether the precompiler converts a COMP item which is the length field of a host variable of VAR; how SQLLIB takes a group of another shape.

<a id="openesql-odbc"></a>

## Micro Focus: OpenESQL through ODBC

Searched on 2026-12-22 for [A database through ODBC](../using/input/openesql.md#a-database-through-odbc): how OpenESQL finds the database, the forms of CONNECT, SQLCODE and SQLSTATE of errors of the driver, and the binding of host variables.

- **Found, in `reference/micro-focus/visual-cobol-11.0-ja/`:** CONNECT (HRDBRHESQL07), SQL/COBOL データ型マッピング (HRDBRHESQL13), the SQLCA (HRDBRHESQL15), SQLSTATE 値 (HRDBRHESQL16), SQLCODE 値 (HRDBRHESQL17), DB, DBMAN, TARGETDB, ALLOWNULLCHAR, AUTOFETCH (HRDBRHSQLO0G, 0H, 12, 04, 07), WHERECURRENT (GUID-DC52546D), DBMAN ユース ケース (GUID-0CF47CF6), COBES0201 and COBES0208.
- **Fetched on 2026-12-22 into `visual-cobol-11.0-ja/`**, from `https://www.amc.rocketsoftware.co.jp/manuals/VC110/Eclipse/<page>`: ODBC (GUID-59EAB9A1), ODBC ドライバーとデータ ソース名 (GUID-48A46C68), ODBC での OpenESQL の使用 (GUID-B2350B0D), データベース接続 of OpenESQL (GUID-CFEF4211) and of JDBC (GUID-0FF2CB36), and the two pages of the database file handler (GUID-40748F62, GUID-2B444A32), whose connection strings are for MFDBFH, not for `EXEC SQL`.
- **Fetched into `visual-cobol-12.0-en/`** by `tools/mf-manuals/rocket.js` from the bundle `visualcobolvs_ug_120`: OpenESQL Preprocessor Options (lnp1742952472170), DBMAN Use Case Scenarios (hib1742952472498), Database Connections (nbj1742952474252), the ODBC subtree (ivi1742952477591, with SQL Error Mapping rzl1742952189757), COBOL Program Migration Support (xva1742952473999), Database Management Systems (txg1742951277566), and the pages of datetimes, fixed-length strings, cursors, stored procedures, data type mapping and known issues. CONNECT (bcj1764777205979), TARGETDB (qqt1742952490982) and the data type mappings (uie1742952528511) were there already.
- **Fetched into `vcedmessages-12.0-en/`** from the bundle `vcedmessages_rg_120`, which the page OpenESQL Messages (npf1769159809345) of 12.0 points to: SQLSTATE Values (fne1742952527671) and SQLCODE Values (hqm1742952528237). Ten guessed names of that bundle (`visualcobol_msgs_120` and others) answered 404; its name was in the link of npf1769159809345.
- **Fetched into `enterprise-developer-12.0-en/`** from `enterprisedevelopereclwin_ug_120`: DIALECT of HCOSS (tko1742951800123) and of HCOPG (ogr1742952786371), with the subtrees of HCOSS (fic1742951274375) and HCOPG (yst1742952179873).
- **SQLCODE of an error of the driver.** The SQLSTATE page says -10000 for every class but `01` and `IM` in Server Express 5.1 WP2 (rhesql16), Visual COBOL 11.0 (HRDBRHESQL16) and the messages of 12.0 (fne1742952527671). The SQLCODE page says "database-provided SQLCODE values" from Visual COBOL 8.0 on (HRDBRHESQL17 of 3.0 to 7.0 lists the values without that sentence), but its only value for an error of ODBC is still -10000. No page gives the SQLCODE of class `IM`, nor says that the native error of ODBC goes to SQLCODE.
- **The web** (2026-12-22): a search for the messages reference with "-10000" found the pages above on microfocus.com and docs.rocketsoftware.com, and a thread of the Rocket community, which is no manual.
- **Not found:** a directive or an option which chooses the database; what `CONNECT WITH PROMPT` does without a dialog; what of the diagnostics of ODBC goes to `SQLERRD(1)` and `SQLERRD(2)` ("SQL server error number", "SQL server severity": iaf1742952518103 of 12.0, rhesql15 of Server Express 5.1 WP2); the SQLSTATE of a failed `INIT`; which `SELECT`s OpenESQL recognises with `NOALLOWSERVERSELECT`; OS authentication with databases other than Oracle, Db2 and SQL Server.
- **Conflicts and gaps noted on review (2026-12-22):** `DB` is the ODBC DSN in HRDBRHSQLO0G, but GUID-CFEF4211 has `INIT` name the data source and `DB` the database. The 11.0 page of `WHERECURRENT` has "Windows only" in an HTML comment, not shown; hff1742952527287 of 12.0 has no such note. `DIALECT` is absent from the option list of Visual COBOL 12.0 (iog1742952486558), which is the only ground for "Visual COBOL has no such option". All four were searched again the same day (below).

### Searched again: WITH NO PROMPT, INIT and DB, WHERECURRENT, DIALECT, statement prefixes

Searched on 2026-12-22 (T0131), on the user's request to search unclear points wider, in other versions and languages and on the web.

- **`WITH NO PROMPT`: not described anywhere; `WITH PROMPT` differs by platform.**
  - Local `reference/micro-focus/`: the CONNECT pages of Server Express 2.0, 2.0.11 SP1, 2.2 SP1, 4.0 (`dbembe.htm`) and 5.1 WP2 (`rhesql07.htm`), Visual COBOL and Enterprise Developer 3.0 to 11.0 in English and Japanese (`HRDBRHESQL07`), 12.0 (`bcj1764777205979`). All have `WITH [NO] PROMPT` in the syntax and explain only `WITH PROMPT`. The Japanese pages translate the same sentence.
  - Server Express 2.0 to 4.0 `dbembe.htm`: "The WITH PROMPT option has no effect in a UNIX environment." Server Express 5.1 WP2 dropped the note.
  - `dbesql.htm`, under Oracle OCI: "WITH PROMPT parameter on CONNECT statement (not available on UNIX)" in Net Express 5.0, 5.0 WS3, 5.1 WP1 and 6.0 and Server Express 2.0, 2.0.11 SP1, 2.2 SP1, 4.0 SP2 (also the Japanese `classic/dbesql.htm`), 5.0 and 5.1 WP2. Net Express 4.0 has "WITH PROMPT parameter on CONNECT statement" without the parenthesis (corrected on review, 2026-12-22); Net Express 3.0 and 3.1 have no such list.
  - No local page has `NOPROMPT`, `SQL_DRIVER_` or `SQLDriverConnect`.
  - The search API of docs.rocketsoftware.com (`https://docs-be.rocketsoftware.com/api/search?q=<words>&page=<n>`, found on 2026-12-22; `/api/bundle` and `/api/bundles` answer 404): "CONNECT WITH NO PROMPT OpenESQL", "SQLDriverConnect", "NOPROMPT ODBC connection OpenESQL" found only the CONNECT pages above and pages of the OpenESQL Assistant.
  - The bundle `netexpress_ug_51wrappack1_html` has no `rhesql07.htm` (404).
  - The web (English, Japanese): Microsoft's SQLDriverConnect reference, Db2 CLI and MariaDB Connector/ODBC describe `SQL_DRIVER_NOPROMPT` of ODBC, which is not OpenESQL. A thread of the Rocket community (2012, "sql error 19703 in connect command ...") uses `CONNECT TO :svr USER :usr-pass WITH NO PROMPT` in a sample but explains nothing. microfocus.com `server-express/sx11/books/dbembe.htm` answered 404; its pages of Visual COBOL 4.0 redirect to opentext.com 404.
  - The Wayback Machine (`archive.org/wayback/available`, CDX) answered "Temporarily Offline" on 2026-12-22.
  - Searched again on review (2026-12-22) for whether a form without `WITH PROMPT` prompts, without an answer, so the doc states it as Cobaltite's decision:
    - grep of `reference/micro-focus/` for `NO PROMPT`, `NOPROMPT` and "prompt(ed) for the connection, login, password or user": only `-noprompt` of cbl2xml (Server Express 4.0 SP2 `dixmls.htm`) and an exit prompt of the SQL utilities (Server Express 5.0 `rhsqup0h.htm`).
    - Net Express 3.0 and 3.1 `dbesql.htm`, the sample connect.app: "Four tests which perform connects and disconnects using a variety of syntax options are run. The fifth test displays an SQL Data Sources dialog." The page does not say which syntax each test uses, and the source of the sample is not in `reference/`.
    - The Japanese HRDBRHESQL07 of Visual COBOL 11.0 translates the one sentence on `WITH PROMPT` and says nothing more.
    - The search API: "WITH PROMPT CONNECT" found only rhesql07 of Server Express 5.1 WP2 and CONNECT of Enterprise Developer 10.0 (cne1764778501751); "SQL_DRIVER_COMPLETE", "ODBC driver prompt connection dialog" and "prompt connection details" found pages of other Rocket products (Vertica, Cypress, SB/XA).
    - A web search for `"WITH NO PROMPT" "EXEC SQL CONNECT" OpenESQL` found the CONNECT pages of Visual COBOL 4.0 and Server Express 1.1 and 2.0, and the OpenESQL Assistant page HCOMDBSASSS022 (it generates "a CONNECT statement" from the current data source, without saying which clause; Japanese copy of Enterprise Developer 2.3 in `reference/`). microfocus.com `visual-cobol/vc60/EclWin/HCOMDBSASSS022.html` answered 301.
- **INIT and DB: resolved for the pages of the options.**
  - Net Express 3.0 `dbesql.htm` (Wayback copy of supportline nx30books), 7.4 Database Connections: "the compiler inserts a call at the start of the program to automatically connect the program to the data source specified in the DB option of the SQL Compiler directive using the login information specified in the PASS option."
  - `DB` "The name of the data source to connect to": Net Express 3.0, 3.1, 4.0 and Server Express 2.0 to 4.0 SP2 `dbesql.htm`, Server Express 5.1 WP2 `rhsqlo0g.htm`, Enterprise Developer 2.2 and 2.3 Japanese `HRDBRHSQLO0G`. "An ODBC DSN": VC 11.0 HRDBRHSQLO0G, 12.0 njx1742952484881.
  - `INIT` has no name to give: `INIT[={[PROT|P]}]` (ibk1742952485065 of 12.0, HRDBRHSQLO0P of 8.0); the `INIT` of the Db2 preprocessor (pev1742952501134) and its `DB`, "the name of the database" (vlq1742952498715), are other options.
  - `INIT=S` and `INIT=X`, which the Comments of ibk1742952485065 (also 11.0, HRDBRHSQLO0P of 3.0 to 11.0 in English and Japanese) name, are values of that Db2 `INIT`: `INIT[={[PROT|P] | S | X}]`, shared and exclusive mode (pev1742952501134 of 11.0 and 12.0, Japanese HRDBRHDB2O10 of 3.0, 10.0 and 11.0). The OpenESQL syntax has them in no version: `INIT[={[PROT|P]}]` (ibk1742952485065, HRDBRHSQLO0P), `[NO]INIT` (Server Express 4.0 SP2 `dbesql.htm`, 5.1 WP2 `rhsqlo0p.htm`).
  - The search API found "INIT - to identify the data source name" only on the overview Database Connections: Enterprise Developer 8.0 (GUID-CFEF4211), Visual COBOL 9.0 (bxw1743705254836), Enterprise Developer 10.0 (qek1743377705641) and 12.0 (nbj1742952474252).
- **WHERECURRENT "Windows only": an old note, withdrawn.**
  - GUID-DC52546D in `reference/micro-focus/`: the note is shown in Visual COBOL 4.0 and Enterprise Developer 4.0 (Japanese); inside `<!-- -->` in the Japanese pages of 5.0, 6.0, 7.0, 8.0, 10.0 and 11.0; absent in the Japanese pages of 9.0 and the English pages of 5.0 to 8.0. The search API finds it in Enterprise Developer 8.0, Visual COBOL 9.0 and Enterprise Developer 10.0 and 12.0 without a note.
  - The contents of `visualcoboleclux_ug_120` and `enterprisedevelopereclux_ug_120` (Visual COBOL and Enterprise Developer 12.0 for Eclipse on Linux/UNIX) have `WHERECURRENT` (hff1742952527287). Fetched by `tools/mf-manuals/rocket.js` into `reference/micro-focus/visual-cobol-12.0-eclux-en/`, with CONNECT, DB, INIT and Database Connections of that book.
  - Bundle names tried for the Linux/UNIX books: `visualcoboleclipseunix_ug_{90,100,110,120}`, `visualcobolunix_ug_120`, `enterprisedevelopereclunix_ug_120`, `visualcoboleclipselinux_ug_120`, `enterpriseserverunix_ug_120` answered 404; `visualcoboleclux_ug_120` and `enterprisedevelopereclux_ug_120` answered 200; the search API also shows `visualcoboleclipseux_ug_90`, `_100` and `entdeveclipseux_ug_100`.
- **DIALECT: Enterprise Developer only.**
  - iog1742952486558, the general list of SQL compiler directive options, is the same page in Visual COBOL and Enterprise Developer 11.0 and 12.0 and has no `DIALECT` in either.
  - Enterprise Developer 12.0 has `DIALECT` under "SQL Compiler Directive Options - HCOSS" (rtw1742951807493) and "- HCOPG" (aod1742952786018). The contents of Visual COBOL 12.0 for Visual Studio (`visualcobolvs_ug_120`) and for Eclipse on Linux/UNIX (`visualcoboleclux_ug_120`) have neither; the Linux/UNIX book of Enterprise Developer 12.0 has `DIALECT` (tko1742951800123).
  - rme1742952214503 (Enterprise Developer 12.0, Developer: My Application Uses DB2): "Enterprise Developer also provides tooling that enables you to migrate DB2 to SQL Server." Fetched into `enterprise-developer-12.0-en/`.
  - Enterprise Developer 2.2 Update 1, 2.2 Update 2 and 2.3 (Japanese, GUID-CC2FB14F) have the default `DIALECT=MAINFRAME`; 12.0 has `DIALECT=NONE`.
- **Statement prefixes.**
  - omn1742951800388 (HCOSS): `[NOPLAN]`, `[MAINFRAME]`, `[NODIALECT]`; pul1742952785439 (HCOPG): `[MAINFRAME]`, `[NODIALECT]`.
  - yke1742951800539, Application Progression from DB2 to SQL Server, stage 4, `DIALECT` `NONE`: "Remove all [MAINFRAME] and [NODIALECT] statement prefixes specified for previous stages. These prefixes cause compilation errors when DIALECT is set to NONE. However, you can specify the [NOPLAN] prefix on statements of your choice."
  - No Visual COBOL page has `NOPLAN` (local grep; search API "NOPLAN statement prefix" found only Enterprise Developer 7.0, 10.0 and 12.0).
  - omn1742951800388 and pul1742952785439, Dependencies: "Statement prefixes must be used in conjunction with the DIALECT compiler directive option." omn1742951800388 on `[NOPLAN]`: "not written to a DBRM even if SQL(DBRMLIB) is specified, but instead treats the statement as dynamic SQL at run time"; its Example 1 adds the bind script and the stored procedures of `ACCESS`. No page found says how the results of such a statement differ from those without the prefix (searched on review, 2026-12-22: the pages above, tko1742951800123, yke1742951800539).
  - The `DIALECT` page of HCOPG lists no prefix for `NONE` (ogr1742952786371), and qqt1742952490982 says "When using HCOPG, the TARGETDB directive is mandatory as well as DIALECT=MAINFRAME"; no page says which of the two `DIALECT` pages holds for `NONE` with `TARGETDB` of PostgreSQL.

<a id="procobol-multibyte-columns"></a>

## Pro*COBOL: multibyte characters in the columns, IRECLEN and ORECLEN

Checked on 2026-12-22 for [input.md](../using/input/procobol-options.md#procobol-ireclen) (ledger T0139). No Oracle page says whether Pro\*COBOL counts the columns of an input line (12 to 72, 73 to 80) and IRECLEN in bytes or in characters, and none mentions a tab. Where Oracle does name a unit for Pro\*COBOL lines, it is bytes. From 11.1 on the guide does not support Unicode source; it says nothing on other multibyte sets, but the fixed bugs of the READMEs show Pro\*COBOL used with them (Shift-based sets, half-width kana).

- **What the pages say.**
  - From 11.1 on: "Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code." (Programmer's Guide 11.1, B28428-03, 4-30, "Unicode Support for Pro*COBOL"; the same in 11.2 to 23; 26, 4.10, GUID-E8EED541; Japanese 26: 「Pro*COBOLでは、Unicodeで記述されたソース・コードをサポートしていません」). Not in 8.0.5 to 10.2.
  - Pro\*COBOL 1.7.3/1.6.9, fixed bug 265143: "Pro*Cobol did string continuation based on columns instead of bytes, which caused problems for COBOL compilers that limit the line length to 72 *bytes* not columns." (README of Pro\*COBOL 1.8.27 for 8.0.5; the same in the Japanese README of 10.1, B56292-13). This is about the generated lines: from then on they are cut by bytes.
  - Pro\*COBOL 1.8.27 and 8.0.5, fixed bug 606918 (also in the Japanese README of 10.1): "In a multi-byte environment, the line break could have occurred between bytes of a multi-byte character, causing compile time errors." It keeps a break out of a character, and gives no unit after the fix.
  - Fixed in Pro\*COBOL 8.0.3, bug 495491: "Source lines longer than IRECLEN usually resulted in spurious errors."; in 8.0.4, bug 547565: "Pro*COBOL would hang when IRECLEN was exceeded." (README of Pro\*COBOL 8.0.5). They do not say what a longer line does after the fix.
  - Fixed in 8.1.6, bug 706465 (Japanese README of 10.1): code after column 72 is accepted with the option EOL_PADDING=FALSE, and IRECLEN must then be set larger than the length of such lines. No unit is given.
  - Japanese README of 11.1 (E05740-04, `reference/oracle/pro-cobol-11.1-readme-ja/`), fixed bugs: 652497 (8.1.5), Pro\*COBOL generated wrong code for applications in Shift-based multibyte character sets; 616759 (8.1.5), spurious errors for multibyte characters other than letters and digits in names; 750712 (8.1.5), invalid code for programs with multibyte characters; 1885390 (9.2.0), Pro\*COBOL did not generate the right length for the filler holding an SQL statement with Japanese half-width kana longer than the largest literal. None gives the unit of a column.
  - IRECLEN and ORECLEN: "Specifies the record length of the input file" / "of the output file", no unit, in every release (26, GUID-251BA944 and GUID-0CB1B401; Japanese 「入力ファイルのレコード長を指定します」). "The IRECLEN and ORECLEN parameters do not have maximum values" (Administrator's Reference for Linux and UNIX 19, chapter 6, "Value of IRECLEN and ORECLEN parameters").
  - The coding areas "can be overridden by your compiler's rules", and "The format of input lines is system-dependent. Check your system-specific Oracle manuals, or your COBOL compiler." (26, GUID-776F3ADD and GUID-B054DAC4).
- **Other product, Pro\*C/C++ 9.2 (A97269), COMP_CHARSET:** "It is intended for use by developers working in a multibyte client-side environment (for example, when NLS_LANG is set to a multibyte character set)"; the backslash "in the second byte of a double-byte character" is escaped; "The need for this feature is common when developing in a Shift-JIS environment"; "This option has no effect when NLS_LANG is set to a single-byte character set." The option concerns the generated C code. That an Oracle precompiler reads its source as bytes of the NLS_LANG set is an inference from it, not a sentence of the page. Pro\*COBOL has no such page.
- **Searched without a result.**
  - Programmer's Guides 8.0.5, 8.1.5, 8.1.6, 9.0, 9.2, 10.1, 10.2, 11.1, 11.2, 12.1, 12.2, 18, 19, 20, 21, 23, 26 (PDF in `reference/oracle/`), the Japanese HTML of 11.1 to 26 and the Japanese PDF of 10.1 and 10.2: IRECLEN, ORECLEN, multibyte, multi-byte, NLS, NCHAR, PIC N, DBCS, column, character set, tab. The multibyte pages are about host variables (NLS_LOCAL, PIC N and PIC G, blank padding), not about lines.
  - Pro\*COBOL Supplement 1.8 (A42524-1) and Programmer's Guide to the Oracle Precompilers 1.8 (A42525-1): the same; the 1.8 guide gives CHAR and VARCHAR2 widths "in bytes, not characters", for database columns.
  - Release Notes 12.1 to 23 and Getting Started for Windows 8.1.6 to 10.2 (with the Japanese of 10.1): only `ireclen=132` in the sample batch files.
  - Globalization Support Guide 19, "Programming with Unicode" (https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/programming-with-unicode.html), and `reference/oracle/dl-nls/`: nothing on precompiler sources.
  - Web searches in English and Japanese (Pro\*COBOL IRECLEN multibyte; 全角 72桁 バイト; IRECLEN 漢字 シフトJIS), 2026-12-22: only the pages above, and compiler manuals of other vendors.
  - Pro\*C/C++ 19 guide PDF (https://docs.oracle.com/en/database/oracle/oracle-database/19/lnpcc/pro-c-c-programmers-guide.pdf) and its globalization page: empty answer and 404.
  - English READMEs of 10.1, 10.2 and 11.2 on docs.oracle.com (`readmes.112/e41331`, `readmes.102/b14227`, `readmes.101/b12813`): 404; the Wayback Machine has none of them.
- **Where the pages are.** The README of 1.8.27 and of 8.0.5 is read from a mirror of the Oracle 8.0.5 documentation at Brookhaven (https://www.sdcc.bnl.gov/phobos/Detectors/Computing/Orant/doc/relnote.805/w27.htm and w28.htm); the Japanese README of 10.1 from https://docs.oracle.com/cd/E16338_01/readmes.112/b56292/procobol101_readme.htm and https://docs.oracle.com/cd/F25597_01/document/products/oracle10g/101/generic/B13723-07/ch09.htm; Pro\*C/C++ 9.2 from https://docs.oracle.com/cd/B10500_01/appdev.920/a97269/pc_10opt.htm; the UNIX reference from https://docs.oracle.com/en/database/oracle/oracle-database/19/unxar/using-oracle-precompilers-and-oracle-call-interface.html.
- **What this means for Cobaltite.**
  - A source read as UTF-8 with a character above ASCII is outside what 11.1 to 26 support, whatever the columns say. Counting UTF-8 bytes there rests on no page.
  - A source in Shift_JIS, EUC or another multibyte set (`--encoding`) is refused by no page, and the READMEs show such sets in use (652497, 1885390). The unit that Oracle names for Pro\*COBOL lines is bytes (265143), Pro\*C by inference reads its source as bytes of the NLS_LANG set, and the guide leaves the format of lines to the compiler. For the input columns and IRECLEN this is indirect: no page says it.
  - Tabs: no page of any release.

<a id="procobol-entry-partly-in-copy"></a>

## A host variable whose entry is partly in a copybook of COPY

Question: does Pro\*COBOL take `:P` with `01 P COPY M.` or `01 P PIC X(5) COPY VAL.`, where the copybook has the rest of the entry?

- Result for a definition in the copybook: refused by the page. Files of `COPY` "should not contain definitions of Host variables", as `COPY` is not parsed (9.0 to 26; 26, 2.2.8, GUID-0499C071).
- Result for a definition in the program, with only `VALUE`, the period or nothing in the copybook: no page tells it (`USQ140`).
- What Oracle tells of `COPY` in a declaration:
  - From 8.1.6 on, code in a COBOL declaration which is an extension or has an error is not flagged as a syntax error unless its variable is used as a host variable (Japanese README of 10.1 and 11.1, section 1.1, E05740-04). It does not say that `COPY` is such code.
  - `01 myvar COPY somefile.cpy` gave a false error, corrected in 8.1.6 (616243, same README).
  - "Use of a COPY statement in a declaration resulted in spurious errors being reported" (447329) and "not all forms of the REPLACING clause were allowed" (456419): README of 1.8 to 8.0.5.
  - `COPY` in the `OCCURS` clause of a table, PCB-S-400 (9128157), corrected in 12.1, and `COPY` with an identifier behind it (14113014), corrected in 12.2: release notes of 12.1, 12.2, 18, 19 and 20.
  - PCB-00223, "Undeclared variable", is for a variable which "was not declared" (Error Messages 9.2, p. 43-9), without a word on `COPY`.
- Searched: "COPY" in all Pro\*COBOL guides, Getting Started, supplements, README files and release notes in `reference/oracle`, HTML and PDF, English and Japanese. No example declares a host variable so.
- Micro Focus speaks for "COPY is not read": pointers, level 88 and other items which Pro\*COBOL 8 rejects are to be put "into copybooks which are not opened by Pro\*COBOL. However, this does not work if you use CP which expands copybooks before Pro\*COBOL is invoked" (Net Express 3.1 and 4.0, `dbcsql.htm`; Enterprise Developer 2.1 to 2.3 ja, `BKDBDBCSQL`; Visual COBOL 12.0, usv1742952511467). It tells nothing of an entry which is partly in one. The page `BKDBDBCSQLU002` of Visual COBOL 5.0 and 7.0 on microfocus.com has the same chapter; the site gave no page to `curl` here ("Access Denied"), so the copies in `reference/` are quoted.
- The web, twice on 2026-12-30:
  - in English (two queries), Japanese and Chinese: the guides of Oracle 8.0.4 to 26 (chapters 2 and 4, the appendix on operating systems), the thread "pro cobol use of copybook in fetch command" (22486) of community.rocketsoftware.com, Broadcom 234899 (another product) and pages of IBM (Db2). None tells what the precompiler does with an entry which is partly in a `COPY`;
  - by the HTML page of DuckDuckGo without a browser: Japanese and Chinese gave the README of 11.1, the guides and pages of Db2; three queries in English gave no result to read.
- COMP5=YES for such an entry (`USQ141`): "All COMP data items (if they are potential host variables) are converted to COMP-5" (Getting Started for Windows 10.2, A96113-04, 2-2) against "Oracle converts all COMP, BINARY or COMP-4 data items to COMP-5" (Net Express 3.1 and 4.0, `dbcsql.htm`; Visual COBOL 12.0, wsr1742952511382). They disagree on items which cannot be host variables, and neither tells whether the precompiler changes an entry of which a part is in a `COPY`, or one whose `PICTURE` needs a constant of a copybook.

<a id="copy-in-exec-sql"></a>

## COPY of COBOL inside a block of EXEC SQL, with OpenESQL and Db2

Question: is a `COPY` statement between `EXEC SQL` and `END-EXEC` carried out?

- **Db2: no.** "Use the 'EXEC SQL' and 'END-EXEC' keyword pair to include SQL statements only. COBOL statements, such as COPY or REPLACE, are not allowed" (Db2 12 Application Programming and SQL Guide, SC27-8845-02, p. 289, "Including code"). "If you use the Db2 coprocessor, you can use COBOL COPY" (p. 288) is about declarations of host variables.
- **OpenESQL: no page speaks of it.** A `COPY` statement "can occur in the compilation group anywhere a character-string or a separator can occur" (HRLHLHCOMP02 of Enterprise Developer 2.1), so it is carried out. `EXEC SQL INCLUDE` is "equivalent to the COBOL COPY facility" (HRDBRHESQL0J of Visual COBOL 5.0), which tells nothing of a `COPY` in a statement.
- Searched: "COPY" in the pages `HRDB*` of Visual COBOL and Enterprise Developer in `reference/micro-focus`, in SC27-8845-02 and in the Programming Guides of Enterprise COBOL 4.2 and 6.2. The web, for OpenESQL, in English and Japanese: no page tells whether COPY may stand between EXEC SQL and END-EXEC. Near it: Server Express on its DB2 module ("exec sql include filename end-exec are permitted and are processed in exactly the same way as the statement: copy filename", `sx10/books/dbedb2.htm`), and the guide of COBOL-IT CitOESQL (its preprocessor expands copybooks, or the compiler with `-preprocess` does).

<a id="procobol-areas-tabs-host-whenever"></a>

## Pro*COBOL: area ends in blocks, tabs, COPY and host names, WHENEVER DO PERFORM

Checked on 2026-12-22 (ledger T0189, applied in T0194). In a block of EXEC SQL, area A matters only for where the EXEC keyword starts (PCB-00403). Comment lines and SQL comments do not depend on any area end after column 7. Pro\*COBOL does not parse COPY. A missing DO PERFORM target is reported by the COBOL compiler (COBCH0348). No page tells as a rule how a tab is counted; Oracle's sample LOBDEMO1.PCO has stops every 8 columns ([below](#procobol-tab-in-sql-text)). What Cobaltite does: [input.md](../using/input/procobol-options.md#procobol-block-area-ends).

- **Found.**
  - Pro\*COBOL 26: GUID-776F3ADD, GUID-EA15DD4C, GUID-11119814, GUID-0499C071, GUID-1F3428EE, GUID-3B5CE55B, GUID-97E271FE, GUID-CA276F71 and GUID-0B66770E (`reference/oracle/pro-cobol-26-programmers-guide-ja/`).
  - Pro\*COBOL 19c E96466-02: 2-9/2-10, 2-12, 2-17 to 2-19, 4-18, 8-14 to 8-17, 14-6.
  - Database Error Messages 9.2 A96525-01, pp. 43-9 and 43-19, and 11.2 E17766-03, p. 108-15: PCB-00223, PCB-00224 and PCB-00403. 8.0.5 and 10.2 have them as well.
  - Visual COBOL/ED Messages 12.0, COBCH0348 (ovb1742952362934, fetched through docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/).
  - SE 4.0 SP2 classic/emsynt.htm and utcsin.htm; Object COBOL Developer Suite 4.2 cyadir.htm (CHANGE-MESSAGE).
  - Visual COBOL 12.0 for VS cpe1742952510998 (CP).
- **Searched without a result.**
  - Programmer's Guides 8.0.5, 8.1.5, 9.2, 10.2, 11.1, 11.2, 12.1, 12.2, 18, 19, 21, 23, 26 (text of the PDFs in `reference/oracle/`): tab, tab stop, area A/B outside 2.2.4, PCB-; nothing on tabs or on multibyte characters at area ends.
  - Database Error Messages 12.1, 12.2, 18, 19, 21: no PCB chapter (0 hits for PCB-00403).
  - docs.oracle.com/en/error-help/db/pcb-00403/, pcb-00224, pcb-00223: 404. ora-01403 answers 200, so the PCB codes are simply absent.
  - COBSQL pages of Visual COBOL 12.0 for VS (the 13 in `reference/micro-focus/visual-cobol-12.0-en/`): no tab rule.
  - MF message lists: no severity for 0348.
  - Web searches on 2026-12-22: "Pro*COBOL precompiler tab character source line column" found only HP/Compaq COBOL tab stops, Actian Ingres ESQL, Sun f77 tab format and MF columns 73 to 80. "Pro*COBOL PCB-S-00224 ambiguously referenced variable COPY copybook" found only IBM pages. "Pro*COBOL プリコンパイル タブ 全角 コメント EXEC SQL 桁 エラー" found only the Oracle guides already held.
- **How the generated code names a host variable (follow-up, 2026-12-22).** Pro\*COBOL passes it as `CALL "SQLADR" USING <item> IN <group> ...`, qualified by the groups of its declaration as Pro\*COBOL parsed it.
  - Bug 634854 (fixed in 8.0.4/8.0.5; Japanese README of 11.1, E05740-04, `reference/oracle/pro-cobol-11.1-readme-ja/procobol_readme.htm`; Japanese README of 10.1, ch09.htm): with MODE=ANSI and a Declare Section below `01 EMP-REC-VARS. 10 EMP-REC.`, the fix gives `EMP-NAME-LEN IN EMP-NAME`, without the groups outside the Declare Section.
  - Bug 693570 (same READMEs): a FILLER group in `01 EMP-REC` gave `TEST-NUMBER IN EMP-NUMBER IN EMP-REC` and compile errors.
  - Bug 631374 (README of 8.0.5, `reference/oracle/pro-cobol-1.8-8.0.5-readme/w28.htm`; Japanese README of 11.1): `01 EMPNAME. 49 EMPNAME-LEN` was generated as `EMPNAME-LEN`, fixed to `EMPNAME-LEN IN EMPNAME`.
  - The compiler side: "The complete set of qualifiers for a data-name must not be the same as any partial set of qualifiers for another data-name" (Object COBOL 4.1 LR 2.6.5.1, lrclan.htm; Enterprise Developer 2.1, HRLHLHCLANU045F001; Net Express 5.1 WP1 lhclan.htm).
  - Inferred, not stated: a level-01 host variable is generated without qualifiers; groups in copybooks of COPY are left out of the chain (GUID-0499C071).
  - Searched without a result: Programmer's Guides 8.0.5 to 26 (SQLADR in generated code, "generated code", SQ0001, SQLCTX, qualif, IN/OF; only SQ0001 FILLER literals in 26, 5.8.1.1, and the WHENEVER STOP note); Pro\*COBOL Supplement 1.8 ch1.htm (`:GROUP.ITEM` fully qualified on the SQL side, dropped from 8.0.5 on); Getting Started for Windows 10.1 and 10.2; Database Error Messages 9.2 and 11.2 (PCB-00223/00224 say nothing of the COBOL scope); web search on 2026-12-22 for "CALL "SQLADR" USING" "IN" Pro*COBOL generated code (only Oracle guides A58232 ch04, A96109 and mirrors). Oracle support was not reachable without login.

<a id="procobol-tab-in-sql-text"></a>

## Pro\*COBOL: a tab in a line of EXEC SQL, USQ052

A tab goes to the next stop of 8 columns. No page states it as a rule, but Oracle's own sample LOBDEMO1.PCO (26, GUID-F7E1C804) shows it.

- **The sample with tabs.** The guides 12.2, 18, 19, 20 and 26 (large-objects-LOBs.html) print ten lines with the character x"09", six of them in blocks. In 19 they are the lines 1975 to 2176 of the page.
- **The same lines with spaces.** The guides 11.2 and 12.1 (pco13lob.htm) have no tab in the sample. The spaces are those of stops every 8:

| 12.2 to 26 | 11.2 and 12.1 | Stops every 8 |
| --- | --- | --- |
| two tabs, `WHENEVER SQLERROR DO PERFORM Z900-SQLERROR` | 16 spaces | 16 |
| a tab and 6 spaces, `END-EXEC.` | 14 spaces | 14 |
| a tab and 3 spaces, `END-EXEC.` | 11 spaces | 11 |
| three tabs, `SELECT SSS FROM LICENSE_TABLE` | 24 spaces | 24 |
| a tab and 6 spaces, `PERFORM D000-LOGOFF.`, not in a block | 14 spaces | 14 |

- **It cannot be one column.** With a tab as one column `WHENEVER` would begin in column 3, in the sequence area, and the first `END-EXEC` in column 8, 7 columns before its `EXEC`.
- **What the sample leaves open.** It has no tab in a literal, and it is of no particular compiler. Micro Focus pads tabs itself (SOURCETABSTOP), and so does cobc 3.2: `VALUE "A<tab>B"` with the tab in column 31 holds x"41202042", and `cobc -E` prints the literal of `EXEC SQL` as `'A  B'`, with `-std=default`, `ibm` and `mf`. So a tab in a literal is the point `USQ052` in every dialect, and one with another stop with the dialect MF ([unspecified behaviour](../unspecified-behaviour.md#points-of-exec-sql)).
- **Referrals to the compiler.**
  - Coding Areas: "These guidelines for source code format can be overridden by your compiler's rules." … "Consult your COBOL compiler documentation for your own platform to determine the actual acceptable formats for COBOL statements." (26, 2.2.4, GUID-776F3ADD; 19c E96466, 2.2.4, p. 2-9/2-10).
  - FORMAT: "The format of input lines is system-dependent. Check your system-specific Oracle manuals, or your COBOL compiler." (26, 14.8.19, GUID-B054DAC4; 19c, p. 14-20; the Japanese guide 26 alike). 8.0.5 (p. 7-21) names only the system-specific Oracle manuals.
  - The system-specific manual, Database Administrator's Reference 19c for Linux and UNIX, 6.4.5 FORMAT Precompiler Option (GUID-455A7B49-DAE8-4C10-9AE6-FEDC578E0F1E): TERMINAL drops columns 1 to 6; nothing on tabs.
- **The compiler side.** SOURCETABSTOP of Micro Focus, every 8 columns by default (HRCDRHCDIRCE), the stops counted in bytes (◐, [micro-focus.md](micro-focus.md#mf-tab-stops-in-bytes)).
  - COBSQL only: "COBSQL supports only a SOURCETABSTOP value of 8" (CSQL-I-049; Visual COBOL 9.0 ja GUID-B8B69057-9E0A-4AFF-A4B6-D40298210748, 9.0 en adh1743705326097, ED 12.0 en aqq1742952538749). First in 9.0; it is about COBSQL, which Cobaltite refuses, not about procob alone, and says nothing of who expands the tab.
- **Searched for a rule without a result.**
  - `reference/oracle`: Programmer's Guides 8.0.5, 10.2, 11.1, 11.2, 12.1, 12.2, 19, 23 and 26 (tab, tabs, white space, input lines); the Japanese guides, HTML 11.1 to 26 and PDF 10.1 and 10.2 (タブ); Getting Started for Windows 8.1.6 to 10.2; Release Notes 12.1 to 23; the Precompilers 1.8 guide and the Pro\*COBOL 1.8 supplement; the READMEs of 8.0.5, 10.1 ja and 11.1 ja; Error Messages 11.2 (no PCB message on tabs or columns but PCB-00403); procobol-samples (no tab bytes).
  - Web: docs.oracle.com, Database Administrator's Reference 19c, chapter 6 (no tabs); searches for "Pro*COBOL" "tab characters" (only HP COBOL, RM/COBOL, ACUCOBOL and Actian) and for procob with tab, PCB-00400 and PCB-00401 (only CSQL-I-049, Rocket community KM000011842, behind a login).
  - `reference/micro-focus`: CSQL-I-049 only in Visual COBOL and Enterprise Developer 9.0 to 12.0; not in ED 2.3 to 8.0 ja nor VC 3.0, 5.0 and 8.0 ja; VC 2.3 ja and 2.3 Update 2 ja have no CSQL pages.
  - The pages of the Micro Focus compiler and of Pro\*COBOL with Micro Focus, searched again: nothing on tabs.

<a id="tsql"></a>

## T-SQL: the procedures which COBOL calls through OpenESQL

Researched on 2026-12-22 for [The interpreter of T-SQL](../using/input/interpreters.md#the-interpreter-of-t-sql) (ledger T0068). Nothing is built yet. An OpenESQL program reaches T-SQL only through `CALL` or `EXECSP` of a stored procedure, alone or as the query of a cursor. What comes back is output parameters, a return status, result sets and messages. An interpreter would run the bodies of those procedures and send their statements of SQL to the database or to the answers, as the PL/SQL interpreter does. It would be for SQL Server 2017, 2019, 2022 and 2025: the versions of the Transact-SQL reference on Microsoft Learn, and the versions OpenESQL of Visual COBOL 12.0 was tested with.

- **What OpenESQL calls** (Visual COBOL 12.0, `reference/micro-focus/visual-cobol-12.0-en/`):
  - `CALL`, format 1: `[FOR :host_integer] [:result_hvar =] CALL stored_procedure_name [(parameter, ...)]`. A parameter is a literal, a DECLARE CURSOR ("only with Oracle 8 or later") or `[keyword =] :param_hvar [IN | INPUT | INOUT | OUT | OUTPUT]`, and INPUT is "(default)". `result_hvar` is "A host variable to receive the procedure or function result" (iaq1742951816041).
  - `CALL`, format 2, `CALL function_name (parm_list) INTO :result_hvar`, is for "A *ProCOBOL database function" (iaq1742951816041), not for SQL Server.
  - `EXECSP` "is an alternative to the CALL statement and provides backward compatibility with the Rocket Software Embedded SQL Toolkit for Microsoft SQL Server". Its parameters are literals or `[keyword =] :param_hvar [OUT | OUTPUT]`, and `WITH RECOMPILE` "Is ignored and has no effect" (gmc1742952483983).
  - "If a stored procedure returns one or more result sets, you must first declare it using the DECLARE CURSOR statement", then OPEN and FETCH. After SQLCODE 100, `GET NEXT RESULT SET` "makes the next result set available", and "If additional result sets are not available, GET NEXT RESULT SET returns an SQLCODE of 100 and sets SQLSTATE to 02000" (qez1742952484255). That it gives 0 when there is another result set is implied: neither the page nor its example states it (yiw1742952217328, qez1742952484255). DECLARE CURSOR takes "A valid stored procedure call which returns a result set" (vrs1742952484075).
  - Arrays: "The stored procedure "sees" one call for each "row" of parameters" (yiw1742952217328).
  - "stored procedure calls are much less portable between data sources than other OpenESQL statements" (yiw1742952217328). Net Express 3.0 (dbesql.htm, 7.12, 1998) has the same list with "Return a result", and "Currently OpenESQL supports only a single result set".
  - The words behind a parameter: Net Express 3.0 and 5.1 WP1 `dbesql.htm`, "If the parameter is a host variable it can be followed by one of the following words, which indicate the parameter type: IN, INPUT, INOUT, OUT, OUTPUT. If no parameter type is specified, INPUT is assumed", of a stored procedure called by `CALL` or `EXECSP`; CURSOR is there a parameter of its own, which "causes the parameter to be unbound"; behind a parameter only cdz1742952471651 of Visual COBOL 12.0 has it, for the markers of a prepared CALL and "host variable parameters in static SQL", and iaq1742951816041 does not name it. gmc1742952483983 has only `[OUT | OUTPUT]` for `EXECSP`.
  - "For this release, OpenESQL was tested with: ... SQL Server 2017, 2019, 2022, and 2025" (txg1742951277566).
  - SQL CLR stored procedures written in COBOL (SPDISPLAY, SQLCLRTRANS and the other pages under yiw1742952217328) run inside SQL Server under .NET. They are not T-SQL and are out of scope.
- **What SQL Server gives back** (Microsoft Learn, fetched on 2026-12-22 into `reference/microsoft/sql-server-tsql/`, see its `sources.tsv`; the page ID is the name of the page in the URL):
  - "SQL Server stored procedures have four mechanisms used to return data": a result set for each SELECT, output parameters, a cursor output parameter, and "an integer return code". "Output parameters and return codes are the last items returned to the client by SQL Server; they are not returned to the application until SQLMoreResults returns SQL_NO_DATA." "any Transact-SQL stored procedure that contains an output cursor parameter cannot be called by ODBC applications" (processing-stored-procedure-results, SQL Server Native Client, monikers 2017 and 2019).
  - RETURN: "Stored procedures can return an integer value to a calling procedure or an application". "If a procedure tries to return a null value (for example, using RETURN @status when @status is NULL), a warning message is generated and a value of 0 is returned" (return-transact-sql). No page gives the SQLSTATE or SQLCODE which this warning brings to an OpenESQL program, so the interpreter refuses it (see the refusals below).
  - Messages: "PRINT statements cause the SQL statement execution to return SQL_SUCCESS_WITH_INFO, and a subsequent call to SQLGetDiagRec returns a SQLState of 01000. A RAISERROR with a severity of ten or lower behaves the same as PRINT. A RAISERROR with a severity of 11 or higher causes the execute to return SQL_ERROR, and a subsequent call to SQLGetDiagRec returns SQLState 42000." (processing-statements-that-generate-messages, SQL Server Native Client). With the SQLSTATE page of OpenESQL (fne1742952527671), PRINT is then SQLCODE 1 and RAISERROR of severity 11 or more SQLCODE -10000.
  - THROW: "When THROW is used to initiate the exception, the severity is always set to 16"; its number is from 50,000 to 2,147,483,647 (throw-transact-sql). RAISERROR with a text raises error 50000, and "Severity levels from 20 through 25 are considered fatal. If a fatal severity level is encountered, the client connection is terminated" (raiserror-transact-sql).
  - TRY...CATCH "catches all execution errors that have a severity higher than 10 that don't close the database connection", but not compile errors and name resolution errors at its own level. "Errors trapped by a CATCH block aren't returned to the calling application." ERROR_NUMBER, ERROR_SEVERITY, ERROR_STATE, ERROR_PROCEDURE, ERROR_LINE and ERROR_MESSAGE give the error (try-catch-transact-sql).
  - For an error of a statement which the database ran, the driver gives the number (SQL_DIAG_NATIVE) and SQL_DIAG_SS_SEVERITY, SQL_DIAG_SS_MSGSTATE, SQL_DIAG_SS_PROCNAME and SQL_DIAG_SS_LINE (sqlgetdiagfield of SQL Server Native Client): what ERROR_* returns.
  - Inference for 2022 and 2025: the pages above on output parameters coming last, PRINT (01000), RAISERROR (42000) and the diagnostic fields are pages of SQL Server Native Client, with the monikers 2017 and 2019 only. No page found states these rules for 2022 and 2025, which OpenESQL was also tested with (txg1742951277566); that they hold there is an inference.
  - "A local temporary table created in a stored procedure is dropped automatically when the stored procedure is finished. The table can be referenced by any nested stored procedures executed by the stored procedure that created the table. The table can't be referenced by the process that called the stored procedure that created the table." (create-table-transact-sql).
  - `SELECT @v = ...`: "If the SELECT statement returns more than one value, the variable gets the last value that the query returns. If the SELECT statement returns no rows, the variable keeps its current value." (select-local-variable-transact-sql).
  - EXECUTE: "Exceeding the maximum of 32 nesting levels causes the complete calling chain to fail"; "A parameter isn't part of a transaction"; DEFAULT gives the default of the parameter, and an error if it has none (execute-transact-sql).
- **Versions.**
  - The pages of the Transact-SQL reference on Learn have the monikers sql-server-2017, sql-server-ver15 (2019), sql-server-ver16 (2022) and sql-server-ver17 (2025), and an "Applies to" line where an element is newer.
  - "To access the online documentation for SQL Server 2005 - 2014, see SQL Server previous versions documentation", and "SQL Server 2014 (12.x) Transact-SQL content is only available offline" (previous-versions-sql-server). None of the pages read has a moniker of SQL Server 2016.
  - What came with each version, from the "What's new" page of the version:

| Version (`kind`) | Learn moniker | Language added, as the page lists it |
| --- | --- | --- |
| 2017 (`"sqlserver:2017"`) | sql-server-2017 | CONCAT_WS, TRANSLATE, TRIM, WITHIN GROUP of STRING_AGG; graph tables and MATCH |
| 2019 (`"sqlserver:2019"`) | sql-server-ver15 | APPROX_COUNT_DISTINCT; UTF-8 collations; scalar UDF inlining (no change of results) |
| 2022 (`"sqlserver:2022"`) | sql-server-ver16 | WINDOW clause, IS [NOT] DISTINCT FROM, DATE_BUCKET, GENERATE_SERIES, IGNORE/RESPECT NULLS of FIRST_VALUE and LAST_VALUE, ISJSON, JSON_PATH_EXISTS, JSON_OBJECT, JSON_ARRAY, APPROX_PERCENTILE_CONT and _DISC, GREATEST, LEAST, DATETRUNC, LEFT_SHIFT, RIGHT_SHIFT, BIT_COUNT, GET_BIT, SET_BIT; new arguments of older functions: `enable_ordinal` of STRING_SPLIT, the characters of LTRIM and RTRIM, LEADING, TRAILING and BOTH of TRIM |
| 2025 (`"sqlserver:2025"`) | sql-server-ver17 | REGEXP_LIKE, _REPLACE, _SUBSTR, _INSTR, _COUNT, _MATCHES, _SPLIT_TO_TABLE; JSON_OBJECTAGG, JSON_ARRAYAGG, the json type; SUBSTRING without length; bigint of DATEADD; UNISTR, PRODUCT, CURRENT_DATE, EDIT_DISTANCE, EDIT_DISTANCE_SIMILARITY, JARO_WINKLER_DISTANCE and _SIMILARITY, BASE64_ENCODE and _DECODE, `\|\|`; vector type and functions |

The page of 2022 lists STRING_SPLIT, LTRIM, RTRIM and TRIM among what is new, but the functions are older (TRIM is in the 2017 row). Their reference pages mark only the new arguments "SQL Server 2022 (16.x) and later" (string-split-transact-sql, ltrim-transact-sql, rtrim-transact-sql, trim-transact-sql, fetched on 2026-12-22). A version gate refuses these arguments, not the functions.

- **How it fits the design** (proposal, as [input.md](../using/input/interpreters.md#the-interpreter-of-t-sql) says):
  - A crate of its own, `crates/cobaltite-tsql`, after the Transact-SQL reference and the errors of SQL Server; not a mode of `cobaltite-plsql`. It shares the frame of embedded SQL: host variables, the SQLCA, the answers.
  - `[database] tsql = "database" | "interpreter" | "mock"`, as `plsql` is: the key that [A database through ODBC](../using/input/openesql.md#a-database-through-odbc) leaves to be named. `"interpreter"` needs `kind = "sqlserver:V"` with V one of 2017, 2019, 2022 and 2025; another V, or none, is refused with the list.
  - Where the bodies come from: `CREATE PROCEDURE` which the program runs with `EXEC SQL`, kept in the session, as for PL/SQL; and files of T-SQL named in the description (a new key, `[database] procedures`). A `CALL` of a procedure which neither gives goes to the database with `connect` and is refused without it.
  - Statements of SQL in a body (SELECT, INSERT, UPDATE, DELETE, MERGE, CREATE TABLE #t, transactions) go to the database with `connect`, and to the answers without it, with the local variables as parameters. There is no SQL engine of our own.
  - The interpreter keeps the rules of the pages above: the return status (RETURN of NULL is refused, below), output parameters only after the last result set, the result sets of SELECT in order, PRINT and RAISERROR as diagnostics with their SQLSTATE, TRY...CATCH by severity, `SELECT @v` keeps the last row, temporary tables dropped when their procedure ends, 32 levels.
  - It also gives the indexer the flow and data of the procedures after the COBOL program (priority 1), with a database or without one.
- **Tests to pin each conclusion** (names to be chosen by the tasks; each names its page):
  - `:RC = CALL P(:A IN, :B OUT)` puts the return status into RC and the output into B (iaq1742951816041, return-transact-sql).
  - `EXECSP P :A, :B OUT` does the same; `WITH RECOMPILE` changes nothing (gmc1742952483983).
  - `RETURN` of NULL is refused, and the message names return-transact-sql and the missing SQLSTATE.
  - Two SELECTs in a procedure under `DECLARE C CURSOR FOR CALL P`: FETCH to 100, `GET NEXT RESULT SET` 0 (implied, see above), then 100 and `02000` (yiw1742952217328, qez1742952484255).
  - PRINT and RAISERROR of severity 10: SQLSTATE 01000, SQLCODE 1; RAISERROR of severity 16: 42000, SQLCODE -10000, error 50000 (processing-statements-that-generate-messages, fne1742952527671, raiserror-transact-sql).
  - An error inside BEGIN TRY goes to the CATCH block with ERROR_NUMBER and ERROR_MESSAGE; a CATCH which does not raise again gives the program SQLCODE 0 (try-catch-transact-sql).
  - `SELECT @v = col` over several rows keeps the last, over none keeps the old value (select-local-variable-transact-sql).
  - A `#t` made in a procedure is gone after it returns, and a nested procedure sees it (create-table-transact-sql).
  - A 33rd nested EXECUTE fails (execute-transact-sql).
  - A function of 2022 under `"sqlserver:2019"`, and one of 2025 under `"sqlserver:2022"`, are refused, and so is `enable_ordinal` of STRING_SPLIT under `"sqlserver:2019"`, while STRING_SPLIT without it runs (what's new pages, string-split-transact-sql).
  - `kind = "sqlserver"` without a version, or `"sqlserver:2016"`, with `tsql = "interpreter"` is refused with the list of versions (previous-versions-sql-server, txg1742951277566).
  - The same programs with `tsql = "database"` against SQL Server and with the interpreter give the same SQLCA, host variables and result sets.
- **Refused from the start, with the reason:**
  - RETURN of NULL: SQL Server gives 0 with a warning (return-transact-sql), but no page gives the SQLSTATE or SQLCODE which the warning brings to the program, nor whether OpenESQL reports it at all.
  - A cursor output parameter: "cannot be called by ODBC applications" (processing-stored-procedure-results).
  - Output host variables of a procedure called through `DECLARE CURSOR`: SQL Server sends them only after the last result set, and no OpenESQL page says when it moves them into the host variables (the SQL CLR note of yiw1742952217328 is about SQL CLR only).
  - SQLSTATE after THROW, and after an error which the interpreter raises itself (division by zero, conversion): no page gives the SQLSTATE that the driver gives for them. The SQLCODE is -10000, as the severity is above 10, so the class is neither 01 nor IM (fne1742952527671). The SQLSTATE of PRINT and RAISERROR is known (above).
  - `SQLERRMC` and `MFSQLMESSAGETEXT` after an error which the interpreter raises without a database: the text starts with what the driver puts in front of it, and only examples show that.
  - RAISERROR of severity 20 to 25: it closes the connection.
  - Comparing and ordering texts without a database, except in a binary collation: the result depends on the collation of the database, and the interpreter has none of its own.
  - Table variables, T-SQL cursors (DECLARE CURSOR inside a body), dynamic SQL (EXEC of a string, sp_executesql) without a database, and SQL CLR procedures: for later units, refused until then.
  - CALL format 2 (`INTO`): a Pro*COBOL function, not SQL Server (iaq1742951816041).
- **Searched without a result.**
  - The Visual COBOL 12.0 pages of stored procedures, CALL, EXECSP, DECLARE CURSOR, GET NEXT RESULT SET, the SQLCA, and SQLSTATE and SQLCODE Values: none says when the output parameters of a cursor CALL reach the host variables, nor what OpenESQL puts into SQLERRD(3) after CALL.
  - Microsoft Learn: a table from the numbers of errors of SQL Server to the SQLSTATE of ODBC Driver 17 or 18 for SQL Server was not found. The page of messages is a SQL Server Native Client page (monikers 2017 and 2019 only), and Native Client is removed from SQL Server 2022 on ("What's new in SQL Server 2022", Platform). No page of the ODBC Driver for SQL Server says that it gives other SQLSTATEs.
  - The archived T-SQL reference of SQL Server 2014 and before: only offline (previous-versions-sql-server). It was not downloaded, as Visual COBOL 12.0 was not tested with those versions.
  - Programs: no OpenESQL program with `EXECSP`, `BEGIN TRY` or `RAISERROR` in the corpora of this repository (`grep` of `*.cbl`, `*.cob`, `*.sql` and `*.toml`, 2026-12-22). Which elements programs really use is therefore not measured. The scope above follows the brief and the pages.

<a id="cobsql-comp-items"></a>

## Micro Focus COBSQL: COMP, COMP-4 and BINARY items with Oracle

**Searched on 2026-12-22 (ledger T0185).** No page describes the conversion of binary items to COMP-5 exactly enough to implement it: the pages disagree on which items, which sections and which program converts them. All of them limit it to USAGE COMP, COMP-4 and BINARY, so the refusal of COBSQL programs can be narrowed to programs with such items. Conclusion: [compatibility.md](../dialects/compatibility/README.md#cobsql-comp-items).

- **Read, local `reference/`** (all already there, nothing downloaded):
  - MAKESYN, fcx1742952535182 (Enterprise Developer 11.0 and 12.0, English), and HRDBRHCSQL09 (Visual COBOL 3.0, English): with MAKESYN COMP and COMP-4 of a Declare Section, without MAKESYN and NOMAKESYN "all variables in Working-Storage defined as COMP or COMP-4" become COMP-5; "Default: None".
  - KEEPCOMP, vue1742952535100 (Enterprise Developer 11.0) and GUID-180AA399 (Visual COBOL 3.0): "Maintains all COMP variables as COMP when the Oracle Pro*COBOL COMP5=yes directive is specified"; overrides MAKESYN.
  - Migration and Development, wsr1742952511382 (Visual COBOL 12.0): with DECLARE_SECTION=NO "Oracle converts all COMP, BINARY or COMP-4 data items to COMP-5"; DECLARE_SECTION=YES, MODE=ANSI, or COMP5=NO with MAKESYN limit it to the Declare Section; NOMAKESYN gives COMP host variables "incompatible with the native byte order expected by Oracle" on x86.
  - Oracle Considerations, znh1742952511316 (Visual COBOL 12.0): BINARY host variables are treated as COMP and "converted to COMP-5 when the Pro*Cobol comp5=yes option is used".
  - PREPROCESS(cobsql), qfm1742952511753 (Enterprise Developer 12.0): only examples with `comp5=yes` between END-C and ENDP; no sentence on which COMP5 value COBSQL passes.
  - Server Express 4.0 SP2 `dbcsql.htm` (and `classic/dbcsql.htm`): MAKESYN "Converts all COMP host variables to COMP-5 host variables. If neither MAKESYN nor NOMAKESYN is set (the default), all variables (not just host variables) defined as COMP or COMP-4 are converted to COMP-5", with "Default: NOMAKESYN" on the same page; sqlca.cob, oraca.cob and sqlda.cob have COMP items, and with comp5=yes MAKESYN converts the SQLCA; the troubleshooting entry "COMP/COMP-5 Conflicts" only says to check the vendor's documentation.
  - Net Express 3.0 to 5.0 and Server Express 2.0 and 5.1 `dbcsql.htm`: "if MAKESYN is not set, … all variables (not just host variables) are converted from COMP to COMP-5", no section named.
  - Object COBOL 4.1 `fhorac.htm` (Oracle 7): "If the original source has host variables defined as COMP, the Pro*Cobol option of comp5=no should be used. If comp5=yes is used when host variables are defined as COMP, COBSQL cannot process the program correctly." Later manuals say the opposite, and they win.
  - Pro\*COBOL Getting Started for Windows 10.2 (A96113-04, 2-2): COMP-5=yes converts "All COMP data items (if they are potential host variables)"; COMP-5=no "ignores COMP-5 host variables", and "Precompiled files generally do not run on Intel platforms"; workaround `MAKESYN "COMP-5" = "COMP"`.
  - Pro\*COBOL Developer's Guide 26ai (G44201-03), F.1: with COBSQL "The MAKEYSYN directive is provided automatically"; F.1.2: "MERANT Micro Focus COBOL stores binary numbers in Big Endian format. Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)", hence `MAKESYN "COMP-5" = "COMP"`.
- **What none of them says:** whether the conversion covers the Linkage, File and Local-Storage Sections and copybooks which Pro\*COBOL does not open; whether COBSQL or Pro\*COBOL converts; which COMP5 value COBSQL passes when none is given; which of the two defaults of the Server Express 4.0 SP2 page holds. No page converts COMP-5, COMP-X or any other usage.
- **Searched without a result:** `comp5=yes` in all of `reference/micro-focus/` (Enterprise Developer 2.1 to 12.0, Net Express 3.0 to 5.1, Object COBOL 4.1, Server Express 2.0): only the pages above and their copies. The amc.rocketsoftware.co.jp mirror was not needed, as `reference/` already has the Server Express 4.0 SP2 pages.

<a id="procobol-cwh-prefetch-cobsql-twice"></a>

## Pro*COBOL: the options of chapter 14, CWH_SQL99, the range of PREFETCH, an option both in PREPROCESS(cobsql) and elsewhere

Searched on 2026-12-22 for [input.md](../using/input/procobol-options.md#options-of-procobol) (ledger T0201, T0203, T0202). The guides are the Programmer's Guides 8.0.5 to 23 and the Developer's Guide 26 (G44201-03) in `reference/oracle`, read with pdftotext.

- **The options of chapter 14.** Table 14-2 of each guide and the pages 14.8.1 to 14.8.60 of 26. Every name in a table is decided in `cobaltite_rules::oracle` (`OPTIONS`); no other name is in any table. 14.3 of 26 (14-3 of 10.2, the same in 8.0.5) lets a name be abbreviated "unless the abbreviation is ambiguous", and lets the options of YES or NO take TRUE or FALSE and 1 or 0; that sentence is in every guide searched (`pdftotext` of 8.0.5, 8.1.5, 8.1.6, 9.0, 9.2, 10.1, 10.2, 11.1, 11.2, 12.1, 12.2, 18, 19, 20, 21, 23, 26, and `ch06.htm` of Precompilers 1.8), with no release which lacks it (2026-12-22). The release of each option is that of the first guide whose syntax has it: CHARSET_PICX and CHARSET_PICN 10.2; DB2_ARRAY, FILE_ID, IMPLICIT_SVPT, MAX_ROW_INSERT, OUTLINE, OUTLNPREFIX, PICN_ENDIAN, RUNOUTLINE, STMT_CACHE 11.1; CWH_SQL99 11.2; the PLAN_ options 12.1.
- **Searched without result.** What HOST=COB74 changes beyond "COB74 refers to the 1974 version" (26, 14.8.21; nothing in 8.0.5 to 26). A maximum of PREFETCH on its option page (none in any guide). Host-table truncation with DBMS=NATIVE and MODE=ORACLE beyond 7.4.6 of 26 (nothing).
- **CWH_SQL99.** Found in 11.2 to 26 only: 11.2 What's New xxvii ("By default, CWH_SQL99, is set to YES and held cursors are closed after ROLLBACK. Set CWH_SQL99 to NO for backward compatible behavior"), Table 14-2 and E-18 DECLARE CURSOR; 26 Table 14-2 and E.14. No guide has a page of the option; Table 14-2 has no asterisk and E-18 calls it a "command-line option". Not in 11.1 or earlier.
- **PREFETCH.** Not in 8.0.5; new in 8.1.3 (9.2, xli; 8.1.5, A-2). One section in chapter 5 with 0 to 9999 in 8.1.5 to 10.2 (8.1.5, 5-20; 9.2, 5-18; 10.2, 5-13). From 11.1 on a second section, under Scrollable Cursors, with 0 to 65535 (11.1, 5-16; 26, 5.6.3), beside the first (11.1, 5-13; 26, 5.5.9); the Japanese 11.1 (pco05sql.htm) and 26 (LNPCB370, LNPCB378) have the same pair. The option page has no range in any guide (8.1.5, 14-36; 10.2, 14-26; 11.1, 14-29; 26, 14.8.50). Pro\*C/C++ 9.2 (pc_10opt.htm) gives 0 to 65535, but it is another product.
- **An option both in PREPROCESS(cobsql) and elsewhere.** Enterprise Developer 11.0 qfm1742952511753 and its pages with "cobsql" (55); Visual COBOL 12.0 vpw1742952351254, which only recommends one place; dbcsql.htm of Server Express 4.0 SP2 (Japanese), Net Express 5.0 and Server Express 5.1, which order COBSQL's own reading; Pro\*COBOL 26, 14.3.1, which orders the levels; one web search (BKDBDBCSQLS005 of Visual COBOL 4.0 to 7.0 and Enterprise Developer 4.0, pco14opt of Oracle 9.2 and 10g). None says which value counts when one option is given twice.
## OpenESQL: BEHAVIOR=UNOPTIMIZED, AUTOCOMMIT, TRANSACTION=AUTO and ESQLVERSION=2.0 (T0234, 2026-12-23)

What these options do is in [input.md](../using/input/openesql.md#openesql). This is what was read, and what is still open.

- Enterprise Developer 11.0 (Japanese): HRDBRHSQLO08 (`BEHAVIOR`: UNOPTIMIZED "未確定カーソルの更新およびスクロールが可能"; its tables of primitive directives have columns for OPTIMIZED, MAINFRAME, JCL, ANSI and CICS only), GUID-A6D23CA1 and GUID-773F494B (with UNOPTIMIZED `CLOSE_ON_COMMIT` and `CLOSE_ON_ROLLBACK` are ignored and the cursors stay open), HRDBRHSQLO05 (`ANSI92ENTRY` closes cursors without HOLD at the end of a transaction), HRDBRHESQL0Y (`SET SCROLLOPTION` needs UNOPTIMIZED; default DYNAMIC, KEYSET with `ESQLVERSION=2.0`, FORWARD if the driver has no DYNAMIC).
- Enterprise Developer 2.3 (Japanese): GUID-643BE97C ("読み取り専用として明示的に指定されたデータ アクセス以外のすべてに対してスクロール可能かつ更新可能") and GUID-F83D3B45 (UNOPTIMIZED for programs with SET CONCURRENCY, SET SCROLLOPTION, SET CURSORTYPE or FETCH after COMMIT).
- Enterprise Developer 11.0 (Japanese): HRDBRHSQLO06 (`AUTOCOMMIT`: every statement committed; `SET AUTOCOMMIT` overrides it; `BEGIN TRANSACTION` starts a transaction until the next COMMIT or ROLLBACK), GUID-89019343 (`TRANSACTION=AUTO` the same), HRDBRHSQLO0K (`ESQLVERSION=2.0` sets AUTOCOMMIT and CURSORCASE, and SET CONCURRENCY=OPTCC, SET SCROLLOPTION=KEYSET).
- Not found: whether a cursor declared `FOR READ ONLY` scrolls with UNOPTIMIZED (a scrolling `FETCH` of it is refused); what a primitive directive does after UNOPTIMIZED (refused); which of ANSI92ENTRY and UNOPTIMIZED wins (refused); whether the commit of autocommit mode closes the open cursors (a `FETCH` then needs its own answer). GEN-SQLCA: see the next section.

<a id="openesql-open-transaction-at-disconnect"></a>

## OpenESQL: changes without COMMIT at DISCONNECT, CONNECT RESET and the end of a run

The evidence points to a rollback, for `USQ058` and `USQ055` alike; one example speaks for a commit, and no text. No page states the rule for DISCONNECT, CONNECT RESET or STOP RUN in so many words. So `rollback` is the only value of the two points, and by default a program that needs the answer is refused.

What speaks for a rollback:

- Release notes of Visual COBOL 10.0, "Resolved Issues", "SQL: OpenESQL", 02731137 (628044), in `mfvisualcobol-vs-100-release-notes.pdf` (p. 38) and `mfvisualcobol-eclipse-100-release-notes.pdf` (p. 44): "A problem that caused an unwarranted rollback when the last SQL statement issued was a commit or rollback, and the next SQL statement was a disconnect has been resolved." So a disconnect rolls back, and the fault was only that it did so with nothing left to roll back. This is a conclusion from the sentence, not its words.
- Embedding a TSQL Stored Procedure into a Program (sbt1742952477048 of Visual COBOL 12.0): "you need to either add an SQL COMMIT statement or add directive SQL(AUTOCOMMIT) to the program that issues the CREATE PROCEDURE. Otherwise the stored procedure is not saved to the data source." The same is in `dbsass.htm` of Net Express 4.0, 5.0 and 5.1 WrapPack 1, BKDBDBINTRS008 of Enterprise Developer 2.1 and HCOMDBSASSS030 of 2.3. It gives the result of a program without COMMIT, but does not name the statement which ends it.
- SET AUTOCOMMIT (obl1742952483734): with OFF, "statements must be explicitly committed (or rolled back) as part of a transaction". The option AUTOCOMMIT has the same words from Net Express 3.0 on (`dbesql.htm`).

AUTOCOMMIT is off by default and in the examples:

- AUTOCOMMIT (fim1742952483467): "Default: NOAUTOCOMMIT"; "OpenESQL default behavior explicitly turns off the SQL connection's autocommit attribute regardless of how the connection was created". "Managing Transactions" says so from Net Express 3.0 to 6.0 and in Server Express 2.0 to 5.1 WrapPack 2 (`dbesql.htm`).
- `ESQLVERSION=2.0` sets AUTOCOMMIT (wnj1742952490699), the default 3.0 does not. TRANSACTION is LOCAL by default (oll1742952484353); BEHAVIOR (uqa1742952474083) does not name AUTOCOMMIT.
- The code of none of the examples in the table below has AUTOCOMMIT, ESQLVERSION or TRANSACTION. lrj1742952478734, listed after it, has `sql(thread=isolate autocommit)` and then `SET AUTOCOMMIT OFF`; it ends its changes with COMMIT or ROLLBACK before DISCONNECT.

Examples of Visual COBOL 12.0 which change data and disconnect without COMMIT. Those of the embedded SQL statements are also in the versions from Server Express 2.0 on (`dbembe.htm`, `HRDBRHESQL…`). None says what is in the database afterwards:

| Page | What it does | What it shows |
| --- | --- | --- |
| bmh1742952517431, UPDATE (Positioned) | updates the rows the user chooses, `DISCONNECT ALL` | of use only if the changes stay; the only example against a rollback |
| yfj1742952516683, SET CONNECTION | CREATE TABLE and INSERT, reads the row on the same connection, `DISCONNECT` | nothing: the row is read before the disconnect. With a commit the table would stay, and a second run would stop at CREATE TABLE |
| jmt1742952515913, PREPARE; xoy1742952517047, SET SCROLLOPTION; fwb1742952468271, SQL TYPEs | make a table, fill it and drop it, `DISCONNECT CURRENT` | nothing: the table is gone either way |
| esh1742952471732, a stored procedure | CREATE PROCEDURE, calls it, `DISCONNECT CURRENT` | nothing: called before the disconnect; by sbt1742952477048 it is not saved |

- wkk1742952478208 and lrj1742952478734 end their changes with COMMIT or ROLLBACK before DISCONNECT. The examples of DELETE (Positioned) (fut1742952514698), EXECUTE (xhp1742952515067) and EXECUTE IMMEDIATE (ezh1742952515167) disconnect only after an error.
- The rule of a text wins over an example, so bmh1742952517431 does not make a commit of it.
- The demonstration programs `static` and `dynamic` of Net Express 3.0 to 6.0 (`dbesql.htm`) drop a table after ROLLBACK and then disconnect, without COMMIT; the text does not say whether the table is there afterwards.

ODBC does not decide it. SQLDisconnect with "an incomplete transaction" returns 25000, "the transaction is unchanged and the connection is open" (`reference/microsoft/odbc/sqldisconnect-function.html`), and "applications must explicitly complete transactions by calling SQLEndTran" (`manual-commit-mode.html`). So OpenESQL has to end the transaction itself before it disconnects, and which way is its own rule.

Other products, no evidence for OpenESQL:

- The DB2 ECM has its own option COMMIT, "2 COMMIT statements are implicitly generated on STOP RUN statements and at the end of the program" (`dbedb2.htm`), the default in `fhsqld.htm` of Object COBOL 4.1. OpenESQL has no such option.
- XDB: "Normal exit from an XDB utility or application program causes the system to perform an implicit COMMIT" (`svlocn.htm` of Net Express 5.1 WrapPack 1), and the SQL Option commits at the end of a program (`dbxdbi.htm` of Net Express 3.1 and 4.0).

Community, no manual: in "OpenESQL issues" (community.rocketsoftware.com, 5283, Visual COBOL 2.3.2, MySQL, an implicit connection) a program inserts rows and ends with STOP RUN; the rows are not in the table. A moderator of the vendor answers "You are not committing your changes to the database" and names COMMIT or `SQL(autocommit)`. It is a report on `USQ055`.

Searched:

- `reference/micro-focus/`: every page and text with OpenESQL, ODBC or EXEC SQL (about 12,300 files, English and Japanese) for commit, rollback, コミット and ロールバック beside disconnect, terminate, end of the program, 切断 and 終了, and for uncommitted and implicit commits; every page with AUTOCOMMIT; every example with DISCONNECT or CONNECT RESET. CONNECT RESET has only its example of syntax (bcj1764777205979).
- The PDF files there, release notes included, for implicit, automatic and unwarranted commits and rollbacks: only the note of 10.0.
- Yahoo! JAPAN, with a headless browser, in English, Japanese and Chinese, with `site:` for docs.rocketsoftware.com, community.rocketsoftware.com and amc.rocketsoftware.co.jp; WebSearch: no page with the rule. Google asked for a captcha, DuckDuckGo gave an error page, Bing gave unrelated hits.
- Not read: the white paper 072 and the OpenESQL tutorial of Visual COBOL 8.0 (`MFVC_800_VS22ESQL01.pdf`) on amc.rocketsoftware.co.jp, whose certificate could not be verified; release notes of other versions in the Wayback Machine, which was offline.

<a id="openesql-gen-sqlca"></a>

## OpenESQL: GEN-SQLCA (T0237, T0322, 2026-12-23)

GEN-SQLCA gives a program without its own SQLCA, SQLCODE or SQLSTATE the SQLCA of `EXEC SQL INCLUDE SQLCA`. What it does is in [input.md](../using/input/openesql.md#openesql). Where the program declares its own SQLCODE or SQLSTATE, the manuals together tell what happens (T0322): the generated SQLCA keeps those two fields under names the program cannot use, and after each `EXEC SQL` statement their values are copied into the program's items. Cobaltite does this since T0325, with the pictures of Db2 (tests `gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015`, `gen_sqlca_own_sqlcode_picture_refused_db2z_definesqlcommunicationcobol`).

- GUID-F3AFCCF2 (Enterprise Developer 7.0 and 8.0 English, 3.0 to 11.0 Japanese; the same text in English as tlz1743705309072 of 9.0, rdc1743377755734 of 10.0 and yez1742952524397 of 11.0 and 12.0): "Generates an SQLCA equivalent to coding an EXEC SQL INCLUDE SQLCA statement". Its Comments: if the program defines SQLCODE (SQLSTATE), "the generated copybook defines SQLCODE and ensures that SQLCODE is updated"; if not, "the generated copybook defines them"; "equivalent to STDSQL(YES) on mainframe DB2 z/OS".
- HRDBRHSQLE01 (Enterprise Developer 11.0 Japanese): COBES0003, "More than one definition exists of one or more of the following fields: SQLCA, SQLCODE, or SQLSTATE"; COBES0004, nested or multi-source programs are not supported.
- HRDBRHESQL15 (Visual COBOL 11.0 Japanese): the layout of the SQLCA, 136 bytes, the same as the copybook which Cobaltite brings.
- BKDBDBESQLS015 (Visual COBOL 11.0 Japanese): without `INCLUDE SQLCA` the compiler still allocates an SQLCA that the program cannot reach, and copies its SQLCODE and SQLSTATE into items of those names the program declares.
- BKDBDBDATAS003 and BKDBDBDATAS004 (SQLCODE and SQLSTATE variables): nothing on GEN-SQLCA beyond the link to it.
- `EXEC SQL INCLUDE SQLCA` together with GEN-SQLCA, and any other name of the SQLCA (SQLERRD, SQLWARN0 ...) that the program declares: the page calls the added SQLCA "equivalent to coding an EXEC SQL INCLUDE SQLCA statement", so the SQLCA, or that name, is then declared twice (COBES0003 for the SQLCA), and no page tells which one the names mean. Refused (test `gen_sqlca_of_open_esql_guid_f3afccf2`).

The program's own SQLCODE and SQLSTATE with GEN-SQLCA (T0322). The STDSQL(YES) that GUID-F3AFCCF2 calls equivalent is described in Db2 for z/OS, now in `reference/ibm/`:

- Db2 12 for z/OS SQL Reference, SC27-8859-02 (2017), "SQL standard language" (db2z_sqlstandardlanguage), p. 334-335:
  - "When STDSQL(YES) is specified, the Db2 precompiler or coprocessor automatically generates an SQLCA that includes the variable name SQLCADE instead of SQLCODE and SQLSTAT instead of SQLSTATE."
  - "After each SQL statement executes, Db2 assigns status information to SQLCODE and SQLSTATE": "Db2 assigns the value in SQLCADE to SQLCODE", "Db2 assigns the value in SQLSTAT to SQLSTATE"; with neither declared, SQLCADE goes to SQLCODE.
  - "SQLCODE should be defined as a fullword integer and SQLSTATE should be defined as a 5-byte character string. SQLCODE and SQLSTATE cannot be part of any structure."
  - "An SQLCA must not be defined in your program, either by coding its definition manually or by using the INCLUDE SQLCA statement." An INCLUDE SQLCA is ignored with a warning; a hand-coded SQLCA, SQLCADE or SQLSTAT conflicts with the generated one at compile time.
- Db2 12 for z/OS Application Programming and SQL Guide, SC27-8845-02 (2017):
  - "Defining the SQL communications area, SQLSTATE, and SQLCODE in COBOL" (db2z_definesqlcommunicationcobol), p. 323-324: "For COBOL programs, when you specify STDSQL(YES), you must declare an SQLCODE variable. Db2 declares an SQLCA area for you in the WORKING-STORAGE SECTION." SQLCODE is declared "as PIC S9(9) BINARY, PIC S9(9) COMP-4, PIC S9(9) COMP-5, or PICTURE S9(9) COMP", SQLSTATE "as PICTURE X(5)"; "Do not declare an SQLSTATE variable as an element of a structure."
  - p. 195: "If you specify the STDSQL(YES) precompiler option, these host variables receive the return codes, and you should not include an SQLCA in your program."
  - Table 141 (db2z_descriptionprocessingoptions), p. 928: STDSQL(YES) "indicates that the precompiled SQL statements in the source program conform to certain rules of the SQL standard"; it implies NOFOR.
- Db2 13 for z/OS on ibm.com/docs (SSEPEK_13.0.0, the same two topics), read only through a summarising fetch tool: the same rules. Not downloadable (403).
- The copy into the program's items is as old as OpenESQL. Net Express 3.0 `dbesql.htm` (OpenESQL): "if you declare either of the data items sqlcode or sqlstate separately, the COBOL Compiler generates code to copy the corresponding fields in the SQLCA to the user-defined fields after each EXEC SQL statement". Server Express 4.0 SP2 `dbesql.htm` has the same sentence, and BKDBDBESQLS015 of Visual COBOL 11.0 the same in Japanese.
- Net Express 3.0 `dbedb2.htm` (DB2 ECM): the same copy, "provided for ANSI compatibility".
- Net Express 3.0 `dbesql.htm` and BKDBDBESQLS015 (注): SQLCA, SQLCODE and SQLSTATE need not be declared as host variables.

Reading:

- The name `SQLCODE` (`SQLSTATE`) means the program's item. The generated SQLCA holds its field under another name (SQLCADE, SQLSTAT in Db2), so there is no second definition (COBES0003).
- After each `EXEC SQL` statement the item receives the value of the SQLCA's field: GUID-F3AFCCF2 "updated appropriately on every SQL statement", BKDBDBESQLS015 "各 EXEC SQL 文の実行後", Db2 "After each SQL statement executes".
- The one of the two that the program does not declare is defined by the generated SQLCA ("If SQLCODE or SQLSTATE is not defined in the application, the generated copybook defines them"). Db2 then has no SQLSTATE at all; for OpenESQL the Micro Focus page wins.
- The other fields (SQLERRD, SQLWARN0, SQLERRM ...) are those of the SQLCA, as with INCLUDE SQLCA: Db2 renames only SQLCODE and SQLSTATE.
- Picture and usage: no Micro Focus page states them. The Db2 rules are what "equivalent" points to: SQLCODE `PIC S9(9)` with BINARY, COMP, COMP-4 or COMP-5; SQLSTATE `PIC X(5)`; neither inside a group. Any other declaration stays refused.
- A DECLARE SECTION, which Db2 requires with STDSQL(YES), is not needed: Micro Focus says these items need not be host variables.
- Still refused: a reference to SQLCADE or SQLSTAT (no Micro Focus page names the renamed fields); `EXEC SQL INCLUDE SQLCA` with GEN-SQLCA (Db2 ignores it with a warning, but no Micro Focus page says so, and COBES0003 names a second SQLCA an error); other SQLCA names declared by the program (neither manual speaks of them).
- So implementing the copy is warranted, for SQLCODE and SQLSTATE at level 01 or 77 with the Db2 pictures above.

Searched without result (2026-12-23):

- ibm.com/docs, Db2 13 and 12 (`/docs/api/v1/content/SSEPEK_13.0.0/...`, `/docs/en/SSEPEK_13.0.0/pdf/db2z_13_apsgbook.pdf`, `db2z_13_sqlrefbook.pdf`, the topic URLs): 403 to curl, with and without browser headers.
- web.archive.org (availability API and CDX for `db2z_sqlstandardlanguage`): "Temporarily Offline".
- public.dhe.ibm.com `ps/products/db2/info/vr{11,12,13}/pdf/en_US/db2z_<v>_{apsgbook,sqlrefbook}.pdf`: 404.
- publib.boulder.ibm.com `epubs/pdf/`: `dsnsqo00`, `dsnapo00`, `dsnsqq00`, `dsnapq00`, `dsnsqp03`, `dsnapp03` 404. Found there, besides the two kept: DB2 10 (`dsnsqm00`, `dsnapm00`), DB2 11 (`dsnsqn00`, `dsnapn00`) and Db2 12 editions -00 and -01; the latest Db2 12 editions (-02) were kept.
- Micro Focus pages in `reference/micro-focus/` (all versions) for `STDSQL`, `SQLCADE` and `SQLSTAT`: only GUID-F3AFCCF2 and its English copies; SQLCADE nowhere.
- BKDBDBDATAS003, BKDBDBDATAS004: nothing on pictures of SQLCODE or SQLSTATE.

<a id="openesql-numbers-into-characters"></a>

## OpenESQL: statements of SQL Server and Db2 with a password

Question: which clauses, functions and procedures take a password, so that it is hidden in what is shown.

- SQL Server: the sources of the Transact-SQL reference, `github.com/MicrosoftDocs/sql-docs` at commit 28064c4cdbf77365b03bc3d8a988d23f1cbd4a69 (2026-12-28). All pages of `docs/t-sql` and `docs/relational-databases/system-stored-procedures` were searched for `passw`, `secret`, `passphrase`, `pass_phrase`, and the syntax of the procedures for parameters with `passw`, `pwd`, `secret`, `provstr`.
  - The rows are in `crates/cobaltite-core/src/password/rows.txt`; the places of the arguments are counted from the syntax of each page.
  - `KEY_SOURCE` and `IDENTITY_VALUE`: "Anyone with these values can re-create the key and decrypt your data" (CREATE SYMMETRIC KEY).
  - Values which are given with a dynamic text: EXECUTE (`EXEC ('...', value) AT`), sp_executesql, sp_prepexec, sp_execute.
- Db2 11.5 (Linux, UNIX, Windows): SQL Reference, 2023-02-07, `ibm/db2-11.5-sql-reference.pdf` (PDF pages): ENCRYPT p. 373, DECRYPT_BIN and DECRYPT_CHAR p. 367, SET ENCRYPTION PASSWORD p. 1881, CREATE SERVER pp. 1376 to 1380, user mappings pp. 953 and 1561 to 1563, connect string pp. 1224 and 1227, external tables pp. 705, 706, 1149, 1150. `WITH HINT` is no secret: GETHINT gives it to who reads the data (p. 384).
- Db2 12 for z/OS: SQL Reference, SC27-8859-02 (PDF pages): ENCRYPT_TDES p. 488, DECRYPT_BIT, DECRYPT_CHAR and DECRYPT_DB p. 479, SET ENCRYPTION PASSWORD p. 2316, SOAPHTTPNC and SOAPHTTPNV p. 600, HDFS_READ p. 2966, JAQL_SUBMIT p. 2976, the procedures ADMIN_COMMAND_UNIX p. 755, ADMIN_JOB_CANCEL p. 820, ADMIN_JOB_FETCH p. 823, ADMIN_JOB_QUERY p. 827, ADMIN_JOB_SUBMIT p. 831, ADMIN_TASK_ADD p. 835, DSNLEUSR p. 955.
- `www.ibm.com/docs` answers 403 to scripts. The PDF of 11.5 is on `public.dhe.ibm.com`.
- Not searched: PostgreSQL, MySQL and Db2 for i.

## OpenESQL: a FETCH of a cursor which is not open, and a NULL without an indicator

- SQLSTATE of the `FETCH`: pih1742952490398 (`ANSI92ENTRY`, Enterprise Developer 11.0 and 12.0) has 24000, with `ODBCV3` 07005, and no SQLCODE. hqm1742952528237 (SQLCODE Values) has no code for it.
- SQLCODE: rbd1742951809525, doc1742951802502 and xkm1742952785860 of Enterprise Developer 12.0 (the default SQLCODE mappings) have `-19519,-501,24501` and `-19516,-502,24502`. -501 is "THE CURSOR IDENTIFIED IN A FETCH OR CLOSE STATEMENT IS NOT OPEN" (Db2 12 for z/OS, Application Programming and SQL Guide SC27-8845-02, page 215 of the file).
- The Japanese page of `ANSI92ENTRY` (HRDBRHSQLO05 of 10.0) has "a cursor which is not open" twice, the second time with -19516 and 07005. The English page has "on an opened cursor" and `OPEN` there, which agrees with the text of -19516, "Cursor is duplicated"; the English one is taken.
- NULL: wyi1742952484157 (`FETCH`; 9.0: heq1743705265507) has the SQLCODE, the SQLSTATE and `SQLWARN2`. The text of -19425, "NULL value returned but no indicator variable supplied", is in the SQLCODE table of `dbdata.htm`, column Message, of Server Express 2.0 and 4.0 SP2 (`classic`, Japanese); the same table of 12.0 (hqm1742952528237) and of Server Express 5.1 has no line for it.
- Searched without result: what the host variable has then, and a NULL in `SELECT INTO` (ahi1742952516498): all pages of 12.0 with "null" or "indicator"; all `db*.htm` of Server Express 2.0 and 4.0 SP2 (`classic`), Net Express 5.0 and 5.1 WP1, with `dbhost.htm` ("Indicator Variables", "Null Values"). Their examples use an indicator, or only insert.
- The web, five queries in English, Japanese and Chinese ("OpenESQL FETCH null value host variable without indicator variable contents", the text of -19425 in quotes, "OpenESQL SELECT INTO NULL no indicator variable SQLSTATE 22002", and the same in Japanese and Chinese): Yahoo! JAPAN gave copies of the pages above (`SE/books/dbdata.htm`, `SE50/dbhost.htm`, `HRDBRHESQL0I`) and pages of other vendors. Bing gave nothing on the subject to a script, DuckDuckGo asked for a check, which was not passed. Without a browser: the one of the agents did not start.
- Without `ANSI92ENTRY` no page tells what a `FETCH` or a `CLOSE` of a cursor which is not open gives. The examples of `OPEN`, `CLOSE`, `FETCH` and `DELETE (Positioned)` do not show it.

## A host variable with a subscript

No precompiler whose manual is at hand takes one, so it is refused.

- **OpenESQL**: Host Variable Groups and Indicator Arrays (iwu1742952492283 of Visual COBOL 12.0; the same text in `dbedb2.htm` of Net Express and Server Express): "subscripting is not allowed in SQL statements". COBES0124 (njz1743377762425 of Visual COBOL 10.0, GUID-F6FF1760 of 3.0 to 8.0, HRDBRHSQLE01): "should not be defined in EXEC SQL statement using a subscript", of the host and the indicator variable. No page has an example with a subscript in EXEC SQL.
- **Db2 12 for z/OS**: Application Programming and SQL Guide (SC27-8845-02), p. 290: no figurative constants, symbolic characters, reference modification and subscripts in SQL statements.
- **NetCOBOL**: Language Reference V11.1 (B1WD-3304-05ENZ0), 8.3.5, rule 4: "A host variable cannot be reference modified or subscripted in an SQL statement"; the same in B1WD-3304-01ENZ0 and B1WD-3477-04ENZ0.
- **HiRDB**: its UAP Development Guide is not in `reference/`; see [HiRDB: binary host variables](#hirdb-binary-host-variables). Refused, and the message says so.

## OpenESQL: a number for a host variable of characters

No page tells what a `PIC X` host variable gets from a number, so it is refused ([openesql.md](../using/input/openesql.md)).

- Visual COBOL 12.0: SELECT INTO (ahi1742952516498) has "The data type and length of the host variable must be compatible with the value assigned to it"; SQL/COBOL Data Type Mappings (uie1742952528511) has only numeric host variables for numbers.
- The other OpenESQL pages of Visual COBOL 12.0 and Enterprise Developer 10.0, for "conversion" and "compatible": nothing on numbers as characters.
- The chapter Data Types (`dbdtyp.htm`) of Net Express 3.0, 5.0 and 6.0 and Server Express 4.0 SP2, for "convert", "conversion" and "compatible": of OpenESQL only dates and times "are converted to character representations"; for the other types a host variable is declared which maps "directly onto them". That "the database engine is able to perform some sort of conversion" is said of COBSQL alone.
- Web, with a browser: Bing (English, Japanese, Chinese, `site:docs.rocketsoftware.com`) gave no page on OpenESQL; Yahoo! JAPAN gave the Japanese edition of the same chapter; Google and DuckDuckGo asked for a check that a person searches.

<a id="procobol-configuration-files"></a>

## Pro*COBOL: the configuration files

The guides tell the name, the place, the order and that each line has one option. None has comments in such a file, or tells what becomes of a second option on a line ([Configuration files](../using/input/procobol-options.md#procobol-configuration-files)).

- Programmer's Guides 8.0.5 to 26 (26: 14.3.1, 14.3.2, 14.4.3, 14.8.8): the order, one option a line, no nesting. They call the file of 1.8 `pccob.cfg`.
- Precompilers 1.8, chapter 6, and its Table 6-2, and Getting Started for Windows 8.1.6 to 10.2 (2-2 or 2-3): `pcccob.cfg`, which is taken, as both agree. "If the file is not found, you get a warning but the precompiler continues processing" (1.8, chapter 6).
- Developer's Guide to the Oracle Precompilers 26 (`running-Oracle-precompilers.html`, Table 6-2 and the text after it): `pcbcfg.cfg` is "usually located in the $ORACLE_HOME/procob directory" on most UNIX systems, against `precomp/admin` of the Programmer's Guides of Pro\*COBOL. Those are taken, so a file in `procob` is not read from 8.0 on; CONFIG= can name it.
- Getting Started for Windows 8.1.6 to 10.2: `pcbcfg.cfg` comes with `COMP-5=` and `include=`.
- Pro\*C/C++ says "Any options entered on a line after the first option are ignored": another precompiler, not taken as evidence for Pro\*COBOL.

<a id="procobol-include-levels"></a>

## Pro*COBOL: INCLUDE= at more than one level

No page tells whether the folders of INCLUDE= given on the command line add to those of a configuration file or replace them, nor in which order they are searched if they add (T0248, 2026-12-23). So a member is taken only where all three readings give the same file ([input.md](../using/input/procobol-options.md#procobol-include-option)).

- Programmer's Guide 19c: 14.7.24 INCLUDE (GUID-FEDE115B) and 2.3.3.2 Search Paths (GUID-29FE45D4) order only several INCLUDE= "on the command line"; 14.3.1 orders the levels of the value of an option (command line over user and system configuration files); 14.4.3 Configuration Files ("one option, with its associated value or values" a line) says nothing of INCLUDE. The same in 26 (14.8.24).
- Programmer's Guides 8.0.5 to 26 and Precompilers 1.8 (chapter 6): the same INCLUDE text; no "accumulate", "cumulative" or "multiple INCLUDE" about options.
- Getting Started for Windows 8.1.6, 9.0, 9.2, 10.1, 10.2 (2-2 or 2-3): `pcbcfg.cfg` has `include=ORACLE_BASE\ORACLE_HOME\precomp\public`, which lets the provided `.cob` files be included "without an explicit INCLUDE= option at the command line". This fits both readings.
- Pro\*C/C++ Programmer's Guide 9.2, INCLUDE: another precompiler, with `INCLUDE=(path_1,...)` and SYS_INCLUDE; not taken as evidence for Pro\*COBOL.

## Pro\*COBOL: the language and territory of the session (T0249, 2026-12-23)

What Cobaltite does is in [input.md](../using/input/sqlca.md#the-language-and-territory-of-the-session). This is what was read, and what is still open.

- Database Globalization Support Guide 19 and 23 (`reference/oracle/dl-nls/setting-up-19.html`, `-23.html`): GUID-86A29834 (the components of NLS_LANG; "If the language is not specified, then the value defaults to AMERICAN"; "If the territory is not specified, then the value is derived from the language value"; without `_` the value "is parsed as a language name"), GUID-1344B558 ("If the NLS_LANG parameter is not set, then the server session environment remains initialized with values of NLS_LANGUAGE, NLS_TERRITORY, and other NLS instance parameters"; the same in 9.2 and 10.2), GUID-7ADAF88C (ALTER SESSION overrides them), GUID-372A5104 (equal character sets: no conversion).
- Database Reference 19, NLS_LANGUAGE (GUID-0DD64F19) and NLS_TERRITORY (GUID-161ABCAF), the same in 23 and 26: the instance value "is overridden by a client-side value if the client uses the Oracle JDBC driver or if the client is OCI-based and the NLS_LANG client setting (environment variable) is defined".
- Database Installation Guide 19, GUID-78A71337: "Oracle JDBC maps the default locale of the Java VM ... to the Oracle Database language and territory settings"; JDBC Developer's Guide 19: NLS_LANG "has no effect" on JDBC.
- NLS_LANG FAQ of Oracle (oracle.com, faq-nls-lang): item 5, `.WE8MSWIN1252` gives AMERICAN_AMERICA; item 4, `ITALIAN_.WE8MSWIN1252` gives ITALY; item 7, without NLS_LANG the values of NLS_INSTANCE_PARAMETERS. SQL*Plus User's Guide 19, 11.2 (GUID-EABC3386): the territory of the default language is AMERICA.
- Oracle8i NLS Guide 8.1.5 (1999): "If territory is not specified, the value defaults to America"; from 9.2 on "derived from the language value", and the later manuals win.

Searched without result:

- Which territory each language derives: `setting-up-19/23.html`, `loc-appendix-A-locale-data.html` (lists of languages and territories only, whose names have letters and blanks), Globalization Support Guide 19 "Customizing Locale Data" (Locale Builder names no default), the appendix of 8.1.5, the NLS_LANG FAQ (only ITALIAN, ITALY). So NLS_LANG without a territory is refused.
- Pro\*COBOL Programmer's Guide 19 (datatypes and host variables): nothing on NLS_LANG which is not set. Administrator's Reference 19 for Linux and UNIX: no default of NLS_LANG.
- 404: `19/jjdbc/JDBC-and-globalization-support.html`, `19/nlspg/programming-in-multilingual-environment.html`, `19/lnoci/oci-globalization-support.html`, `19/nlspg/database-globalization-support-guide.pdf`, `19/ladbi/setting-language-preferences-for-client-connections.html`.
- Not checked: the mapping of the locales of Java to languages and territories of Oracle (GDK LocaleMapper); Cobaltite sets the session itself after CONNECT, so it is not used.

## Pro\*COBOL: bytes as they are with the character set of the database (T0251, 2026-12-23)

ODPI-C can pass the bytes of host variables as they are: a connection takes the character set of NLS_LANG as its encoding, and then every text in and out is bytes of that set. JDBC has no such way, so Java keeps the refusal of [input.md](../using/input/sqlca.md#the-same-character-set-as-the-database). The crate oracle has the functions for it (`vendor/oracle/README.cobaltite.md`), and the Rust runtime uses them since T0252. This is what was read.

- ODPI-C (odpi-c.readthedocs.io, `structs/dpiCommonCreateParams.html`): `encoding` "Specifies the encoding to use for CHAR data ... Either an IANA or Oracle specific character set name is expected", `nencoding` the same for NCHAR; the default is `dpiContextCreateParams.defaultEncoding`, which is "UTF-8" when not set (`structs/dpiContextCreateParams.html`). The crate oracle 0.6.3 (`vendor/oracle/src/context.rs`) leaves the default, so Cobaltite connects in UTF-8 today.
- ODPI-C, the texts of a connection in that encoding: the SQL of `dpiConn_prepareStmt` ("as a byte string in the encoding used for CHAR data", `functions/dpiConn.html`), the user name and password, `dpiQueryInfo.name` (the column names), `dpiBytes.ptr` of CHAR values, and `dpiErrorInfo.message`, whose `encoding` "For OCI errors ... is the CHAR encoding used when the connection was created" (`structs/dpiErrorInfo.html`). `dpiVar_setFromBytes` takes the bytes as given (`functions/dpiVar.html`).
- The crate oracle 0.6.3 reads all of these as UTF-8 (`String::from_utf8_lossy` in `src/lib.rs` and `src/sql_value.rs`, `str::from_utf8` for CLOBs in `src/sql_type/lob.rs`) and has no setter for `encoding`. Passing bytes needs a patch: the encoding of the connector, statements from bytes, CHAR values and CLOBs as bytes, error messages and column names as bytes.
- The database's character set is known only after CONNECT (T0249's session block), but the encoding is fixed when ODPI-C connects. So the connection must take the character set of NLS_LANG always, as Pro\*COBOL's OCI does; with a different database character set Oracle then converts, not Cobaltite's tables.
- JDBC Developer's Guide 19, 4.4.3 "Class oracle.sql.CHAR" (GUID-CFA6BCB6): "All Oracle JDBC drivers handle all character data in the Java UCS2 character set. Using the oracle.sql.CHAR does not prevent conversions between the database character set and UCS2 character set"; GUID-98B72A83: "oracle.sql.CHAR is not an exact representation of the data in Oracle format. oracle.sql.CHAR is constructed from java.lang.String". Chapter 19 "Globalization Support": NLS_LANG "has no effect". So JDBC gives no bytes of the database for CHAR data; only SQL which casts to RAW (UTL_RAW) would, and that changes the statement. T0292 measured otherwise for a CHAR in the set of the database ([below](#jdbc-bytes)).
- A JA16SJIS database for the tests: gvenzl/oracle-free (the image of `tools/oracle-db.sh`) has a database made in advance and no setting of its character set (its README has none). oracle/docker-images, `OracleDatabase/SingleInstance/dockerfiles/23.26.0/Containerfile.free`, builds Oracle Free from the RPM of download.oracle.com, and its `createDB.sh` puts `ORACLE_CHARACTERSET` (default AL32UTF8) into `CHARSET` of `oracle-free-26ai.conf` before `oracle-free-26ai configure` makes the database. So `-e ORACLE_CHARACTERSET=JA16SJIS` on the first start of that image gives one. Tried on 2026-12-23 (T0253): `tools/oracle-db.sh` with `COBALTITE_ORACLE_CHARSET=JA16SJIS` builds it from commit e8be1c6e0738 with the RPM 23.26.4 (`--build-arg INSTALL_FILE_1`), and NLS_DATABASE_PARAMETERS then has NLS_CHARACTERSET JA16SJIS; tests/oracle-sjis runs against it.

<a id="jdbc-bytes"></a>

## Pro\*COBOL in Java: the bytes of CHAR and VARCHAR2 through JDBC (T0292, 2026-12-23)

The Oracle JDBC driver can keep the bytes, although its guide says that all character data goes through UCS2. It does so at a database in AL32UTF8, not at one in JA16SJIS (T0293, below). An `oracle.sql.CHAR` in the character set of the database is sent with its bytes as they are, and `getBytes` and `getCHAR` give the bytes of a column. Since T0292 the Java runtime sends the bytes of host variables this way, and since T0314 it gets those of CHAR data by `getBytes`; statement texts with such codes are still refused at a database of the set of NLS_LANG ([input.md](../using/input/sqlca.md#the-same-character-set-as-the-database)).

- Read: JDBC Developer's Guide 19 and 23 (`reference/oracle/jdbc-{19,23}-developers-guide/`), the same text in both.
  - 4.4.3 "Class oracle.sql.CHAR" (GUID-CFA6BCB6): all drivers handle character data in UCS2, and CHAR "does not prevent conversions"; its only use is "character data in the form of raw bytes encoded in an Oracle Globalization Support character set".
  - 19 "Globalization Support" (GUID-CE02B998): NLS_LANG has no effect; other character sets need orai18n.jar.
  - Neither says what `getBytes` of a CHAR column gives, nor whether `setCHAR` converts a CHAR in the set of the database.
- Measured with Oracle Database Free 23.26.4 (AL32UTF8 database) and ojdbc11 23.26.2 and 23.26.4 (test `jdbc_keeps_the_bytes_of_the_set_of_the_database`, cobaltite-cli tests/oracle.rs):
  - `setCHAR` of `new CHAR(X'8790', AL32UTF8)`, bytes which are no UTF-8, stores 87,90 (DUMP). `getBytes` and `getCHAR().getBytes()` give X'8790', `getString` U+FFFD U+FFFD.
  - `setBytes` on a VARCHAR2 binds a RAW, which the database stores as the hexadecimal characters `8790`.
  - A CHAR of another set goes through UCS2: `setCHAR` of `new CHAR(X'8790', JA16SJIS)` and of X'81E0' both store U+2252 (e2,89,92); X'ED40' and X'FA5C' both U+7E8A; X'85' is refused (ORA-17154). Without orai18n.jar a JA16SJIS CHAR is refused (ORA-17056). On the client, `new CHAR("≒", JA16SJIS)` has X'81E0'.
- Measured at a JA16SJIS database (T0293, port 1522 of `tools/oracle-db.sh`, Oracle Database Free 23.26.4, ojdbc11 23.26.4; test `jdbc_converts_the_bytes_in_ja16sjis_guid_cfa6bcb6`, cobaltite-cli tests/oracle_sjis.rs): the driver keeps no bytes there.
  - Without orai18n.jar a JA16SJIS CHAR is refused (ORA-17056), also at a database of that set.
  - With it, `setCHAR` of a JA16SJIS CHAR converts through the characters: X'8790' and X'81E0' are both stored as 81,e0, X'ED40' as fa,5c.
  - `getBytes` and `getCHAR().getBytes()` give the column in UTF-8 (X'E28992' for 81,e0, X'E7BA8A' for fa,5c), with orai18n.jar or without, so Java cannot tell X'8790' from X'81E0' in a column.
  - So `setChars` (T0292) and the fetch by `getBytes` (T0314) keep the bytes only at a database in AL32UTF8. Used (T0323): Java takes the driver to keep them only at AL32UTF8 (`CobolDatabase.DRIVER_KEEPS`, the only set measured to); at a database in JA16SJIS it sends and gets texts as characters and refuses what would differ from `run`, and each program of tests/oracle-sjis does what `run` does or is refused in Java.
- Used (T0292): at a database of the set of NLS_LANG, Java binds the text of a host variable whose bytes are not ASCII as an oracle.sql.CHAR of those bytes (`Bind.sent`, `setChars` in `CobolDatabase.java`). Its log writes these bytes, and the text of a statement with its codes, as the log of ODPI-C does (`dynamic_text_with_other_codes_in_java_guid_372a5104`). Still refused there: codes in the texts of statements, and host variables in blocks of PL/SQL.
- Used (T0314): `getBytes` of CHAR, VARCHAR2 and LONG columns, of the texts of RETURNING (`getReturnResultSet`) and of OUT bind variables of blocks and CALL (`CallableStatement.getBytes`), as `Value.chars`; tests/oracle/samecharset-bytes.cbl checks each against `run` on 1521 (AL32UTF8).
- Searched for the text of a statement as bytes (T0314): the JDBC Developer's Guide 19 and 23 (`reference/oracle/jdbc-*`, chapters 4 and 19) have only `prepareStatement` and `prepareCall` with a `java.lang.String`, and say that all drivers handle character data in UCS2 (GUID-CFA6BCB6); no form of the text in bytes, so codes in it stay refused at a database of the set of NLS_LANG.

<a id="plane16-ja16sjis"></a>

## Pro\*COBOL: characters which JA16SJIS does not have (T0289, 2026-12-23)

Oracle converts a character which JA16SJIS does not have, also one of the private use planes 15 and 16, to the replacement character X'8148'. Cobaltite's table does the same, so no refusal is kept for these planes.

- Searched first: the Database Globalization Support Guide 19 and 23 give no mapping of JA16SJIS (Table A-4 only names the set), and no conversion of supplementary characters to it.
- Measured on Oracle AI Database 26ai Free 23.26.4 (gvenzl/oracle-free:23-slim, AL32UTF8, NCHAR AL16UTF16), 2026-12-23:

| Character | `UTL_I18N.STRING_TO_RAW(UNISTR(..), 'JA16SJIS')` | `CONVERT(TO_CHAR(..), 'JA16SJIS', 'AL32UTF8')` |
| --- | --- | --- |
| U+100041 (plane 16) | 8148 | 81,48 |
| U+F0000 (plane 15) | 8148 | |
| U+1F600 (emoji) | 8148 | |
| U+0E01 (Thai, BMP) | 8148 | |
| U+3042 (control) | 82A0 | |
| U+E000 (BMP private use) | F040 | |

- `TO_CHAR` of the plane-16 character gives X'8148' too, so the conversion from AL16UTF16 through the database set gives the same.
- Test: `characters_which_ja16sjis_does_not_have_are_x8148_guid_372a5104` (sql/oracle.rs) repeats this through the connection in JA16SJIS and checks Cobaltite's table against it.

<a id="procobol-sql-text-not-nls"></a>

## Pro\*COBOL: SQL text when the source encoding is not the NLS_LANG set (T0301, 2026-12-23)

Pro\*COBOL does not convert the SQL text from the encoding of the source: Oracle's pages take the statement to be in the client character set of NLS_LANG, and Pro\*COBOL has no option which names an encoding of the source. With NLS_LANG in UTF8 or AL32UTF8 a source with characters above ASCII is outside what Pro\*COBOL supports. For the other pairs of sets no Pro\*COBOL page says what happens. Host variables are taken as bytes of the NLS_LANG set and converted by Oracle.

- **Pro\*COBOL and Unicode.** "Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code." (Programmer's Guide 11.1, B28428-03, 4-30; the same in 11.2 to 23; 19, 4.9, GUID-E8EED541; 26, 4.10). Japanese 19: 「ロケールにUTF8を設定する場合は、ASCIIコードのみを使用してソース・コードを記述する必要があります」. Not in 8.0.5 to 10.2. The page says "locale", not NLS_LANG; the name UTF8 is the Oracle name of the set.
- **The statement is in the client character set.** "Being part of a SQL or PL/SQL statement, the text of any literal, with or without the prefix N, is encoded in the same character set as the rest of the statement. On the client side, the statement is in the client character set, which is determined by the client character set defined in NLS_LANG, or specified in the OCIEnvNlsCreate() call, or predefined as UTF-16 in JDBC. On the server side, the statement is in the database character set." and "When the SQL or PL/SQL statement is transferred from client to the database server, its character set is converted accordingly." (Database Globalization Support Guide 19, E96349-17, "NCHAR String Literal Replacement", GUID-50BE1BB8; the same in 10.2, B14225-02, and in the 23 page, G43222-10).
- **Other product, Pro\*C/C++.** "Pro*C/C++ does not use the Unicode OCI API for SQL text. As a result, embedded SQL text must be encoded in the character set specified in the NLS_LANG environment variable." (Globalization Support Guide 19, "Pro*C/C++ Programming with Unicode", GUID-302CBDBC; the same sentence in 9.2, A96529-01, and 10.2, B14225-02, and in the 23 page). The Globalization Support Guides of 9.2, 10.2, 19 and 23 do not name COBOL anywhere; that Pro\*COBOL's SQLLIB does the same is an inference.
- **NLS_LANG labels, it does not convert.** "The character set defined with the NLS_LANG parameter does NOT CHANGE your client's character set. It is used to let Oracle know what character set you are USING on the client side, so Oracle can do the proper conversion." (Oracle, NLS_LANG FAQ, faq-nls-lang). "When these settings are the same, Oracle Database assumes that the data being sent or received is encoded in the same character set as the database character set, so character set validation or conversion may not be performed. This can lead to corrupt data if the client code page and the database character set are different" (Globalization Support Guide 19, GUID-372A5104).
- **Host variables.** The table of 4.9.7 "Working With New Options" gives the "character set of host variables" of PIC X as NLS_LANG, or NLS_NCHAR with CHARSET_PICX=NCHAR_CHARSET when NLS_NCHAR is set (Programmer's Guide 19, GUID-1AEFC772). CHARSET_PICX: "the PIC X bind or define buffer is converted according to server-side Database Character Set" (19, 14.7.4, GUID-580951D4; CHARSET_PICN 14.7.5, GUID-974C52A4). No page converts a host variable from the encoding of the source; a VALUE literal is what the COBOL compiler made of the source bytes.
- **Options.** The options of chapter 14 (19: ASACC to XREF, CHARSET_PICX, CHARSET_PICN, NLS_LOCAL, PICX, PICN_ENDIAN) have none for the encoding of the source; NLS_LOCAL is about blank padding of multibyte host variables (14.7.35). Pro\*COBOL has no NLS_CHAR (that is Pro\*C).
- **Searched without a result.**
  - Programmer's Guides 8.0.5, 9.2, 10.2, 11.1, 11.2, 12.1, 12.2, 19 and 26 (PDF in `reference/oracle/`) and the Japanese HTML of 19, for NLS_LANG, Globalization, character set, Unicode, code page, source, convert: only the pages above. 4.8 "Globalization Support" (GUID-77DA3012) says the set of NLS_LANG "specifies the encoding scheme used for the terminal"; 4.9.2 (GUID-B1D97B84) only gives the form N'...'.
  - Globalization Support Guide 19, "Supporting Multilingual Databases with Unicode" (https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/supporting-multilingual-databases-with-unicode.html): nothing on precompilers.
  - OCI Programmer's Guide 19, "OCI Programming Basics" and "Statement Functions" (`lnoci/OCI-programming-basics.html`, `lnoci/statement-functions.html`): OCIStmtPrepare2 gives the statement text and its length, no character set.
  - The 26 URL of "Programming with Unicode" (`.../26/nlspg/programming-with-unicode.html`) answers the same bytes as the 23 URL.
  - Web searches, 2026-12-23: "Pro*COBOL NLS_LANG source code character set embedded SQL text Shift-JIS" and 「Pro*COBOL ソースコード 文字コード NLS_LANG 埋込みSQL 変換 SJIS UTF8」: only the Programmer's Guides, Micro Focus pages on COBLANG and the NLS_LANG FAQ. My Oracle Support needs a login and was not tried.
- **Where the pages are.** Saved in `reference/oracle/dl-nls/`: `programming-with-unicode-19.html`, `-23.html`, `-10.2.htm`, `-9.2.htm` and `faq-nls-lang.html` (from https://docs.oracle.com/en/database/oracle/oracle-database/19/nlspg/programming-with-unicode.html, the same for 23, https://docs.oracle.com/cd/B19306_01/server.102/b14225/ch7progrunicode.htm, https://docs.oracle.com/cd/B10501_01/server.920/a96529/ch6.htm and https://www.oracle.com/database/technologies/faq-nls-lang.html).
- **What this means for Cobaltite.**
  - Never convert the SQL text from the encoding of the source to the NLS_LANG set: no page does it.
  - NLS_LANG UTF8 or AL32UTF8 and a statement with a character above ASCII from a source in another encoding: refuse, citing GUID-E8EED541 (and GUID-302CBDBC).
  - Other pairs (for example a source in EUC and NLS_LANG JA16SJIS): the statement is taken as bytes of the NLS_LANG set (GUID-50BE1BB8), so sending the source bytes labeled as that set is what the pages describe, but a text which is not valid in that set is not described anywhere; refusing non-ASCII statement text whenever the two sets differ is the safe reading.
  - Host variables: the bytes as they are, labeled as the NLS_LANG set (GUID-1AEFC772), as T0251 does.

<a id="procobol-orasfnmc-bytes"></a>

## Pro\*COBOL: the bytes of the file name in ORASFNMC (T0319, 2026-12-23)

No Pro\*COBOL page says in which bytes ORASFNMC holds the file name. Cobaltite takes the bytes of the name in the encoding of the source, as a literal has them, cut before a character, and marks the field not known where a character has no code or more than one ([input.md](../using/input/sqlca.md#the-oraca)).

- **What the Guide says.** "This string field holds the filename. At most, the first 70 characters are stored." and ORASFNML "holds the length of the filename stored in ORASFNMC" (Programmer's Guide 19, E96466-02, 8.4.5.9, 8-23); PIC X(70) in Figure 8-3 (8-20). Japanese 19 (F16159-02, `error-handling-and-diagnostics.html`): 「先頭から最長70文字分が保存されます」.
- **Why not NLS_LANG.** The name is that of the precompiled file, which only the generated program has when SQLLIB fills the ORACA; no data of the database is involved, and no page converts the program's own data to NLS_LANG.
- **Searched without a result.** Programmer's Guide 19 (English PDF and Japanese HTML): "ORASFNM", "filename", "file name", "INAME", "NLS_LANG"; no word on the generated code that holds the name, nor on its encoding.

<a id="ja16sjis-round-trip"></a>

## Pro\*COBOL: the codes of JA16SJIS where tables of Shift-JIS differ, and bytes which are none (T0328, 2026-12-23)

At a database in JA16SJIS with NLS_LANG in JA16SJIS, Oracle keeps every byte, also those which are no character, and `run` and compiled do the same; Java gets what the server converts to UTF-8, so it refuses what it cannot know, but it cannot see a first byte dropped at the end of a text.

- Searched first, Database Globalization Support Guide 19 (E96349-17), saved in `reference/oracle/dl-nls/`:
  - Table A-4 "Recommended ASCII Database Character Sets" (GUID-9529D1B5): JA16SJIS is "Shift-JIS 16-bit Japanese", MB, ASCII, UDC; JA16SJISTILDE "The same as JA16SJIS except for the way that the wave dash and the tilde are mapped to and from Unicode". The 23 guide says the same.
  - "Character Sets" of Appendix A (GUID-344E34CA): "Oracle Database does not document individual code page layouts"; the repertoire and code points are in Oracle Locale Builder. So the mapping of X'815F', X'817C', X'8191', X'8192' and X'81CA' is not in any guide; it was measured (`sql/nls.rs`, T0251).
  - "Character Sets with User-Defined Characters" (GUID-EB114CE0): Shift-JIS has 1880 code points for user-defined characters, X'F040' to X'F9FC' (Table 12-1), and JA16SJIS has 1880 (Table 12-2); "User-Defined Character Cross-References Between Character Sets" (GUID-F40ADCD2): "the Shift-JIS UDC value F040 and the IBM Host UDC value 6941 are mapped to the same Unicode PUA value E000".
  - "Data Conversion for Thin Drivers", Table 7-6 (Programming with Unicode, GUID-B53EF51C): for CHAR data of a database whose set is not US7ASCII, WE8ISO8859P1, WE8DEC or WE8MSWIN1252, "conversion between the UTF-16 encoding of a Java string and UTF-8 happens in the thin driver. Then, conversion between UTF-8 and the database character set happens in the database server."
- Measured on Oracle AI Database Free 23.26.4 in JA16SJIS (port 1522 of `tools/oracle-db.sh`), each code put in by `UTL_RAW.CAST_TO_VARCHAR2` and from a host variable, then fetched (tests/oracle-sjis `round-*`, `invalid-*`):

| Bytes | Stored | `run`, compiled | JDBC getString | Java |
| --- | --- | --- | --- | --- |
| 8160 815F 817C 8191 8192 | the same | the same | U+301C U+FF3C U+FF0D U+FFE0 U+FFE1 | the same bytes |
| F040 F9FC | the same | the same | U+E000 U+E757 | the same bytes |
| 81CA | 81CA | 81CA | U+FFE2 | refused: also X'EEF9', X'FA54' |
| 8540 | 8540 | 8540 | U+FFFD U+0040 | refused |
| 81AD | 81AD | 81AD | U+FFFD | refused |
| 8220 | 8220; 82 from a host variable, which strips the blank (PICX=VARCHAR2) | the same | U+FFFD | refused |
| EAA7 | EAA7 | EAA7 | U+4953 | refused |
| 4182 | 4182 | 4182 | U+0041 | X'4120': not yet |
| 82 | 82 | 82 | NULL | not yet |

- The characters which JDBC gets are those of `sql/nls.rs`, which were taken by UTL_I18N: CP932 and JA16SJIS agree on all codes tested but X'8160'.
- The defect: the server drops a first byte of JA16SJIS at the end of a text when it converts to UTF-8, and gives NULL for one alone, which Java cannot see in the value it gets; the column Java above is as T0328 found it. Queries now get the stored bytes from the server (T0337) and texts of host variables go as RAWs in `UTL_RAW.CAST_TO_VARCHAR2` (T0350), so `invalid-*` are the same in Java as in `run`, and `JAVA_NOT_YET` of tests/oracle_sjis.rs is empty. RETURNING and what a block gives back in a host variable come as their bytes too (DUMP, UTL_RAW.CAST_TO_RAW, T0353); LONG columns, columns of cursor variables, host tables which a block gives back and CALL with a text, which no wrap reaches, are refused, as the driver gives them only as characters ([java.md](../translation/java.md)).
- Tests: `two_codes_of_one_character_in_ja16sjis` and `jdbc_gets_what_the_server_converts_guid_b53ef51c` (apps/cobaltite-cli tests/oracle_sjis.rs).

<a id="jdbc-stored-bytes-ja16sjis"></a>

## Pro\*COBOL in Java: a JDBC way to the stored bytes of CHAR data at a JA16SJIS database (T0334, 2026-12-23)

No setting of the thin driver gives the stored bytes of CHAR data at a JA16SJIS database. The server can give them: `UTL_RAW.CAST_TO_RAW` around each CHAR and VARCHAR2 column of the query returns every stored byte, X'4182', X'82' and X'8790' included.

- Searched, Oracle Database JDBC Developer's Guide 19:
  - 21.2.3 "About Defining Column Types", Table 21-1 (GUID-4E1011BD): a CHAR or VARCHAR2 column can be defined as CHAR or VARCHAR only, not as a binary type. `defineColumnType` is deprecated since 12.1.
  - 19 "Globalization Support" (GUID-CE02B998) and 4.4.3 "Class oracle.sql.CHAR" (GUID-CFA6BCB6), already in `reference/oracle/jdbc-19-developers-guide/`: no property that sets the character set of the client.
  - The Javadoc of `oracle.jdbc.OracleConnection`, 19 and 23: no documented property for the character set of the client. The class has the property `JDBCDriverCharSetId`, which is not in the Javadoc.
- Searched for the server side: PL/SQL Packages and Types Reference 19, UTL_RAW, "CAST_TO_RAW Function" (GUID-E837A246): "The data itself is not modified in any way, but its datatype is recast to a RAW datatype". Also SQL Language Reference 19:
  - DUMP (GUID-A05793C9): `start_position` and `length` select bytes of the internal representation.
  - SUBSTR (GUID-C8A20B57): SUBSTRB counts bytes.
  - SELECT (GUID-CFA006CA): `subquery_factoring_clause` with a list of column aliases.
- Measured on Oracle AI Database Free 23.26.4 in JA16SJIS (port 1522), with ojdbc11 23.26.4, without and with orai18n.jar:

| Way | X'4182' | X'82' | X'8790' |
| --- | --- | --- | --- |
| getBytes, getBinaryStream, getAsciiStream | 41 | NULL | E28992 (UTF-8) |
| defineColumnType VARBINARY, BINARY, RAW | 41 | NULL | E28992 |
| property `JDBCDriverCharSetId=832` | ORA-17056 without orai18n.jar; 41 with it | | |
| `UTL_RAW.CAST_TO_RAW(col)` | 4182 | 82 | 8790 |
| `UTL_I18N.STRING_TO_RAW(col)`, `DUMP(col, 16)` | 4182 | 82 | 8790 |

- Limits of the server route, measured:
  - A RAW has at most 2000 bytes in SQL: CAST_TO_RAW of a longer value is ORA-06502, and so is UTL_RAW.SUBSTR over it.
  - SUBSTRB turns half a character at either end into a blank, so the value cannot be cut in pieces with it: X'8790' across byte 2000 comes back as X'20' twice.
  - `DUMP(col, 16, start, length)` gives exact bytes. Its text is cut silently at 3996 characters, so at most about 1300 bytes per call. A start beyond the end gives NULL.
  - A CHAR column comes with its blanks, NULL stays NULL, and a NUMBER becomes its text.
- A query of unknown columns can be wrapped as `WITH W (C1, …, Cn) AS (<query>) SELECT …, UTL_RAW.CAST_TO_RAW(Ci), … FROM W`. Its columns come from `getMetaData` before execution, as the runtime already does for DATE and RAW. Measured:
  - It works with two columns of one name, `SELECT *`, a WITH of the query's own, UNION ALL, ORDER BY (the rows keep the order), FETCH FIRST, and bind variables.
  - FOR UPDATE inside the WITH is ORA-00907. After the outer query it works.
- More of the wrap, measured on both databases (ports 1521 and 1522) with a probe of T0337, 2026-12-23:
  - FOR UPDATE OF a column of the tables after the outer query is ORA-00904; OF its alias (Ci) works. NOWAIT, SKIP LOCKED, and ORDER BY inside the WITH with FOR UPDATE after it work.
  - A LONG column passes through the WITH. A CURSOR expression in the WITH is ORA-22902.
  - DUMP of NULL is the text `NULL`; the bytes are hexadecimal in lower case without a leading zero (`Typ=1 Len=2: a,41`).
  - `getPrecision` gives 10 for VARCHAR2(10 BYTE) and VARCHAR2(10 CHAR) alike, so the bytes of a column are not known from it.
  - Pinned by tests/oracle-sjis `raw-long`, `raw-cursor`, `raw-dynamic` and `raw-forupdate`; `raw-forupdate` checks with NOWAIT from a second connection which rows a join FOR UPDATE OF locks in `run`, which Java refuses.
- Blocks, RETURNING and sending, measured:
  - `RETURNING UTL_RAW.CAST_TO_RAW(col) INTO ?` gives the bytes; so does CAST_TO_RAW inside a block.
  - An OUT bind of a VARCHAR2 registered as VARBINARY is read as hexadecimal (ORA-06502).
  - Bytes sent with `setBytes` to `UTL_RAW.CAST_TO_VARCHAR2(?)` are stored unchanged: X'8790', X'4182' and X'82'.
- Test: `jdbc_gets_the_stored_bytes_from_the_server_only_guid_e837a246` (apps/cobaltite-cli tests/oracle_sjis.rs, probe tests/jdbc/SjisRaw.java). The Java runtime takes this route for the CHAR and VARCHAR2 columns of queries since T0337 (`CobolDatabase.raw`).

<a id="ja16sjis-first-byte"></a>

## Pro\*COBOL: a first byte of JA16SJIS without its second (T0335, 2026-12-23)

Oracle converts a first byte of JA16SJIS which has no second byte by one rule for all 55 first bytes: before a byte which cannot follow it both are one U+FFFD, at the end of the text it is dropped, alone the text is NULL. `sql/nls.rs` does the same, but refuses one alone and one before blanks at the end.

- Searched first: the Database Globalization Support Guide 19 says nothing of bytes which are no character of a multibyte set, and Oracle "does not document individual code page layouts" (GUID-344E34CA). `sql/nls.rs` took the mappings with UTL_I18N (T0251), which gives an error for a first byte at the end, so it refused it as not known.
- T0328 measured the conversion of the server to UTF-8 for the JDBC thin driver at the database in JA16SJIS (Table 7-6, GUID-B53EF51C): X'4182' is A, X'82' NULL, X'8220' one U+FFFD ([above](#ja16sjis-round-trip)).
- Measured here what Pro\*COBOL gets: OCI with NLS_LANG in JA16SJIS sends host variables to Oracle AI Database Free 23.26.4 in AL32UTF8 (port 1521 of `tools/oracle-db.sh`), and the stored bytes are read with RAWTOHEX (tests/oracle `sjisend`, `sjislead`, `sjiscut`):

| Bytes of the host variable | Stored | For |
| --- | --- | --- |
| X'41' and a first byte | 41 | each of the 55 first bytes |
| a first byte, a byte X'00' to X'3F', X'7F', X'FD' to X'FF', and A | EFBFBD41 | all 3740 (55 × 68) |
| X'85', X'86', X'EB', X'EC' or X'EF', which are no character of their own, such a byte, and A | EFBFBD, the byte (EFBFBD for X'FD' to X'FF'), 41 | all 340 |
| X'82' in `PIC X(1)` | NULL | |
| X'8220' in `PIC X(2)` | NULL: the blank is taken away first (PICX=VARCHAR2, 10.2, 14-25), then X'82' is dropped | |
| X'82A082' | E38182 | also from a block of PL/SQL |

- Refused in `sql/nls.rs`, with these measurements in the message: a first byte alone, which a database of the set of NLS_LANG keeps (GUID-372A5104) while there is no character before it to tell which bytes change; and one before blanks at the end, as Pro\*COBOL takes the blanks of `PIC X` away before it sends, and Cobaltite reads the characters first (`host_text` of sql.rs), so that the two rules would give U+FFFD where Oracle has NULL.
- T0453 (2026-12-25): the refusal before blanks is gone where the blanks are sent. CHARF, VARCHAR (as far as its length goes) and LONG send them (Pro\*COBOL Programmer's Guide 10.2, 4-23, 14-25), and Oracle converts the first byte with the first blank to U+FFFD, as before any other byte which cannot follow it: X'8220' of a CHARF `PIC X(2)` is stored as X'EFBFBD' and X'41822020' of `PIC X(4)` as X'41EFBFBD20' (tests/oracle `sjiscut`, rows 3 and 9). Cobaltite reads those bytes as they go (`decode_sent`).
  - Still refused: a text whose blanks are not known to go, such as the name of a descriptor in a host variable, which SQLLIB keeps itself (10.2, 10-12).
  - The text of a statement of dynamic SQL in a host variable was the open case. It does not reach this rule: it is read code by code (`decode_coded`), which refuses any first byte without its second, blanks after it or not. The guides say only to blank-pad the host string and that a null in it is part of the statement (12.2, 9-5; 8.0.3 and Precompilers 1.8 alike), not whether SQLLIB takes its blanks away.
  - Tests: `blanks_go_before_the_characters_are_read_14_25`, `a_first_byte_before_blanks_not_known_to_go_10_12` (interpreter and Java), `a_first_byte_without_its_second_t0335` (sql/nls.rs).
- Not measured: JA16EUC, which stays refused (GUID-344E34CA); the interpreter of PL/SQL refuses U+FFFD in any text (sql/interpreted.rs), so `sjislead` runs only with the database.
- Tests: `a_first_byte_without_its_second_t0335` (sql/nls.rs); tests/oracle `sjisend` with `sjisend.interpreter`, `sjislead`, `sjiscut`.

<a id="procobol-exec-sql-points"></a>
## Pro\*COBOL: points of EXEC SQL no manual settles (T0362, 2026-12-24)

The 27 points `USQ001` to `USQ047` of `crates/cobaltite-rules/unspecified/sql.toml` are refusals that existed before T0362, each with its page. T0362 moved them onto the registry, and retired `USQ013`, which no place reaches (unspecified-behaviour.md). What T0362 itself checked, and what it carried over unchecked, are kept apart below.

- **Checked in T0362, by reading** the Pro\*COBOL Programmer's Guide 26 (G44201-03):
  - 13.4.14 OPEN: at most 32 LOBs open; READ WRITE of a BFILE and WRITE after READ ONLY are errors; nothing on OPEN of a LOB or BFILE that is open already (`USQ006`, `USQ007`).
  - 13.4.17 WRITE and 13.4.19 polling: "Polling is begun by using FIRST, then NEXT to write subsequent pieces. The LAST keyword is used to write the final piece"; "No offset is needed in the LOB WRITE NEXT". Nothing on ONE or FIRST during a polling write, NEXT without FIRST, or NEXT and LAST with an offset (`USQ001` to `USQ003`).
  - 5.3.3 DML Returning Clause: the clause and its host variables; nothing on a statement that returns no row (`USQ013`).
- **Checked in T0362, by phrase search** of the guides 8.0.5 to 26 in `reference/oracle/` as text: "already open" occurs only for cursors and a PL/SQL sample; "without flushing" only for buffered INSERT (26, 7.15). The hits of the other phrases ("SQLDNUM", "RETURNED_LENGTH", "02112", "ORA-01405", "SQLROWIDGET") were counted, not read.
- **Carried over, not re-checked in T0362**: the pages which the refusal texts cite, written when each refusal was made: Pro\*COBOL Programmer's Guide 10.2 (13-5, 13-11, 13-16, 8-9, 8-20, 10-11 to 10-19, 11-5 to 11-9, 14-30), 23 (7-6, 8-9), the Programmer's Guide to the Oracle Precompilers 1.8, the Error Messages manuals (`USQ017`), the SQL Reference of Db2 for z/OS (`USQ029`) and the OpenESQL pages of Visual COBOL 11.0 (`USQ033`, `USQ044`, `USQ046`, `USQ047`).
- **Open**: reading those pages in the other releases, and a search of docs.oracle.com for the LOB points.
- **Measured in T0380 (2026-12-25)** on Oracle Database Free 23.26.4, in the task container, with DBMS_LOB in SQL\*Plus and with a program run with the database (`lob_points_measured_usq006_usq007_usq008`): the values of `USQ006` to `USQ008` in [unspecified behaviour](../unspecified-behaviour.md#points-of-exec-sql). Also measured there: the second OPEN of a BFILE counts once of SESSION_MAX_OPEN_FILES (10: nine other locators opened, the tenth got ORA-22290), and DBMS_LOB.GETLENGTH gives the length of an unopened BFILE. Of an unopened BFILE, DBMS_LOB.READ from beyond the end (offsets 6 and 20 of a file of 5 bytes) gave ORA-22289 FILEREAD and LOADFROMFILE of 3 from offset 20 ORA-22289 LOADFROMFILE; LOADFROMFILE of an amount of 0 gave ORA-21560, opened or not; READ beyond the end of an opened BFILE gave NO_DATA_FOUND. DBMS_LOB.FILECLOSEALL with no file open gave ORA-22289 (FILECLOSEALL).
- **T0471 (2026-12-25)**: the errors of LOAD FROM FILE of an amount of 0 and FILE CLOSE ALL with no BFILE open are documented, not unspecified.
  - Pro*COBOL Programmer's Guide 10.2, 13-4, Table 13-1: the statements are "a functional equivalent to the PL/SQL interface", LOADFROMFILE() for LOAD FROM FILE and FILECLOSEALL() for FILE CLOSE ALL. 13-12 and 13-14 say nothing of the two cases.
  - PL/SQL Packages and Types Reference 19, DBMS_LOB (`reference/oracle/plsql-packages-19/DBMS_LOB.html`): FILECLOSEALL raises UNOPENED_FILE "No file has been opened in the session" (GUID-027FBE8C); LOADFROMFILE raises INVALID_ARGVAL for an amount below 1 (GUID-25F5EE35), and only positive, nonzero amounts are permitted (Rules and Limits, GUID-4D20E628); UNOPENED_FILE is 22289 and INVALID_ARGVAL 21560 (Exceptions, GUID-35960696).
  - Measured on Oracle Database Free 23.26.4 (task container, SQL\*Plus): FILECLOSEALL gave no error after a FILEOPEN and FILECLOSE, again after that, after a FILEOPEN which failed (ORA-22288) and after a ROLLBACK; and in the program of `lob_points_measured_usq006_usq007_usq008`, none for a second FILE CLOSE ALL after one which closed the only open BFILE. So "opened in the session" is meant as written.
  - The OCI functions which a Pro*COBOL program calls (OCILobLoadFromFile2, OCILobFileCloseAll) are not in `reference/`; the guide names the DBMS_LOB routines, which `run` with a database sends.
- **T0481 (2026-12-25)**: COPY of an amount of 0 is documented too, and what comes first was measured.
  - PL/SQL Packages and Types Reference 19, DBMS_LOB, COPY Procedures (GUID-092C14BA): INVALID_ARGVAL for an amount below 1; COPY() is the equivalent of LOB COPY (Pro*COBOL Programmer's Guide 10.2, 13-4, Table 13-1).
  - Measured on Oracle Database Free 23.26.4 (task container, a block of DBMS_LOB in SQL\*Plus, each case rolled back):

    | Call | Result |
    | --- | --- |
    | COPY, amount 0, into a row locked by FOR UPDATE | ORA-21560 (position 3), the target unchanged |
    | COPY, amount 0, into a LOB opened READ ONLY | ORA-21560 (position 3) |
    | COPY, amount 2, into a LOB opened READ ONLY | ORA-22294 |
    | COPY, amount 0, into a row not locked | ORA-21560 (position 3) |
    | COPY, amount 2, into a row not locked | ORA-22920 |
    | COPY, amount 0, dest_offset 0 | ORA-21560 (position 4) |
    | LOADFROMFILE, amount 0, of a file which does not exist | ORA-21560 (position 3) |
    | LOADFROMFILE, amount 2, of a file which does not exist | ORA-22289 (LOADFROMFILE) |
    | LOADFROMFILE, amount 0, into a LOB opened READ ONLY, the BFILE opened or not | ORA-21560 (position 3) |
    | LOADFROMFILE, amount 2, into a LOB opened READ ONLY, the BFILE opened | ORA-22294 |
    | LOADFROMFILE, amount 0, into a row not locked | ORA-21560 (position 3) |

  - So the amount of 0 is checked before the lock, the mode and the file; the offsets come before it, but Cobaltite refuses an offset of 0 already. ORA-22294 and ORA-22920 are not in the DBMS_LOB page, which only says "an error is returned" for a write to a LOB opened READ ONLY (OPEN, Note), so the answers refused those cases with a larger amount; T0508 made them the points `USQ060` and `USQ061` (below).
  - COMMIT or ROLLBACK ... RELEASE "logs off the database" (Pro*COBOL Programmer's Guide 10.2, 3-11 for COMMIT, 3-12 for ROLLBACK). A statement before the next CONNECT has no session; the answers refuse FILE CLOSE ALL there, where they gave ORA-22289 before. What SQLLIB gives then was not measured: the precompiler is no allowed source.
- **`USQ060` to `USQ062`, T0508 (2026-12-25)**: COPY and LOAD FROM FILE of more than 0 into a LOB opened READ ONLY, into a row which is not locked, or into a temporary LOB opened READ ONLY. No page names the error, so all three are points ([unspecified behaviour](../unspecified-behaviour.md#points-of-exec-sql)), with the values measured here.
  - Searched: Pro*COBOL Programmer's Guide 10.2, 13-5 (the row must be locked), 13-10 and 13-14 (COPY and LOAD stop at the end of the source without an error), 13-15 (WRITE into a LOB opened READ ONLY is an error); PL/SQL Packages and Types Reference 19, DBMS_LOB: OPEN (GUID-28A86576, Note: "an error is returned"), Operational Notes (GUID-04F68159: "you must lock the row"), COPY (GUID-092C14BA) and LOADFROMFILE (GUID-25F5EE35), whose exceptions name neither error.
  - Measured on Oracle Database Free 23.26.4 (task container, a block of DBMS_LOB in SQL\*Plus, each case rolled back):

    | Call | Result |
    | --- | --- |
    | COPY, amount 2, into a LOB opened READ ONLY, CLOB and BLOB | ORA-22294; the LOB stays open and unchanged |
    | COPY, amount 2, into a row not locked, CLOB and BLOB | ORA-22920 |
    | COPY, amount 2, into a LOB opened READ ONLY whose row is not locked | ORA-22294 |
    | COPY, amount 2, of an empty source or from after its end, into a LOB opened READ ONLY or a row not locked | ORA-22294 or ORA-22920 |
    | COPY or LOADFROMFILE, amount 2, into a temporary LOB opened READ ONLY | ORA-24823 |
    | LOADFROMFILE, amount 2, into a temporary LOB opened READ ONLY, the BFILE not opened | ORA-24823 |
    | LOADFROMFILE, amount 2, into a LOB opened READ ONLY or a row not locked, the BFILE not opened or no file | ORA-22289 |
    | LOADFROMFILE, amount 2, into a row not locked, the BFILE opened | ORA-22920 |
    | LOADFROMFILE, amount 2, into a LOB opened READ ONLY whose row is not locked, the BFILE opened | ORA-22294 |
    | LOADFROMFILE of 10 from a file of 5 bytes, or from its offset 6 or 20 | ORA-22993 or ORA-22994, also into a LOB opened READ ONLY or a row not locked |
    | COPY, amount 2, into a locator got without FOR UPDATE, after a SELECT ... FOR UPDATE or an UPDATE of its row, before or after the locator was got | no error, copied |
    | the same after a SELECT ... FOR UPDATE of another row | ORA-22920 |

  - So the mode comes before the lock, and an unopened BFILE before both; a temporary LOB opened READ ONLY is another error, which comes first. The lock is that of the row when the LOB is written, whichever statement of the transaction took it; the answers know the statement which got the locator only, so after another statement which may have locked rows they refuse at every level; so does a dynamic statement of which only part of the text is known, and this is kept for each runtime context, which has its own connection (12-6). The answers take ORA-22294, ORA-22920 and ORA-24823 at `measured`, for COPY also with nothing left of the source (LOAD FROM FILE from after the end of the file gives ORA-22994 first, T0524): the guide says only that reaching the end of the source is no error (13-10, 13-14), while the mode and the lock are still errors (13-15, 13-5).
  - Also seen: LOADFROMFILE of more than is left of the file gave ORA-22993 and ORA-22994, where `run` with a database asks the length first and sends only what is left (13-14); ORA-22994 is taken in T0524 (below).
- **ORA-22994 from an offset after the end of the source, T0524 (2026-12-25)**: LOB COPY and LOAD FROM FILE whose source offset is after the end of the source. The Database Error Messages name the error with its cause, so it is no point; the answers had copied nothing (with fillers up to the offset of the target) and `run` with a database had sent nothing.
  - Database Error Messages 19 (E95938-07), 84-38: ORA-22994 "source offset is beyond the end of the source LOB", cause "The source offset for a LOB COPY or LOB LOADFROMFILE is beyond the end of the source LOB". ORA-22993 (cause 2: "the end of the source LOB/FILE value was reached before the specified input amount was copied/loaded") is not taken: Pro\*COBOL Programmer's Guide 10.2, 13-10 and 13-14, say that COPY and LOAD then stop without an error.
  - PL/SQL Packages and Types Reference 19, DBMS_LOB: COPY (GUID-092C14BA) "It is not an error to specify an amount that exceeds the length of the data in the source LOB"; LOADFROMFILE (GUID-25F5EE35) "There is an error if the input amount plus offset exceeds the length of the data in the BFILE". Neither names the offset after the end.
  - Measured on Oracle Database Free 23.26.4 (task container, SQL\*Plus, the target of a row locked by FOR UPDATE, each case rolled back):

    | Call | Result |
    | --- | --- |
    | COPY, amount 2, from the offset 4 or 20 of XYZ, to the offset 3 or 10 of ABCDE | ORA-22994; unchanged |
    | COPY, amount 2, from the offset 1 of an empty CLOB or BLOB, to the offset 10 or 3 | no error; length 5, no fillers |
    | COPY, amount 2, from the offset 2 of an empty CLOB | ORA-22994 |
    | COPY, amount 5, from the offset 2 of XYZ, to the offset 10 | no error; `ABCDE    YZ`, BLOB with zero bytes |
    | COPY, amount 9, from the offset 3 of XYZ, to the offset 10 | no error; length 10 |
    | COPY, amount 2, from the offset 20, into a row not locked | ORA-22920 |
    | COPY, amount 2, from the offset 20, into a temporary CLOB; opened READ ONLY | ORA-22994; ORA-24823 |
    | LOADFROMFILE, amount 2, from the offset 6 of HELLO, opened | ORA-22994 |
    | LOADFROMFILE, amount 2, from the offset 1 or 2 of an empty file | ORA-22994 |
    | LOADFROMFILE, amount 2, from the offset 6, the BFILE not opened | ORA-22289 |
    | LOADFROMFILE, amount 2, from the offset 6 or 20, into a temporary LOB opened READ ONLY, the BFILE opened or not | ORA-24823 |

  - So COPY checks the mode and the lock of the target first and LOADFROMFILE the source first (T0508: ORA-22994 also into a LOB opened READ ONLY or a row not locked). The answers give ORA-22994 at these places, and `run` with a database sends COPY as it is and LOADFROMFILE with nothing left with the amount asked.
- **ORA-22292 at OPEN READ WRITE, T0523 (2026-12-25)**: OPEN READ WRITE of a LOB of a table whose row is not locked. The Database Error Messages name the error with its cause, so it is no point: the answers give it as the database does.
  - Database Error Messages 19 (E95938-07), 84-11, and 10.2, 14-43: ORA-22292 "Cannot open a LOB in read-write mode without a transaction", cause "An attempt was made to open a LOB in read-write mode before a transaction was started", action "issuing a SQL DML or SELECT FOR UPDATE command"; "Opening the LOB in read-only mode does not require a transaction".
  - Pro\*COBOL Programmer's Guide 10.2, 13-14 (OPEN) and PL/SQL Packages and Types Reference 19, DBMS_LOB, OPEN (GUID-28A86576) do not name it.
  - Measured on Oracle Database Free 23.26.4 (task container, a block of DBMS_LOB in SQL\*Plus, DBMS_TRANSACTION.LOCAL_TRANSACTION_ID shown before the OPEN, each case rolled back); the locator was got without FOR UPDATE unless said:

    | Before OPEN READ WRITE | Transaction id | Result |
    | --- | --- | --- |
    | nothing; CLOB and BLOB | none | ORA-22292 "cannot open a LOB in read/write mode without a transaction" |
    | UPDATE of a row of another table | yes | opened; a COPY into it then gave ORA-22920 |
    | SELECT ... FOR UPDATE of another row | yes | opened |
    | SELECT ... FOR UPDATE of its row (the locator) | yes | opened |
    | SAVEPOINT | yes | ORA-22292 |
    | UPDATE of no row | yes | ORA-22292 |
    | LOCK TABLE ... IN ROW SHARE MODE | yes | ORA-22292 |
    | SET TRANSACTION READ ONLY | yes | ORA-22292 |
    | an INSERT which failed (ORA-00001) | none | ORA-22292 |
    | UPDATE of a row, then CREATE TABLE and DROP TABLE | none | ORA-22292 |
    | CREATETEMPORARY, OPEN READ WRITE of it and WRITEAPPEND | none | the temporary LOB opened; then ORA-22292 |
    | OPEN READ ONLY of the same LOB | none | ORA-22292, before ORA-22293 |

  - So the transaction which the message means is one which changed or locked a row. The answers know that none did when no statement since the end of the transaction may lock rows (`lob::cannot_lock`, T0508): they give ORA-22292 there; after one which may, they refuse at every level.
- **`USQ070`, T0518 (2026-12-25)**: what a fixed host variable of `EXEC SQL VAR ... IS RAW` or `LONG RAW` gets from a RAW, or a text such as a VARCHAR2 column gives, of fewer bytes. No page tells, so it is a point ([unspecified behaviour](../unspecified-behaviour.md#points-of-exec-sql)), refused at every level: SQLLIB fills the host variable, so Oracle Database Free cannot be measured for it.
  - Searched: Pro*COBOL Programmer's Guide 10.2, 4-6 (RAW and LONG RAW are "fixed-length binary data"), 4-8 (VARRAW), Table 4-9 on 4-31, 4-18 ("Fetching Truncated Values") and 4-19 (indicator values), which speak only of a longer value; 23, 4.1.2.15 (RAW) and 4.1.2.22 (VARRAW); OCI Programmer's Guide 19c, Data Types (RAW, VARRAW: nothing on output padding).
  - Settled on the same pages, so no point: a longer RAW is cut with no error and a warning, and the indicator gets its length (4-18, 4-19; with DBMS=V7 or V8, 7-4).
- **`USQ078`, T0541 (2026-12-25)**: what the rest of the data of a host variable of `EXEC SQL VAR ... IS VARRAW` or `LONG VARRAW` gets after fewer bytes than it holds. No page tells, so it is a point ([unspecified behaviour](../unspecified-behaviour.md#points-of-exec-sql)): those bytes are not known, and a program that uses them ends there.
  - Searched: Pro*COBOL Programmer's Guide 10.2, 4-8 (VARRAW: "to get the length of a VARRAW variable, simply refer to its length field"), 4-6 (LONG VARRAW), 4-18 and 4-19 (only a longer value), 5-3, 7-4, Table 4-9 on 4-31; 19, 4.1.2.22 and 4.6.4.2 (VARCHAR on output: "Pro*COBOL sets the length field", nothing of the rest); 8.0.5, 4-13 to 4-19. None tells what the bytes after those received get.
  - Before T0541 they were set to zero bytes (a `PIC X(n)`) or to spaces (a group that got a text), which no page says.
- **`USQ055`, searched in T0144 (2026-12-25)**: what happens to changes which no COMMIT or ROLLBACK ended when a run of OpenESQL without AUTOCOMMIT ends normally. The page of the end of a program does not say it; other pages point to a rollback: [the changes at DISCONNECT and at the end of a run](#openesql-open-transaction-at-disconnect).
  - Visual COBOL 12.0, the OpenESQL pages with "rolled back": ROLLBACK (gmp1742952484448), SET AUTOCOMMIT (obl1742952483734), SQLCLRTRANS (enc1742952483561), OPTION (pdc1742951808147), Embedded SQL statements (wmr1742952513950), SAVEPOINT (xtr1742952483652). None is about the end of a run.
  - INIT (ibk1742952485065): PROT "protects the database when an application terminates abnormally", that is, only an abnormal end.
  - Database Connections (nbj1742952474252): the rollback of INIT is for an abnormal end; for an implicit connection "OpenESQL automatically disconnects from the data source when the program terminates", without saying whether the open transaction is committed or rolled back.
  - Visual COBOL 11.0 (Japanese): AUTOCOMMIT (HRDBRHSQLO06), ESQLVERSION (HRDBRHSQLO0K); TRANSACTION (GUID-89019343) gave no page on amc.rocketsoftware.co.jp.
  - Server Express 4.0 SP2 and Net Express 4.0 (`dbesql.htm`), Server Express 2.0 (`dbembe.htm`): only AUTOCOMMIT and ROLLBACK.
  - What a transaction changed (T0521, 2026-12-25): PostgreSQL gives a transaction its id also for `SELECT ... FOR UPDATE`, which only locks rows, so `txid_current_if_assigned` cannot tell a lock from a write; the message says "wrote or locked rows". MySQL commits before and after a definition ("Statements That Cause an Implicit Commit", 15.3.3 of the MySQL 8.4 Reference Manual, https://dev.mysql.com/doc/refman/8.4/en/implicit-commit.html, read 2026-12-25): DDL, and GRANT, REVOKE, TRUNCATE TABLE; not CREATE or DROP TABLE with TEMPORARY.
- **`USQ058`, searched in T0509 (2026-12-25)**: what CONNECT RESET (or DISCONNECT) does with changes of its connection which no COMMIT or ROLLBACK ended. The pages of the two statements do not say it; the release notes of 10.0 point to a rollback: [the changes at DISCONNECT and at the end of a run](#openesql-open-transaction-at-disconnect).
  - CONNECT (bcj1764777205979 of Visual COBOL 12.0 for Linux/UNIX): "Resets (disconnects) the specified connection", nothing about the transaction.
  - DISCONNECT (iij1742952484981 of Enterprise Developer 12.0; HRDBRHESQL0D of Visual COBOL 11.0, Japanese; `rhesql0d.htm` of Server Express 5.1 WrapPack 2): "Closes the connection(s) to a database. In addition, all cursors opened for that connection are automatically closed", nothing about the transaction.
  - Database Connections (nbj1742952474252): the rollback of INIT=PROT is for an abnormal end only.
  - Server Express 4.0 SP2 (`dbesql.htm`, `dbembe.htm`): most examples disconnect after COMMIT or after an error; those which do not are in [the section named above](#openesql-open-transaction-at-disconnect).
  - SQLDisconnect in the ODBC reference: with a transaction open it returns SQLSTATE 25000, the transaction is unchanged and the connection stays open. Nothing is left to the driver.
- **`USQ059`, searched in T0509 (2026-12-25)**: which of the two texts of -19701 ("NULL connection name" or "Connection name not found") and of -19702 ("Connection name not found" or "Attempt to close non-existent connection") comes when. Every version gives both with "or", and no other page names them.
  - SQLCODE Values: hqm1742952528237 (Visual COBOL and Enterprise Developer 12.0 messages), dxt1743377759522 (10.0), dnw1743705313671 (9.0), HRDBRHESQL17 (Visual COBOL 3.0, 5.0 to 8.0; Enterprise Developer 7.0, 8.0), `rhesql17.htm` (Server Express 5.1 WrapPack 2).
  - Server Express 2.0, 2.0.11 SP1, 2.2 SP1 and 4.0 SP2 (`dbdata.htm`).
- **`USQ063`, searched in T0510 (2026-12-25)**: what EXECUTE of a prepared statement which returns a result set gives. Every page says only that it cannot be done.
  - EXECUTE: "Only statements that do not return results are permitted" (xhp1742952515067 of Visual COBOL 12.0; HRDBRHESQL0G of Visual COBOL 11.0, and 3.0, 5.0, 8.0 and 10.0, Japanese; `rhesql0g.htm` of Server Express 5.1 WrapPack 2).
  - PREPARE: "If the prepared statement is used by an EXECUTE statement, :hvar cannot contain a SQL statement that returns results" (jmt1742952515913; HRDBRHESQL0M).
  - Dynamic SQL (`dbdyna.htm` of Server Express 4.0 SP2 and 5.1 WrapPack 2): "If a dynamic SQL statement returns a result, you cannot use the EXECUTE statement. Instead, you must declare and use a cursor."
  - SQLCODE Values (hqm1742952528237): no code for it. Only EXECUTE IMMEDIATE says what it does with results: discarded, +1 if rows came (ezh1742952515167).
- **`USQ064`, searched in T0510 (2026-12-25)**: what a text of dynamic SQL with what it cannot have, or USING with another number of host variables than parameter markers, gives. The pages say what is not allowed, not what happens.
  - PREPARE (jmt1742952515913; HRDBRHESQL0M): no host variables or comments, no SELECT INTO, no keywords exclusive to Embedded SQL.
  - EXECUTE IMMEDIATE (ezh1742952515167; HRDBRHESQL0H): no parameter markers or host variables.
  - EXECUTE (xhp1742952515067; HRDBRHESQL0G) and OPEN (xth1742952515813; HRDBRHESQL0L): the numbers "must match".
  - SQLCODE Values (hqm1742952528237): -19199, "ESQL Keyword(s) detected in PREPARE/EXECUTE IMMEDIATE statement", without the keywords; -19313, "Too few host variables", without saying when; -19957, "Statement text not found or empty", which an empty text gets.
  - The web, with Yahoo! JAPAN ("OpenESQL -19199 ESQL Keyword detected in PREPARE" and others): the lists of the preprocessor messages (HRDBRHSQLE01), no page with the keywords or with what a wrong text gives.
  - `dbdyna.htm` of Server Express 4.0 SP2 and 5.1 WrapPack 2: the same rules, nothing more.
- **`USQ065`, searched in T0510 (2026-12-25)**: at which connection EXECUTE, or OPEN of a cursor of a prepared statement, runs when the current connection is another than that of PREPARE. No page says it.
  - PREPARE (jmt1742952515913; HRDBRHESQL0M), EXECUTE (xhp1742952515067; HRDBRHESQL0G), OPEN (xth1742952515813; HRDBRHESQL0L): no word of a connection.
  - DECLARE CURSOR (HRDBRHESQL08): only a cursor declared `AT db_name` switches to its connection for the statements which refer to it.
  - SET CONNECTION (HRDBRHESQL0W), CONNECT (bcj1764777205979): which connection is current, nothing about prepared statements.
  - `dbdyna.htm` of Server Express 4.0 SP2 and 5.1 WrapPack 2: nothing either.
- **`USQ057`, searched in T0473 (2026-12-25)**: what SQLLIB leaves in SQLERRD(1), (2), (4) and (6) of Pro\*COBOL. Every guide reserves them for future use; none gives a value.
  - Pro\*COBOL Programmer's Guide, 8.3.4.5 "SQLERRD": "SQLERRD(1) This field is reserved for future use. SQLERRD(2) This field is reserved for future use.", likewise (4) and (6), in 8.0.5, 9.2, 10.2, 11.1, 11.2, 12.1, 12.2, 19 (p. 8-9), 23 (p. 8-9) and 26; Japanese 19 and 26, GUID-FC85E714. The same in the Programmer's Guide to the Oracle Precompilers 1.8, chapter 8, "SQLERRD".
  - Figure 8-2 declares `SQLERRD OCCURS 6 TIMES PIC S9(9) COMPUTATIONAL` without VALUE. SQLERRD(3) is the rows processed and SQLERRD(5) the parse error offset (19, 8.3.3.4).
  - Running the Pro\*C precompiler on Oracle Database Free to see what SQLLIB writes was proposed and declined: the precompiler is no allowed source (user, 2026-12-25), so there is no `measured` level.
  - The full record, with the Db2 for z/OS side of SQLERRD(1), is in [the search records](README.md#sqlerrd1-procobol-and-db2-for-zos-t0473-2026-12-25).
- **`USQ067`, searched in T0522 (2026-12-25)**: what a statement gives after COMMIT or ROLLBACK ... RELEASE and before CONNECT. The guide says only that RELEASE logs off and that a program must log on before it queries or changes data.
  - Pro\*COBOL Programmer's Guide 10.2: 3-1 ("must log on to Oracle before querying or manipulating data"), 3-11 and 3-12 (RELEASE "logs off the database"), 3-14 (Using the RELEASE Option, about the end of a program only), 9-10 (Method 2: re-prepare after "you log off and reconnect"), Table 8-4 (8-23 to 8-26: SQLSTATE 08003 "connection does not exist" without an Oracle error), Table E-2 (E-3: the purposes of the statements), 12-6 (ENABLE THREADS is the first executable statement) and 12-8 (examples with CONTEXT ALLOCATE before CONNECT); AUTO_CONNECT (14-10) connects only at the first executable statement. The same text in 19c.
  - Oracle Database Error Messages 8.0.5 (15-73), 19 and 21 (72-15): ORA-01012 "not logged on", whose cause is an Oracle call of a host language program without a logon, in terms of OCI (OLON, OLOGON), not of a precompiler statement; the messages SQL-02100 to SQL-02140 of SQLLIB have none for it (SQL-02125 is about the text of an error without a connection).
  - SQLLIB cannot be measured on Oracle Database Free, which has no Pro\*COBOL.
- **`USQ081` to `USQ088`, searched in T0512 (2026-12-25)**: what OpenESQL does where it cuts a value, with host tables in the cases below, and with a double beyond `COMP-1`. The pages settle the usual case, not these.
  - Searched in `reference/micro-focus/`: Visual COBOL 8.0 (en), 11.0 (ja) and 12.0 (en) pages of OpenESQL, every page with "truncat" (8.0, 12.0) or 切り捨て (11.0), and every page with "indicator variable" or 標識.
  - Cuts (`USQ081` to `USQ084`): The SQLCA Data Structure (iaf1742952518103 of 12.0, HRDBRHESQL15 of 11.0 and 8.0) gives `SQLWARN1` for truncation and one SQLCODE and SQLSTATE; SQLSTATE Values (HRDBRHESQL16) gives `01004`; SQLSTATE (fne1742952527671 of the messages of 12.0) gives SQLCODE +1 for class 01 and the message of the driver. SELECT INTO (HRDBRHESQL0T: "If data is truncated, the value of sqlwarn1 is set to 'W'") and Variable-length Character Strings (BKDBDBDTYPU015: "the data is truncated and the SQLWARN1 flag ... is set") say that a value is cut, not where in a character, nor what the indicator gets. The fixed-length binary, VARBINARY and BLOB pages (GUID-54084BF1, GUID-F8175EF7, GUID-A4949848) say the same of bytes. GET DIAGNOSTICS (GUID-4A30C0B6) has a record per truncated column, without an indicator. EXTENDEDINDICATOR (GUID-8984903C) and FETCH (HRDBRHESQL0I) name no length of a cut value. None says which SQLCODE and SQLSTATE come when a cut meets 21000 and `SQLWARN4` of a SELECT INTO of two rows (CHECKSINGLETON, HRDBRHSQLO0B).
  - A NULL without an indicator in the same row (`USQ084`): FETCH (wyi1742952484157 of 12.0) gives the code of the NULL, `22002` and `SQLWARN2`, and nothing of another warning. The web, with Yahoo! JAPAN ("OpenESQL NULL indicator truncation SQLCODE 1 -19425 SQLWARN2"): copies of the pages and the lists of the preprocessor messages.
  - Host tables (`USQ085` to `USQ087`): SELECT INTO (HRDBRHESQL0T) fills "up to either the maximum size of the array, the value of host_integer or the number of rows returned, whichever is the smallest", and gives `SQLWARN4` for the rows discarded by a SELECT INTO of host variables which are not tables, but not whether it does so for tables, nor the SQLCODE when fewer rows are found. INSERT (HRDBRHESQL0K), UPDATE (HRDBRHESQL11) and DELETE (HRDBRHESQL0B) execute "once for each set of array elements"; PARAMARRAY (HRDBRHSQLO0V) binds them as parameter arrays; none says what happens when one set fails.
  - `COMP-1` (`USQ088`): SQL/COBOL Data Type Mappings (uie1742952528511 of 12.0, HRDBRHESQL13 of 11.0) map `SQL_REAL` to `COMP-1` and `SQL_DOUBLE` to `COMP-2`; SELECT INTO (HRDBRHESQL0T) says that "The data type and length of the host variable must be compatible with the value assigned to it", not what happens when it is not. The SQLCODE list (hqm1742952528237) has no code for it.
  - Micro Focus may not be measured, so these have no value.
- **`USQ098` to `USQ102`, searched in T0637, and `USQ103`, in T0601 (2026-12-26)**: what `SET OPTION` of OpenESQL leaves open, `ROW_NUMBER` and `COLUMN_NUMBER` of a record which has none, and the SQLCODE of a statement with `FOR` of 0 or less. The pages settle none of them.
  - Searched in `reference/micro-focus/`: SET OPTION (zao1742952516965 of 11.0 and 12.0, HRDBRHESQL0X of 2.1 to 10.0; the options of dates and times are there from 3.0 on) has the values and "see the equivalent SQL Compiler Directive Options topic", no scope and no text for `DEFAULT` or `EXTERNAL`. The directives DATE (gxg1742952483267; its `EXTERNAL` is a format of Oracle), TIME (lnr1742952483182, no `EXTERNAL`), DATEDELIM (erg1742952523196), TIMEDELIM (ica1742952526758), TSTAMPSEP (kih1742952526947) and DETECTDATE (xcz1742952523748): "Behavior at run time: Source file" (GUID-710A224F). SET TRACELEVEL (dkf1742952517148): what its `DEFAULT` does. CONNECT (bcj1764777205979): nothing on `APPLICATION` and `HOST`. GET DIAGNOSTICS (ykl1742952515265, GUID-4A30C0B6): "The row number associated with the diagnostic record".
  - `FOR`: ホスト配列 (BKDBDBHOSTU002 of Visual COBOL 11.0 and Enterprise Developer 2.3; `dbhost.htm` of Net Express, Server Express and Reuze, "The FOR Clause"): the number of elements processed is the smallest of the dimensions and `FOR`, for every statement with `FOR`, and with 0 or less no rows are processed. The pages of INSERT, FETCH, SELECT INTO, UPDATE, DELETE, EXECUTE and CALL, and the SQLCODE list (hqm1742952528237), do not speak of 0.
  - ODBC, for the values: Microsoft, SQLGetDiagField: `SQL_NO_ROW_NUMBER` and `SQL_NO_COLUMN_NUMBER` are -1, `SQL_ROW_NUMBER_UNKNOWN` and `SQL_COLUMN_NUMBER_UNKNOWN` -2. The keywords of `APPLICATION` and `HOST`: Microsoft, "DSN and connection string keywords and attributes" (`APP`, `WSID`); IBM Db2 11.5, `ClientApplName` and `ClientWrkStnName`; psqlODBC, `pqopt`.
  - The web, through Playwright: Google answered 429; DuckDuckGo showed a challenge; Bing gave no usable hits in English and Chinese. Yahoo! JAPAN, in English, Japanese and Chinese: for `SET OPTION` the index pages of Enterprise Developer 2.3 and the DETECTDATE page of 3.0 on amc.rocketsoftware.co.jp; for `ROW_NUMBER` the GET DIAGNOSTICS page of Visual COBOL 4.0; for `FOR` the ホスト配列 page of Visual COBOL 6.0, `SE/books/dbhost.htm`, `reuze/60d/dbhost.htm` and a COBOL-IT guide on docs.rocketsoftware.com, which opened without text.
  - Micro Focus may not be measured. The values at `unguaranteed`, and why two have none, are in [unspecified-behaviour.md](../unspecified-behaviour.md#points-of-exec-sql).
- **`USQ091`, `USQ092` and `USQ094`, searched in T0624 (2026-12-26)**: what `SET :h = OPTION ...` of OpenESQL gives, and what `GET DIAGNOSTICS` gives where its page does not say it. `USQ094` is the message of a statement which ended well. The pages settle none of them.
  - Searched in `reference/micro-focus/`: SET host_variable (dvh1742952516867 of 11.0 and 12.0, GUID-AA126AF6 of Visual COBOL 3.0 to 11.0 and Enterprise Developer 3.0 to 11.0, in English and Japanese) says "Provides information about OpenESQL connections and databases" and what `CURRENT CONNECTION` and `CURRENT DATABASE` give; `OPTION` is only in the syntax and in two examples. SET OPTION (zao1742952516965, HRDBRHESQL0X) does not name the other statement. SQL Error Mapping (rzl1742952189757 of 12.0, GUID-7736738D of 11.0) applies the error map to the records and gives spaces for `~`. GET DIAGNOSTICS (ykl1742952515265 of 12.0, GUID-4A30C0B6 of 2.2 to 11.0): "The message text associated with the diagnostic record", which its example displays for each record; "In most cases when a statement executes successfully, only one record is generated"; "has no effect on the SQLCA or SQLSTATE, SQLCODE"; the `ROW_COUNT` of `INSERT`, `UPDATE`, `DELETE` and `FETCH`. WHENEVER (HRDBRHESQL12) acts "after running an Embedded SQL statement", by the SQLCODE. FETCH, the positioned and searched `UPDATE` and `DELETE` and `INSERT` name GET DIAGNOSTICS only as a related topic.
  - The web, through Playwright: Google answered 429; DuckDuckGo showed a challenge; Bing gave unrelated pages in English and none in Chinese; Yahoo! JAPAN found, in English, Japanese and Chinese, only pages of amc.rocketsoftware.co.jp: SET host_variable and GET DIAGNOSTICS of Enterprise Developer 3.0, the contents of 2.2 and 2.3, the OpenESQL error messages of Visual COBOL 7.0 and two introductions to OpenESQL.
  - Micro Focus may not be measured. `USQ094` has spaces at `unguaranteed`; the others have no value, for the reasons in [unspecified-behaviour.md](../unspecified-behaviour.md#points-of-exec-sql).
- **`USQ110`, searched in T0616 (2026-12-26)**: whether OpenESQL sends a group of two items at level 49, whose bytes are no text or which is for a binary column, as `VARCHAR` or as `VARBINARY`. The pages settle what the group receives, and that dynamic SQL statements, `ALLOWNULLCHAR` and SQL TYPE host variables let data into binary columns (tvg1742952540748), not what a static statement without them sends.
  - Searched in `reference/micro-focus/`: Variable-length Binary Strings (tvg1742952540748 of Visual COBOL 12.0, GUID-F8175EF7 of 11.0) has the group as its third form, `varbin-field3`, and recommends `SQL TYPE IS VARBINARY`. Variable-length Character Strings (xmk1742952487196, BKDBDBDTYPU015) has the same group for `VARCHAR`. SQL/COBOL Data Type Mappings (uie1742952528511, HRDBRHESQL13) maps `SQL_VARBINARY` to `SQL TYPE VARBINARY(n)` only. `dbdtyp.htm` and `dbhost.htm` of Server Express and Mainframe Express Reuze keep level 49 for `VARCHAR`.
  - The web, through Playwright: Google answered 429; DuckDuckGo showed a challenge; Bing gave unrelated pages. Yahoo! JAPAN, in Japanese and English: the options of the OpenESQL Assistant of Enterprise Developer 6.0 (GUID-94901744, "Use level 49" for `VARCHAR`), `SE50/dbhost.htm`, `SE50/dbdtyp.htm`, and the directives of Visual COBOL 8.0, none with `VARBINARY`; in Chinese nothing.
  - Whether a parameter is a binary one, from the driver: "SQLDescribeParam returns the description of a parameter marker associated with a prepared SQL statement" (ODBC API reference of Microsoft). A driver may give one type for all: "If the SQLDescribeParam function is enabled, the SQL_VARCHAR data type is returned for all parameters" (Oracle Database Development Guide 19c, the ODBC driver). The page of MySQL Connector/ODBC could not be read (2,275 bytes, no text), so with `kind = "mysql"` the type counts as not known.
  - Micro Focus may not be measured, and no value is recorded: as text the database would convert or refuse the bytes, as bytes a `VARCHAR` column would not take them.
- **`USQ113`, searched in T0616 (2026-12-26)**: what dynamic SQL, or a static statement with `ALLOWNULLCHAR`, sends for text in a group of two items at level 49 where the driver does not tell whether the parameter is a binary one. No page settles it.
  - Searched in `reference/micro-focus/`: the pages of `USQ110` above; ALLOWNULLCHAR (amb1742952491182 of Visual COBOL 12.0), on `PIC X` only; DESCRIBEVARCHAR49 (sub1742952523574), on `DESCRIBE` and `PREPARE` only. `SQLDescribeParam` is only in DETECTDATE (xcz1742952523748; HRDBRHSQLO0J of 2.2 to 9.0): `SERVER` "Issues SQLDescribeParam calls to the DBMS", for dates and times. `dbodbc.htm` of Server Express 2.0 has a driver with which it "results in all parameters being described with a data type of SQL_VARCHAR".
  - The web, through Playwright: Google answered 429; DuckDuckGo showed a challenge; Bing gave no page of OpenESQL. Yahoo! JAPAN: in English GUID-94901744 above and DESCRIBEVARCHAR49 of Visual COBOL 9.0, in Japanese the compatibility guide of Visual COBOL 8.0 for Net Express and Server Express (found by its title, not read), in Chinese nothing.
  - Micro Focus may not be measured. `varchar` at `unguaranteed` rests on the form for `VARCHAR` (xmk1742952487196), as which a static statement sends the group.
- **`USQ114`, searched 2026-12-26**: what the host variables of the return value and the output parameters get at `CLOSE` of the cursor of a call which gives no row, or more than one, for them. No page settles it.
  - Searched in `reference/micro-focus/`: OPEN (HRDBRHESQL0L of Visual COBOL 5.0 to 11.0, xth1742952515813 of 12.0): `CLOSE` updates the output host variables of a procedure which gives a return value, output parameters or both and a result set. CLOSE (HRDBRHESQL05), Working with Stored Procedures and Result Sets (yiw1742952217328, BKDBDBESQLS017), CALL (iaq1742951816041), EXECSP (gmc1742952483983), and `dbesql.htm` and `dbstpc.htm` of Net Express say nothing of a number of rows.
  - The web, through Playwright: Google did not answer within 60 seconds; DuckDuckGo showed a challenge; Bing gave unrelated pages. Yahoo! JAPAN, in English and Japanese: BKDBDBESQLS017 of Visual COBOL 8.0, `dbesql.htm` of Mainframe Express Reuze 6.0d, BKDBDBESQL of Enterprise Developer 2.2 Update 2 and the known issue GUID-1F1C4505 of Enterprise Developer 2.3 Update 1, all four read; GUID-D8BCDC19 of Visual COBOL 7.0, `dbembe.htm` of Server Express and DECLARE CURSOR (vrs1742952484075), found and not opened there. In Chinese only an article on Oracle.
  - Micro Focus may not be measured, so it has no value.
- **`USQ115`, searched 2026-12-29**: which flags of SQLWARN Pro\*COBOL sets after UPDATE and DELETE without WHERE, and after a group function in a statement which changes rows.
  - Pro\*COBOL Programmer's Guide 10.2, 19 and 26: "Oracle sets SQLWARN(5)" (10.2, 5-8), "check the SQLWARN flags after preparing the statement" (9-10), "a warning flag in the fifth component" (E-66). In the same guides SQLWARN4 "is no longer in use" and SQLWARN5 is for CREATE (8-9). Counted from 1 the fifth component is SQLWARN4.
  - 8.0.3 and 8.0.5: SQLWARN2, 5, 6 and 7 are not in use (9-20), but SQLWARN2 and 5 are described, and SQLWARN(4) is for UPDATE and DELETE without WHERE (9-25).
  - Database Error Messages: ORA-24347 (NULL in an aggregate function) and ORA-24348 (UPDATE or DELETE without WHERE) are warnings.
  - 8.1.5 has the same two statements on SQLWARN2 and 5 (8-20 against 8-25), with SQLWARN4 no longer in use; the guide of 8.1.6, for the same release 8.1, has left out the first, so only 8.0 is a registered point for them. The lists of 8.1.6 and 9.0 count from 1: SQLWARN(5) is "no longer in use", SQLWARN(6) is for CREATE.
  - Measured with Oracle Database Free 23.26.4 through OCI (`design/probes/procobol-sqlca`): no ORA-24348; ORA-24347 only with the rows of a query, not with INSERT, UPDATE, DELETE, MERGE and `CREATE TABLE ... AS SELECT` (`oci-7.txt`; JDBC gives it for them). What SQLLIB does beside that cannot be measured.
  - The web, without a browser, in English, Japanese and Chinese. Which flag it is: Pro\*C/C++ 2.2 to 26 have the same sentence with `sqlwarn[4]`, which counts from 0 (https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcc/embedded-SQL.html), and Pro\*COBOL 9.0.1 counts SQLWARN(1) to SQLWARN(6) in its list (https://docs.oracle.com/cd/A91202_01/901_doc/appdev.901/a89865/pco08err.htm), so that SQLWARN(5) is SQLWARN4.
  - Whether it is set: yes in the Programmer's Guide to the Oracle Precompilers 9.2, 19 and 21, "This flag is set if every row in a table was processed by an UPDATE or DELETE statement without a WHERE clause" (https://docs.oracle.com/en/database/oracle/oracle-database/19/zzpre/error-handling-diagnostics.html); "no longer in use" in Pro\*C/C++ 8.1.5 to 10.2 and Pro\*COBOL 9.0.1 to 26. So it stays a registered point.
  - Group functions in a statement which changes rows: nothing.
- **`USQ116`, searched 2026-12-29**: more host variables than columns in SELECT INTO and FETCH. Pro\*COBOL Programmer's Guide 10.2, 8-9 ("The number of items returned is the lesser of the two", SQLWARN3) against Sample Program 8 (9-17: an Oracle error); the same in 8.0.5, 19 and 26. ORA-01007 of the Error Messages is what OCI gives to a program which defines more, measured at the execution. The web: Pro\*C/C++ 2.2 to 10.2 and the Precompilers guides 9.2 to 21 have "the lesser of the two" as well; a post by Oracle staff on a FETCH of Pro\*C with ORA-01007 (https://www.orafaq.com/usenet/comp.databases.oracle.misc/2000/05/01/1451.htm) speaks for an error; the Error Help of ORA-01007 does not name the precompilers.
- **`USQ117`, searched 2026-12-29**: the FETCH after one which ended with ORA-01455, ORA-01457 or ORA-03400. Pro\*COBOL Programmer's Guide 10.2, 7-6, 8-8, 4-31 and 5-13 (PREFETCH), the same in 19 and 26; OCI Programmer's Guide 19c, `OCIStmtFetch2`. Measured: another row for each number of rows fetched ahead and of elements. The web: the host arrays of Pro\*C/C++ 8.0 to 26, the host tables of Pro\*COBOL 9.0.1 and the Error Help of both errors do not tell the row of the next FETCH.
- **`USQ118`, `USQ119`, the web, 2026-12-29**: SQLERRD(3) after a statement which failed is "undefined, with one exception", an error in an array operation (Pro\*C/C++ 8.0 to 10.2, chapter on runtime errors); nothing on CALL, CREATE TABLE ... AS SELECT, EXPLAIN PLAN or MERGE. The points stay as they are.
- **`EXECUTE ... USING` with another number of host variables than placeholders, the web, 2026-12-29**: Pro\*C/C++ 2.2, 10.2 and 26 ask for a host variable for each placeholder and do not tell the error; SQLSTATE 07001 has no error number in the tables of Pro\*C/C++ 8.0 to 10.2 and Pro\*COBOL 9.0.1; the Error Help of ORA-01008 and ORA-01006 does not name EXECUTE. It stays refused.
- **`USQ121`, searched 2026-12-29**: how many rows Pro\*COBOL fetches ahead, and so which statement gets the error of a row, where PREFETCH alone does not tell.
  - Pro\*COBOL Programmer's Guide 10.2: PREFETCH is 1 by default, has no effect for array fetches and is off for LONG and LOB columns (5-13, 14-26); "OPEN identifies the active set" (5-9), the first FETCH gets the first row (5-10). The same in 8.1.5 (5-20, 14-36), 11.1 to 26 (5.5.9, 14.8.50). MEMFORPREFETCH (26, 14.8.49) is a size in bytes; how it goes with PREFETCH is not told. The section on scrollable cursors (26, 5.6.3) gives another range.
  - No guide tells which statement gets an error, nor what a cursor with both kinds of FETCH does.
  - OCI Programmer's Guide 19c, `OCI_ATTR_PREFETCH_ROWS` and `OCI_ATTR_PREFETCH_MEMORY`: how many rows and how much memory, whichever is reached first.
  - Measured with Oracle Database Free 23.26.4 through OCI and JDBC (`design/probes/procobol-sqlca`, oci-5.txt): with n rows ahead the execution has the error of the rows 1 to n, and each fetch which finds the buffer empty that of the next n + 1; the good rows of the batch are lost; the next fetch is ORA-01002. A scrollable cursor with rows fetched ahead ends with ORA-01403 before a later error.
- **`USQ128`, searched 2026-12-29**: whether a DECIMAL (7) of an SQLDA of Method 4 is rounded or cut at the scale of its format.
  - Pro\*COBOL Programmer's Guide 10.2: SELDFMT, "PP.+SS", sends to "Extracting Precision and Scale" for its scale (11-7); there "Scale specifies where rounding will occur. For example, a scale of 2 means the value is rounded to the nearest hundredth (3.456 becomes 3.46)" (11-14), of the scale of a column. A DECIMAL whose "significant digits are lost during data conversion" is "truncated to the declared length" (4-5). The same in 8.0.3, 8.0.5, 8.1.5 and 8.1.6 to 26, and in the Programmer's Guide to the Oracle Precompilers 1.8, chapter 4.
  - Programmer's Guide to the Oracle Call Interface 7.3, chapter 3, PACKED DECIMAL: the decimals are "specified in the FMT parameter of the ODEFIN or ODEFINPS routine and in the SCALE parameter"; it tells what a number which "loses significant digits" becomes (asterisks), and nothing of decimals.
  - Measured with Oracle Database Free 23.26.4 through OCI (`design/probes/procobol-sqlca/oci-4.txt`): a DECIMAL defined with a precision and a scale is cut. How SQLLIB defines it from the format is not told, so that is no measurement of Pro\*COBOL.
  - The web, without a browser, in English: only the chapters 4 and 11 of the guides. [Chapter 4 of 26](https://docs.oracle.com/en/database/oracle/oracle-database/26/lnpcb/datatypes-and-host-variables.html) has the sentence on the declared length; "the digits after the decimal point are truncated" stands there under INTEGER, not DECIMAL.
- **Which binary number a COMP-1 or COMP-2 gets for a NUMBER, measured 2026-12-29** (`design/probes/procobol-sqlca/oci-16.txt`, Oracle Database Free 23.26.4 through OCI): that of the arithmetic of `as_oracle` (crates/cobaltite-runtime/src/floating.rs), for each of 10194 doubles and floats, by a fetch, a block and CALL; also for each FLOAT of `oci-4.txt`, `oci-9.txt`, `oci-10.txt` and `oci-14.txt`. It is often not the nearest one, also for two digits as 1.9.
  - Pro\*COBOL Programmer's Guide 10.2: "Oracle9i can represent numbers with greater precision than floating point implementations", and "FLOAT stores binary (not decimal) numbers; so, fractions do not convert exactly" (4-5); nothing on which number is given. The same in 8.0.3 to 26, and in the Programmer's Guide to the Oracle Precompilers 1.8, chapter 4.
  - Programmer's Guide to the Oracle Call Interface 7.3, chapter 3, FLOAT: the conversion, without its precision.
- **Decimals which a block gives to a DECIMAL or DISPLAY, measured 2026-12-29** (`design/probes/procobol-sqlca/oci-11.txt`, Oracle Database Free 23.26.4 through OCI): rounded at the scale of the bind variable, by an assignment, SELECT INTO and an OUT parameter in the block; cut by a fetch, RETURNING, CALL and CALL ... INTO. The DISPLAY there is type 91, SIGN LEADING SEPARATE; the four others of Table 4-6 are rounded by a fetch, RETURNING and CALL too (`oci-13.txt`), and no page of the guides 8.0.5 to 26 speaks of it. The Pro\*COBOL guide has only the conversion, which cuts (10.2, 4-5); PL/SQL rounds at the scale of a NUMBER (PL/SQL User's Guide 10.2, 3-3).
- **`USQ135`, searched 2026-12-29**: of how many digits the fraction is which `-FRAC` of `TIMESTAMP-RECORD` and `TIMESTAMP-OFFSET-RECORD` gets. No page settles it.
  - Searched in `reference/micro-focus/`: TIMESTAMP-RECORD (rkz1742952528124 of Visual COBOL 12.0): sent "left justified", 678000000 for 678, and "right justified when returned from a SELECT or FETCH statement". TIMESTAMP-OFFSET-RECORD (iht1742952544101), SQL/COBOL Data Type Mappings (uie1742952528511) and DESCRIBEDTREC (GUID-D9FDAD96) give no number of digits; nor do the same pages of Visual COBOL 9.0 and Enterprise Developer 2.1 to 12.0. The example of `dbdtyp.htm` (Server Express 2.2 to 5.1, Net Express 4.0 to 6.0) only inserts.
  - `dbdtyp.htm` of Net Express 6.0 has a note on porting to .NET at TIMESTAMP and TIMESTAMP-RECORD: "a fractional value of 123456 under Windows is returned by .NET as 123000". It speaks for the digits as the value has them, zeros at the end included, but has a value of six digits only; TIMESTAMP-RECORD of Visual COBOL 12.0 and TIMESTAMP of Enterprise Developer 8.0 (GUID-4BC11970) do not have it.
  - Against it, by inference: `fraction` of the structure of ODBC is "the number of billionths of a second" (Microsoft, ODBC API Reference, [C Data Types](https://learn.microsoft.com/en-us/sql/odbc/reference/appendixes/c-data-types), note b), so .678 would be 678000000, which is not "right justified". No page of Micro Focus says that the record is that structure.
  - The web, without a browser, in English, Japanese and Chinese (OpenESQL with TIMESTAMP-RECORD, FRAC, datetime2): pages of Micro Focus, and of IBM and Embarcadero on other products; no forum post. www.microfocus.com answered 403.
  - Micro Focus may not be measured. `digits-of-the-value` at `unguaranteed` rests on "right justified" and on the note.
- **`USQ136`, searched 2026-12-29**: whether `-TZ-MIN` of `TIMESTAMP-OFFSET-RECORD` has a sign for an offset before UTC. No page settles it.
  - Searched in `reference/micro-focus/`: iht1742952544101 of Visual COBOL 12.0 and GUID-9D145A42 of Enterprise Developer 2.1 to 11.0 have both items as `PIC S9(4) COMP-5` and no example; TIMESTAMP-OFFSET (jvj1742952544020) and the format of its text (obn1742952541195) have the sign before the hours only.
  - The web, without a browser, in English, Japanese and Chinese (OpenESQL with TIMESTAMP-OFFSET-RECORD and tz-min): nothing of Micro Focus or on a forum. Microsoft on SQL_SS_TIMESTAMPOFFSET_STRUCT ([Type support, ODBC Date and Time](https://learn.microsoft.com/en-us/sql/relational-databases/native-client-odbc-date-time/data-type-support-for-odbc-date-and-time-improvements)): "If the timezone_hour is negative, the timezone_minute must be negative or zero", and with an hour of zero the minutes may be from -59 to 59.
  - Micro Focus may not be measured. `sign-of-the-hour` at `unguaranteed` rests on that structure, whose items have the order and the types of the record; that the record is that structure is an inference.
- **`USQ120`, searched 2026-12-29**: what SQLWARN and SQLSTATE of Pro\*COBOL have after a statement which the database ends with ORA-24344 and which is no static `CREATE` of a procedure, function, package or package body. No page settles it.
  - Searched in `reference/oracle/`: the Pro\*COBOL Programmer's Guides 8.0.3 to 26 and their Japanese editions 11.1 to 26. All have the same sentence: "This flag is set when an EXEC SQL CREATE {PROCEDURE | FUNCTION | PACKAGE | PACKAGE BODY} statement fails because of a PL/SQL compilation error" (10.2, 8-9; 26, 8.3.4.6). The Programmer's Guide to the Oracle Precompilers 1.8, chapter 8, has it too; the Pro\*C/C++ guides 19 and 26 have no `sqlwarn[5]`. Creating Stored Subprograms (10.2, 6-15, 6-16) names `CREATE FUNCTION`, `PROCEDURE` and `PACKAGE` only.
  - The web, without a browser: Yahoo! JAPAN, in English and Japanese, gave pages on ORA-24344 of Quest, Stack Overflow and the Database Error Help, and chapter 8 of the precompilers guide 19, none with SQLWARN after another statement; in Chinese nothing. DuckDuckGo showed a challenge; the pages of Bing had no result to read.
  - Measured on Oracle Database Free 23.26.4: the database gives ORA-24344 for each of these statements. That is no measurement of Pro\*COBOL, so the value `sqlwarn5` is accepted at `measured` only, with its warning.
- **`USQ124` and `USQ125`, searched 2026-12-29**: whether GET DESCRIPTOR above WITH MAX is SQL-02147 or "no data found", and which value a host variable keeps which USING gives for two place-holders to which a block gives different values. No page settles them ([descriptors after an error](README.md#procobol-descriptors-after-an-error), [another number of host variables](README.md#procobol-another-number-of-host-variables)).
- **`USQ122`, searched 2026-12-29**: whether a second `EXECUTE` of a data definition statement which `PREPARE` executed runs it again. No page settles it.
  - Pro\*COBOL Programmer's Guide 10.2, 9-4 (the same in 19 and 26): "SQL data definition statements such as CREATE are executed once the PREPARE is completed", and with Method 2 a statement is "parsed just once by calling PREPARE once, and executed many times", but not with `RELEASE_CURSOR=YES`, and 9-10 not with `MODE=ANSI` after a COMMIT. Nothing on an `EXECUTE` of a data definition statement, nor on what an `EXECUTE` without the new `PREPARE` gives after a COMMIT with `MODE=ANSI`. 8.0.3, chapter 11, and the Precompilers 1.8, chapter 10: "executed when they are PREPAREd".
  - DBMS_SQL (PL/SQL Packages and Types Reference 19): "DDL statements are run on the parse, which performs the implied commit", and its Example 2 has PARSE and then one EXECUTE of a `create table`, so the first EXECUTE does nothing. A second one is not in it. The OCI guides 7.3 and 19 have nothing on it.
  - The web, without a browser, as none starts on the machine of the search: Yahoo! JAPAN in English, Japanese and Chinese gave the chapters of the guides (8.0.4 with the sentence of 8.0.3), articles on DDL in PL/SQL, and pages of Db2, none with a second `EXECUTE`. Bing and DuckDuckGo gave no result to read.
  - Measured on Oracle Database Free 23.26.4, by OCI and by DBMS_SQL: the execution of the parsed statement is 0 and does nothing, also a second time ([record](README.md)). That is no measurement of Pro\*COBOL, so the value `nothing` is accepted at `measured` only, with its warning.
- **`USQ126`, searched 2026-12-29**: what `EXECUTE`, `DESCRIBE` and `OPEN` give at another connection than that of the `PREPARE`. No page settles it: [record](README.md), "a cursor or statement at another connection, SQL-02117 and SQL-02122".
- **`USQ127`, searched 2026-12-29**: what they give after a COMMIT or ROLLBACK with MODE=ANSI without another `PREPARE`. No page settles it: [record](README.md), "EXECUTE after COMMIT without a new PREPARE, with MODE=ANSI".
- **`USQ129`, searched 2026-12-29**: what they give for a statement which was executed with RELEASE_CURSOR=YES, without another `PREPARE`. No page settles it: [record](README.md), "EXECUTE without a new PREPARE, with RELEASE_CURSOR=YES".
- **`USQ133`, searched 2026-12-29**: what `EXECUTE` and `EXECUTE IMMEDIATE` of a query give. No page settles it: [record](README.md), "EXECUTE and EXECUTE IMMEDIATE of a query".
- **`USQ137`, `USQ138` and `USQ139`, searched 2026-12-29**: a group outside of `SELECT`, `FETCH` and `INSERT`, the SQLCA after `FOR` of 0, and one table of indicators for a table of groups. No page settles them: [record](#procobol-groups-and-for).
- **`USQ140`, searched 2026-12-30**: a host variable whose definition is in the program and whose entry goes on in a `COPY` without one. No page settles it: [record](#procobol-entry-partly-in-copy).
- **`USQ141`, searched 2026-12-30**: whether COMP5=YES converts a binary item where the precompiler does not read all of the entry which it would change, or of its `PICTURE`. No page tells it: [record](#procobol-entry-partly-in-copy).
- **`USQ142` and `USQ143`, searched 2026-12-30**: the order of the bytes behind an SQLDA with HiRDB or no precompiler, and of the length for SQLTYPE 448 and 456 of OpenESQL before Server Express 2.0 or with 8192. From Server Express 2.0 on the older books settle the length as COMP-5: [record](#sqlda-order-of-bytes). HiRDB tells the order for data codes of its own, and its SQLDA is not executed yet.
- **`USQ144` and `USQ145`, searched 2026-12-30**: whether COBSQL, or COMP5=YES for the length of a `CALL "SQLADR"` buffer, converts a binary item with a number of bytes, as `COMP (4)`. No page tells it.
  - COBSQL: fcx1742952535182 ("all variables in Working-Storage defined as COMP or COMP-4 are converted to COMP-5"; with MAKESYN those "inside a DECLARE SECTION") and wsr1742952511382 ("Oracle converts all COMP, BINARY or COMP-4 data items to COMP-5" with DECLARE_SECTION=NO) name no item with a number, and do not agree on those without.
  - SQLADR: the Programmer's Guide 19c, F.1.2 (GUID-5EBBE48C) has the order in which SQLLIB reads a length, and Getting Started for Windows 10.2, 2-2, converts "all COMP data items". Neither speaks of a number of bytes, which only the pages of the USAGE clause have (HRLHLHPDF40Q; RM/COBOL Language Reference 12, p. 140).
- **`USQ134`, searched 2026-12-29**: what `EXECUTE ... USING` does with host tables beside single items, and which element it takes. No page settles it: [record](README.md), "EXECUTE with tables and single items in USING".
- **The directions of `EXECSP`, searched 2026-12-26**: whether its `OUT` may stand for an `INOUT` parameter. It may, as that of `CALL`.
  - `dbesql.htm` of Net Express 5.1 and BKDBDBESQL of Enterprise Developer 2.2 Update 2 give the words which "indicate the parameter type: IN, INPUT, INOUT, OUT, OUTPUT" for the parameters of both statements. The page of `EXECSP` (gmc1742952483983) has only `OUT` and `OUTPUT`, and the grammar takes only these.
- **Which routine PostgreSQL calls**: "Function Type Resolution" (10.3), "CALL", "pg_proc", "pg_cast", "pg_type" and "Constants" (4.1.2) of the PostgreSQL 16 documentation. The arguments of `OUT` parameters of `CALL` are not evaluated, and NULL is customary.
- **The type of a number in a call**: the pages of Visual COBOL 12.0 for each integer type list its host variables: Small Integer (jaa1742952539433), "a 2-byte integer", Integer (kpz1742952539497), "a 4-byte integer", both with `COMP`, `COMP-5`, `COMP-X` and `BINARY`, and Big Integer (ocn1742952539566), "an 8-byte integer", with `PIC S9(18)` `COMP-3` and `COMP-5` and `PIC X(8)` `COMP-5` and `COMP-X`. SQL/COBOL Data Type Mappings (uie1742952528511) has `COMP-5` only for the first two, and `PIC S9(18) COMP-3` for `SQL_BIGINT` while `COMP-3` is `SQL_DECIMAL` too: here it goes as `numeric`. `PIC S9(18) COMP` is on none of them.
- **`USQ111`, searched in T0513 (2026-12-26)**: what the connection is when a program with `INIT` of OpenESQL starts after a statement of EXEC SQL was executed, or has `ENTRY`.
  - Searched in `reference/micro-focus/`: INIT (ibk1742952485065 of Visual COBOL 12.0; HRDBRHSQLO0P of 3.0 to 11.0) is for "the first SQL program executed in a run unit", else compiling with it "could cause your program to terminate abnormally". DB (njx1742952484881), PASS (kwt1742952485167), Database Connections (nbj1742952474252) and `dbesql.htm` of Net Express ("the compiler inserts a call at the start of the program") do not name a second start or `ENTRY`. `bkmc.pdf` of Net Express 4.0, page 44, has `INIT` once in an application, for Db2.
  - The failure of the connection is settled, which retired `UDI012`: SQLCODE -1, "Autoconnect failure" (hqm1742952528237).
- **`USQ112`, searched in T0513 (2026-12-26)**: what a program gets when a stored procedure gives a result set to `CALL` or `EXECSP` without a cursor.
  - Searched in `reference/micro-focus/`: Working with Stored Procedures and Result Sets (yiw1742952217328 of Visual COBOL 12.0, BKDBDBESQLS017 of 11.0) asks for a cursor first. CALL (iaq1742951816041, HRDBRHESQL04), EXECSP (gmc1742952483983) and GET NEXT RESULT SET (qez1742952484255) say nothing of one without it.
- The web for `USQ111` and `USQ112`, through Playwright: Google answered 429; DuckDuckGo showed a challenge; Bing gave unrelated pages; in Chinese nothing. Yahoo! JAPAN:
  - In English: `dbesql.htm` of Mainframe Express Reuze 6.0d, BKDBDBESQLS017 of Enterprise Developer 2.3 and Visual COBOL 8.0, BKDBDBESQL of Enterprise Developer 2.2 Update 2, and known issues of Visual COBOL 7.0 (GUID-D8BCDC19) and Enterprise Developer 2.3 Update 1 (GUID-1F1C4505).
  - In Japanese: `dbembe.htm` of Server Express and `bkmc.pdf` above.
  - The known issues tell what OPEN (HRDBRHESQL0L of 5.0 to 11.0) says too: the output host variables of a procedure which is called with `OPEN` and gives a result set are updated when the cursor is closed. So that is executed and is no point.
- Micro Focus may not be measured, and neither point has a value: each choice (the first connection stays, a new one, an error; the rows are dropped, an error) would be a guess.
- **`USQ090`, searched in T0580 (2026-12-26)**: what a host table in `USING` of `OPEN` of OpenESQL does. The pages settle host tables of `INSERT`, `UPDATE`, `DELETE`, `SELECT INTO`, `FETCH`, `CALL` and `EXECUTE`, not of `OPEN`.
  - Searched in `reference/micro-focus/`: ホスト配列 (BKDBDBHOSTU002 of Enterprise Developer 2.3 (ja), and of Visual COBOL 11.0 (ja), downloaded for this, with the same bytes in Visual COBOL 9.0 and 10.0 and Enterprise Developer 11.0): host arrays are for the input of `INSERT`, `UPDATE` and `DELETE` and `INTO` of `SELECT` and `FETCH`, and perform "multiple CALL, EXECUTE, INSERT, or UPDATE operations"; `OPEN` is not named. OPEN (HRDBRHESQL0L of the 30 versions here; xth1742952515813 of 12.0 (en)) has `USING :hvar`, "One or more input host variables corresponding to parameter markers", with no array and no `FOR`, while EXECUTE (xhp1742952515067), EXECUTE IMMEDIATE (ezh1742952515167), CALL (iaq1742951816041) and EXECSP (gmc1742952483983) have `FOR :host_integer`, "the maximum number of host array elements processed". ARRAYCHECK (hwn1742952522094) checks indicator arrays only.
  - The web, through Playwright: Google answered 429; DuckDuckGo showed a challenge; Bing gave unrelated pages for '"OpenESQL" "OPEN" cursor "USING" "host array"' and for "OpenESQL OPEN USING 主机数组"; Yahoo! JAPAN ("OpenESQL OPEN USING ホスト配列") found the ホスト配列 page of Enterprise Developer 2.3 above, the OpenESQL overview of 2.2 U2, and Oracle and IBM pages of other products, and ('"OpenESQL" "OPEN" "host array" USING') the FETCH page on docs.rocketsoftware.com and a COBOL-IT page which answers 404.
  - Micro Focus may not be measured, so it has no value.
- **`USQ089`, searched in T0576 (2026-12-26)**: the SQLCODE of a `FETCH` of OpenESQL into host tables which gets some rows, but fewer than the elements it is for. The pages settle no more rows (100) and `SQLERRD(3)` (the rows of this `FETCH`), not this.
  - Searched in `reference/micro-focus/`: FETCH (HRDBRHESQL0I of Visual COBOL 11.0 (ja) and of Enterprise Developer 3.0 to 11.0 (ja), whose 2.1 to 2.3 have the first sentence only; wyi1742952484157 of 12.0 (en)): "If there are no more rows to fetch SQLCODE is set to 100 and SQLSTATE is set to 02000", "SQLERRD(3) contains the number of elements processed. For FETCH it is the number of rows actually fetched", and `FOR :host_integer` "the maximum number of host array elements processed". The FETCH of Embedded ADO (tjq1742952519083) says the same. Every page of Visual COBOL 11.0 (ja) with ホスト配列 and of 12.0 (en) with "host array": SELECT INTO (HRDBRHESQL0T, which gives the rows of a SELECT INTO, not this SQLCODE), INSERT (HRDBRHESQL0K), ARRAYCHECK, PREFETCH, the OpenESQL Assistant's array FETCH (HCOMTHESQL18, Auxiliary Code tab); none speaks of a last, shorter batch.
  - Server Express 4.0 (ja) on amc.rocketsoftware.co.jp: `SE/books/dbembe.htm` (FETCH, the same text as above) and `SE/books/dbdata.htm` (`SQLERRD(3)` of OpenESQL is "the number of rows affected"; the running total of FETCH there is that of DB2, 5.1.6.2).
  - The web, through Playwright: Google answered 429; Bing gave unrelated pages for the English queries and no hits for the Chinese one ("OpenESQL FETCH 宿主数组 SQLCODE 100 SQLERRD"); DuckDuckGo showed a challenge; Yahoo! JAPAN ("OpenESQL FETCH ホスト配列 SQLCODE 100 SQLERRD(3)", '"OpenESQL" "array fetch" SQLCODE 100 last rows') found the FETCH pages of ED 3.0 and 7.0 and docs.rocketsoftware.com (the same text), the Server Express books above, and pages of Oracle Pro*C (running total) and Db2 for z/OS (+100 for a short rowset), which are other products.
  - Micro Focus may not be measured, so it has no value.
- **`USQ077`, searched in T0552 (2026-12-25)**: what FETCH and CLOSE of a cursor which is not open give. CLOSE of a closed cursor is settled; FETCH of one, and CLOSE of a cursor never opened, are not.
  - Pro\*COBOL Programmer's Guide 10.2: 5-11 ("You cannot fetch from a closed cursor because its active set becomes undefined"), E-10 ("Rows cannot be fetched from a closed cursor"), 14-22 (MODE=ANSI: "You cannot open a cursor that is already open or CLOSE a cursor that is already closed"), 3-16 (a FETCH of a cursor FOR UPDATE after COMMIT "generates a Fetch out of Sequence error"), Table 8-4 on 8-24 (SQLSTATE 24000 for ORA-01001 to ORA-01003 and SQL-02114). No error is named for a FETCH. The same text in 19 and 26.
  - Oracle Database Error Messages 19 (154-2) and 21 (158-2): SQL-02114 "Invalid SQL Cursor usage: trying to CLOSE a CLOSEd cursor", "An attempt was made to CLOSE a cursor that was already CLOSEd with MODE={ANSI|ANSI14}. A CLOSEd cursor can be re-CLOSEd only when MODE={ORACLE|ANSI13}." This settles CLOSE again; it says nothing of a cursor never opened.
  - Oracle Database Error Messages 19 (72-13) and 21 (72-14): ORA-01001 "invalid cursor", whose cause is an invalid cursor in a host language call in terms of OCI (OOPEN, OLON), not a precompiler statement.
  - Programmer's Guide to the Oracle Precompilers 1.8 (1997): Table 6-4 "close an already CLOSEd cursor": error -2114 with MODE=ANSI, no error with MODE=ORACLE; chapter 4 ("You cannot fetch from a closed cursor", COMMIT closes all explicit cursors with MODE={ANSI|ANSI14}); appendix F, CLOSE ("Rows cannot be fetched from a closed cursor"). No error for a FETCH either.
  - Pro\*C/C++ Programmer's Guide 19c, "Datatypes and Host Variables": "You cannot FETCH from a CLOSEd cursor variable", without an error.
  - SQLLIB cannot be measured on Oracle Database Free, which has no Pro\*COBOL.
  - Browser search of T0547 (Yahoo! JAPAN, docs.oracle.com, Oracle error help): nothing more ([search records](README.md#exec-sql-browser-search-t0547)).
- **OPEN of an open cursor, read in T0559 (2026-12-25)**: settled, not a point. MODE=ORACLE opens it again; MODE=ANSI, ANSI14 and ANSI13 give SQL-02117, SQLSTATE 24000.
  - Oracle Database Error Messages 19 (154-3) and 21 (158-3): SQL-02117 "Invalid SQL Cursor usage: trying to OPEN an OPENed cursor", "An attempt was made to OPEN a cursor that was already OPENed with MODE={ANSI|ANSI14|ANSI13}. An open cursor can be re-OPENed only when MODE=ORACLE."
  - Programmer's Guide to the Oracle Precompilers 1.8 (1997): Table 6-4 "open an already OPENed cursor": error -2117 with MODE=ANSI, no error with MODE=ORACLE (DBMS=V7 and V6).
  - Pro\*COBOL Programmer's Guide 10.2: 14-22 (MODE=ANSI: "You cannot open a cursor that is already open ... (When MODE=ORACLE, you can reOPEN an open cursor to avoid re-parsing.)"), 5-11 ("When MODE=ANSI, you must close the cursor before reopening it"), C-5 (reopening is an Oracle extension), Table 8-4 on 8-24 (SQLSTATE 24000 for SQL-02117). The guide names only MODE=ANSI; Error Messages names ANSI14 and ANSI13 too, and no page contradicts it.
  - Not settled: whether a cursor which REQUEST BEGIN or END may have closed is still open (26, 5.10), so its OPEN with MODE=ANSI, ANSI14 or ANSI13 stays refused.
- **`USQ130` and `USQ131`, searched 2026-12-29**: which connection is current after the current one ended while others are open, and whether a statement prepared before its connection ended is still prepared after a new CONNECT. No page says either.
  - DISCONNECT (iij1742952484981 of Enterprise Developer and Visual COBOL 12.0): "The current connection is either the most recent connection established by a CONNECT statement or a subsequent connection set by a SET CONNECTION statement"; all cursors of the connection are closed; nothing on prepared statements. CONNECT (bcj1764777205979): "all database transactions other than CONNECT RESET work through this most recently declared current connection". SET :h = CURRENT CONNECTION (dvh1742952516867): NONE "if there is no current open connection".
  - The pages of Enterprise Developer 10.0 to 12.0 with "current connection", in English and Japanese: COMMIT, ROLLBACK, INSERT, DELETE, UPDATE, DECLARE CURSOR, SET CONNECTION, SET ERRORMAP, SET TRANSACTION ISOLATION. The example of SET CONNECTION (yfj1742952516683) chooses the connection again before each use.
  - PREPARE (jmt1742952515913), EXECUTE (xhp1742952515067), RESET CONNECTION (epa1742952516327), CLOSE (upl1742952514415: "The cursor must be declared and opened before it can be closed", no SQLCODE).
  - The web, with Yahoo! JAPAN in English and Japanese (eight queries on DISCONNECT, SET CONNECTION, prepared statements, CLOSE after DISCONNECT, -19199, -19701, -19425): copies of the pages above, Reuze 6.0 `dbesql.htm` (an example ends its only connection with DISCONNECT CURRENT) and pages of other vendors. DuckDuckGo and Google asked for a check of the browser, which was not passed.
- **`USQ072`, searched in T0511 (2026-12-25)**: which SQLCODE SET CONNECTION to a name of no connection gives. No page says it.
  - SQLCODE Values (hqm1742952528237): -19701 "NULL connection name" or "Connection name not found", -19702 "Connection name not found" or "Attempt to close non-existent connection"; both "occur when a program refers to a connection which does not exist".
  - SET CONNECTION: yfj1742952516683 of Visual COBOL 12.0, HRDBRHESQL0W of Visual COBOL 3.0 to 11.0 and Enterprise Developer 2.1 to 11.0 (`reference/micro-focus/`): no error named.
  - Net Express 4.0 `dbesql.htm`: SET CONNECTION only in the text on connections, no error.
- **`USQ071`, T0525 (2026-12-25)**: GET DESCRIPTOR ... DATA of an ANSI item without DATA whose TYPE is a RAW type into another kind of host variable, or of another TYPE into a RAW host variable. Searched, by reading and by phrase search of the guides as text:
  - Pro\*COBOL Programmer's Guide 10.2: 10-4 (GET DESCRIPTOR after the FETCH gives the returned data), 10-11 and 10-12 (GET DESCRIPTOR, Usage Notes: "For both input and output, you must set the type to be the external type of your host variable"), Table 4-9 on 4-31 (conversions between columns and host variables; RAW into a character host variable gives hexadecimal characters, note 3), Table 11-2 on 11-12 (the codes). None says what GET gives from an item of one type into a host variable of another.
  - The same Usage Notes in the guides of 12.2, 19 and 26 (`reference/oracle/pro-cobol-*-programmers-guide.pdf`, phrase "external type of your host variable"), with nothing more.
  - SQLLIB, not the database, does this conversion: Oracle Database Free cannot measure it, so the point has no source (scope `SQL`).
  - Settled by the same pages, not points: an item of a RAW type keeps the bytes (10-12 with Table 4-9), and a buffer of an SQLDA whose SELDVTYP is a RAW type gets them, as "These codes determine how Oracle data is converted when stored in the data buffers" (10.2, 11-7).
  - Browser search of T0547 (Yahoo! JAPAN, docs.oracle.com, Oracle error help): nothing more ([search records](README.md#exec-sql-browser-search-t0547)).
- **`USQ093`, T0561 (2026-12-26)**: in the bytes of which character set RETURNED_OCTET_LENGTH of an ANSI item with NATIONAL_CHARACTER 2 and no DATA is. No page says it.
  - Pro\*COBOL Programmer's Guide 10.2, 10-12: Table 10-4 "Length of the returned data in bytes"; Usage Notes "The fields OCTET_LENGTH and RETURNED_OCTET_LENGTH are the lengths in bytes". The same in the 16 guides held from 8.1.5 to 26 (phrase search of their text); 8.0.5 has no ANSI dynamic SQL.
  - Pro\*COBOL Developer's Guide 26, 4.10.7 (the table is in the guides from 11.1 on): the character set of the data is NLS_LANG or NLS_NCHAR by PIC X or PIC N, CHARSET_PICX, CHARSET_PICN and whether NLS_NCHAR is set. An item without DATA has no host variable.
  - Pro\*C/C++ Programmer's Guide 18, 19 and 26, "ANSI Dynamic SQL", GET DESCRIPTOR (`docs.oracle.com/en/database/oracle/oracle-database/<version>/lnpcc/ANSI-dynamic-SQL.html`): the same sentences, no character set.
  - SQLLIB counts it, not the database: Oracle Database Free cannot measure it (scope `SQL`).
  - Engines: Google `/sorry/` (429) and DuckDuckGo (image challenge), not bypassed; Bing gave dictionary pages for "returned" to the English query. Yahoo! JAPAN, six queries in English, Japanese and Chinese (`"RETURNED_OCTET_LENGTH"` with Oracle NCHAR, Pro\*COBOL character set bytes, `site:docs.oracle.com`, 各国語文字 バイト単位, 国家字符集 字节 描述符): the Pro\*COBOL and Pro\*C guides above, and guides of other products (Fujitsu, ECPG, GaussDB), which are no evidence.
- **`USQ095`, T0632 (2026-12-26)**: what an indicator of Method 4 which is no 2-byte binary, as a PIC S9(9) COMP table, gets. No page says it. That the indicators at SELDI/BNDDI are 2-byte integers is settled, by the same search.
  - Pro\*COBOL guides 1.8 (Supplement) and 8.0.3 to 26, and the Japanese ones held but 11.1, which has no Method 4 chapter here: `SEL-DI PIC S9(9) COMP` in the example "Declare the SQLDAs" of all of them (10.2, 11-18; 26, GUID-6F093975). `PIC S9(4) COMP` everywhere else: Figure 11-1 (10.2, 11-4; COMP-5 in the 64-bit figure of 21), 11-29, Sample Program 10 (11-32, 11-33; GUID-C057FFDB; `procobol-samples/sample10.cbl`). SELDI and BNDDI hold "the addresses of data buffers that store indicator-variable values" (11-8; GUID-50504330), and 5-3 has the 2-byte integer.
  - Pro\*C/C++ Programmer's Guide, chapter 15, of 9.2, 10.2, 11.2, 19, 21, 23 and 26: `short **I` for the same field (19, 15.2.3, GUID-54CB400D), and an array of `short` with `FOR :array_size` (15.6.19, GUID-94EB52EA).
  - Release notes, readme files, Getting Started: nothing on it. Error Messages 8.0.5 to 19: PCC-00024 and PCB-00229 "Indicator variables must be defined as 2-byte integers", for declared indicator variables only. OCI 7.3, 19 and 26: `sb2`.
  - -2 for a length above 32767 is said of indicator variables (5-3), not in any Method 4 chapter.
  - SQLLIB reads and writes the indicators, not the database: Oracle Database Free cannot measure it (scope `SQL`).
  - The web: WebSearch in English and Japanese gave only copies of the guides. Browser: Bing, two English queries, one Japanese and one Chinese, unrelated pages; Google `/sorry/` (429) and DuckDuckGo (image challenge), not bypassed. GitHub code search (`SEL-DI OCCURS`, `SELDI SQLADR COMP`, `BND-DI SQLADR`): programs with S9(4) only.
- **`USQ096`, T0634 (2026-12-26)**: what a block or CALL does when it gives a VARCHAR host variable a value longer than its length field, within its declared length. No page tells it.
  - Pro\*COBOL Programmer's Guide 19c, 6.1.2 (GUID-9F511045) and 6.4.3 (GUID-823348E3): the program must set the length field to the maximum before the block. 6.8.2.2 (10.2, 6-16): the same concepts hold for CALL. The guides of 8.0.5 to 26 say the same.
  - 6.1.3.2 (GUID-EDB24807) and 6.5.2 (GUID-DB2A26EF): a cut value raises no exception, and the indicator gets the original length; not which length cuts it.
  - Pro\*C/C++ 19c, 5.1.4 (GUID-6601390B): for a pointer to a VARCHAR, in SELECT and FETCH, the length member is the maximum length. 7.3.3 (GUID-41DF2AB2): the rule of 6.4.3, also for CHARZ and STRING.
  - Local manuals, searched for "length field", "length component", "truncated", "alen" and 長さフィールド: Pro\*COBOL guides 8.0.3 to 26, the Supplement and Precompilers 1.8, readme files and release notes, Pro\*C 19, OCI 7.3, 19 and 26, PL/SQL User's Guide 2.3, 8.0.5 and 10.2, PL/SQL Language Reference 19 and 26, the samples. Error Messages 8.0.5 to 21: ORA-01458, 01459, 01480, 06502, 06505 and SQL-02xxx; none is about a short length field.
  - docs.oracle.com: Pro\*C 2.2, 8.0.4, 8.1.5, 9.2, 10.2, 19, 21, 23 and 26, OCI 8.0.4 and 8.1.7, the error help of ORA-01406, 01458, 01459, 01460, 01480, 06502 and 06505. The same sentences, no consequence.
  - Not reached: `community.oracle.com/thread/536701` and community.hpe.com (403), the comp.nus.edu.sg mirror (401). My Oracle Support needs a login.
  - WebSearch, four queries in English, one in Chinese and one in Japanese: Oracle's guides, and pages on C#, JDBC and PHP binds. Browser: Yahoo! JAPAN, four queries, Oracle's guides and Ask TOM questions on other subjects; Bing, dictionary pages; Google 429 and DuckDuckGo a challenge, not bypassed.
  - SQLLIB decides what it binds: Oracle Database Free would only show what a bind of our own choice does (scope `SQL`).
- **`USQ097`, T0648 (2026-12-26)**: what a program finds in a COMP host variable which COBOL cuts to its PICTURE, after Oracle put a number there which only its bytes hold. What is stored is settled, what the program sees is not.
  - Pro\*COBOL Programmer's Guide 10.2 (19c the same): 4-5 INTEGER is a signed 2-, 4- or 8-byte binary number; 4-31 only a number too large for the bytes is an error; 9-2 Oracle "gets the addresses of the host variables so that it can read or write their values". Database Error Messages 10.2, 12.2 and 19: ORA-01455 is an overflow of the integer, ORA-01457 is about COMP-3; none names the PICTURE.
  - Micro Focus: TRUNC (HRCDRHCDIR73; e_tGrNvvqQi1SuyfwFUsHw; cyadir.htm and prwrit.htm of Server Express 4.0 SP2; the compatibility guide of COBOL for UNIX 5.0) is about stores by statements of COBOL. About 961 held pages with TRUNC were searched; none names SQL, or a value beyond the PICTURE which comes from outside. COBSQL (wsr1742952511382) tells only that COMP can become COMP-5.
  - IBM: Enterprise COBOL 6.4 Programming Guide, p. 419 and 420: TRUNC(STD) "applies only to USAGE BINARY receiving fields in MOVE statements and arithmetic expressions"; p. 509, host variables of SQL: "the data might not be valid because of the decimal truncation rules". CICS TS 5.3 Application Programming Guide (SC34-7401-00), p. 26: COMP-5 for such values.
  - The web, 2026-12-26: Google `/sorry/` (429) and DuckDuckGo (image challenge), not bypassed. Bing, in English and Chinese: unrelated pages, and the last Chinese query could not be read. Yahoo! JAPAN, three queries in Japanese and English: only the user guide of Raincode, about its own compiler.
- **Numbers in an item without a sign, T0647 (2026-12-26)**: 0 to 65535 in 2 bytes and 0 to 4294967295 in 4, as an unsigned integer.
  - The readme of Pro\*COBOL 8.0.5 (w28.htm, "Support of additional datatypes", for 2.0.2 on) names the item: "unsigned comp will be treated as a 2 or 4 byte unsigned integer". The Japanese readmes of 10.1 (ch09.htm) and 11.1 repeat it; that of 11.1 is later than the guide of 10.2.
  - COBSQL (wsr1742952511382) lists `PIC 9(4)` COMP, COMP-4, BINARY and COMP-5 among the types of Pro\*COBOL 8.x or later.
  - Against it: note 4 of the Programmer's Guide, "Only signed numbers (PIC S...) are allowed" (10.2, 4-13), stands unchanged in the guides of 19c (Table 4-6) and 26 (Table 4-7), later than the readmes, on the rows of BINARY, COMP, COMP-4 and COMP-5. So those guides do not support the declaration.
  - Why the readme is followed: the guides do not say what happens with such an item, and the readmes do. The two do not give different values, and none of the pages read tells of an error. Table 4-4 has the external datatype UNSIGNED too, a "2-byte or 4-byte unsigned integer".
  - 8 bytes: the readme names only 2 and 4, so the most is that of a signed INTEGER (4-5); above it is refused, for what Oracle gives and for what is sent.
- **`USQ074` and `USQ075`, searched in T0529 (2026-12-25)**: which SQLTYPE and SQLLEN DESCRIBE of OpenESQL puts for each column type, and the default for dates and times. The pages give the values of SQLTYPE by name and SQLLEN only in part; they disagree on the default of dates.
  - SQLDA データ構造体 (HRDBRHESQL18 of Visual COBOL and Enterprise Developer 10.0 and 11.0, Japanese; fnw1742952544182 of 12.0): the SQLDA, the values of SQLTYPE (ESQL-CHAR 452 to ESQL-PICX-VARYING 1208), SQLLEN "the length of the value", for DECIMAL precision in the first byte and scale in the second, SQLNAMEC the position of a derived column.
  - DESCRIBE (HRDBRHESQL0C): by default DATE-RECORD, TIME-RECORD and TIMESTAMP-RECORD; with BEHAVIOR=OPTIMIZED strings; "most drivers do not fully implement" DESCRIBE BIND VARIABLES.
  - DESCRIBE 文 (BKDBDBDATAS022, fetched from amc.rocketsoftware.co.jp/manuals/ED110/Eclipse/): "the return value of DESCRIBE depends on the data source", generally COMP-3 for NUMERIC and DECIMAL and COMP-5 for integers, SQLLEN "1, 2, 4, or 18" for integers; BKDBDBDATAS019 to BKDBDBDATAS021: PREPARE INTO, FETCH, OPEN and EXECUTE with an SQLDA.
  - DESCRIBEDTCHAR (GUID-158F8CE2: "BEHAVIOR=OPTIMIZED automatically sets DESCRIBEDTCHAR"), DESCRIBEDTREC (GUID-D9FDAD96: default DESCRIBEDTREC), DESCRIBEVARCHAR49 (GUID-AE7E4012), DESCRIBEVARCHARPICX (GUID-56744C9F: default); BEHAVIOR (HRDBRHSQLO08: default BEHAVIOR=OPTIMIZED, MAINFRAME the same).
  - Not found: SQLLEN of BIGINT other than "18", of dates and times, of floating-point, long and Unicode columns, and whether the W types of ODBC reach OpenESQL as such.
  - The precision of a NUMERIC which has none declared, for DESCRIBE CURSOR (elf1742952514882 of Enterprise Developer 12.0): BKDBDBDATAS022 gives SQLLEN "the precision and the scale" of the result, and no page says what they are for such a column. The source of psqlODBC (`main`, REL-16_00_0000, REL-13_02_0000; `getNumericColumnSizeX` and `getNumericDecimalDigitsX` in `pgtypes.c`, SQLDescribeCol in `results.c`) and PostgreSQL 16 with psqlODBC:
    - SQLDescribeCol gives 28 and 6 for a column of a table, and for an expression 28 with the scale of the rows read so far; with `UnknownSizes=2` both of the rows. With `UnknownSizes` 1 (`SQL_ATTR_PGOPT_UNKNOWNSIZES`, 65542) the first SQLDescribeCol of the result set gives the size 0 for one without a precision, and a declared one its own.
    - With `Parse=1`, or for a cursor with a scroll type and a concurrency, that first size is 28 for a column of a table without a precision too.
- **`USQ076`, searched in T0532 (2026-12-25)**: what SQLERRD(5) of Pro\*COBOL has where the guide on the parse error offset does not settle it.
  - Pro\*COBOL Programmer's Guide 19, 8.3.3.4 "Parse Error Offset", p. 8-7 and 8-8: "If Oracle finds an error, an offset is stored in the SQLCA variable SQLERRD(5) ... The offset specifies the character position in the SQL statement at which the parse error begins. The first character occupies position zero", and "If your SQL statement does not cause a parse error, Oracle sets SQLERRD(5) to zero". The same in the Programmer's Guide to the Oracle Precompilers 1.8, chapter 8, "SQLERRD".
  - 10.2, 8-20: "Statements parsed by Pro\*COBOL, such as CONNECT, FETCH, and COMMIT, are not saved in the ORACA". Whether Oracle sets SQLERRD(5) after a statement which it does not parse no guide says; the set of statements is that of `USQ028`.
  - No guide gives the text which the precompiler sends Oracle for a statement with host variables, in which the offset of the database counts. ODPI-C gives `dpiErrorInfo.offset` in bytes of the text which the client sent (for `dpiStmt_executeMany` the offset of a row); ojdbc11 23.26.4.0.0 gives `getErrorPosition` of `oracle.jdbc.OracleDatabaseException`, with `isSqlRewritten` where the driver changed the text (javap on the build machine).
  - The precompiler is no allowed source (user, 2026-12-25), so there is no `measured` level.
- **`USQ118` and `USQ119`**: what SQLERRD(3) of Pro\*COBOL has after a statement which failed, and after statements which process rows of which the guide does not speak.
  - Pro\*COBOL Programmer's Guide 10.2, 8-9 (23, 8-9): it "holds the number of rows processed by the most recently executed SQL statement. However, if the SQL statement failed, the value of SQLERRD(3) is undefined, with one exception. If the error occurred during a table operation, processing stops at the row that caused the error, so SQLERRD(3) gives the number of rows processed successfully." The same in the guides 8.0.5 to 26 and in the Programmer's Guide to the Oracle Precompilers 1.8, chapter 8.
  - "The rows-processed count is zeroed after an OPEN statement and incremented after a FETCH statement. For the EXECUTE, INSERT, UPDATE, DELETE, and SELECT INTO statements, the count reflects the number of rows processed successfully" (the same page). Nothing on CALL, CREATE MATERIALIZED VIEW ... AS SELECT and EXPLAIN PLAN.
  - The example of WHENEVER SQLERROR DO PERFORM (10.2, 8-13; 23, 8-15) has a paragraph `DEL-ERROR` for an error of a DELETE of one row, with the comment "Check for the number of rows processed" and `IF SQLCA.SQLERRD(3) = 0 ... ELSE ...`. Pro\*C 9.2, chapter 9, has the same with "no rows deleted". Both branches are there and no result is told, so it shows that programs look at the field then, and does not settle its value; the text of 8-9 holds.
  - After a FETCH or SELECT INTO of host tables which an error stops at a row, SQLERRD(3) has the rows returned, for FETCH the cumulative number (10.2, 7-6).
  - CREATE TABLE ... AS SELECT: the README of Pro\*COBOL 10.1 and 11.1 (Japanese, `reference/oracle/pro-cobol-10.1-readme-ja/`, `pro-cobol-11.1-readme-ja/`) lists as a corrected defect (bug 414298) that the rows processed were not updated in sqlca.sqlerrd after `EXECUTE IMMEDIATE :create_as_select`; it is corrected in 8.1.5. So the rows count. That the statement itself, not in EXECUTE IMMEDIATE, counts them too is our conclusion.
  - The sample programs of the vendor in `reference/oracle/procobol-samples` (sample3, 8, 10, 12, 14) look at SQLERRD(3) only after a statement which ended well.
  - LOB DESCRIBE has a rule of its own (10.2, 13-19).
  - The web, in English, Japanese and Chinese, with a browser: Brave and Yahoo! JAPAN answered; Google and later Brave asked for a captcha, DuckDuckGo and Mojeek refused, Bing gave pages on other subjects. Found: the guides above, the README above, notes on Pro\*C of uralowl.my.coocan.jp ("processed rows"), a lesson on Db2 (kb.cts-g.ai). CSDN 119741428 and 109117118 and cnblogs 10173051 and 10173059 were in the results and not opened. Nothing tells a value after a failure, nor the rows after CALL or EXPLAIN PLAN.
  - The precompiler is no allowed source, so there is no `measured` level.
- **SQLNAME of a parameter of DESCRIBE BIND VARIABLES FOR, `USQ074`, searched in T0546 (2026-12-25)**: what SQLNAME DESCRIBE BIND VARIABLES FOR puts for an input parameter, which has no name.
  - DESCRIBE (HRDBRHESQL0C of Visual COBOL 11.0, Japanese; elf1742952514882, English; Enterprise Developer 11.0 and Visual COBOL 6.0 the same): BIND VARIABLES FOR returns "information about input parameters ... rather than information about results columns", and nothing on SQLNAME.
  - SQLDA データ構造体 (HRDBRHESQL18): SQLNAMEC is "the column name", and for a derived column its position in the select list; nothing on parameters.
  - BKDBDBDATAS019 to BKDBDBDATAS022 (SQLDA の使用, Visual COBOL and Enterprise Developer 11.0, the same bytes; now in `reference/`): SQLD, SQLTYPE and SQLLEN after DESCRIBE, nothing on SQLNAME.
  - A local search of every page of Visual COBOL 6.0 and 11.0 and Enterprise Developer 11.0 in `reference/micro-focus/` for `BIND VARIABLES` finds only the DESCRIBE pages above. The browser search of T0547 found nothing more ([search records](README.md#exec-sql-browser-search-t0547)).

## Pro\*COBOL: a CHARF in a block of PL/SQL, USQ051 (T0384, T0387, 2026-12-24)

A CHARF host variable or host table in a block is bound as a CHAR of its bytes, as the manuals say; what a longer value does is the point `USQ051` ([unspecified behaviour](../unspecified-behaviour.md#points-of-exec-sql)).

- **What the manuals say**:
  - Pro\*COBOL Programmer's Guide 19c (E96466-02), 4.1.2.2 CHARF (GUID-C6E97CC3), the same in 21c, 23c and 26ai: on input Oracle reads the bytes of the host variable and keeps trailing blanks; on output it blank-pads, and cuts a longer value, the indicator getting its length.
  - Same guide, 6.6 Host Tables and PL/SQL (GUID-F737A34F), and Table 6-1, the same from 10.2 to 26ai: CHARF "can only be mapped to PL/SQL tables of type CHAR".
  - Same guide, 6.6.1 ARRAYLEN (GUID-FD098D13), also 8.0.5, 10.2 and the Precompilers 1.8 guide (A42525-1, ch. 5): a host table is bound with its declared dimension.
  - Same guide, 6.1.3.2 (GUID-EDB24807) and 6.5.2 (GUID-DB2A26EF): PL/SQL raises no exception when it cuts a value for a host variable, and sets the indicator to the original length. This needs a bind larger than the host item; nothing says how much larger.
  - PL/SQL Language Reference 19c (E96448-09), "How Blank-Padding Works": a CHAR receiver is blank-padded to its maximum size, which for a bind is not given.
  - OCI Developer's Guide 19c (E96204-10): CHAR input passes all `value_sz` bytes (GUID-B57A3BE0); PL/SQL Indexed Table Binding (GUID-9603C427) gives `value_sz` and `maxarr_len` as seen on the client only; Buffer Expansion During OCI Binding (GUID-2A4C92CD) and OCI_ATTR_MAXDATA_SIZE (GUID-AD86F080) leave the size of the PL/SQL variable to OCI's "best estimates". The same in 26ai (G43197-06) and, without the attribute, in OCI 7.3 (A32546-1, 1996).
  - Pro\*C/C++ 19c (E96467-01), 7.5, Table 7-1: CHARF maps only to a PL/SQL table of CHAR; CHAR_MAP says nothing on blocks. Pro\*COBOL 19c 14.7.43 PICX (GUID-A4D334AC) is about local CHAR variables, not binds.
- **Searched without result**: the Pro\*COBOL guides 8.0.5, 10.2, 19c, 21c, 23c and 26ai in `reference/oracle/` (CHARF, PL/SQL, blank-pad, declared dimension); the Precompilers 1.8 guide, ch. 5, 6, 10 and appendix E; the PL/SQL User's Guides 8.0.5, 9.2 and 10.2; on docs.oracle.com (2026-12-24) the OCI 19c and 26 pages on binding and data types (the OCI 23 URLs redirect to 26), OCI 7.3 ch. 2 to 6, and seven pages of Pro\*C 19c; a web search for SQLT_AFC with `value_sz` in PL/SQL, which found only usenet threads (not used).
- **Measured** on Oracle Database Free 23.26.4, with raw OCI and through ODPI-C (ledger T0384-afc.c/.out, T0387-afcm.c/.out), databases in AL32UTF8 and JA16SJIS:
  - The client in the character set of the database: PL/SQL sees the bytes of the item; a shorter value is blank-padded to them, compares blank-padded, and a longer one ends the block with ORA-06502.
  - Another client character set: PL/SQL sees the bytes times the width of a character (12 for 4 bytes at AL32UTF8, 8 at JA16SJIS); a longer value comes back cut, with the indicator 0.
  - ODPI-C sets OCI_ATTR_MAXDATA_SIZE for every CHAR bind (`dpiStmt__bind`), which the OCI guide advises against for PL/SQL; raw OCI with and without it gives the same sizes.
  - Oracle shares the cursor of a block among sessions. A child parsed with a larger bind keeps its size (V$SQL_BIND_METADATA: MAX_LENGTH 4000 for a child of the earlier CHAR(2000) bind, 4 for a fresh text), and a table bound smaller then gets ORA-06502 "host bind array too small", even for a shorter value. A session of another character set does the same (`a_charf_table_in_a_block_is_bound_by_its_bytes_guid_f737a34f`).
  - A lone first byte of JA16SJIS at the end of a value given to a CHAR bind is dropped (tests/oracle-sjis `blocktable-charf`, `block-4182`).

<a id="procobol-a-text-bind-cut-usq056-t0455-2026-12-25"></a>

## Pro\*COBOL: a text bind cut to the bind of the client, USQ056 (T0455, 2026-12-25)

What becomes of a value which a block gives a text bind variable, longer than the bind of the client, where NLS_LANG is not the database character set, is the point `USQ056` ([unspecified behaviour](../unspecified-behaviour.md#points-of-exec-sql)).

- **What the manuals say**: the OCI pages of the record of `USQ051` above, Buffer Expansion During OCI Binding (GUID-2A4C92CD) and OCI_ATTR_MAXDATA_SIZE (GUID-AD86F080), leave the size of the PL/SQL variable to OCI's estimates. Pro\*COBOL Programmer's Guide 19c, 6.1.3.2 (GUID-EDB24807) tells how a value longer than the host variable is cut, not the client bind.
- **Searched without result**: the same guides as for `USQ051`; none gives the size of a VARCHAR2 bind in PL/SQL for a client in another character set.
- **Measured** on Oracle Database Free 23.26.4, through ODPI-C with a VARCHAR2 bind of 8191 characters, at databases in AL32UTF8 and JA16SJIS, with NLS_LANG in AL32UTF8, UTF8, US7ASCII, JA16SJIS, JA16SJISTILDE, JA16EUC and JA16EUCTILDE (`the_size_of_a_text_bind_in_each_character_set_t0455`):
  - The client bind has 8191 characters of its set: 32764 bytes in AL32UTF8, 24573 in UTF8 and JA16EUC, 16382 in JA16SJIS, 8191 in US7ASCII.
  - NLS_LANG in the database set: PL/SQL has those bytes; a longer value is ORA-06502.
  - Another set: PL/SQL has three times those bytes at AL32UTF8 and two times at JA16SJIS, at most 32767; a value between the client bind and that size comes back cut to the whole characters within the client bind, without an error (`RPAD('a', 8192)` gives 8191 bytes with NLS_LANG in US7ASCII).
- **The database path** (T0506): a cut leaves the value with more bytes than the client bind less one character of NLS_LANG, the character which did not fit, and leaves no other trace; so a value that long which comes back through the database is the point, and a shorter one was not cut (`a_text_bind_cut_usq056_with_the_database_t0506`; the same measurement test checks that each value Oracle cut is caught).

<a id="procobol-host-tables-and-national-binds-cut-usq056-usq068-t0535-2026-12-25"></a>

## Pro\*COBOL: host-table elements and national binds cut to the bind of the client, USQ056 and USQ068 (T0535, 2026-12-25)

Elements of host tables of VARCHAR2 in a block are cut like a text where NLS_LANG is not the database set (`USQ056`), and national binds are cut in every set (`USQ068`) ([unspecified behaviour](../unspecified-behaviour.md#points-of-exec-sql)).

- **What the manuals say**: the same as for `USQ056` above: OCI leaves the size of the PL/SQL variable to its estimates (GUID-2A4C92CD, GUID-AD86F080); the Pro\*COBOL guide tells how a value longer than the host variable is cut (19c, 6.1.3.2 GUID-EDB24807) and that PIC N goes as NVARCHAR2 (26, 14.8.5), not the size of the client bind.
- **Measured** on Oracle Database Free 23.26.4 through ODPI-C, at databases in AL32UTF8 and JA16SJIS, with NLS_LANG unset, US7ASCII, UTF8 and JA16SJIS (`host_tables_and_national_binds_in_each_character_set_t0535`):
  - An element of a PL/SQL table of VARCHAR2(8000), another set: cut to 8000 characters of NLS_LANG without an error. At AL32UTF8: 8001 or more bytes give 8000 in US7ASCII; 32767 give 24000 in UTF8; 16001 or more give 16000 in JA16SJIS. At JA16SJIS: 32767 give 32000 in AL32UTF8; 8001 give 8000 in US7ASCII, 16001 are ORA-06502.
  - The same set: no cut (32767 bytes ORA-06502 at AL32UTF8; 16001 bytes ORA-06502 at JA16SJIS).
  - An NVARCHAR2 of 8191 characters: 16383 characters of ASCII whole, 16384 ORA-06502, in every set; 10922 characters U+30A2 come back as 10921 (21842 bytes of AL16UTF16) with NLS_LANG unset, UTF8 or JA16SJIS. 16383 came back as 10922 with US7ASCII, but this measuring test connects without NLS_NCHAR.
  - **Measured** as run connects for PIC N, with NLS_NCHAR in AL16UTF16, on Oracle Database Free 23.26.4 at a database in AL32UTF8 (`a_national_bind_cut_usq068_with_the_database_t0535`): 16383 characters U+30A2 come back as 10921 (32763 bytes of UTF-8) with NLS_LANG in AL32UTF8, US7ASCII, UTF8 and JA16SJIS, the whole characters within 32764 bytes, as Java cuts them.

<a id="procobol-browser-search-t0424"></a>

## Pro\*COBOL: tabs in EXEC SQL and CHAR binds of host tables, searched again with a browser (T0424, 2026-12-25)

A browser search found one guide not held before, the Pro\*COBOL guide of Oracle8 8.0.3. It is silent on both points too. So the sample LOBDEMO1.PCO tells the stops of a tab, a tab in a literal is the point `USQ052` ([above](#procobol-tab-in-sql-text)), and the size of a CHAR bind in a block is the point `USQ051` ([above](#procobol-a-charf-in-a-block-of-plsql-usq051-t0384-t0387-2026-12-24)). How the browser was run: [micro-focus.md](micro-focus.md#mf-browser-search-t0424).

- **New**: Programmer's Guide to the Oracle Pro\*COBOL Precompiler, Release 8.0, A54659-01 (8.0.3), from the Wayback copy of a UMBC mirror (`reference/oracle/pro-cobol-8.0.3-programmers-guide/`; preface, chapter 5 and appendixes C and E not archived).
  - "Coding Area" (ch04): "You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)"; with FORMAT=TERMINAL "columns 1 through 6 are omitted, making column 7 the left-most column". Nothing on tabs.
  - "Using Host Tables" (ch06): "By default, when binding such a host table, Pro\*COBOL use its declared dimension"; Table 6-1 maps CHARF only to a PL/SQL table of CHAR; "PL/SQL does not raise an exception when a truncated string value is assigned to a host variable". The same as 8.0.5 to 26ai; no bind length.
  - ch03: with a multi-byte NLS variable, CHARF input "is stripped of any trailing double-byte spaces" (PIC N, not this point).
- **Queries** (q3, 12, DuckDuckGo and Yahoo! JAPAN): "Pro\*COBOL tab character in EXEC SQL source", "Pro\*COBOL precompiler tab expansion column", "\"Pro\*COBOL\" tab stop source format TERMINAL ANSI", "Pro\*COBOL タブ文字 EXEC SQL プリコンパイル", "Pro\*COBOL 制表符 EXEC SQL 预编译", "site:docs.oracle.com Pro\*COBOL tab character", "procob tab character PCB-S error", "Pro\*COBOL CHARF host table PL/SQL block bind length", "Pro\*COBOL host table PL/SQL table CHAR ORA-06502 \"host bind array too small\"", "Pro\*COBOL PIC X host array PL/SQL table CHAR VARCHAR2 binding length", "site:docs.oracle.com \"host bind array too small\"", "Pro\*COBOL ホスト表 PL/SQL 表 CHAR バインド 長さ".
- **What they found**: the guides already held (8.0.5 A58232, 9.2 A96109, 11.2, 12.1, 18, 19c, 21c, 23ai, their Japanese editions), the Japanese PDFs of 8.1.5 (A62771-1), 9.0.1 (J04180-01) and 9.2 (J06298-01) on docs.oracle.com/cd/F25597_01 (translations of books held in English), Pro\*COBOL messages 9.2 and 8.0.3 (PCB, held), "Running the Oracle Precompilers" of 21c (zzpre), NEC's "COBOL SQL アクセス プログラミングの手引" (another vendor), and forum threads on ORA-06502 "host bind array too small" (Stack Overflow, Experts Exchange, orafaq, Tek-Tips; not evidence). None says how a tab is counted, or how long a CHAR bind of a host table is in PL/SQL.
- **AMC FAQ** (Micro Focus side): CB05007, SX03009 and VC05001 are about loading the Oracle run-time (`rtsora`, `ORASQL8`); nothing on tabs or binds.

<a id="openesql-cursor-options-t0539"></a>

## OpenESQL: cursor options through ODBC no page settles (T0539, 2026-12-25)

Five points of OPEN and of positioned statements are refused, because the Micro Focus pages searched do not say what OpenESQL does there. A browser search of the web (T0547) found no page that settles them, so they stay refusals, the choice of SCROLL and OPTIMISTIC as the point `USQ079` since T0545 ([search records](README.md#exec-sql-browser-search-t0547)). The choice among the options of the driver and the read-back are pinned by unit tests of the description library (`scroll_and_optimistic_options_through_odbc_vrs1742952484075`, `attributes_read_back_through_odbc_vrs1742952484075`), as psqlODBC reaches only some of their cases.

- **A concurrency without a scroll option** (`DECLARE C CURSOR LOCKCC FOR …`, `UPD_CONCURRENCY` on a cursor of type FORWARD): DECLARE CURSOR (vrs1742952484075) lists the options but not their combination; BEHAVIOR (HRDBRHSQLO08) gives defaults per DBMS only; RO_CURSOR, UPD_CONCURRENCY, UPD_CURSOR (BKDBDBESQL08F004, F005, F006) say "standard ODBC types". None says what happens when the driver changes the concurrency (psqlODBC changes LOCK and VALUES to ROWVER, 01S02).
- **`WHERE CURRENT OF` in dynamic SQL**: at which connection, and with a cursor which is not open. Searched: PREPARE (jmt1742952515913), EXECUTE (xhp1742952515067), EXECUTE IMMEDIATE (ezh1742952515167), UPDATE and DELETE (Positioned) (bmh1742952517431, fut1742952514698) of Visual COBOL 12.0; all pages of `reference/micro-focus` which have both `CURRENT OF` and `PREPARE` or `EXECUTE IMMEDIATE`. No example and no sentence of a positioned statement in dynamic SQL. The web was not searched: nothing is refused for it, the driver answers.
- **The ODBC cursor name with NOCURSORCASE**: UPDATE (Positioned) (bmh1742952517431) and DELETE (Positioned) (fut1742952514698) say OpenESQL "sets ODBC cursor names to be the same as COBOL cursor names"; CURSORCASE (HRDBRHSQLO0F) says how COBOL cursor names compare, not in which case the ODBC name is set. With NOCURSORCASE, WHERE CURRENT OF a cursor whose DECLARE writes its name in lower case is refused.
- **SCROLL and OPTIMISTIC with more than one option the driver supports**: DECLARE CURSOR (vrs1742952484075) says OpenESQL picks an option the driver supports, not which one. With one option it is taken; with none the cursor is refused; several are the point `USQ079` (T0545), refused by default, at `unguaranteed` the first which the driver supports of `KEYSET`, `STATIC` and `DYNAMIC`, and `OPTCC` before `OPTCCVAL`.
- **A read only cursor with kind = "sqlserver" and no RO_CURSOR**: BEHAVIOR (HRDBRHSQLO08) gives the default "FORWARD or IC_FH", and RO_CURSOR (BKDBDBESQL08F004) says IC_FH becomes FORWARD on a connection with MARS. Whether the connection has MARS is not in the description of the input, so the cursor is refused rather than taken as FORWARD.
- **A driver which does not keep an attribute as set** (read back after setting): no page says whether OpenESQL fails the OPEN or goes on with the changed attribute. Refused.

<a id="procobol-ansi14-close-on-commit-t0574"></a>

## Pro\*COBOL: what COMMIT and ROLLBACK close under MODE=ANSI14 without CLOSE_ON_COMMIT (T0574, 2026-12-25)

Not settled: Oracle's pages contradict each other in every Pro\*COBOL guide from 8.0 to 26ai, and no page reconciles them. Under MODE=ANSI14 (or ISO14) without CLOSE_ON_COMMIT, a COMMIT or ROLLBACK may close every explicit cursor not declared WITH HOLD, or only the cursors of FOR UPDATE and CURRENT OF. No manual settles which, so this is the point `USQ080` ([unspecified behaviour](../unspecified-behaviour.md#points-of-exec-sql), T0575; refused by default). MODE=ANSI (all close) and MODE=ANSI13 and ORACLE (only FOR UPDATE and CURRENT OF) are not in doubt.

- **All explicit cursors close** (Pro\*COBOL Developer's Guide 26ai, G44201-03; 19c E96466-02 pages in brackets):
  - 3.6 Using the COMMIT Statement (LNPCB-GUID-F6D78EC6, 19c 3-11): "If MODE=ANSI | ANSI14 or CLOSE_ON_COMMIT=YES is used, then all explicit cursors are closed." Then: "When MODE={ANSI13 | ORACLE}, explicit cursors not referenced in a CURRENT OF clause remain open across commits."
  - 3.7 Using the ROLLBACK Statement (LNPCB-GUID-C323E4D2, 19c 3-13): "If MODE={ANSI | ANSI14}, then all explicit cursors are closed."
  - The same two sentences appear in 8.1.6 to 26ai and in the Japanese 26ai guide. 8.0.3, 8.0.5 and 8.1.5 have "MODE={ANSI|ANSI14}, closes all explicit cursors".
  - Developer's Guide to the Oracle Precompilers, Release 26, G44321-01: 6.7.47 MODE (ZZPRE-GUID-6D682FBD) says "Issuing a COMMIT or ROLLBACK closes all explicit cursors. (When MODE={ANSI13|ORACLE}, a commit or rollback closes only cursors referenced in a CURRENT OF clause.)". The sentence stands under "When MODE=ANSI"; ANSI14 is on this side there only because the parenthesis names just ANSI13 and ORACLE. 4.4.4 Closing a Cursor (ZZPRE-GUID-9ABBDACE) says "when MODE={ANSI|ANSI14}, issuing a commit or rollback closes all explicit cursors", and 7.5 (ZZPRE-GUID-73E5DA28) says the same of ROLLBACK; both name ANSI14. The COMMIT bullet of 7.4 (ZZPRE-GUID-A4B199D5) reads "when MODE={ANSI13|ORACLE}, closes all explicit cursors". The sentence after it says the opposite, and the 1.8 text of the same bullet has "MODE={ANSI|ANSI14}", so that bullet is a slip.
  - Programmer's Guide to the Oracle Precompilers 1.8 (A42525-1, 1997), written before CLOSE_ON_COMMIT existed, says the same in ch04 (Closing a Cursor), ch06 (MODE) and ch07 (COMMIT, ROLLBACK).
  - The usage notes of CLOSE_ON_COMMIT in Pro\*COBOL 8.0.3 and 8.0.5 say "Issuing a COMMIT or ROLLBACK closes all explicit cursors. (When MODE={ANSI13|ORACLE}, a commit or rollback closes only cursors referenced in a CURRENT OF clause.)". From 8.1.5 to 10.2 the parenthesis reads "When MODE=ORACLE". From 11.1 on the sentence is gone.
- **Only the cursors of FOR UPDATE and CURRENT OF close**:
  - 14.3.2 Macro and Micro Options (LNPCB-GUID-B8F5D2F9), Table 14-1 (19c 14-4): the row "MODE=ANSI14 | ANSI13 | ISO14 | ISO13" sets CLOSE_ON_COMMIT=NO, DECLARE_SECTION=YES and END_OF_FETCH=100. The Japanese 26ai table is the same, and so is the table in every guide since 8.0.5 (Table 7-1 there).
  - What CLOSE_ON_COMMIT=NO means: 14.8.6 CLOSE_ON_COMMIT (LNPCB-GUID-839B1E64, 19c 14-14) says "When CLOSE_ON_COMMIT=NO (when MODE=ORACLE), issuing a COMMIT or ROLLBACK will close only cursors that are declared using the FOR UPDATE clause or are referenced in a CURRENT OF clause". 5.5.4 Closing a Cursor (LNPCB-GUID-7EFA839A) says the same.
- **Why neither side wins**:
  - Both stand in the same edition of every guide since 8.0, so the rule that the later manual wins does not decide it.
  - Both could be true only if MODE=ANSI14 closed cursors apart from the micro option. The 8.0.3 notes of CLOSE_ON_COMMIT speak of "the existing behavior which is associated with the MODE option". But for MODE=ANSI the guides say CLOSE_ON_COMMIT=NO keeps the cursors open (5.5.1 Declaring a Cursor, LNPCB-GUID-925C6FC9: "Setting CLOSE_ON_COMMIT=NO when MODE=ANSI results in performance improvement"). There, then, MODE does not close cursors apart from the micro option, and no page says that ANSI14 is different.
  - 14.8.6 and 5.5.4 tie NO to MODE=ORACLE and YES to MODE=ANSI, and do not name ANSI14.
  - SQL-02114 (Database Error Messages 19 and 21) names MODE={ANSI|ANSI14} only for a CLOSE of a cursor already closed. It does not say what COMMIT closes.
  - Pro\*C/C++ has no MODE=ANSI14: Table 10-1 of Pro\*C 9.2 lists only ANSI and ORACLE.
  - It cannot be measured. The behaviour is in the run time of the precompiler (SQLLIB), not in the database, and Pro\*C is not an allowed source.
- **Searched**: the guides in `reference/oracle/`, docs.oracle.com, Yahoo! JAPAN, Bing and WebSearch. Google and DuckDuckGo showed challenges, which were not passed. See [README.md](README.md#procobol-ansi14-close-on-commit-t0574).

<a id="procobol-is-distinct-from-t0646"></a>

## Pro\*COBOL: IS [NOT] DISTINCT FROM in the SQL of Oracle (T0646, 2026-12-26)

No SQL Reference of Oracle has the predicate, up to 26ai (G57157-02, July 30, 2026), so strict mode reports it for every version of Pro\*COBOL. Conclusion: [sql.md](../using/input/sql.md).

- **Local**, searched as text, also across line ends, for `DISTINCT FROM`, `T151`, `T152` and "DISTINCT predicate":
  - The SQL References 8.0.5, 8.1.5, 8.1.6, 8.1.7, 9.0, 9.2, 10.1, 10.2, 11.1, 11.2, 12.1, 12.2, 18, 19, 20, 21, 23 and 26, and the PL/SQL Language References 23 and 26: none has it. "distinct from" is there only in prose (the `SET` function).
  - Table 6-1 of 26 (page 3 of chapter 6) lists the conditions: `IS [NOT] NULL|TRUE|FALSE` and `IS OF type` are there, `IS DISTINCT FROM` is not.
- **docs.oracle.com**, release 26: Conditions, Comparison Conditions, Null Conditions, and Oracle Support for Optional Features of SQL/Foundation: 200, none has it. The last goes from T141 to T172.
- **Error Help of 26ai**, ORA-00908 (`reference/oracle/database-error-help/ora-00908.html`): "Unexpected token string after IS or IS NOT, when expecting a predicate, like NULL or TRUE." It names NULL, TRUE, FALSE, JSON, NAN and EMPTY, not DISTINCT.
- **The server**: a manual can lag behind it, so the test `is_distinct_from_is_refused_by_the_database_t0646` asks Oracle Database Free. Measured on 23.26.4 (2026-12-26): both forms are ORA-00908, and the same query with `DECODE` is taken. The message of strict mode speaks only of the SQL Language References.
- **Other pages**, no manuals, which agree:
  - modern-sql.com, `is-distinct-from`: Oracle has neither T151 nor T152; it names `DECODE(A, B, 0, 1) = 0` instead.
  - www.cnblogs.com/xjnotxj/p/12734792.html (2020, Chinese): Oracle does not support it.
- **Not readable**: forums.oracle.com, a post whose address is `support-is-not-distinct-from-syntax-7785`: 403.
- **Search engines**:
  - Yahoo! JAPAN, in English, Japanese and Chinese: the hits above; the others are on other databases.
  - Bing, in English and Chinese: only pages on other subjects.
  - Google (429) and DuckDuckGo asked for a check, which was not passed.

<a id="procobol-units-of-plsql"></a>

## Pro\*COBOL: units of PL/SQL made by CREATE, and their last semicolon

A unit which ends with `END` needs the semicolon after it, or the database makes it invalid with ORA-24344. The guide does not tell what goes to the database, so it is measured on Oracle Database Free 23.26.4, in AL32UTF8 and in JA16SJIS, by ODPI-C and JDBC.

| Unit | With the last semicolon | Without it |
| --- | --- | --- |
| PROCEDURE, FUNCTION, PACKAGE, PACKAGE BODY, TYPE BODY, TRIGGER with a block | VALID | INVALID |
| TYPE | VALID | VALID |
| TRIGGER with CALL | INVALID | VALID |

- **The warning**: ODPI-C gives ORA-24344 as the last warning of the connection, JDBC an `SQLWarning` of the statement (Database Error Messages 19: "success with compilation error"). `ALTER ... COMPILE` and `CREATE FORCE VIEW` give it too. Pro\*COBOL tells it in SQLWARN5 after a static `CREATE` of a procedure, function, package or package body (Programmer's Guide 10.2, 8-9), with "The failure generates a warning, not an error" (6-16); the others are the point `USQ120`.
- **Another warning**: `CREATE TABLE ... AS SELECT` with NULLs in an aggregate function ends without a warning in OCI (`design/probes/procobol-sqlca/oci-7.txt`). JDBC gives the same `SQLWarning`, ORA-17110 "Execution completed with warning", for it (ORA-24347, "Warning of a NULL column in an aggregate function", Database Error Messages 19) and for ORA-24344. `CREATE MATERIALIZED VIEW` with such a query, `BUILD DEFERRED` too, and `CREATE VIEW` end without a warning, and the unit is VALID. Programmer's Guide 10.2, 8-9, has SQLWARN2 for the NULLs which a group function left out and does not limit it to queries; no client tells it for the view, and only JDBC for the table: both are the point `USQ115`. Not for a view BUILD DEFERRED, nor for one ON PREBUILT TABLE, which registers a table that has the rows, "to avoid the expense of executing the query" (SQL Language Reference 19 and 23, ch. 14, CREATE MATERIALIZED VIEW; 10.2, 15-12).
- **No commit**: a cursor FOR UPDATE is fetched from after ALTER SESSION, SET ROLE, EXPLAIN PLAN and CREATE PRIVATE TEMPORARY TABLE; after COMMENT and ALTER TABLE it is ORA-01002 (SQL Language Reference 19, ch. 10).
- **Tests**: `the_units_of_plsql_which_a_program_makes_6_15_8_9` (cobaltite-cli, run, compiled and Java, both databases), `the_statements_which_commit_by_themselves_2_1_3_11` (cobaltite-interp).

<a id="procobol-raw-bind-of-a-block-t0526"></a>

## Pro\*COBOL: the size of a bind of a block against the size of its host variable

A block may give a host variable a longer value than its item, read it back whole, and give it a shorter one, without ORA-06502. So Cobaltite binds a RAW with 32767 bytes and a text with at least 8191 characters, not with the size of the item, for which Oracle raises ORA-06502.

- **The error is excluded**: "Pro\*COBOL no longer returns ORA-6502 with PL/SQL bind (9905110)" (Release Notes 12.1, 12.2, 18, 19, 21 and 23, "Bugs Fixed in Pro\*COBOL Release 12.1"; the 19c Japanese edition, GUID-78508DB0-F1F7-435B-B43A-934B23FE1D29).
- **Texts**: "PL/SQL does not raise an exception when a truncated string value is assigned to a host variable", and an indicator gets the original length (Programmer's Guide 26, 6.1.3.2 and 6.5.2; the same in 8.0.5 to 23).
- **RAW**: "RAW data is like CHAR data, except that Oracle9i assumes nothing about the meaning of RAW data and does no character set conversions" (Programmer's Guide 10.2, 4-6; 19c, 4.1.2.15; the same in 8.0.5 to 26). So the rule of the texts holds within the block. A RAW still longer at its end is refused, as no page has a cut of a RAW.
- **The size itself** is told by no page. The program declares the size of a bind (OCI Programmer's Guide 19c, GUID-2A4C92CD). For a VARCHAR it is that of its length field, which the program sets to the declared length before the block (10.2, 6-1 and 6-8).
- **Searched** for the size: the Pro\*COBOL Programmer's Guides 8.0.5 to 26 (the buffers of an SQLDA and of LOBs, and CONVBUFSZ of 19, 4.12.2.1, are others) and the release notes 12.1 to 23. On the web, Yahoo! JAPAN gave chapter 6 of the guide and general pages on ORA-06502, Bing nothing related, and DuckDuckGo a challenge.
- **Measured** on Oracle Database Free 23.26.4 with a bind of the size of the item and a value of one byte more: ORA-06502 for a RAW, and for a text where NLS_LANG is the set of the database, also when the block replaces the value by a shorter one.
- **Tests**: `a_raw_bind_of_a_block_t0526` (the bind of the item's size), `a_longer_value_read_back_in_a_block_6_1_3_2` (run, compiled programs and Java).

<a id="plsql-bytes-of-a-bind"></a>

## The bytes of a text bind in PL/SQL, in the interpreter as in the database

The interpreter gives a text of a block the bytes which Oracle has for the bind of the database path. No page tells them, so they are measured on Oracle Database Free 23.26.4, at a database in AL32UTF8 and one in JA16SJIS.

- **NLS_LANG in the set of the database**: the bytes of the bind of the client. **In another set**: three times them at AL32UTF8 and two times at JA16SJIS, at most 32767, and the value is cut to the bind of the client. This holds for NLS_LANG in AL32UTF8, US7ASCII, JA16SJIS, UTF8, JA16EUC and JA16EUCTILDE, for texts and for the elements of host tables of VARCHAR2 and CHAR.
- **A bind of 32767 bytes**, whose size counts bytes: a value of 100 to 32767 bytes which the block gives, OUT or IN OUT, comes whole at both databases with NLS_LANG in AL32UTF8, UTF8, JA16SJIS and US7ASCII. A size in characters has only 32764 of them in AL32UTF8 and 32766 in JA16SJIS, and a longer value is ORA-06502. 10923 half-width katakana at AL32UTF8 are 32769 bytes and ORA-06502 with either.
  - Pages: "Oracle returns the number of bytes specified for the output host variable" (Pro\*COBOL Developer's Guide 26, 4.1.2.20); `value_sz` of `OCIBindByName` is "always expected to be the size in bytes" (OCI Programmer's Guide 19).
  - The JDBC driver takes and gives an element of a PL/SQL table of at most 32766 bytes.
- **More than 32767 bytes** in the bind of the client: a LONG. LENGTHB of it is ORA-22998, a number or DATE into it PLS-00382, and `IS NULL` runs. A RAW of more than 32767 bytes is ORA-06502 in `UTL_RAW.LENGTH`. The interpreter refuses such a block.
- **At most 32767 bytes in NLS_LANG, more in the set of the database** (10923 half-width katakana from JA16SJIS to AL32UTF8, 32769 bytes): ORA-01460, for a text, a CHARF and the elements of host tables of VARCHAR2, CHAR and CHARF. The interpreter refuses such a block.
- **In a statement of SQL of the block**: a value of 32000 bytes is whole in LENGTH, in LIKE and in a CLOB column. A VARCHAR2(4000) column takes 4000 bytes, and 4001 are ORA-12899.
- **A block of `EXECUTE IMMEDIATE`** (PL/SQL Language Reference 23, ch. 14, does not tell the size): a text of `USING OUT` or `IN OUT` has the length of the variable, in its bytes or characters, a parameter that of its argument, a CHAR which is only OUT 2000 bytes and an NCHAR 1000 characters. A RAW has the bytes of its variable, as a parameter OUT or IN OUT of RAW has those of its argument.
- **Tests**: `the_sizes_of_binds_by_the_interpreter_as_by_the_database_t0570`, `a_text_which_grows_over_32767_bytes_in_the_set_of_the_database_t0570`, `a_long_is_refused_from_the_length_at_which_oracle_has_one_t0570`, `the_binds_of_a_block_of_execute_immediate_have_the_length_of_their_variables_t0570` (cobaltite-description, both databases), `a_text_at_the_most_of_a_varchar2_of_plsql_guid_2a4c92cd` (tests/oracle.rs).

<a id="plsql-char-tables-in-another-set"></a>

## Host tables of texts in a block: VARCHAR2 or CHAR, and the LENGTH of a long CHAR

Table 6-1 gives a host table of STRING, VARCHAR, LONG VARCHAR and VARCHAR2 a PL/SQL table of VARCHAR2, and one of CHARF, CHARZ and LONG a table of CHAR (Pro\*COBOL Programmer's Guide 10.2, 6-11; Developer's Guide 26, 6.6). A long element of a table of CHAR can have too small a LENGTH where NLS_LANG is not the set of the database; no page says so.

- **Measured** on Oracle Database Free 23.26.4, at a database in AL32UTF8 and one in JA16SJIS, with letters of ASCII, by LENGTH in a procedure which gets the table. The numbers of US7ASCII and UTF8 are those at AL32UTF8; at JA16SJIS the same sizes are short, by other numbers:

| NLS_LANG | Table of CHAR of 2000 characters or 32767 bytes | CHARF, a CHAR of the bytes of its element |
| --- | --- | --- |
| the set of the database | right, 2000 to 8001 bytes | right, 2000 to 8001 and 32767 |
| US7ASCII | 2000 right; 2001 gives 1867, 3000 gives 2846, 8001 gives 7819 | right to 8001; 32767 gives 31179 |
| UTF8 | right to 3000; 8000 gives 7927 | right to 8001; 32767 gives 32378 |
| AL32UTF8 at JA16SJIS | right to 8000; 8001 gives 7996 | right to 8001; 32767 gives 32748 |
| JA16SJIS at AL32UTF8 | right to 8001; 10922 half-width katakana are wrong | right to 32767 |

- LENGTHB is right in each case, and so is LENGTH of an element of a table of VARCHAR2 from 2000 to 8001 bytes.
- Not measured: CHARF of 8002 to 32766 bytes, which is refused as from 8002 bytes on.
- **Parameters**: a table of VARCHAR2 for a parameter TABLE OF CHAR is ORA-06550, and one of CHAR for TABLE OF VARCHAR2 too. The program gets that error.
- **Tests**: `host_tables_of_string_varchar_and_charz_in_a_block_6_11` (tests/oracle.rs, both databases), `an_element_of_a_table_of_char_whose_length_comes_short_6_11` (cobaltite-description), `host_tables_of_string_and_varchar_are_tables_of_varchar2_6_11` (cobaltite-interp).

<a id="jdbc-plsql-tables-of-raw-t0656"></a>

## Host tables of RAW in a block: LONG RAW, and the JDBC driver (T0656, 2026-12-26)

A host table of RAW, VARRAW or LONG VARRAW is a PL/SQL table of RAW. One of LONG RAW is refused, and Java refuses one which a block uses whole.

- **LONG RAW**: Table 6-1 "Legal Datatype Conversions" of the Pro\*COBOL Programmer's Guides 10.2 (6-11), 19, 23 and 26 has a row for host tables of RAW, VARRAW and LONG VARRAW, and none for LONG RAW. Table 7-1 of the Pro\*C/C++ Programmer's Guide 19 has none either.
- **JDBC**: "The database only exports a limited form of this to the client where the keys must be numeric, positive and dense and the values can be only numeric or string" (JDBC Java API Reference 19, `OraclePreparedStatement.setPlsqlIndexTable`). The same page names RAW for `elemMaxLen`, which does not say that the driver takes such a table.
- **Not used**: `createOracleArray` (JDBC Developer's Guide 19, 4.7) needs the name of a type of the database, which a block of the program does not give.
- **IN, OUT or IN OUT**: Oracle Database Free 23.26.4 takes the table for OUT where the block only gives its elements values (`:=`, INTO, USING OUT, an OUT parameter), and for IN OUT where it reads one anywhere. As OUT, the elements before the last which gets a value come back NULL, and those after it are not touched. The same for RAW, texts and numbers, and for the tables which the JDBC driver binds.
- **Tests**: `a_host_table_of_raw_in_a_block_t0656` and `a_host_table_which_a_block_only_gives_values_t0656` (both databases), `raw_route_host_tables_of_blocks_t0358` (the text which Java sends), `tests/oracle-refused/raw-table-block.cbl`.

<a id="jdbc-parameter-modes"></a>

## The mode of the parameter of a routine, for the JDBC driver

The JDBC driver does not give back a PL/SQL table which goes to an IN parameter, and no page says so. So Java looks for the mode of the parameter in the text of the block and in the data dictionary.

- **ALL_ARGUMENTS** (Database Reference 19, 2.72, GUID-1F535054): IN_OUT is IN, OUT or IN/OUT; POSITION is that of the argument, 0 for the value of a function; OVERLOAD numbers the overloaded ones of a package; DATA_LEVEL 0 is the parameter itself. Asked by OWNER, PACKAGE_NAME and OBJECT_NAME: its OBJECT_ID is not always the object number of NAME_RESOLVE, as for DBMS_OUTPUT (9149 and 9147, Oracle Database Free 23.26.4).
- **DBMS_UTILITY.NAME_RESOLVE** (PL/SQL Packages and Types Reference 19, GUID-4A02342B): resolves a name "including synonym translation and authorization checking as necessary"; context 1 is "PL/SQL (for 2 part names)"; the types are 7 (procedure), 8 (function) and 9 (package). A name of a database link gives DBLINK, not the object.
- **Not used**: DBMS_DESCRIBE.DESCRIBE_PROCEDURE of the same manual has the same modes, but gives each overloaded one in arrays, and no more than ALL_ARGUMENTS.
- **Not told by any page**: which overloaded one PL/SQL takes for a call of the program. So the mode counts only where all of them agree. Where the database compiles the block with an expression in the place of an element, that has the type of the element, `TO_NUMBER('0')` for a number, as PL/SQL looks for PLS_INTEGER before NUMBER (PL/SQL Language Reference 19, 8, "Overloaded Subprograms").
- **Test**: `the_mode_of_a_parameter_by_the_data_dictionary_guid_1f535054` (tests/oracle.rs, both databases).

<a id="java-block-bind-size-t0626"></a>

## The size of a text bind inside a block, in Java (T0626, 2026-12-26)

No page tells which size the JDBC driver declares for a text bind, or with which one PL/SQL binds a variable to a statement of its own. So the way Java takes is checked at a database, not by a page.

- **What pages say**: the program declares the size of a bind (OCI Programmer's Guide 19c, GUID-2A4C92CD). NVL gives a VARCHAR2 for character data (SQL Language Reference 23, "NVL"). `||` of a VARCHAR2 is limited to 4000 characters, or 32767 with MAX_STRING_SIZE = EXTENDED ("Concatenation Operator").
- **Searched**: the JDBC Developer's Guides 19 and 23 for `defineParameterType` (not there) and 32767 (only for the elements of PL/SQL tables); the PL/SQL Language References 19 to 26.
- **Measured** on Oracle Database Free 23.26.4 (T0623): a local VARCHAR2(32764) of the block with a value of 10 bytes gives the statement a bind of at most 4000 bytes. A host variable in `USING` of a dynamic statement gives it the size of its own bind, and a variable of PL/SQL or a parameter that of its value (T0626).
- **Comparison**, measured on the same database in AL32UTF8 and JA16SJIS: a local CHAR and a fixed CHAR of the JDBC driver (`setFixedCHAR`) are compared blank-padded with a CHAR; `NVL(Q, :e)` and `COALESCE(Q, :e)` are not. `CASE WHEN :e IS NULL THEN Q END` is, but leaves the limit of 4000 bytes. A local CHAR of 4001 bytes gives the statement the larger limit itself.
- **Longer texts compared**, measured there with 10, 1500, 4000, 4001 and 32000 bytes: `f || 'X '` equals `f || 'X'` for the fixed CHAR of the driver, and for a local CHAR where it is not limited to 4000 bytes; not for an NVL. DUMP shows 96 and 1. The same holds in CONCAT, UPPER, CASE, a subquery in FROM, LATERAL, APPLY, JOIN USING and NATURAL JOIN.
- **Rows compared**: UNION, DISTINCT, GROUP BY and ORDER BY do not pad: two such texts, one with a blank more, are two rows with each of the three.
- **Delimiters**: the delimiter of LISTAGG and the character of SYS_CONNECT_BY_PATH (SQL Language Reference 23) stay as they are, without an NVL.
- **Tests**: `a_text_bind_in_sql_of_a_block_t0626` (tests/oracle.rs) compares each form in run and Java.

<a id="procobol-fetch-without-into"></a>

## Pro\*COBOL: FETCH without INTO, and Figure 7-2

A FETCH of Pro\*COBOL needs INTO or USING. One drawing shows INTO as optional; it is of the array syntax of DB2 only.

- **FETCH** (Programmer's Guide 19c, 5-11, E-37): "the INTO clause and list of output host variables are part of the FETCH statement". The drawing has no way around INTO and USING, nor has that of FETCH DESCRIPTOR.
- **Figure 7-2, "Additional Fetch Syntax"** (19c, 7-20; the same in the guides 11.1 to 26): INTO can be left out. It holds only with `DB2_ARRAY=YES` (7-21), an option which is refused. Whoever adds that option has to lift the refusal of FETCH without INTO for it.
- **Tests**: `two_hyphens_inside_the_name_of_a_cursor_2_2_6` for the refusal; `EXEC ORACLE OPTION (DB2_ARRAY=YES)` is refused in the tests of the options (cobaltite-interp).

<a id="procobol-for-zero"></a>

## Pro\*COBOL: FOR with a count of 0, and P in a picture

With a count of 0 no rows are processed. The older guides of Pro\*COBOL tell it, and those of the Precompilers up to 21; the later ones of Pro\*COBOL do not name 0. What SQLCODE is then stays open.

- **FOR of 0**: "the number must be positive. If it is negative or zero, no rows are processed" (Programmer's Guide 8.0.5, 10-12; 8.0.3, chapter 10; Precompilers 1.8, chapter 9; 9.2, https://docs.oracle.com/cd/B10500_01/appdev.920/a42525/ch09.htm; 21, 9.7, https://docs.oracle.com/en/database/oracle/oracle-database/21/zzpre/using-host-arrays.html). Pro\*C/C++ 2.2 and 8.0 add "and Oracle issues an error message", without a number (https://docs.oracle.com/cd/A58617_01/server.804/a58233/arr.htm).
- **FOR below 0**: from 8.1.5 on "the value is treated as an unsigned quantity. An attempt to pass a negative value ... will result in unpredictable behavior" (10.2, 7-13), which holds before the older text.
- **Not told**: SQLCODE and SQLERRD(3) after such a statement. ORA-24333, "zero iteration count", is that of OCI; no page ties it to FOR.
- **P in a picture**, as `PIC 999PP`: searched in the Programmer's Guides 8.0.5 to 26 and the readme of 8.0.5 for "P" in a picture, "scaling" and "scaled". Table 4-6 and the text around it have only 9, S and V. No page names P.
  - Binary items: "scaled binary numbers are not supported" (Programmer's Guide 8.0, 9.0.1 and 26, "Datatypes and Host Variables"), and PCB-00209 "Scale is not supported for host variable" for COMP, COMP-4, COMP-5 and BINARY (Error Messages 8.0.5 to 10.2). That P is such a scale is an inference.
  - COMP-3 and DISPLAY: nothing.
- **Searched**: `reference/oracle/`, all guides of Pro\*COBOL and of the Precompilers there, and Pro\*C/C++ 19; the web in English, Japanese and Chinese, without a browser.

<a id="procobol-groups-and-for"></a>

## Pro\*COBOL: where a group may be used, and FOR above the smallest table

A group is for INTO and VALUES clauses only, and FOR above the smallest table processes as many rows as that table has.

- **Groups**: "Group items cannot be used except in INTO or VALUES clause" (PCB-00204, Database Error Messages 10.2, 55-5). 8.0.5 has it as "nested group item", with the same cause. The Programmer's Guide 10.2, 4-17, names INTO of SELECT and FETCH and VALUES of INSERT, as every edition from 8.0.5 to 26. RETURNING, MERGE and USING are named nowhere. The message is older than RETURNING, which 8.0.5 does not have, so it forbids other clauses and does not grant these.
- **Neighbours in the same chapter**: PCB-00201 and PCB-00202 (indicators of groups), PCB-00203 (a group in a group), PCB-00208, PCB-00209, PCB-00234 (the variable of FOR), PCB-00238 to PCB-00240 (tables of groups), PCB-00553 (FOR before SELECT, LOB and DEALLOCATE DESCRIPTOR).
- **JUSTIFIED**: PCB-00214, "JUSTIFIED clause not allowed for host variable", is in Database Error Messages 8.0.5, 8.1.5, 8.1.6, 8.1.7, 9.0, 9.2, 10.2 and 11.2. The release notes of 12.1 to 23 say that it is not returned any more (bug 9266470).
  - Without the number: the books of 10.1 and 11.1 in `reference/oracle`, between two which have it, and [Oracle7 Server Messages 7.3, chapter 4](https://docs.oracle.com/cd/A57673_01/DOC/server/doc/MSG73/ch4a.htm), "Precompiler Messages", for 1.8.
  - At the text of an implicit VARCHAR, two items of level 49: no page shows the clause there. Read: the format and its examples in chapter 4 (8.0.5 to 26; 10.2, 4-21; 12.1, 4-22), the option VARCHAR in chapter 14, the release notes of 12.1 to 23, and the 15 sample programs of Oracle, of which none has JUSTIFIED. Taken as a host variable like any other: PCB-00214 up to 11.2, allowed from 12.1 on.
  - A second description of the same storage as the way out before 12.1: the guide has a group with REDEFINES among its host variables (8.0.5, 3-7; 11.2, 2-13). Which entry can be redefined is a rule of COBOL: not one with OCCURS, nor a record of level 01 of the FILE SECTION (Enterprise COBOL 6.4 Language Reference, pp. 225 and 226; HRLHLHPDF40K, where Micro Focus allows both as an extension); cobc 3.2 warns of the first.
  - Where the text goes in such an item: chapter 4 of the Programmer's Guides 8.0 to 26 does not name the clause; on the web, in English and Japanese, no run was found.
- **The messages are not always those of the guide**: PCB-00217 refuses OCCURS INDEXED, while the guide has an example with INDEXED BY (chapter 7, all editions). The guide holds where both speak.
- **FOR above the table**: "determined by the smaller of" the smallest array and FOR (10.2, E-24, E-35, E-42, E-65). 7-13 only asks to make sure. EXECUTE (E-30) and OPEN (E-52) do not have the sentence. For INSERT, E-42 speaks of arrays in the WHERE clause, and E-41 of a limit, so it is inferred. PCB-00233 ("too small for the number of rows processed") may speak against it for a literal; its words do not say of which statement.
- **FOR of OPEN**: "can only be used when the OPEN is equivalent to EXECUTE" (E-52), so not for a query.
- **An elementary indicator table for a table of groups** (7-16): the form only, no example of its values.
- **Examples read**: the sample programs of Oracle (14 has INTO a table of groups; none has a group in VALUES or USING, a FOR clause or a subscripted host variable), and the examples of chapters 4, 7, 9 and 10.
- **Searched without a result for USING, FOR of 0 and the elementary indicator**: the readme files and release notes of 8.0.5 to 23, Pro\*C/C++ 19 and 26, the Precompilers 19. On the web, with a headless browser in English, Japanese and Chinese: Yahoo! JAPAN gave the guides and error messages of Oracle only; Google and DuckDuckGo refused the browser; the hits of Bing had nothing to do with the question.
- **Searched for a group in RETURNING, MERGE and a block**: Yahoo! JAPAN in English, Japanese and Chinese, over HTTP without a browser, gave the guides and error messages of Oracle and pages on other databases, none with the answer. Bing gave no result which could be read that way.

<a id="procobol-ref-data-address"></a>

## Pro\*COBOL: REF DATA keeps the address of the host variable

`REF DATA`, `REF INDICATOR` and `REF RETURNED_LENGTH` of `SET DESCRIPTOR` keep the address which the host variable has at the `SET`. For a parameter that is the item given in this `CALL`, also after the `CALL` has ended or another one has other arguments.

- **Address:** "Reference semantics uses the addresses of your host variables, avoiding a copy" (Developer's Guide 26, 10.4.1; the same in 10.2, 10-6).
- **Value:** "The host variable data at the time of execution of the SQL statement is used, not its data at the time of the SET", and "The retrieved data is written directly into ename_data and empno_data after each FETCH" (the same section). Its example changes `VAL` from 1 to 2 between `SET` and `EXECUTE`: 2 is used with `REF`, 1 without.
- **Which items:** "allowed only before DATA, INDICATOR and RETURNED_LENGTH".
- **Follows, not written out:** the case of a parameter or of `SET ADDRESS OF`. No example has a descriptor in one program and its `FETCH` in another.
- **Not told:** what comes of an address whose storage is gone.
- **Searched:** the guides 8.1.6 to 26 for reference semantics and for host variables of the Linkage Section, whose examples are about contexts of threads only.
- **Web, in English:** searched with WebSearch/WebFetch, no browser: chapter 10 of the guides of 8.1.5 to 21, nothing more.

<a id="procobol-text-tables-of-a-block"></a>

## Pro\*COBOL: the PL/SQL table of a host table of texts

Table 6-1 gives each external type its PL/SQL table: VARCHAR2 for STRING, VARCHAR, LONG VARCHAR and VARCHAR2, and CHAR for CHARF and CHARZ. An element of up to 32767 bytes comes whole.

| Host table | CHAR | VARCHAR2 | Others |
| --- | --- | --- | --- |
| CHARF, CHARZ | yes | no | none |
| STRING, VARCHAR, VARCHAR2 | no | yes | LONG, LONG RAW, RAW |
| LONG VARCHAR | no | yes | LONG, LONG RAW, RAW |
| LONG | yes | no | LONG |

- **Source:** Developer's Guide 26, 6.6, PDF p. 176; the same in 9.2, 10.2 (6-11), 11.2, 19 and 21, and in Table 7-1 of Pro\*C/C++ 19 for CHARF, CHARZ and LONG.
- **STRING** is "like the VARCHAR2 datatype except that a STRING value is always terminated by a LOW-VALUE character" (4.1.2.17).
- **Length:** a CHAR or VARCHAR2 variable of PL/SQL has up to 32767 bytes (PL/SQL Language Reference 26, PDF p. 124 and 146). The 2000 bytes of a CHAR are those of a column (OCI Programmer's Guide 19, Table 5-1).
- **Not told:** why Oracle Database Free gave the length 2976 for 3000 characters of a CHAR element with NLS_LANG in another set. OCI "expands the buffer using its best estimates" (GUID-2A4C92CD).
- **An older limit:** "The maximum array size is 32512 divided by the internal size of the datatype" (OCI 7.3, OBNDRA); not in the guides of 19 and 26.
- **To measure** at a database in AL32UTF8 and one in JA16SJIS, with NLS_LANG in the same and in another set: LENGTH and LENGTHB of an element of 2000, 2001, 3000, 8000, 8001 and 32767 bytes, for CHARF, CHARZ and STRING, as a table of CHAR and of VARCHAR2; a table of VARCHAR2 given to a parameter TABLE OF CHAR.
- **Web, in English, Japanese and Chinese:** searched with WebSearch/WebFetch, no browser: CHAR binds over 2000 bytes, in PL/SQL and with another client character set. The chapters of the guides, and forums on other drivers, which are no evidence.

<a id="procobol-text-of-32767-bytes"></a>

## Pro\*COBOL: a text of 32767 bytes in a block

A `PIC X(32767)` which goes as VARCHAR2 gets all its bytes from a block. The size of the bind counts bytes, so the last 3 bytes in AL32UTF8 and the last one in JA16SJIS are lost only where a bind is sized in characters.

- **The host variable:** "Oracle returns the number of bytes specified for the output host variable" and "Specify the maximum length of a VARCHAR2(n) value in bytes, not characters" (Developer's Guide 26, 4.1.2.20; the same in 10.2, 4-7 and 4-8).
- **The bind:** `value_sz` of `OCIBindByName` is "the maximum size possible in bytes of any data value", "always expected to be the size in bytes" (OCI Programmer's Guide 19 and 26, Bind, Define, and Describe Functions).
- **PL/SQL:** a VARCHAR2 has up to 32767 bytes (PL/SQL Language Reference 26, PDF p. 124).
- **The error is excluded** by the release notes: [a bind of a block](#procobol-raw-bind-of-a-block-t0526).
- **How:** `dpiConn_newVar` of ODPI-C has `sizeIsBytes`, which `vendor/oracle` uses for CHAR and RAW.
- **To measure** at both databases: a VARCHAR2 bind of 32767 bytes, in and out, with 32764 to 32767 bytes, for one item and for the elements of a table.
- **Web, in English:** searched with WebSearch/WebFetch, no browser: ORA-06502 with 32767 bytes, ODPI-C and multibyte sets. The pages of OCI only.

<a id="procobol-web-search-of-points"></a>

## Pro\*COBOL and PL/SQL: open points searched on the web

Searched with WebSearch/WebFetch, no browser, in English, Japanese and Chinese (`UPL002` in English and Japanese). No page of Oracle settles one of them.

- **`USQ122`, a data definition statement executed again after one `PREPARE`:** two posts by Oracle staff bear out that the `PREPARE` executes it. "When you parse a DDL statement (which is what PREPARE does), it is also then executed", and "doing an execute after a DDL parse is just a no-op" (T. Smith, languages documentation, 1993: https://www.orafaq.com/usenet/comp.databases.oracle/1993/07/14/0255.htm); "DDL statements are executed at the parse, which is the PREPARE" (S. Urman, 1994: https://www.orafaq.com/usenet/comp.databases.oracle/1994/06/10/0309.htm). Neither speaks of a second `EXECUTE`; the measured value stays the only source for it.
- **`USQ126`, `USQ127`, `USQ129`, a statement executed at another connection, after a transaction with MODE=ANSI, or with RELEASE_CURSOR=YES, without another `PREPARE`:** the guides of Pro\*C/C++ and Pro\*COBOL say only that it has to be prepared again. No error number is given.
- **`USQ128`, more decimals than the format of a DECIMAL of an SQLDA:** the chapters on datatypes and Method 4 of 8.1.7 to 26, nothing more than the guides at hand.
- **`USQ124`, `USQ125`:** the chapters on dynamic SQL; "each appearance must correspond to a host variable", nothing on two values for one, nor on VALUE above MAX.
- **`UPL002`:** "If the statement affects no rows, then the values of the variables are undefined" (PL/SQL Language Reference 11.1, RETURNING INTO Clause). Oracle calls the values after TOO_MANY_ROWS undefined too. It stays undefined.
- **`USR013`, `REPLACE` of text in `EXEC SQL`:** nothing for Pro\*COBOL but fixed bugs in reading its syntax ([record](micro-focus.md#mf-replace-in-exec-sql)); what IBM says of its own precompiler is no evidence here.

<a id="hirdb-binary-host-variables"></a>

## HiRDB: binary host variables of more than 8 bytes

Whether HiRDB takes a COBOL item of more than 8 bytes as an integer is not known: its manual could not be read. Such a host variable is refused, and the message says why.

- **`reference/`** has no HiRDB UAP Development Guide, the manual with the data descriptions of COBOL for the SQL data types.
- **itpfdoc.hitachi.co.jp**, where Hitachi has the manual, could not be read: its certificate cannot be verified.
- **Web search** (DuckDuckGo, Bing; the names of the manual, `BIGINT`, `COMP-5`, データ記述): no answer from the first, no page of Hitachi from the second.

<a id="procobol-text-into-number"></a>

## Pro\*COBOL: a text or a DATE for a numeric host variable

Which texts are a number, and which error the others give, no page tells in full. The errors of Oracle Database 23 are measured; those of older releases are refused.

- **Pro\*COBOL Programmer's Guide 10.2, 4-31**: a CHAR of 1234 goes into `PIC S9(4) COMP`, 10F and 65543 do not; the decimal character is that of the session. Table 4-9 has no conversion of a DATE to a number. No error is named.
- **Error Messages 19 and 21**: ORA-01722 "invalid number" and ORA-00932 "inconsistent datatypes: expected string got string"; there is no ORA-03400. That a fetch into a number gives them, neither says.
- **Two candidates before 23** for a text which is no number: ORA-01454 "cannot convert column into numeric datatype" ("A non-numeric value could not be converted into a number value"), beside ORA-01455 in Error Messages 8.0.5 (PDF page 366), 9.2 (171), 19 (2193) and 21 (2347), and ORA-01722. No page gives either to a fetch.
- **ORA-03400** is of the new release: its page of Error Help (https://docs.oracle.com/en/error-help/db/ora-03400/) offers 26ai only, "Attempted conversion from column type to define type failed on server side".
- **Measured** with the client and server of Oracle Database Free 23.26.4 (design/probes/procobol-sqlca/oci-10.txt, oci-17.txt, oci-18.txt; the last two are the same at databases of AL32UTF8 and JA16SJIS): ORA-03400 and ORA-00932, with other texts than those manuals have. ORA-00932 comes when the query is executed, whatever its rows are; for a cursor, whose columns the `FETCH` defines after `OPEN`, by each `FETCH` and not by `OPEN`, also for a NULL and without a row, and the cursor stays at its row. After ORA-03400 the row of the next `FETCH` depends on how many rows were fetched ahead (`USQ117`).
- **Not settled by the measurement**: a text beyond the range of a NUMBER into COMP-2 (1E127 gives 1E126, -1E126 gives 0) and a BINARY_FLOAT or BINARY_DOUBLE (-2.7 gives the double next to the nearest one). No rule was found, so they are refused.
- **Searched**: `reference/oracle/` (Error Messages, Pro\*COBOL, Pro\*C, Precompilers, OCI 7.3, 19 and 26, the sample programs), and the web in English, Japanese and Chinese for ORA-01722, 01454, 03400 and 00932 with fetch, define, OCIStmtFetch, Pro\*C, Pro\*COBOL, ODPI-C, python-oracledb, node-oracledb and DBD::Oracle: no page names the error of a fetch before 23.

## The order of the bytes behind an SQLDA of Db2 and OpenESQL
<a id="sqlda-order-of-bytes"></a>

**Question**: on a little-endian machine, is an integer, a length at level 49 or an indicator which an SQLDA points to COMP or COMP-5?

- **OpenESQL, integers and indicators: COMP-5; a COMP item is told by adding 8192 to SQLTYPE, a COMP indicator by adding 4096.** "The OPEN or EXECUTE Statements", cck1742952470485 (Visual COBOL 12.0) and BKDBDBDATAS021 (Visual COBOL 11.0, Japanese). The page of FETCH, zbg1742952470400, does not name the flags; it lets the program overwrite SQLTYPE. BKDBDBDATAS021 has them since Visual COBOL 3.0 (web search, English); older books (`dbdata_1.htm` of Server Express 5.1) name only the fields to fill.
- **OpenESQL, the length of 448, 449, 456 and 457: COMP-5 from Server Express 2.0 on; `USQ143` before it, without a release of Micro Focus, and with 8192 in every release.** The SQLDA tables of Server Express 2.0 to Enterprise Developer 2.3 give `S9(4) COMP-5` for the length of 448/449 (`dbdata.htm`, `rhesql18.htm`, `HRDBRHESQL18`), and `dbdtyp.htm` says "If you are using OpenESQL, the length field must be defined as COMP-5" from Server Express 2.0 to Net Express 5.0. From 3.0 on the SQLDA pages have only names and values (`HRDBRHESQL18` of 3.0 to 5.0; `fnw1742952544182` of 11.0 and 12.0, ESQL-CHAR 452 and ESQL-CHAR-FIXED 454), and the older books count. No page gives 8192 for a length; the page of host variables says COMP or COMP-5 (`xmk1742952487196` of 12.0, `BKDBDBDTYPU015`). 456 is in no OpenESQL list, which has 408 for LONG VARCHAR.
- **The table of SQLTYPE, by release group:**
  - Server Express 2.0 and 2.0.11 SP1: 448/449 and 452/453 for text, 484/485, 496/497, 500/501.
  - Server Express 2.2 SP1 and the table of `classic/dbdata.htm` of Server Express 4.0 SP2: 448/449 and 454/455 for text, 484/485, 496/497, 500/501; no 452, and bigint is 484. For Net Express 4.0 and 5.0, Server Express 4.0 SP1 and 5.0, whose pages have only the sentence of `dbdtyp.htm`, the table of Server Express 4.0 SP2 is ours.
  - Server Express 5.1 (`rhesql18.htm`, the table of `MF:NE-5.1`) and Enterprise Developer 2.1 to 2.3 (`HRDBRHESQL18`): 448/449, 452/453, 484/485, 492/493, 496/497, 500/501.
  - 3.0 and later: the table is gone; the constants name 452 and 454. The remedy which sets another SQLTYPE for a `PIC X` item is 454 (455 with an indicator) in Server Express 2.2 and in the group of Server Express 4.0 SP2, and 452 (453) in the other releases from Server Express 2.0 on; before Server Express 2.0 and for rules without a release of Micro Focus it is 452/453, by Table 33 of the Db2 7 Application Development Guide.
  - No table is in the books before Server Express 2.0: `fhsqld.htm` of Object COBOL 4.1 and `dbdtyp.htm` of Net Express 3.0 and 3.1 have no SQLTYPE table (the levels before Object COBOL 4.1 have no page). `USQ143` holds there, and the lengths `LEVEL-1` to `LEVEL-9`, `COBOL-3.2`, `OC-4.1`, `NE-3.0` and `NE-3.1` are before Server Express 2.0 (`LEVEL-10` stands for `OC-4.1`).
  - The SQL Option Help pages `rhsqda04.htm` of Server Express 4.0 SP2 and 5.0 are not the OpenESQL table: they belong to SQL Option, a separate relational database product and its XDB database, which `dbintr.htm` of both names beside the three preprocessors OpenESQL, the DB2 ECM and COBSQL. The OpenESQL table has 454/455 in Server Express 2.2 and 4.0 SP2, and 408 for LONG VARCHAR.
  - The fixed-length character items 454 and 455 are taken as 452 and 453 are.
- **Db2: COMP-5 for all three.** Table 33 of the Db2 7 Application Development Guide (db2a0180.htm) has `PIC S9(4) COMP-5` for 500, `S9(9) COMP-5` for 496, `S9(18) COMP-5` for 492 and a length `PIC S9(4) COMP-5` for 448 and 456, and says that these are the values of SQLTYPE in the SQLDA; db2a0179.htm has indicators as `PIC S9(4) COMP-5`.
  - dbedb2.htm of Net Express 3.0: the embedded SQL support "requires the format of integers to be USAGE COMP-5"; for host variables with COMP, COMP-4 and BINARY the DB2 ECM "generates additional code to convert the format". An SQLDA has no such code.
  - Db2 for z/OS (SC27-8859-02, Table 242) runs on a big-endian machine, where both are one.
  - ibm.com/docs, with the table of 11.5, answers 403 to scripts, and was left at that. The Db2 11.5 SQL Reference (PDF) has the SQLDA without COBOL.
- **HiRDB: the order is told, but not for these values of SQLTYPE.** HiRDB Version 10 UAP Development Guide (3020-6-560-40, Japanese, itpfdoc.hitachi.co.jp):
  - 8.2.11 (W5600270.HTM): on Linux and Windows the client library takes the binary items of SQL statements as integers of C, little-endian: host variables, the items and indicators of `?` parameters and the SQL descriptor area. With `-Xb` of the preprocessor and `-BigEndian,Bin` of COBOL2002 they are big-endian, and the library converts them. The items are declared COMP, whose bytes COBOL2002 has in the order of the machine without that option.
  - Appendix B.1 (W5600743.HTM): the data code is the one byte SQLCOD, 240 and 241 for INTEGER, 244 and 245 for SMALLINT, 192 and 193 for VARCHAR. 500, 496, 492, 448 and 456 are no codes of HiRDB, so `USQ142` stays for them; an SQLDA of HiRDB is not executed yet. Appendix B.2 of Version 9 (W4560735.HTM) has the area in COBOL, USQLDA with USQLCOD and USQLXDIM, which is not that of Db2.
- The web, by the result pages of Yahoo! JAPAN without a browser (none starts on the machine of the search):
  - Japanese: the pages of HiRDB above; for OpenESQL `dbdtyp.htm` of Server Express 5.0, which `reference/` has, and BKDBDBESQL of Enterprise Developer 2.2 Update 2.
  - Chinese, three queries: pages of Db2 for z/OS, SQL Server, GaussDB and others, none on OpenESQL or HiRDB with COBOL.

## OpenESQL: SELECT INTO host tables, more rows than the elements (USQ085) and fewer (USQ086)

- **USQ085 settled by a reading.** Pages: SELECT INTO `ahi1742952516498` (Visual COBOL 11.0 en and 12.0 en without the DIALECT=MAINFRAME row; Enterprise Developer 11.0 en and 12.0 en with it), `HRDBRHESQL0T` (Visual COBOL 11.0 ja without that row; Enterprise Developer 11.0 ja with it), Host Arrays `lld1742952467952` (Visual COBOL 12.0 en), `dbhost.htm` of Server Express 4.0 SP2 and 5.1 WrapPack 2, The SQLCA Data Structure `iaf1742952518103` (Visual COBOL 12.0 en), CHECKSINGLETON `HRDBRHSQLO0B` and ANSI92ENTRY `HRDBRHSQLO05` (Enterprise Developer 11.0 ja). The directive table of `ahi1742952516498` (Enterprise Developer 11.0/12.0 en; Visual COBOL 11.0/12.0 en has it without the DIALECT=MAINFRAME row) gives CHECKSINGLETON -811 / 21000 / SQLWARN4 W, NOCHECKSINGLETON 0 / 00000 / space, DIALECT=MAINFRAME -811 / 21000 / W, ANSI92ENTRY -1 / 21000 / W, and +1 / 21000 / W with none, for "more rows from the database than the statement in the application is able to accept". The array is "populated up to either the maximum size of the array, the value of host_integer or the number of rows returned, whichever is the smallest"; Host Arrays: "returns the number of rows defined in the array, and an SQLCODE message is issued to indicate that the additional rows could not be returned"; `dbhost.htm`: 25 rows of an array, "If the SELECT statement could return more than 25 rows, then 25 rows will be returned and SQLCODE will be set to indicate that more rows are available but could not be returned", with `display sqlerrd(3)`; `iaf1742952518103`: "SQLERRD(3) The number of rows affected." Reading: n is the smaller of the table size and `FOR`; rows > n put the first n rows into the tables, give the row of the directive table and SQLERRD(3) n; rows = n give 0, 00000 and no warning. `HRDBRHSQLO05`: ANSI92ENTRY's -1 is when neither CHECKSINGLETON nor NOCHECKSINGLETON is set. The DIALECT=MAINFRAME row (Enterprise Developer 11.0/12.0 en `ahi1742952516498`, Enterprise Developer 11.0 ja `HRDBRHESQL0T`) is not reached: `SQL(DIALECT=...)` is refused as an option OpenESQL does not have (`HRDBRHSQLO03`). `WITH ... SELECT ... INTO` host tables is taken by the lowering (`withSelectStatement`) and has the same rule. Examples read: the code examples of those pages and the host-array example of `dbhost.htm`.
- **USQ086 still a point.** No page gives the SQLCODE of a SELECT INTO host tables which finds some rows fewer than the elements: the pages above, `HRDBRHESQL0I` (Visual COBOL 11.0 ja), the SQLCODE list `hqm1742952528237` (VCM 12.0 en), `dbhost.htm` of Server Express 4.0 SP2 and 5.1 WrapPack 2, and the web (2026-12-25 Yahoo! JAPAN; 2026-12-30 community.rocketsoftware.com: thread 13632's OpenESQL Assistant code takes rows while SQLSTATE is below 02000, with no SQLCODE of a shorter batch; 2026-12-31 headless Firefox: Bing en and zh, Yahoo! JAPAN ja and zh gave only the pages above and other products, Google timed out, DuckDuckGo gave a challenge; record in [README.md](README.md#openesql-select-into-host-tables-more-rows-than-the-elements-usq085-and-fewer-usq086-2026-12-31)). Value at `unguaranteed`: 0 and 00000, no warning (docs/unspecified-behaviour.md).

## Pro*COBOL: the name cut of Method 4 (USQ030, USQ160) and DESCRIBE above WITH MAX (USQ161)

- **Pages.** Pro*C/C++ Programmer's Guide 19 (`pro-c-19-programmers-guide/Oracle-dynamic-SQL-method-4.html`, 15.3.8, 15.3.9, 15.3.11, 15.3.12) and 26 (`pro-c-26-programmers-guide/` the same): "When stored in the data buffer to which S[i] points, the ith name is truncated to the length in M[i] if necessary" (15.3.8), and the same of Y[i] for indicator-variable names (15.3.11); C "contains the number of characters in each select-list or placeholder name" (15.3.9), Z the same of indicator-variable names (15.3.12). Pro*COBOL Programmer's Guide 10.2, 19 and 26 (11-9, 11-10, 11-11) and the 9.2.0.1 online page `pco11ody.htm` of docs.oracle.com (opened): MAX-VNAMEL "the maximum lengths of the data buffers", CUR-VNAMEL "the actual lengths of the names of the select-list or place-holder. DESCRIBE sets the table of actual lengths to the number of characters in each select-list or place-holder name", and the same for indicator-variable names. None of the Pro*COBOL editions has the truncation sentence (searched the whole texts of 10.2, 19 and 26 and the HTML of 9.2.0.1).
- **The cut is a reading.** That the Pro*C sentence holds for Pro*COBOL is a reading: the fields of the SQLDA are the same (S, M, C, X, Y, Z of the Pro*C guide; SELD/BNDD VNAME, MAX-VNAMEL, CUR-VNAMEL, I-VNAME, I-MAX-VNAMEL, I-CUR-VNAMEL of Figure 11-1 of the Pro*COBOL guide), and no Pro*COBOL page names another result of a name longer than its buffer. Programs read: the Method 4 example of the Pro*COBOL 1.8 Supplement, chapter 4 (`ch4.htm`: MAX-VNAMEL 5, buffers `PIC X(5)`, names ENAME, EMPNO, COMM and :BONUS of at most 5 characters: no cut shown), and `procobol-samples/sample10.cbl` (declares CUR-VNAMEL, does not read it; MAX-VNAMEL 80). None of the vendor's Pro*COBOL examples has a name longer than its buffer, so none shows the cut or the length of a cut name.
- **CUR-VNAMEL for a name that fits.** 15.3.9 and 15.3.12 and Pro*COBOL 11-10 and 11-11 say "the number of characters in each select-list or placeholder (indicator-variable) name", in the character set of `NLS_LANG` (Pro*COBOL 10.2, 4-33). A multibyte name that fits counts characters (`あ` of JA16SJIS, X'82A0', is 1 character and 2 bytes). Such a name is a select-list name (the column name of the answer): the place-holders of a dynamic statement are ASCII (`oracle_binds` takes `is_ascii_*` names; a `:あ` in the text gives SQLDFND 0 and CUR-VNAMEL 0, measured). No page gives a different count for a cut name inside a character: the cut is at M[i] bytes (15.3.8 and 15.3.11), and we count the complete characters of the stored bytes (`ours`).
- **USQ160: CUR-VNAMEL of a cut name.** No page tells whether CUR-VNAMEL (or BNDDI-CUR-VNAMEL) is the number of characters of the cut name or of the whole name: 15.3.9 and the Pro*COBOL 11-10 both say "the number of characters in each ... name", after the buffer received the truncated name in Pro*C's 15.3.8 and 15.3.11. Searched: the guides named above, their editions 8.x to 26 in `reference/oracle/`, the 1.8 Supplement, Pro*C 19 and 26, the sample programs, and the web (below). Point USQ160, scope SQL; `unguaranteed` = complete characters of the stored cut prefix (the buffer can hold no more than M[i] bytes, and the stored name is the cut one); default refuses only where the program reads that CUR-VNAMEL table after the DESCRIBE (by a statement, an end of a block or a read host variable of EXEC SQL).
- **SQL-02149 against Sample Program 12.** Database Error Messages 19, 154-7 (whole PDF, `database-error-messages-19.pdf`): SQL-02149 "ANSI Dynamic insufficient item descriptor areas. Cause: The SQL statement being described contains more output items (or columns) than were allocated in the descriptor. Action: Increase the MAX number of occurrences when allocating the descriptor." Pro*COBOL Programmer's Guide 10.2 (10-22, 10-23) and 19 (Sample Program 12 in `procobol-samples/sample12.cbl` and in the chapter): `ALLOCATE DESCRIPTOR :BDSC WITH MAX 20`, `DESCRIBE INPUT`, `GET :BNDCNT = COUNT`, `IF BNDCNT < 0 DISPLAY "TOO MANY BIND VARIABLES." GO TO END-SQL`; `DESCRIBE OUTPUT`, `GET :SELCNT = COUNT`, `IF SELCNT < 0 DISPLAY "TOO MANY SELECT-LIST ITEMS." GO TO END-SQL`; `WHENEVER SQLERROR GOTO SQL-ERROR` is in force. SQL-02149 speaks of output items (or columns) only, not of place-holders. The sample tests `< 0`, not a number; Pro*COBOL 11-6 has SQLDFND set to `-11` when SQLDNUM is 10 and DESCRIBE finds 11 (Method 4), "you cannot process the SQL statement without reallocating the descriptor", which gives the likeness `-n` for the recorded choice. No page gives the number, the SQLCODE and SQLSTATE after an accepted DESCRIBE above WITH MAX, or what items the descriptor holds then. Point USQ161, scope SQL; default refuses at the DESCRIBE (program stops, descriptor unchanged); `unguaranteed` gives COUNT = `-n`, SQLCODE 0, SQLSTATE 00000, no warning flag and no items stored (every `VALUE m` is above COUNT and is "no data found", 10-11). SQL-02149 is no longer given by Cobaltite.
- **FETCH ... INTO DESCRIPTOR with COUNT below 0.** Pro*COBOL Programmer's Guide 10.2 and 19, 10-19 (`FETCH`): `FOR array_size` at most the array size of `ALLOCATE`, `RETURNED_LENGTH` undefined for fixed-length character types; 10-11: `GET DESCRIPTOR ... = COUNT`, `VALUE item_number` above COUNT is "no data found"; Sample Program 12 (10-22 to 10-25) goes to `END-SQL` when `COUNT < 0`. No page tells what a `FETCH ... INTO DESCRIPTOR` does when `COUNT` is `-n` and the descriptor has no items. Recorded under USQ161 `unguaranteed` `minus-n`: nothing stored, cursor advanced, SQLCODE, SQLSTATE and SQLERRD(3) of the FETCH itself. Searched the same guides, editions, samples and web below; no page or example of FETCH with a negative or zero COUNT.
- **The web, 2027-01-01, with the Playwright browser.** Google: HTTP 429 (the sorry page); DuckDuckGo (html): the challenge page; Bing en with setlang=en&cc=us: unrelated results (office.com connectivity pages and office.com) and no COBOL page; Yahoo! JAPAN, Japanese/English/Chinese queries (`"CUR-VNAMEL" truncated OR 切り詰め "MAX-VNAMEL"`, `"MAX-VNAMEL" 切り詰め OR truncated "CUR-VNAMEL" sqlda`, `Pro*COBOL SQLDA CUR-VNAMEL 截断 MAX-VNAMEL`, `"SQL-02149" DESCRIBE OUTPUT OR INPUT COUNT Pro*COBOL`, `"TOO MANY SELECT-LIST ITEMS" OR "TOO MANY BIND VARIABLES" Pro*COBOL COUNT`): only the Oracle documentation pages of the guides above (docs.oracle.com appdev.920 `pco11ody.htm` opened: same CUR-VNAMEL text, no truncation), the Pro*COBOL Programmer's Guide PDFs, the latest 10 ANSI dynamic SQL page with the same Sample Program 12, a Method 4 sample with SQLDFND < 0, and unrelated pages; nothing on the length of a cut name or on COUNT below 0 other than the pages in `reference/`.
