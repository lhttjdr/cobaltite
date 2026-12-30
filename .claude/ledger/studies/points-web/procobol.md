# Points of Pro*COBOL, SQLLIB, Db2 and PL/SQL: results published by others (T1208, 2026-12-30)

Scope: `sql` with scope SQL, ORACLE or IBM (64) and `plsql` (5), 69 points. **3 settled, 9 narrowed, 1 borne out (it has a measured value already), 56 open.**
Pro\*C results are used where SQLLIB decides. Pages read are saved in `~/.cobaltite/scratch-moved/points-web/procobol/`.

## 1. Settled or narrowed

| Code | What holds | Value to take | Effect on programs |
| --- | --- | --- | --- |
| **USQ133** settled | EXECUTE and EXECUTE IMMEDIATE of a query: SQLCODE 0, also when no row matches; no error | `discarded`, as the point has it; can become the default | refused at the default today |
| **USQ116** settled | more host variables than columns: ORA-01007 (SELECT INTO shown; FETCH by one run whose struct is not shown) | new value `ora-01007` | refused at every level today |
| **USQ053** settled for COMP5=YES | COMP items become COMP-5, so SQLLIB reads them right; COMP5=YES is the default "on relevant platforms" from 8.1.7. COMP5=NO with NOMAKESYN or without COBSQL: RTS 114 | new value `comp-5`; keep the refusal for COMP5=NO, naming COMP5=YES or MAKESYN | COMP length fields and indicators on x86 |
| **USQ077** narrowed | FETCH after an OPEN which failed, and of a cursor closed at COMMIT: ORA-01001. Open: FETCH never opened at all; CLOSE of one never opened | `ora-01001` borne out | none beyond the level |
| **USQ067** narrowed | a statement at a connection which was never made: ORA-01012. After RELEASE itself: no run found | `ora-01012` borne out | the same |
| **USQ032** narrowed, **pages disagree** | README: the fetch goes on after the NULL and SQLERRD(3) has all rows. Guides, for host tables: Oracle "stops processing, sets SQLERRD(3) to the number of rows processed" | decision needed, see below | SQLERRD(3), and the rows after the NULL |
| **USQ028** narrowed | after a statement which the precompiler parses (ROLLBACK), SQLLIB keeps no text of the one before | empty text; told of `sqlgls()`, the ORACA by inference | programs which show ORASTXTC |
| **USQ096** narrowed | SQLLIB checks the length field before the block, for OUT too: spaces in it (8224) give ORA-01458. Too small a length: open | none for the open part | a VARYING item not initialised |
| **USQ076** narrowed | with Method 4, `sqlerrd[4]` points to the number of the column in error (corrected in 1.8.75) | none yet: which errors is not told | programs of Method 4 |
| **USQ118** narrowed | MERGE of a host table ended by ORA-00001: SQLERRD(3) did not give the row; INSERT did | not known for MERGE, although 8-9 has the exception for "a table operation" | MERGE with host tables |
| **USQ141** narrowed | Micro Focus: COMP5=YES converts "all data items defined as USAGE COMP"; Oracle: those which are "potential host variables" | `comp-5` borne out; nothing on COPY | none |
| **USQ017** narrowed | before 8.0.5 the text is `ORA-01405: fetched column value is NULL` | that text; 20 to 25 stay open | SQLERRMC |
| **UPL002** borne out | after TOO_MANY_ROWS the variable has the first row | as measured | none |

### Evidence

- **USQ133**
  - T. Kyte (Oracle), 1999-10-26, https://www.orafaq.com/usenet/comp.databases.oracle.server/1999/10/26/3230.htm: `prepare s2` from `select * from emp`, `execute s2`; printed `executed select 0`. Version not told.
  - A. Vinokur, 1999-10-25 and 10-28, Pro\*C/C++ 8.0.5.0.0, Oracle 8.0.5, SunOS 5.6: `.../1999/10/25/3004.htm`, EXECUTE IMMEDIATE of a query without a row: `OK : sqlca.sqlcode == 0`; `.../1999/10/28/3578.htm`, `AFTER EXECUTE : sqlca.sqlcode = 0`.
  - The same runs bear out -1003 for EXECUTE after a PREPARE which failed (-942), which `docs/using/input/sql.md` has. SQLERRD(3) was not printed.
