# Search records

English · [简体中文](zh/evidence.md) · [日本語](ja/evidence.md)

Where the docs say that a page or a manual is not to be had, this file keeps the record of where it was looked for: the folders, mirrors and URLs tried, what they answered, and when. The conclusions are in [compatibility.md](compatibility.md) and [compatibility-notes.md](compatibility-notes.md); each section here is linked from the paragraph it belongs to.

<a id="mf-pointer-dereferencing"></a>

## Micro Focus: Pointer Dereferencing (10.0)

The page Pointer Dereferencing (GUID-EFD3A9F2-B798-4B2A-878A-B5D6A5DA8E57 of Visual COBOL 10.0) and its examples (GUID-306D5973-D080-423C-BF41-DB8904EA732E) are nowhere to be read (2026-12-17). Conclusion: [compatibility-notes.md](compatibility-notes.md#micro-focus-diagrams).

- Not in any of the 55 folders of `reference/micro-focus/`, nor in the tables of contents of the whole Japanese help of Visual COBOL and Enterprise Developer 10.0 and 11.0 (`toc.tsv`).
- amc under VC100, VC110, ED100 and ED110 answers 404.
- microfocus.com (www, without www and origin-www, the paths vc100, vc110 and ed100) answers 404 or 444, and 403 for automated fetches.
- 10252761.microfocus.com no longer resolves.
- The Wayback Machine has no capture of 39 URLs.
- docs.rocketsoftware.com has no such page.
- archive.today asks for a captcha and was not tried.

<a id="mf-reserved-words-13-15"></a>

## Micro Focus: tables of reserved words of levels 13 to 15

No table of Net Express 6.0 SP1, 5.1 WrapPack 5, Studio Enterprise Edition 6.0 or Visual COBOL R1 was found. Conclusion: [compatibility-notes.md, note 5](compatibility-notes.md#note-5).

Looked for on 2026-12-17:

- microfocus.com: `documentation/` with `net-express/nx60`, `nx60sp1`, `nx60sp2`, `nx51ws02` to `nx51ws06`, `server-express/sx51`, `sx51ws05`, `sx60`, `sx60sp1`, `studio-enterprise-edition/see60`, `visual-cobol/vcr1`, `vcr2`, `reuze/51`, `60`, `60sv` and `lhares01.htm` answer 404.
- Wayback Machine: nothing under `supportline.microfocus.com/documentation/books/` `nx51ws02` to `nx51ws06`, `nx60`, `nx60sp1`, `nx60sp2`, `sx51ws02`, `sx51ws05`, `sx60`, `sx60sp1`, `se60`, `see60`, `studio60`, `vcr1` to `vcr3`, `vc20` to `vc22`, `ed20`, `ed21`, `mx31` to `mx40`, `lhares01.htm` and `HRLHLHARES01.html`, nor in the infocenter `com.microfocus.eclipse.infocenter.studee60ux`, whose other pages are there.
- amc: `ED21`, `ED22`, `ED22U1`, `ED22U2` and `ED23` only.

Checked again on 2026-12-18, with nothing found:

- The topics "Resolving conflicts between reserved keywords and data item names" of the 44 books of 7.0 to 12.0 on docs.rocketsoftware.com give the list of the guides (the books of Visual COBOL) or none (those of Enterprise Developer).
- docs.rocketsoftware.com has no book before 7.0 (its list of maps), and none in Japanese after 9.0.
- amc answers 404 for `VC20` to `VC23`, `VC22U1`, `VC22U2`, `VCR3`, `VCR4`, `VC2010`, `VC2010R4`, `VC110U1`, `NX60SP1`, `NE60SP1`, `SX60SP1`, `SEE60SP1`, and for `VC120`, `VC12`, `ED120` and `ED12`.
- In the Wayback Machine the pages of reserved words under microfocus.com/documentation are only those of Net Express 3.0 and 3.1 and Server Express 1.0 and 2.0. `supportline.microfocus.com/documentation/books/nx60/` has no `lhares01` (of its `lha` pages only `lhacha01`); `nx60sp1`, `sx60`, `sx60sp1`, `nx51ws05` and `sx51ws05` have no `lh` page at all.
- The help files of Studio Enterprise Edition 6.0 SP1 and SP2 (`SEWin60SP1.chm` and the others) are cut at 5 MiB, before the Language Reference.
- The `MF` directive of 6.0 SP1 (HRCDRHCDIR4E in it) has levels only up to 12.
- microfocus.com sends its pages of documentation to opentext.com.

<a id="mf-reserved-words-server-express"></a>

## Micro Focus: tables of reserved words of Server Express 4.0 and 5.1

Server Express 4.0 without a service pack and 5.1 have no table here (2026-12-17). Conclusion: [compatibility-notes.md, note 5](compatibility-notes.md#note-5).

- The Wayback Machine has no `lrares.htm` or `lhares01.htm` of `sx40`, `sx40sp1`, `sx51` or `sx51ws02`, on supportline or on microfocus.com.
- On amc, `lhares01.htm` answers 404 under `SE40SP0`, `SE40GA`, `SE51WS2`, `SE60`, `SE60SP1`, `NE50`, `NE51`, `NE60`, `NX60`, `SEE60`, `VCR1` to `VCR4` and `ED20`, and under `books/` of `SE40`, `SE51` and `SE60`; and `HRLHLHARES01.html` under `html/` of `SE60`, `VCR1` and `ED20`.
- Only `SE40` (4.0 SP1), `SE50` and `SE51` answer, with the tables named in note 5.

<a id="mf-reserved-words-10-11"></a>

## Micro Focus: English tables of reserved words of 10.0 and 11.0 from their own year

No English table of 10.0 or 11.0 from their own year was found (2026-12-18). Conclusion: [compatibility-notes.md, note 5](compatibility-notes.md#note-5).

- In the Wayback Machine `vc100` of microfocus.com has no page of the reserved words tables, and `vc110` and `ed110` nothing.
- The help files of 10.0 are cut at 5 MiB, before the Language Reference.
- docs.rocketsoftware.com has only empty pages; its API shows no earlier edition.

<a id="plsql-number-arithmetic"></a>

## PL/SQL: the arithmetic of NUMBER and the errors of Oracle Database Free 23.26

Oracle AI Database 26ai Free (23.26.4) tells or does some things which no manual tells. The interpreter follows the manual, and where the manual is silent the measurement; a case which the manual decides and Oracle does otherwise has `oracle = false` (crates/cobaltite-plsql/tests/cases/number.toml).

### The `Help:` line of every error

- Every message of an error ends with `Help: https://docs.oracle.com/error-help/db/ora-NNNNN/`, NNNNN its first ORA code. It is in the message of ODPI-C, and in SQLERRMC when the first 70 bytes reach it (apps/cobaltite-cli/tests/oracle/plsql.cbl).
- Checked: PL/SQL Language Reference 23, ch. 3 and ch. 12; Pro*COBOL Programmer's Guide 26 (only links to docs.oracle.com/en/error-help/db/); Database Reference 26, `ERROR_MESSAGE_DETAILS` (that parameter adds details of the values, as ORA-03302 for ORA-01722, and not this line). No manual describes the line.
- `ALTER SESSION SET ERROR_MESSAGE_DETAILS = OFF` did not remove it on Free 23.26.4 (tried 2026-12-19).
- The interpreter writes the line for release 26; all its messages are those of 26.

### A result of 1.0 x 10^126 or more

- The manual: "If you specify an arithmetic expression whose value has an absolute value greater than or equal to 1.0 x 10^126, then Oracle returns an error" (SQL Language Reference 23, NUMBER Data Type, 2-12; SQL Language Reference 26, the same; SQL Language Reference 21, NUMBER Data Type). The PL/SQL Language Reference 21, 23 and 26 say nothing different: nothing of that range in NUMBER Data Types, Arithmetic Operators or PLS_INTEGER and BINARY_INTEGER Data Types.
- Measured on Free 23.26.4 (2026-12-19):
  - SQL: `SELECT 1e125*1e125 INTO X FROM dual` raises ORA-01426, numeric overflow.
  - PL/SQL with local variables raises nothing: `X := 1e125; Y := 100; X := X*Y;`, `9e125 + 9e125`, `1e125 / 1e-5` go on, and an exception handler does not run. Once a value is 1e126 or more, arithmetic with it gives wrong values: `(1e125*10)/1e125` is 1e126, not 10, and `1e125*10.001` is 1e126.
  - Exactly 1e126 is a result of 1e125*10; the literal 1e126 is PLS-00569, numeric overflow or underflow, at compile time, and 1e131 with a minus exponent is zero.
- Decision (2026-12-19): a result of 1.0 x 10^126 or more is ORA-01426, numeric overflow, as the manual and SQL say; exactly 1e126 is allowed. The cases which say so are `oracle = false`.

### `**`: overflow and a fractional exponent

- Measured: `X ** E` which overflows (2**1000, 10**127, 10**126), `0**-1` and `(-1)**0.5` raise ORA-06502, PL/SQL: value or conversion error. `2**-1` and `2**2**3` do not compile (PLS-00103): the exponent is a primary.
- A fractional exponent is computed by exp and ln and is not rounded to the nearest digit: 2**0.5 is 1.41421356237309504880168872420969807855 (the square root of 2 is ...7857), 4**0.5 is 1.999...99, 9**0.5 is 3.000...01. No manual tells the algorithm, so the interpreter refuses a fractional exponent for now.
- An integer exponent is done by squaring, each product rounded to 20 digits of base 100.

### Rules which are measured only

- Rounded to 20 digits of base 100 (40 decimal digits), half away from zero: 1/3, 2/3, 1 + 5e-39 is 1.000...01 and 1 + 4.9e-39 is 1; a product keeps the 20 first digits of base 100 (123456789012345678901234567890123456789 * 12345).
- Underflow is zero: 1e-130/10 is 0.
- MOD(n, 0) is n; MOD has the sign of n.
- NUMBER(p,s): rounded half away from zero, as Table 2-2 of the SQL Language Reference 23; ORA-06502, number precision too large, when the rounded value is 10^(p-s) or more.
- PLS_INTEGER: +, -, * in 32 bits, ORA-01426 on overflow; / and ** are NUMBER; MOD is an integer; an integer literal in the range of PLS_INTEGER is a PLS_INTEGER; NUMBER to PLS_INTEGER rounds half away from zero, ORA-01426 out of range; SIMPLE_INTEGER wraps around and is NOT NULL (PLS-00218, PLS-00382 for NULL); NATURAL, POSITIVE and SIGNTYPE check their ranges with ORA-06502 (Table 4-3 of LR 23, ch. 4).

<a id="plsql-datetime"></a>

## PL/SQL: datetimes and intervals on Oracle Database Free 23.26

The interpreter follows the SQL Language Reference 23 (2-18 to 2-23, 2-66 to 2-72); what PL/SQL does differently, or what no page tells, was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-19). The cases are in crates/cobaltite-plsql/tests/cases/datetime.toml.

- **Interval literals of PL/SQL are fewer than those of SQL.**
  - DAY TO SECOND is the only DAY TO; `DAY TO HOUR` and `DAY TO MINUTE` are PLS-00103, expecting SECOND.
  - DAY TO SECOND takes `D H:M:S[.f]` only; `'4 5'` and `'5:12:10'` are PLS-00166.
  - `HOUR TO MINUTE`, `HOUR TO SECOND` and `MINUTE TO SECOND` were PLS-00166 with every value of Table 2-15, so the interpreter refuses them.
  - A literal has no precision: `INTERVAL '123' YEAR(3)` is PLS-00103 at the parenthesis. Its fields take up to 9 digits.
- **Literals.**
  - DATE takes no time and TIMESTAMP must have one (PLS-00166).
  - Fields of one or two digits are taken (`DATE '2024-1-3'`).
  - PLS-00166 is reported where DATE, TIMESTAMP or INTERVAL is.
- **Arithmetic.**
  - A number of days added to a DATE is rounded to the nearest second, half away from zero.
  - DATE − DATE is the seconds divided by 86400, as a NUMBER.
  - A sign before an INTERVAL is PLS-00306.
  - PLS-00306 of arithmetic is reported at the left operand, that of a comparison at the operator.
- **The Julian calendar before 1582-10-15.** The SQL Language Reference 23 tells only that an ANSI date literal "must use the Gregorian calendar" (Date Literals, 2-66) and that Oracle's Julian days count from 4712 BC (Using Julian Days, 2-18). Measured with `TO_CHAR(d, 'J')`:
  - 1582-10-04 is Julian day 2299160 and 1582-10-15 is 2299161, so `DATE '1582-10-04' + 1` is 1582-10-15.
  - 1500-02-29 and 1000-02-29 are dates (every fourth year is a leap year before 1582), and 1700-02-29 is not.
  - The days 1582-10-05 to 1582-10-14, in neither calendar, are 1582-10-15 as literals, as TIMESTAMP literals and through `TO_DATE`.
  - Added months keep them as they are, with the Julian day of other days: 1582-09-10 + 1 month is 1582-10-10 with Julian day 2299166, which is that of 1582-10-20. The interpreter keeps a count of days and refuses this.
- **Years before Christ are refused, because Oracle is not the same with itself about them.**
  - `DATE '-0001-01-01' + 365` is 0001-01-01, but `DATE '0001-01-01' - 365` is -0001-01-02.
  - `DATE '0001-01-01' - 366` and `- 731` are the same date, with Julian day 1720693.
  - Between -0001-12-31 (Julian day 1721057) and 0001-01-01 (1721424) the Julian days jump by 367.
  - In BC years, -4-02-29 is a date but -1-02-29, -5-02-29 and -4712-02-29 are not.
  - `DATE '-4712-01-01'` is Julian day 1; one day less is ORA-01841, and `DATE '-4713-01-01'` and `DATE '0000-01-01'` are PLS-00166.
  - Searched, with nothing that tells this (2026-12-19):
    - SQL Language Reference 12.2, 19, 21, 23 and 26: Using Julian Days, Table 2-4 (the year "-4712 to 9999 (excluding year 0)"), DATE Data Type ("January 1, 4712 BC, to December 31, 9999 AD"). Their note says only that Oracle's Julian days use the astronomical year, in which 4713 BC is -4712.
    - Globalization Support Guide (reference/oracle/dl-nls: Setting Up 19 and 23, Locale Data appendix): calendar systems, Gregorian the default; nothing on BC dates or the change of calendar.
    - The DATE of the older SQL references and of the external data types: 7 bytes of century, year, month, day, hour, minute and second (docs.oracle.com, 8.1.7 Concepts "Built-In Datatypes", 11.1 SQL Reference "Datatypes"). Database Concepts is not in reference/.
- **Not done yet, and refused:**
  - DATE plus an interval with a fraction of a second.
  - INTERVAL * or / NUMBER whose result is no whole number of months or nanoseconds, as no page tells how it is rounded.
- **An ORA-06502 which depends on the order of statements.** In one block, `S - INTERVAL '5' DAY = INTERVAL '0 0:0:0' DAY TO SECOND - INTERVAL '0 18:47:50' DAY TO SECOND` followed by `Y / 7 = INTERVAL '2' MONTH` (Y an INTERVAL YEAR TO MONTH of 1-2) raises ORA-06502. Each alone gives TRUE, and so does the other order. No manual tells this; the interpreter gives TRUE, and the cases test the two apart.

## PL/SQL: conversions and format models on Oracle Database Free 23.26

The interpreter follows the SQL Language Reference 23: Implicit Data Conversion (2-59 to 2-61), Table 2-16 to 2-18 of the format models (2-84 to 2-101), and TO_CHAR, TO_NUMBER, TO_DATE and TO_TIMESTAMP (chapter 7). What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-20). The cases are in crates/cobaltite-plsql/tests/cases/convert.toml and datefmt.toml.

- **The session's settings are those of a new session of Oracle Database Free.**
  - NLS_DATE_FORMAT is `DD-MON-RR`, and NLS_TIMESTAMP_FORMAT is `DD-MON-RR HH.MI.SSXFF AM`.
  - The numeric characters are `.,`, and the currency is `$`.
  - The language and the date language are AMERICAN, and the calendar is GREGORIAN.
- **Where the measurement differs from the manual.**
  - TO_CHAR of a NUMBER without a format writes up to 100 characters in fixed notation, not the 64 of TM9 that Table 2-16 gives. Beyond that, it writes a 100-character scientific form.
  - Table 2-17 shows one blank where the result has one for each digit position of the format and one for the sign. For example, `TO_CHAR(0, '99.99')` is `'   .00'`.
- **Number formats.**
  - L without an NLS parameter right-aligns the result to the length of the format plus 10.
  - With an NLS parameter, the leading blanks are removed.
  - EEEE has a fixed width. A third digit of the exponent takes the place of the first blank: `TO_CHAR(1E+123, '9.9EEEE')` is `' 1.0E+123'`.
  - PR writes `<` and `>` around a negative number and a blank after a positive one.
- **TO_NUMBER with a format** wants the text to follow the format exactly. `' 1234.5'` and `'1234.5'` with `'9,999.99'` are ORA-06502 without detail.
- **Datetime formats.**
  - FF without digits writes nine digits in PL/SQL, also for a TIMESTAMP(6) variable, whose value is rounded to six.
  - With FX, RR takes exactly two digits.
  - Without FX, TO_DATE skips blanks and takes fewer digits than the element has: `'31-JAN-2'` with `DD-MON-RR` is 2002-01-31.
- **Implicit conversions.**
  - `||` writes a NUMBER as its text (`12 || 'a'` is `'12a'`).
  - A text compared with a DATE is read with `DD-MON-RR`.
  - `'1,000' + 1` and `'1 2' + 1` are ORA-06502 "character to number conversion error".
- **Refused, as no page tells what Oracle does:**
  - YY in TO_DATE, and a year or month missing from the text, both of which take those of the current date.
  - An NLS_DATE_LANGUAGE other than AMERICAN.
- **A text bind variable of the Oracle client.** cobaltite-description binds a text as VARCHAR2(32767). Oracle refuses `:1 := DATE '2024-01-01'` into such a bind with PLS-00382, presumably because a bind longer than 4000 bytes is a LONG. The cases therefore assign a datetime to a VARCHAR2 variable first.