- **USQ116**
  - Micro Focus knowledge base SI2810621, 2015-04-09, https://community.rocketsoftware.com/rocket-visual-cobol-28/ora-01007-variable-not-in-select-list-15208: `SELECT VARCHAR INTO :VARCHAR-DATA`, a group of a length and a text, with VARCHAR=NO: "compiles OK but when run gets an ORA-01007". That the group counts as two variables is our reading.
  - Pro\*C, 2000-05-01, https://www.orafaq.com/usenet/comp.databases.oracle.misc/2000/05/01/1451.htm: cursor of one column, FETCH into a struct: `ORA-01007 : variable not in the select list`. T. Kyte: the struct "probably" has more elements.
  - Agrees with Sample Program 8 (9-17) and with the database through OCI. Against it: 8-9, "the lesser of the two".
- **USQ053**
  - Micro Focus knowledge base 3957, 2013-02-16, https://community.rocketsoftware.com/rocket-net-express-server-express-30/cobsql-pro-cobol-on-intel-alpha-based-chips-4126: "On relevant platforms, COMP5=YES is the default in Oracle 8.1.7 and later"; "All data items defined as USAGE COMP are converted to USAGE COMP-5"; a table of valid combinations with MAKESYN; it names Oracle notes 70245.1 and 70012.1 (login).
  - Run, 2003-07-02, https://groups.google.com/g/comp.lang.cobol/c/m88heh_fOLA: Oracle 8.1.7, Micro Focus 4.1, Unixware 7.1.1, empty configuration file: error 114 at SQLBEX; gone with `comp5=yes`. So the default was not YES there.
  - Run, 2014-10-13, `.../rocket-visual-cobol-28/error-114-in-execution-cobol-procobol-15116`: Visual COBOL 2.2, Pro\*COBOL 11.2.0.3, AIX: 114 with `nomakesyn`, `comp5=no`; "run OK" with `makesyn`, `comp5=yes`. AIX is big-endian, so byte order does not explain it.
- **USQ077**
  - Oracle note 1007395.6 (102913.611), products PROC, PROCOBOL and others 1.3 to 1.5, quoted in https://www.experts-exchange.com/questions/20118604/OWS-ORA-1001.html: "Since the open is not successful, the fetch fails", "causes ORA-01001".
  - README of Pro\*COBOL 10.1 (ja, B56292-13, `procobol101_readme.htm`), 1.8.51, bug 869146: code which closes the cursor after COMMIT gave ORA-01001 at run time. README of 1.8.27 (`w27.htm`), bug 63012: up to 1.6.26 a FETCH after CLOSE still gave rows without RELEASE_CURSOR=YES.
- **USQ067**
  - Run, 2007-11-09, https://www.orafaq.com/forum/t/92191/: CONNECT ... AT DBTESTL only, then SELECT without AT: `ORA-01012: not logged on`. Version not told.
  - 2014-09-03, `.../rocket-enterprise-suite-33/procob-autoconnect-oracle-database-17246`: Pro\*COBOL program without CONNECT: "error code ORA 1012".
  - README of 1.8.27 and 8.0.5, bug 642112: SQLLIB itself returned ORA-01012 where no embedded CONNECT was made.
- **USQ032**: README of Pro\*COBOL, section on the move to the OCI of version 8 (from 8.1.5), ja, `pro-cobol-10.1-readme-ja/ch09.htm` 1.3 and `pro-cobol-11.1-readme-ja/procobol_readme.htm` (E05740-04): 問合せ処理は停止しません。以降の各行も引き続きユーザー・ホスト変数に取り出され、処理済行数には選択またはフェッチされた行の総数が反映されます. Against it: guides 10.2, 7-7, 19, 7.4.5, and 26.
- **USQ028**: README of Pro\*C/C++ 8.0.5, bug 471975 (fixed in 8.0.3), https://www.sdcc.bnl.gov/phobos/Detectors/Computing/Orant/doc/relnote.805/w26.htm: "sqlgls() no longer returns "old" statement text when called after a statement that is parsed by the precompiler"; after ROLLBACK WORK RELEASE "This returns NO statement text". It speaks of the text saved for the ORACA.
- **USQ096**: 2011-01-07, https://www.orafaq.com/forum/t/164682/: Pro\*COBOL, `PIC X(10) VARYING` for an OUT parameter: `ORA-01458: invalid length inside variable character string`, "resp-len ... is 8224". Version not told.
- **USQ076**: README 10.1 (ja) and 11.1 (ja), bug 746347.
- **USQ118**: 2008-08-04, https://www.orafaq.com/forum/t/122876/: Pro\*C and database 10.2.0.3.0, Linux x86_64. The numbers are not given.
- **USQ141**: knowledge base 3957, as above, against Getting Started for Windows 10.2, 2-2.
- **USQ017**: 1994-11-19, Pro\*C 1.5.10.1, Oracle 7.0.16, HP-UX, https://www.orafaq.com/usenet/comp.databases.oracle/1994/11/19/0716.htm; the text of 8.0.5 is the same.
- **UPL002**: https://jeffkemponoracle.com/2008/03/too_many_rows-side-effect/ (2008-03-10, `TOO MANY ROWS: v=1`), https://orafaq.com/forum/t/124970 (2008-09-16, 7499, and 7844 with ORDER BY DESC).

### To decide or to do

1. **USQ032**: `docs/using/input/sql.md:1103` says "no more rows are put". The README says that they are; the guides agree with us. Both are pages of Oracle in `reference/`. The README tells of the change to OCI 8, which the guides may not have followed; "the later manual wins" speaks for the guides. A database can show what OCI does, not SQLLIB.
2. The four README files in `reference/oracle` had answers (USQ028 by its Pro\*C twin, USQ032, 067, 076, 077) which no search record names: their lists of bugs deserve one full reading against all points.

## 2. Still open

Reach and what each got: usual = two or more queries for USQ057, 097, 127, 129, 138 (127, 129 and 138 also in Chinese, 127 and 129 in Japanese), one for the others; seldom = one at most; hardly = none. So the search is thin for USQ080, 115, 119, 123, 126, 134, 140.

- **Usual**: USQ057, 080, 097, 115, 119, 123, 126, 127, 129, 134, 138, 140. Rest of the guides only, or posts without the statement:
  - USQ138: ORA-24333 "if the count = 0" in Pro\*C, https://www.orafaq.com/forum/t/65787/ (2006-07-05), the statement is not shown: a hint against `success-of-no-rows`, no proof.
  - USQ123: ORA-01008 in Pro\*C, https://www.orafaq.com/forum/t/90566/, no statement.
  - USQ140: a group whose items are in a COPY gives PCB-S-00208 (Pro\*COBOL 12.1, thread 22486 of the Rocket community, 2017-06-06); that is a neighbour, not the point.
- **Seldom**: USQ029, 030, 031, 034, 035, 037, 038, 041, 052, 054, 071, 095, 117, 121, 122, 124, 125, 128, 137, 139; UPL003, UPL005. Of these only USQ029, 034, 035, 117, 137 and UPL003 had a query of their own today; the others no hit in the threads read.
- **Hardly, no query of their own**: USQ001 to 008, 039, 043, 051, 056, 060, 061, 062, 068, 070, 078, 093, 120; UPL001, UPL004.

### To read later

- https://blog.csdn.net/u014646950/article/details/106747056 (**USQ127, USQ129**): by a search engine's summary, EXECUTE after COMMIT with CLOSE_ON_COMMIT=YES, and with RELEASE_CURSOR=YES, gives ORA-01001 without a new PREPARE. That would contradict both values `executed`. The server answered 521 each time; not read, so not evidence.
- community.oracle.com, forums.oracle.com, asktom.oracle.com: 403, not worked around. Titles which fit: `sqlca-sqlerrd-2-for-array-insert-5592` (USQ118), `pro-c-software-that-worked-in-c-fails-in-c-invalid-cursor-3269` (USQ129), `ora-24333-zero-iteration-count-0059` (USQ138), thread 2220360 (USQ067), discussion 3592140 (USQ080).
- community.rocketsoftware.com: no thread is wanted beyond those read.

## 3. Text for docs/evidence

> **Pro\*COBOL: results published by others.** Searched with WebSearch in English, Japanese and Chinese, without a browser; read: the Usenet archive and the forum "Precompilers, OCI & OCCI" of orafaq.com (840 titles listed, about 100 threads fetched), Google Groups, Experts Exchange, the Rocket community, README files of Pro\*C and Pro\*COBOL.
> `USQ133`: EXECUTE and EXECUTE IMMEDIATE of a query give 0 (Pro\*C 8.0.5, 1999). `USQ116`: ORA-01007 (Micro Focus SI2810621; Pro\*C, 2000). `USQ053`: Micro Focus knowledge base 3957, COMP5=YES converts and is the default from 8.1.7 on the platforms concerned; error 114 without it. `USQ077`: ORA-01001 after a failed OPEN (Oracle note 1007395.6) and after COMMIT closed the cursor (bug 869146). `USQ067`: ORA-01012 without a connection (orafaq 92191; bug 642112). `USQ032`: README of 10.1 and 11.1 (the fetch goes on) against the guides, 7-7 (it stops). `USQ028`: bug 471975. `USQ096`: ORA-01458 for a length field of spaces.
> Not readable: the forums of Oracle and Ask TOM (403), My Oracle Support (login), CSDN 106747056 (521), the Wayback Machine (429).
