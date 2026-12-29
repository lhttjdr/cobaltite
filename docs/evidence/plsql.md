# Search records: PL/SQL

English · [简体中文](../zh/evidence/plsql.md) · [日本語](../ja/evidence/plsql.md)

Part of [Search records](README.md). Related: [all docs](../README.md)

<a id="plsql-number-arithmetic"></a>
## PL/SQL: the arithmetic of NUMBER and the errors of Oracle Database Free 23.26

Oracle AI Database 26ai Free (23.26.4) tells or does some things which no manual tells. The interpreter follows the manual, and where the manual is silent the measurement; a case which the manual decides and Oracle does otherwise has `oracle = false` (crates/cobaltite-plsql/tests/cases/number.toml).

### The `Help:` line of every error

- Every message of an error ends with `Help: https://docs.oracle.com/error-help/db/ora-NNNNN/`, NNNNN its first ORA code. It is in the message of ODPI-C, and in SQLERRMC when the first 70 bytes reach it (apps/cobaltite-cli/tests/oracle/plsql.cbl).
- Checked: PL/SQL Language Reference 23, ch. 3 and ch. 12; Pro*COBOL Programmer's Guide 26 (only links to docs.oracle.com/en/error-help/db/); Database Reference 26, `ERROR_MESSAGE_DETAILS` (that parameter adds details of the values, as ORA-03302 for ORA-01722, and not this line). No manual describes the line.
- `ALTER SESSION SET ERROR_MESSAGE_DETAILS = OFF` did not remove it on Free 23.26.4 (tried 2026-12-19).
- The interpreter writes the line for releases 23 and 26; releases 19 and 21 have none ([PL/SQL: the releases 19, 21, 23 and 26](#plsql-versions)). Errors -20000 to -20999, of RAISE_APPLICATION_ERROR, have no such line (measured).

### A result of 1.0 x 10^126 or more

- The manual: "If you specify an arithmetic expression whose value has an absolute value greater than or equal to 1.0 x 10^126, then Oracle returns an error" (SQL Language Reference 23, NUMBER Data Type, 2-12; SQL Language Reference 26, the same; SQL Language Reference 21, NUMBER Data Type). The PL/SQL Language Reference 21, 23 and 26 say nothing different: nothing of that range in NUMBER Data Types, Arithmetic Operators or PLS_INTEGER and BINARY_INTEGER Data Types.
- Measured on Free 23.26.4 (2026-12-19):
  - SQL: `SELECT 1e125*1e125 INTO X FROM dual` raises ORA-01426, numeric overflow.
  - PL/SQL with local variables raises nothing: `X := 1e125; Y := 100; X := X*Y;`, `9e125 + 9e125`, `1e125 / 1e-5` go on, and an exception handler does not run. Once a value is 1e126 or more, arithmetic with it gives wrong values: `(1e125*10)/1e125` is 1e126, not 10, and `1e125*10.001` is 1e126.
  - Exactly 1e126 is a result of 1e125*10; the literal 1e126 is PLS-00569, numeric overflow or underflow, at compile time, and 1e131 with a minus exponent is zero.
- Decision (2026-12-19): a result of 1.0 x 10^126 or more is ORA-01426, numeric overflow, as the manual and SQL say; exactly 1e126 is allowed. The cases which say so are `oracle = false`.

### `**`: overflow and a fractional exponent

- Measured: `X ** E` which overflows (2**1000, 10**127, 10**126), `0**-1` and `(-1)**0.5` raise ORA-06502, PL/SQL: value or conversion error. `2**-1` and `2**2**3` do not compile (PLS-00103): the exponent is a primary.
- A fractional exponent is computed by exp and ln and is not rounded to the nearest digit: Oracle gives 2**0.5 as 1.41421356237309504880168872420969807855 (the square root of 2 is ...7857), 4**0.5 as 1.999...99 and 9**0.5 as 3.000...01. The interpreter computes exp and ln with 220 decimal digits and rounds to NUMBER (2**0.5 is ...7857, 4**0.5 is 2, 9**0.5 is 3, within the accuracy of the manual); the cases round to 30 decimal places (docs/evidence/README.md, "PL/SQL: the numeric and math functions").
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
  - Blanks go before and after the fields and beside a sign: `DATE ' 2020-01-02 '`, `DATE '2020 - 01 - 02'`, `TIMESTAMP '2020-01-02 03 :04:05'`, `INTERVAL '- 1' DAY`. A tab, an end of line, a T between date and time, and other marks between the fields (`DATE '2020/01/02'`) are PLS-00166 (59 literals measured, tests/measured/literals.txt). A blank after the sign of a year was not measured and is refused.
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
  - Without FX, blanks at the start of the punctuation of the format take all the blanks of the text there. Each character of it left takes one punctuation character or blank of the text, also a sign, so `'Jan  5 2024'` fits `Mon DD YYYY` and `Mon  DD YYYY`, and Oracle takes `'2024 -1'` with `YYYY HH24` as 1 o'clock. The interpreter refuses this one, as it has no month.
  - The text can have fewer of them than the format (`'Jan 5 2024'` with `Mon  DD YYYY`). Where it has none, the number needs all its digits and any error is ORA-01861; where it has fewer, what does not fit is ORA-01861 too, as `'Jan 5 x'` with `Mon DD, YYYY`.
  - Without FX, TO_DATE takes fewer digits than the element has: `'31-JAN-2'` with `DD-MON-RR` is 2002-01-31.
  - Without FX, other punctuation goes for that of the format, or none (`'31/JAN/24'`, `'31JAN24'`), and the name of a month for MM (String-to-Date Conversion Rules, ch. 2; tests/measured/dates-of-texts.txt).
  - An element out of its range is an error at once, before what comes after it: a letter for a number is ORA-01858, for a year ORA-01841; a minus is out of every range, a plus is nothing.
  - TO_CHAR of a text without a format is the text, of a CHAR with its blanks; of a national text it is that text as a VARCHAR2.
  - TO_CHAR of a text with a format is that of its number, also with a NULL format: `TO_CHAR('12', '99')` is `' 12'`. A text which is no number is ORA-06502 "character to number conversion error", and a format of dates ORA-01481.
- **Implicit conversions.**
  - `||` writes a NUMBER as its text (`12 || 'a'` is `'12a'`).
  - A text compared with a DATE is read with `DD-MON-RR`.
  - `'1,000' + 1` and `'1 2' + 1` are ORA-06502 "character to number conversion error".
- **Refused:**
  - YY in TO_DATE, and a year or month missing from the text, as both take those of the current date.
  - An NLS_DATE_LANGUAGE other than AMERICAN.
- **Text bind variables on the database path.** These are now bound as VARCHAR2(8191).
  - The client sizes a VARCHAR2 bind in characters of up to 4 bytes, so a bind of n takes 4n bytes (measured: a bind of 5 took 20 characters, and 21 were ORA-06502).
  - PL/SQL takes a bind of more than 32767 bytes as a LONG, into which a DATE is PLS-00382. 8191 takes a DATE; 8192 does not.
  - So a text bind takes 32764 bytes, and a longer value is ORA-06502. The interpreter binds a VARCHAR2 of 32764 bytes to match.
- **A block which gives a host variable a longer text cuts it.**
  - The Pro*COBOL Programmer's Guide says it is cut with no exception, and the indicator gets its length (26, 6.1.3.2 and 6.5.2; the same in 8.0.5, 10.2, 12.2 and 19).
  - None of these says whether SQLWARN1 and SQLSTATE 01004 report it, as they do for a column (SQLCA, and the SQLSTATE table of 26). So a program which looks at one of them, or acts on WHENEVER SQLWARNING, ends there, a compiled one at the block; every other program runs on. They are known again after the next statement.
  - The length which the indicator gets is not known where PL/SQL padded a CHAR to the bind: that is 8191 characters or more here, and Oracle's own runtime can bind another length. A text of that length with only blanks after what fits is refused where the host variable has an indicator.
  - A RAW which is too long stays refused: the guides tell only of "a truncated string value".

## PL/SQL: control statements on Oracle Database Free 23.26

The interpreter follows chapter 5 of the PL/SQL Language Reference 23 and the diagrams of chapter 14 for IF, CASE, LOOP, WHILE, FOR, EXIT, CONTINUE and GOTO, with the iterator of chapter 14 (FOR LOOP Statement Overview, Iterator). What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-20). The cases are in crates/cobaltite-plsql/tests/cases/control.toml and collections.toml.

- **FOR bounds.**
  - They are evaluated once and rounded half away from zero: `1.5..3.5` is 2, 3 and 4.
  - A NULL bound is ORA-06502, and a bound beyond PLS_INTEGER is ORA-01426.
  - A BOOLEAN bound is PLS-00862, reported where the range begins.
- **FOR iteration controls of 21c.**
  - The implicit type of the iterand is that of Table 14-1: PLS_INTEGER for a stepped control and a single expression control, the element type of the collection for VALUES OF, its index type for INDICES OF, and the index type and the element type for PAIRS OF. An explicit type converts each value; one beyond it is ORA-06502 (`NUMBER(2)` with 100).
  - The bounds, the step and the single expression are converted to the type of the iterand: `BY 2.5` is 3 and `BY 0.5` is 1 for PLS_INTEGER, `BY 0.4` is 0 and ORA-06502; `FOR n NUMBER(5,1) IN 1.0..2.0 BY 0.25` is 1, 1.3, 1.6, 1.9. A step of 0, below 0 or NULL is ORA-06502, and a text which is no number is ORA-06502 with its detail.
  - The value after the last of a range is tested before it is converted to the type: `2147483645..2147483647 BY 2` ends without ORA-01426 (a step or bound beyond PLS_INTEGER is ORA-01426 when the control starts).
  - The iterand is immutable unless MUTABLE, or all the controls are cursor controls: an assignment is PLS-00363. With MUTABLE, the changed value of a stepped or REPEAT control is the one the next value is from; a VALUES OF, INDICES OF or PAIRS OF value does not change the sequence. The index iterand of INDICES OF and of PAIRS OF cannot be MUTABLE: PLS-00861 at line 0, column 0, and PLS-00854 at the iterand.
  - The iterand of the first control is the default value of its type, NULL: `FOR i IN i + 1..3` is ORA-06502 when it runs. Between controls the iterand keeps the last value it had, the value a WHILE was not TRUE for too; a control which produces no value leaves it as it was.
  - A collection variable is read at each step (the manual leaves what happens when the collection changes unspecified): an element added in the loop body at a key after the current one is seen, and one deleted is skipped, in the order of its keys (binary order for text: 'C' < 'a' < 'b'). A null nested table and an empty associative array produce no values.
  - WHILE is evaluated before WHEN on the same control, and an expression of neither which is not BOOLEAN is PLS-00382. A WHEN before a WHILE is PLS-00103 at the WHILE, with the list of an expression.
  - The errors: PLS-00855 (PAIRS OF with one iterand, at the control), PLS-00856 (two iterands for a control which is not PAIRS OF, at the control), PLS-00857 (REVERSE of a single expression, at it), PLS-00860 (the expression is no collection, at line 0, column 0), PLS-00862 (the type of the iterand is not compatible with the control, at the control or where the range begins), PLS-00863 (the iterand must be numeric, at its name), and PLS-00364 (the loop index variable of an implicit type in the expression of its own collection control, at the use).
- **Labels.**
  - A label after END LOOP or END CASE need not be that of the statement.
  - EXIT or CONTINUE with a label of two nested loops ends or goes on with the inner one.
  - PLS-00373 (a label which is no loop's) is reported at the EXIT, not at the label.
  - A label which no statement follows is PLS-00103 with its own list of expected symbols.
- **GOTO.**
  - A label in an IF or CASE branch is PLS-00375. "Statement ignored" is then reported at the THEN or ELSE which begins that branch.
  - A label in a loop or a block is not seen from outside it: PLS-00201.
  - A label which two statements have is PLS-00371.
- **Not done yet, and refused:** the cursor FOR loop of unit 10, and the cursor iteration controls of the iterator (LR 23, ch. 14, cursor_iteration_control).

## PL/SQL: functions of SQL in expressions on Oracle Database Free 23.26

The interpreter follows chapter 7 of the SQL Language Reference 23 for the character, numeric, NULL-related and regular expression functions which PL/SQL takes in its expressions. What the pages leave open was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-20 and 2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/functions.toml and sql_functions_more.toml.

- **Result types.** A CHAR argument gives a VARCHAR2, as the package STANDARD declares them, but COALESCE and NULLIF give the argument as it is: for `C CHAR(5) := 'ab'`, `UPPER(C) = 'AB'` and `NVL(C, 'x') = 'ab'` are FALSE, `COALESCE(C, 'x') = 'ab'` is TRUE.
- **Positions and lengths are rounded:** `SUBSTR('hello', 1.7, 2.9)` is `ell`, `LPAD('ab', 2.9)` is ` ab`, `ROUND(2.567, 1.9)` is 2.57.
- **Arguments which are not needed are not converted:** `NVL(1, 'x')` and `COALESCE(1, 'a')` are 1.
- **REMAINDER and BITAND.** REMAINDER is n - m*N, N the nearest integer to n/m with a half to the even one: `REMAINDER(11, 4)` is -1, `REMAINDER(11, 5)` is 1, `REMAINDER(5.5, 2)` is -.5, and `REMAINDER(5, 2)` is 1, `REMAINDER(7, 2)` is -1, `REMAINDER(-5, 2)` is -1. In a PL/SQL expression a divisor of zero is ORA-06502 without a detail (measured: `REMAINDER(11, 0)`), not ORA-01476. BITAND cuts its arguments toward zero and takes negative ones as two's complement: `BITAND(1.9, 2)` is 0, `BITAND(-1, 5)` is 5, `BITAND(-1, -5)` is -5.
- **ASCIISTR and UNISTR.** ASCIISTR writes each character outside ASCII as a backslash and four upper-case hexadecimal digits for its UTF-16 units (`ASCIISTR('aé日')` is `a\00E9\65E5`); UNISTR reads them back, and `\\` is one backslash.
- **Bytes, characters, UTF-16 units and code points.** The database character set is AL32UTF8 and NCHAR is AL16UTF16: `LENGTHB('é日a')` is 6, and LENGTHC, LENGTH2 and LENGTH4 are 3. SUBSTRB and INSTRB count bytes, SUBSTRC and INSTRC characters, SUBSTR2 and INSTR2 UTF-16 units, SUBSTR4 and INSTR4 code points; positions and lengths are rounded as the others (`SUBSTR2('é日a', 2.9, 1.2)` is `a`).
- **REVERSE** is a function of SQL, but the PL/SQL compiler of Oracle Database Free 23.26.4 does not know it: `REVERSE('abc')` in a PL/SQL expression is PLS-00201 "identifier 'REVERSE' must be declared" at its name.
- **Functions of SQL only.** DECODE, DUMP and VSIZE, named in "SQL Functions in PL/SQL Expressions", are PLS-00204 "function or pseudo-column 'X' may be used inside a SQL statement only" at the name of the function, with "Statement ignored" at the statement. The others of that list (BIN_TO_NUM, LNNVL, SYS_CONNECT_BY_PATH, WIDTH_BUCKET, COLLATION, NLS_COLLATION_ID, NLS_COLLATION_NAME) are not known to the PL/SQL compiler of Oracle Database Free 23.26.4: as REVERSE, each is PLS-00201 at its name.
- **Names which are not declared.** Measured for 45 names, as a value, an operand, a condition, an argument, a target, a statement and in a declaration (tests/measured/unknown-names.txt).
  - PLS-00201 has the first two names: `NOPE.X.Y` is "identifier 'NOPE.X' must be declared", at the first of them.
  - What a package does not have, as `DBMS_OUTPUT.NOPE` or `STANDARD.NOPE`, is PLS-00302 at it.
  - A name after that of a function or a procedure is PLS-00225 "subprogram or cursor 'SYSDATE' reference is out of scope" at the last name: `SYSDATE.X`, `SYSDATE.X.Y`, `UPPER.X(1)`, and a function of the block.
  - Refused: a name after the value of a call (`SYSDATE().X`, PLS-00487 at Oracle), and as a value or a target a call of several names of which none is known.
- **The column of an error counts bytes.** A character before it takes its bytes in the database character set (measured in AL32UTF8: 'a😀b', 'あいう' and 'あい' in the line move the column by 13; after 'アイ' it is 4 more than after 'xx' in AL32UTF8 and 2 more in JA16SJIS, and after 'ｱｲ' 4 more and the same).
- **How many errors ORA-06550 tells.** Oracle tells the first 20, "Statement ignored" and "Item ignored" counted as well: of 11 statements with an error each, ten. The `Help:` line comes after them.
- **Regular expression functions** (SQL Language Reference 23, ch. 7, "Regular Expression Functions"): REGEXP_LIKE, REGEXP_COUNT, REGEXP_INSTR, REGEXP_SUBSTR and REGEXP_REPLACE.
  - REGEXP_LIKE is a BOOLEAN in a PL/SQL expression; a match is leftmost-first, as Oracle's (`REGEXP_SUBSTR('abc', 'b|bc')` is `b`). The match parameters i, c, n, m and x are taken; another letter, or a pattern the engine here does not take, is refused.
  - A NULL argument gives NULL, except that a NULL pattern to REGEXP_REPLACE gives the source and a NULL replacement removes the match. A position or an occurrence below 1 is ORA-01428 "Argument N is out of range." at the line of the call, with its Help line; a return option or subexpression out of range is the same.
  - `REGEXP_COUNT('banana', 'an')` is 2; `REGEXP_INSTR('banana', 'an', 1, 2)` is 4, and with return option 1 the position after the first match is 4; `REGEXP_SUBSTR('banana', 'an.')` is `ana`; `REGEXP_REPLACE('banana', 'a(.)', '<\1>')` is `b<n><n>a`, and occurrence 0 in REGEXP_REPLACE replaces all.
- **Errors.**
  - ORA-06502 without a detail: `INSTR` with an occurrence of 0, `CHR(-1)`, `POWER(0, -1)`.
  - ORA-06502 "character to number conversion error" for a text which is no number where a number is wanted.
  - ORA-06502 "character string buffer too small" for a result longer than 32767 bytes.
  - PLS-00306 at the name of the function, with "Statement ignored", for a wrong number of arguments or a BOOLEAN argument, also `COALESCE` with one argument.
- **Not done yet, and refused:** the other functions of chapter 7 which PL/SQL has (BFILENAME, CHARTOROWID, CONVERT, NEW_TIME, NUMTODSINTERVAL, NUMTOYMINTERVAL, RAWTONHEX, ROWIDTOCHAR, ROWIDTONCHAR, SCN_TO_TIMESTAMP, TIMESTAMP_TO_SCN, TO_DSINTERVAL, TO_MULTI_BYTE, TO_NCHAR, TO_SINGLE_BYTE, TO_TIMESTAMP_TZ, TO_YMINTERVAL, TREAT, USERENV, VALIDATE_CONVERSION; NLS_UPPER, NLS_LOWER, NLS_INITCAP, NLSSORT, the NLS_CHARSET_ functions, EXTRACT, the national character types, SOUNDEX, COMPOSE, DECOMPOSE, NCHR, CAST and the numeric and math functions are in the sections below, and the functions of dates in their own).

<a id="plsql-other-characters"></a>

## PL/SQL: characters other than ASCII in functions on Oracle Database Free 23.26

The interpreter follows chapter 7 of the SQL Language Reference 23 for UPPER, LOWER, INITCAP, ASCII, CHR, SUBSTRB, NEXT_DAY and the formats of ROUND and TRUNC of dates. The database character set is AL32UTF8 and NCHAR is AL16UTF16; what the pages leave open was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/character_sets.toml; the tables of case are made by crates/cobaltite-plsql/measure/case_map.sql and case_map.js.

- **The case of UPPER, LOWER and INITCAP is Oracle's, not Unicode's or Rust's.** Measured in PL/SQL on each code point from U+0001 to U+10FFFF but the surrogates, in VARCHAR2 and NVARCHAR2 (src/case_map.rs). A character becomes one character, never more (`UPPER('ß')` is `ß`, `UPPER('ǆ')` is `Ǆ`). The tables differ from the simple case of Unicode in about 100 code points: Oracle maps to upper case the letters of Unicode 17 such as U+16EA0 (to U+16EB8) and U+1F80 (to U+1F88), and does not map U+019B, U+023A, U+023E, U+023F, U+0240, U+0250 to 0252, U+025C, U+0261, U+0264 to 0266, U+026A to 026C, U+0271, U+027D, U+0282, U+0287, U+029D, U+029E. `LOWER('İ')` is `i`, and `UPPER('ı')` is `I`.
- **The database character set keeps a case which would make the character longer in AL32UTF8.** NVARCHAR2 has 1505 mappings to upper case and 1488 to lower; VARCHAR2 has the same but those which take a character of two bytes to three (`LOWER('Ⱥ')` is `Ⱥ`, NVARCHAR2 gives `ⱥ`; `UPPER('ɐ')` is `ɐ`, NVARCHAR2 gives `Ɐ`). The mapping to a shorter one stays in both (`UPPER('ⱥ')` is `Ⱥ`). The result is of the character set of the argument.
- **INITCAP of a word** is the upper case of its first character and the lower case of the rest; a word is a run of the word characters of the character set. In AL32UTF8 there are 234 ranges of them and in AL16UTF16 229: the letters with a case and the digits of Unicode, and no CJK ideograph (`INITCAP('éCOLE 日本a ǆX')` is `École 日本A Ǆx`). U+0380 to U+0382 change case in NVARCHAR2 and not in VARCHAR2.
- **ASCII** of a character is the number of its bytes in AL32UTF8, the first the highest (`ASCII('é')` is 50089, `ASCII('😀')` 4036991104), and in NVARCHAR2 the number of its UTF-16 units (`ASCII(N'é')` is 233, `ASCII(N'😀')` 3627933184).
- **CHR above 127** is the bytes of the number, the first the highest, in AL32UTF8: `CHR(50089)` is `é`, `CHR(14844588)` is `€`, `CHR(4036991104)` is `😀`. The number is truncated (`CHR(127.6)` is 7F). Beyond 4294967295 or below 0 is ORA-06502; bytes which end in the middle of a character (`CHR(57986)` is C2A9 cut to two bytes) are ORA-29275 "partial multibyte character". Bytes which are no character of UTF-8 (`CHR(128)` is 80, `CHR(49729)` is C241) Oracle keeps as they are, which a text here cannot hold: refused.
- **SUBSTRB which cuts a character** gives a space for each of its bytes in the part taken; when the part begins in a character at one of the first three bytes of the text, the spaces go to the end of that character, beyond the length (`SUBSTRB('é日a', 4, 1)` is one space, `SUBSTRB('日', 2, 1)` is two, `SUBSTRB('a😀', 3, 1)` is three, `SUBSTRB('é日a', 1, 3)` is `é `). Measured on 1581 positions and lengths, which the model of src/functions.rs gives all.
- **SUBSTRB of NCHAR or NVARCHAR2** counts the bytes of AL16UTF16 and takes the whole units of two bytes: `SUBSTRB(N'é日a', 2, 3)` is `日`, `SUBSTRB(N'é日a', 2, 2)` is NULL. Measured on 1314 positions and lengths. Half of a character beyond U+FFFF, which Oracle keeps alone, is refused.
- **NEXT_DAY** reads the day in the case of LOWER: `'frİ'` is Friday, `'frı'` ORA-01846, though UPPER of ı is I; `'FRIé'` and `'SUNDAY日'` are taken, the three first letters being enough. A format of ROUND or TRUNC of a date with any character other than ASCII is ORA-01821 "date format not recognized", even one whose UPPER is ASCII (`'ıw'`, `'MMé'`).
- **LPAD and RPAD count the display length, which no manual gives for a character** (T0497). The SQL Language Reference says n is the length of the result as displayed on a terminal, which in some multibyte character sets differs from the number of characters (19c, 23ai and 26ai, ch. 7, LPAD and RPAD); the Globalization Support Guide repeats it for RPAD of NCHAR ("Programming with Unicode") and gives no width of a character either. So the interpreter refuses LPAD and RPAD of a character other than ASCII which would be counted, in every character set. Measured in PL/SQL on Oracle Database Free 23.26.4 at a database in AL32UTF8 and one in JA16SJIS (2026-12-25; the test `lpad_and_rpad_count_the_display_length_sql_lr_23_ch_7_t0497` of cobaltite-description checks it):

  | Block | AL32UTF8 | JA16SJIS |
  | --- | --- | --- |
  | `LPAD('日本', 5, '*')` | `*日本` | `*日本` |
  | `LPAD('日本', 3)`, `RPAD('日本', 3, '*')` | ` 日`, `日 ` (a cut wide character becomes a blank, not the pad) | the same |
  | `LPAD('a', 4, 'ア')` | ` アa` | the same |
  | `LPAD('Α', 3, '*')`, `LPAD('Ж', 3, '*')` | `**Α`, `**Ж` (1 column) | `*Α`, `*Ж` (2 columns) |
  | `LPAD('ｱ', 3, '*')`, `LPAD('é', 3, '*')`, combining U+0301 | 1 column each | ｱ 1 column |
  | 가, Ａ, 😀 | 2 columns each | Ａ 2 columns |
  | ①, ─, ¥ | 1 column each | ① and ─ 2 columns |
  | `LPAD(CHR(9), 3, '*')`, `LPAD(CHR(0), 3, '*')`, `RPAD(CHR(127), 3, CHR(7))` | 1 column each | the same |
  | NVARCHAR2 `LPAD(x, 5, '*')` of 日本 | `*日本` | the same |

<a id="plsql-national-functions"></a>

## PL/SQL: national character types, SOUNDEX, COMPOSE, DECOMPOSE, NCHR and CAST on Oracle Database Free 23.26

The interpreter follows the PL/SQL Language Reference 23, ch. 4 ("PL/SQL Data Types") for NCHAR and NVARCHAR2, and the SQL Language Reference 23, ch. 7 for SOUNDEX (p. 367), COMPOSE (p. 89), DECOMPOSE (p. 119), NCHR and CAST (Table 7-1 on p. 61). What the pages leave open was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/national.toml and cast.toml.

- **NCHAR and NVARCHAR2.** The national character set is AL16UTF16, two bytes for each character: `LENGTHB` of an NVARCHAR2 `'ééé'` is 6, and of NCHAR(5) `'ab'` is 10. The size is in characters: NVARCHAR2(5) takes `'ééé'`, not `'abcdef'`. NCHAR is padded with blanks (`NCHAR(5) := 'ab'` has 5 characters), and `NCHAR(3) := ''` is three blanks. A value too long is ORA-06502 "character string buffer too small".
- **SOUNDEX** (SQL Language Reference 23, ch. 7, SOUNDEX, p. 367) takes the first ASCII letter in upper case and up to three digits: b, f, p, v are 1; c, g, j, k, q, s, x, z 2; d, t 3; l 4; m, n 5; r 6. An adjacent letter of the same digit is left out; a vowel, h, w, y or anything which is not an ASCII letter resets it. Digits fill to four characters: `SOUNDEX('Smith')` and `SOUNDEX('Smythe')` are S530, `'Ashcraft'` A226, `'Pfister'` P236, `'bib'` and `'b b'` B100. No ASCII letter gives NULL (`''`, `'123'`, `'é'`). An NVARCHAR2 gives an NVARCHAR2: `SOUNDEX(NVARCHAR2 'Robert')` is R163, and `LENGTHB(SOUNDEX(NVARCHAR2 'Robert'))` is 8.
- **COMPOSE** (ch. 7, COMPOSE, p. 89) is canonical composition of what it gets, without decomposing the input or reordering its marks: `'e'` + U+0301 is U+00E9; `'e'` + U+0301 + U+0323 is U+00E9 + U+0323; U+212B stays; and Hangul jamo U+1100 + U+1161 compose to U+AC00. An NVARCHAR2 gives an NVARCHAR2: `LENGTHB(COMPOSE(NVARCHAR2 'abc'))` is 6.
- **DECOMPOSE** (ch. 7, DECOMPOSE, p. 119) is NFD, or NFKD with `'COMPATIBILITY'`: `'é'` is `'e'` + U+0301, `'Å'` is `'A'` + U+030A, `'ﬁ'` (U+FB01) stays in canonical form and is `'fi'` with COMPATIBILITY, `'²'` stays and is `'2'` with COMPATIBILITY. Combining marks are ordered by canonical class: `DECOMPOSE('é' + U+0323)` is `'e'` + U+0323 + U+0301. An NVARCHAR2 gives an NVARCHAR2 (`LENGTHB(DECOMPOSE(NVARCHAR2 'é'))` is 4). A NULL or unknown form is ORA-06502 without a detail.
- **NCHR** (ch. 7, NCHR) returns an NVARCHAR2 of the UTF-16 unit of its number after cutting the fraction toward zero, of its low 16 bits: `NCHR(65)` is `'A'` (`LENGTHB` 2), `NCHR(26085)` is `'日'`, `NCHR(131137)` is `'A'`, `NCHR(65.9)` is `'A'`. A negative number is ORA-06502 without a detail, with ORA-06512 at "SYS.STANDARD", line 563 before that of the statement.
- **CAST** (ch. 7, CAST, Table 7-1, "Allowed Conversions for CAST", p. 61). In PL/SQL the type has no length, precision or scale: `CAST('1' AS VARCHAR2(10))` is PLS-00103 at the parenthesis, where Oracle adds that "," was substituted for "(" to continue. A CAST which Oracle does not take is PLS-00382 "expression is of wrong type" at the operand, with "Statement ignored" at the statement: a text variable or literal to VARCHAR2, CHAR, NVARCHAR2 or NCHAR, the same TIMESTAMP or interval type, RAW from a number, a DATE from a number or a number from a DATE.
  - A text which an expression gives goes to a text type of its own kind (tests/measured/casts-texts.txt): the value of a function such as UPPER, TO_CHAR, USER or TZ_OFFSET, of `||` and of a CAST to VARCHAR2 goes to VARCHAR2 and NVARCHAR2, not to CHAR; that of a function which returns CHAR, and of COALESCE, NVL2 and CASE of literals, to CHAR only. Refused, as not measured: the other functions.
  - A CAST to BOOLEAN which goes straight into a text is TRUE or FALSE there, and into a number 1 or 0 (tests/measured/casts-boolean.txt): an assignment, an initial value, an IN parameter, RETURN, a constructor and TO_CHAR, also with NOT before it or as the results of a CASE. Not into PLS_INTEGER, CLOB, BLOB, RAW, ROWID or a datetime, nor that of NULL (PLS-00382); beside `||` it is PLS-00306. A BOOLEAN variable goes into none of them. Refused, though Oracle converts there too: as an argument of the other functions, and beside `+` and a comparison with a text.
  - Numbers, texts and BOOLEANs: `CAST(123 AS VARCHAR2)` and `CAST(123 AS CHAR)` are `'123'`; `CAST(TRUE AS NUMBER)` is 1, `CAST(FALSE AS NUMBER)` 0; `CAST(TRUE AS VARCHAR2)` is `'TRUE'`; `CAST(0 AS BOOLEAN)` and `CAST(0.0 AS BOOLEAN)` are FALSE, `CAST(2 AS BOOLEAN)` and `CAST(-1 AS BOOLEAN)` TRUE. A text is trimmed of spaces and in any case TRUE, YES, ON, T, Y, 1 or FALSE, NO, OFF, F, N, 0; anything else is ORA-06502 without a detail. `CAST(NULL AS BOOLEAN)` compiles and is NULL.
  - Between numbers it depends on the declared type (each pair measured, tests/measured/casts.txt and casts-numbers.txt; PLS-00382 is Oracle's answer, not a refusal of the interpreter):

    | From | INTEGER, INT | SMALLINT | DECIMAL, DEC, NUMERIC | NUMBER | PLS_INTEGER and its kin |
    |---|---|---|---|---|---|
    | a text, BINARY_FLOAT, BINARY_DOUBLE | yes | yes | yes | yes | yes |
    | PLS_INTEGER, BINARY_INTEGER, NATURAL, POSITIVE, SIGNTYPE | yes | yes | yes | yes | only to its own type |
    | INTEGER, INT | yes | PLS-00382 | PLS-00382 | PLS-00382 | yes |
    | SMALLINT | PLS-00382 | yes | PLS-00382 | PLS-00382 | yes |
    | DECIMAL, DEC, NUMERIC without a precision | PLS-00382 | PLS-00382 | yes | PLS-00382 | yes |
    | NUMBER, DECIMAL and the like with a precision | PLS-00382 | PLS-00382 | PLS-00382 | PLS-00382 | yes |
    | NUMBER, a numeric host variable | PLS-00382 | PLS-00382 | PLS-00382 | yes | yes |

  - An expression has a type there too: arithmetic, ABS, ROUND, NVL and INSTR of integers are a PLS_INTEGER; a literal such as `5`, the methods of a collection, and a CASE or COALESCE of different integers are a BINARY_INTEGER; LENGTH is a NATURAL, SIGN a SIGNTYPE, ASCII and the functions of DBMS_LOB an INTEGER. Arithmetic with a NUMBER or an INTEGER, MOD and `/` are a NUMBER. SIMPLE_INTEGER is as BINARY_INTEGER.
  - INTEGER, SMALLINT, DECIMAL, DEC and NUMERIC round to a whole number: `CAST('12.5' AS DECIMAL)` is 13. DECIMAL, DEC and NUMERIC without a precision have no digits after the point as variables and parameters either ("the scale (s) defaults to 0", SQL Language Reference 19, ch. 2, "ANSI, DB2, and SQL/DS Data Types"). More than 38 digits are ORA-06502 "number precision too large".
  - Oracle does not always round a text cast to one of these types where the value goes straight into a NUMBER which is a host variable, a parameter, a variable of an outer subprogram, or the value of a function or of a constructor. That depends on PLSQL_OPTIMIZE_LEVEL: at 0 and 1 it is rounded, as the manual says (INTEGER is NUMBER(p,0)); at 2, the default, and at 3 `:1 := CAST('12.5' AS INTEGER)` gives 12.5 in a numeric host variable, and 1e40 is taken. The interpreter does as Oracle at level 2.
    - Not rounded: the CAST alone, and beside a literal which changes nothing (`+ 0`, `- 0`, `* 1`, `/ 1`), into a host variable, as the value of a function and in a constructor.
    - Oracle computes the same CAST once, also of a copy of its variable: `:1 := CAST('12.5' AS INTEGER); :2 := CAST('12.5' AS INTEGER);` gives 12.5 and 13, and a loop gives 13 (levels 2 and 3). Refused, if the value would be rounded: such a CAST in a loop, in a block with GOTO, and beside another one but of another literal.
    - Rounded: beside any other literal (`+ 1` gives 14), in CASE, after a minus, in the functions but those below, and in a variable of the block, an element or a text.
    - Refused, if the value would be rounded or is too long, as Oracle rounds in some cases only: beside a variable, and in NVL, NVL2 and TO_NUMBER; into a parameter or a variable of an outer subprogram (the parameter is 12.5 after the call, but 13 where the subprogram itself looks at it); and for OTHERS (of two fields of a record the first is 12.5, the second 13).
    - Refused too: a CAST in the second argument of NVL whose first is not NULL, in the value of a function, a parameter or an outer variable, if the text is no number of 38 digits or comes from a function of the program. `RETURN NVL(N, CAST('1e40' AS INTEGER))` with N 0 is ORA-06502 at level 2 and 0 at level 3; so is a text which is no number. In a host variable and in a constructor it is 0 at both, in a host variable also with the NVL beside `+ 1` or in another NVL. A function of the program in the CAST is called at each level. Not measured, and refused: the NVL in NVL2 or TO_NUMBER, and in a constructor beside an operator which changes the value or in another NVL.
    - Measured: 2897 blocks at level 2 (tests/measured/casts-targets.txt), and 1151 at the levels 0 to 3 (tests/measured/casts-operators.txt).
  - CLOB takes a text, a CLOB and an NCLOB, BLOB a RAW and a BLOB, VARCHAR2 a CLOB, NVARCHAR2 an NCLOB, and RAW a BLOB. CLOB from a number, and BLOB from a text or a number, are PLS-00382.
  - Refused, as they were not measured: NATURALN and POSITIVEN as the type; ROUND, NVL and the like of a SIMPLE_INTEGER to an integer type. Not done yet: a CAST to NCLOB. Refused also: a text with a number of 1E126 or more, of which Oracle makes an infinite NUMBER; FLOAT, REAL and LONG.
  - Characters: `CAST(123 AS NCHAR)` and `CAST(123 AS CHAR)` are in the database character set (`LENGTHB` 3), where `CAST(123 AS NVARCHAR2)` is in the national character set (`LENGTHB` 6); they are not padded.
  - Dates and timestamps: a DATE to VARCHAR2 is in NLS_DATE_FORMAT (`02-JAN-24`); `CAST(TIMESTAMP '2024-01-02 03:04:05.6' AS DATE)` drops the fraction; a TIMESTAMP to VARCHAR2 is in NLS_TIMESTAMP_FORMAT with nine digits of the fraction (`02-JAN-24 03.04.05.600000000 AM`); a text is read in the default formats. DATE to DATE is allowed; TIMESTAMP to TIMESTAMP is PLS-00382.
  - Intervals and RAW: a text is read as an interval (`'2-3'` as INTERVAL YEAR TO MONTH, `'1 02:03:04'` as INTERVAL DAY TO SECOND); `CAST('123' AS RAW)` is `0123` (LENGTH 4), `CAST('abc' AS RAW)` is `0ABC`, a text which is not hexadecimal is ORA-06502 "hex to raw conversion error", and a RAW to VARCHAR2 is its hexadecimal characters.

<a id="plsql-nls-functions"></a>

## PL/SQL: NLS functions and EXTRACT on Oracle Database Free 23.26

The interpreter follows the SQL Language Reference 23, ch. 7, for NLS_UPPER, NLS_LOWER, NLS_INITCAP, NLSSORT, NLS_CHARSET_NAME, NLS_CHARSET_ID, NLS_CHARSET_DECL_LEN and EXTRACT (datetime), and ch. 3 for the NLS parameters. The session of Oracle AI Database 26ai Free 23.26.4 has NLS_SORT=BINARY, NLS_LANGUAGE=AMERICAN and the database character set AL32UTF8; what the pages leave open was measured on it (2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/nls_functions.toml and extract.toml.

- **NLS_UPPER, NLS_LOWER, NLS_INITCAP.** Each character is mapped to its simple case, one character for one: `NLS_UPPER('aBc é ß 日 ς İ ı µ')` is `ABC É ß 日 Σ İ I Μ` (ß stays ß), `NLS_LOWER('İ ẞ')` is `i ß`, and NLS_INITCAP starts a word after any character which is no letter or digit (`NLS_INITCAP('hello-world foo_bar 1st')` is `Hello-World Foo_Bar 1st`). The NLS_SORT of the second argument does not change the result, also TURKISH (`NLS_UPPER('i ı I İ', 'NLS_SORT=TURKISH')` is `I I I İ`). A number or a DATE is converted to text first; a NULL first argument gives NULL, and a NULL second argument is as none.
- **The nlsparam.** It is `NLS_SORT = sort`, in any case and with spaces around it. The sort is a value of V$NLS_VALID_VALUES without a space, or one with `_CI` or `_AI` after it (BINARY_CI, GENERIC_M_CI). Any other text is ORA-06502 without a detail: `NLS_SORT=X`, `X_CI`, `BINARY_CI_AI`, `CANADIAN FRENCH`, `NLS_SORT=`, `NLS_LANGUAGE=AMERICAN`, and a bare `BINARY_CI`.
- **NLSSORT.** In PL/SQL its RAW goes into a text as its hexadecimal characters. With BINARY (also without nlsparam) it is the bytes of the text in AL32UTF8 and a zero byte: `NLSSORT('abc')` is `61626300`, `NLSSORT('é')` is `C3A900`. BINARY_CI takes the simple lower case of each character first (`NLSSORT('ABC', 'NLS_SORT=BINARY_CI')` is `61626300`, É is `C3A900`, ß stays `C39F00`). NULL and the empty text give NULL. BINARY_AI (which removes accents and makes ß `ss`) and the linguistic sorts (`GENERIC_M` gives `01EA01EF01F4000002020200020202`), whose keys no page tells, are refused.
- **NLS_CHARSET_NAME and NLS_CHARSET_ID.** The 279 character sets of Oracle Free 23.26.4 with ids from 1 to 2002 (US7ASCII 1, WE8ISO8859P1 31, WE8MSWIN1252 178, JA16SJIS 832, ZHS16GBK 852, UTF8 871, AL32UTF8 873, AL16UTF16 2000, AL16UTF16LE 2002), measured with NLS_CHARSET_NAME of each id. An id is rounded half away from zero (873.4 is AL32UTF8, 873.5 is NULL) and a text is converted; an unknown id gives NULL. A name is found in any case but not with spaces (`'utf8'` is 871, `'AL32UTF8 '` NULL).
- **NLS_CHARSET_DECL_LEN.** The bytes divided by two, truncated, for AL16UTF16 (2000), and the bytes for every other character set; both numbers are truncated first (`NLS_CHARSET_DECL_LEN(11.9, 2000)` is 5, `(10, 2000.9)` is 5). An id of no character set (0, 99999, 2001.9) or a negative number is ORA-01760 "illegal argument for function" with ORA-06512 at "SYS.STANDARD", line 264.
- **Not known to PL/SQL.** NLS_CHARSET_MAX_LEN, as NLS_COLLATION_ID and NLS_COLLATION_NAME, is PLS-00201 at its name in a PL/SQL expression.
- **EXTRACT (datetime).** YEAR, MONTH and DAY of a DATE; also HOUR, MINUTE and SECOND of a TIMESTAMP, SECOND with its fraction (`6.123456789`); YEAR and MONTH of an INTERVAL YEAR TO MONTH; DAY, HOUR, MINUTE and SECOND of an INTERVAL DAY TO SECOND. Every field of a negative interval is negative (`EXTRACT(HOUR FROM INTERVAL '-4 5:6:7.89' DAY TO SECOND)` is -5). A NULL variable gives NULL. A field which the value has not is PLS-00656 "field 'HOUR' not available in input argument" at the field, also for the literal NULL, without "Statement ignored"; a number or a text is PLS-00306 "wrong number or types of arguments in call to ' SYS$EXTRACT_FROM'" at EXTRACT. TIMEZONE_HOUR and the other time zone fields are PLS-00656 for a TIMESTAMP without a time zone, which are not done yet.
- **Not done here.** USER, UID and SYS_CONTEXT need the session of the database; DBTIMEZONE, SESSIONTIMEZONE and TZ_OFFSET the time zones, which the interpreter has not; DECODE and DUMP are of SQL only (PLS-00204).

<a id="plsql-binary-float"></a>
## PL/SQL: BINARY_FLOAT and BINARY_DOUBLE on Oracle Database Free 23.26

The interpreter follows LR 23, ch. 3 ("BINARY_FLOAT and BINARY_DOUBLE Data Types", Table 3-1), the SQL Language Reference 23, ch. 2 ("Floating-Point Numbers", "Numeric Precedence"), ch. 6 (floating-point conditions) and ch. 7 (TO_BINARY_FLOAT, TO_BINARY_DOUBLE, NANVL, TO_CHAR). The values are IEEE 754 single and double precision. What the pages leave open was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21); the cases are in crates/cobaltite-plsql/tests/cases/binary_float.toml.

- **Text form.** A value as a VARCHAR2 (assignment, `||`, TO_CHAR without a format, a text bind) has 9 significant digits (BINARY_FLOAT) or 17 (BINARY_DOUBLE), without zeros at the end but one after the point, and an exponent of a sign and three digits: `1.5f` is `1.5E+000`, `0.1d` `1.0000000000000001E-001`, `0.1f` `1.00000001E-001`, `2d` `2.0E+000`. Zero of either sign is `0`; NaN is `Nan`, the infinities `Inf` and `-Inf`. A text form longer than its VARCHAR2 is ORA-06502.
- **Literals and types.** `1.5f` and `2d` (also F and D); one beyond the range of its type or too small to be other than zero is PLS-00569 (`1e39f`, `1e-46f`, `1e309d`). A size (`BINARY_DOUBLE(10)`) is PLS-00566. SIMPLE_FLOAT and SIMPLE_DOUBLE are NOT NULL (PLS-00218 without a value).
- **Constants.** The twelve of Table 3-1: `BINARY_FLOAT_MAX_NORMAL` is `3.40282347E+038`, `BINARY_FLOAT_MAX_SUBNORMAL` `1.17549421E-038`, `BINARY_DOUBLE_MAX_SUBNORMAL` `2.2250738585072009E-308`, `BINARY_DOUBLE_MIN_SUBNORMAL` `4.9406564584124654E-324`.
- **Arithmetic.** IEEE arithmetic without an error: `1d/0` is `Inf`, `0d/0` `Nan`, `1e308d*10` `Inf`. The result is BINARY_DOUBLE if an operand is one, else BINARY_FLOAT (`1.5f + 1`), and `**` is BINARY_DOUBLE. MOD keeps the sign of the dividend, and `MOD(7d, 0)` is 7.
- **The sign of a zero.** It shows in a division: `1 / z` is -Inf of a -0. Measured with `z` as `m * a`, of -5d and 0d:
  - A -0 comes from `+`, `-` and `*` as IEEE 754 has it, also from an underflow (`-1e-300d * 1e-300d`), from `CEIL(-0.5d)` and `ROUND(-0.2d)`, and from a number too small for a BINARY_FLOAT (`TO_BINARY_FLOAT(-1e-300d)`).
  - A 0 without a sign comes from `/`, MOD, REMAINDER, unary minus (so `-0d` is 0), `TRUNC(-0.5d)`, `ROUND(z)`, ABS, SQRT, the functions EXP to TANH, and a text (`TO_BINARY_DOUBLE('-0')`, `TO_BINARY_FLOAT('-1e-60')`).
  - CEIL, FLOOR, TRUNC, unary plus, TO_BINARY_DOUBLE, TO_BINARY_FLOAT, NANVL, NVL, COALESCE, NULLIF, CAST, variables, fields, parameters and results of functions keep the sign.
  - `ATAN2(z, -1d)` and `ATAN2(z, z)` are -pi, `ATAN2(0d, z)` is pi. `POWER(z, -1)` and `POWER(z, -3)` are -Inf.
  - GREATEST and LEAST of a 0 and a -0 give 0. With PLSQL_OPTIMIZE_LEVEL=0 they give the -0 if it is the second argument; the interpreter does as the default, level 2.
  - A variable whose initial value the compiler computes has a 0 without a sign (`x BINARY_DOUBLE := -5d * 0d`), at PLSQL_OPTIMIZE_LEVEL 2 and 0:
    - It computes numeric literals, operators, CEIL, FLOOR, ROUND, TRUNC, NVL, TO_BINARY_DOUBLE and TO_BINARY_FLOAT of them, and constants whose own value it computes (`k CONSTANT BINARY_DOUBLE := 0d`, also a NUMBER or a PLS_INTEGER).
    - Left to the run, so that the sign is kept: a constant with the value of a variable, a function of the block or a text, and NANVL, GREATEST, LEAST, COALESCE, NULLIF, CAST and CASE.
    - The same value assigned in the block, the initial value of a field of a record and the default of a parameter keep the sign too.
- **Comparisons.** In the higher type of the two: `0.1f = 0.1` and `0.1d = 0.1` are TRUE, `0.1f = 0.1d` FALSE. NaN is above every value and equal to itself, and -0 equals 0.
- **IS NAN and IS INFINITE.** A NUMBER is neither (`1 IS NAN` is FALSE). A text is converted to a NUMBER (`'NaN' IS NAN` is ORA-06502 "character to number conversion error"). A DATE is PLS-00306 "wrong number or types of arguments in call to 'IS NAN'".
- **To NUMBER and PLS_INTEGER.** A NUMBER gets the decimal of the 17 or 9 digits (`0.1d` is .10000000000000001, `0.1f` .100000001), and zero below 1.0E-130 (`1e-300d`). A PLS_INTEGER gets the even integer of a half (`2.5d` is 2, `3.5d` 4). Beyond PLS_INTEGER before the rounding is ORA-01426 (`2147483647.4d`). NaN is ORA-06502.
- **From NUMBER and text.** The nearest value, an infinity beyond the range and zero below it (`BINARY_FLOAT := 1e39` is `Inf`, `:= 1e-46` 0). A NUMBER goes to BINARY_FLOAT through its BINARY_DOUBLE (`1.0000000596046447753906251` is 1.0). A text may have blanks around it, and `NaN`, `INF` and `INFINITY` in any case, with a sign before the infinities. Any other text is ORA-06502 without a detail (`'1,5'`, `'  '`).
- **Functions.** TO_BINARY_FLOAT and TO_BINARY_DOUBLE take a number, a text (with a format, read as TO_NUMBER reads it) and a BOOLEAN (1 or 0); a DATE is PLS-00306. NANVL gives the second argument when the first is NaN, in the higher type of the two (`NANVL(1, NULL)` is 1, `NANVL(BINARY_FLOAT_NAN, '1')` `1.0E+000`, a text which is no number ORA-06502). TO_CHAR with a format formats the NUMBER of the value; NaN and the infinities are `#` over the width of the format plus one, and 64 of them for TM9. TO_NUMBER is the NUMBER of the value.
- **Math.** ABS, CEIL, FLOOR, ROUND, TRUNC and SQRT have the type of their argument (SQL Language Reference 19, ch. 7).
  - `SQRT(2d)` is `1.4142135623730951E+000`. SQRT below 0 is NaN, and of -0 it is 0, as is TRUNC of a value between -1 and 0.
  - ROUND gives a half to the even integer, although its page has FLOOR(n + 0.5): `ROUND(2.5d)` is `2.0E+000` and `ROUND(3.5f)` `4.0E+000`.
  - CEIL, FLOOR, ROUND and TRUNC of NaN and of an infinity give it back. SIGN is -1 below 0, and 1 for 0, -0 and NaN.
  - ROUND and TRUNC with a number of digits give a NUMBER of the exact binary value: `ROUND(2.55d, 1)` is 2.5, where that of the NUMBER 2.55 is 2.6; `TRUNC(2.55d, 2)` is 2.54. NaN is ORA-06502, and an infinity or a value beyond the range of NUMBER is refused as below.
  - EXP, LN, LOG, POWER, ATAN2, SIN, COS, TAN, ASIN, ACOS, ATAN, SINH, COSH and TANH of either type give BINARY_DOUBLE ("If the argument is BINARY_FLOAT, then the function returns BINARY_DOUBLE", SQL Language Reference 19, ch. 7, EXP, LN, SIN and the like; POWER, LOG and ATAN2: "If any argument is BINARY_FLOAT or BINARY_DOUBLE"). Their special values are those of IEEE: `EXP(Inf)` is Inf and `EXP(-Inf)` 0, `LN(0)` -Inf and `LN(-1)` NaN, `ASIN(2)` and `ACOS(2)` NaN, `ATAN(±Inf)` ±pi/2, `SINH(±Inf)` ±Inf, `TANH(±Inf)` ±1, `POWER(0, -1)` Inf, `POWER(NaN, 0)` 1 (but `POWER(1, ±Inf)` and `POWER(-1, ±Inf)` are NaN, and `POWER(-Inf, Inf)` is -Inf, where IEEE 754 has 1, 1 and Inf), `LOG(0, 2)` +0. A result of 0 has no sign (measured: `1 / SINH(z)` of a -0 is Inf), but ATAN2 and POWER look at that of an argument, as below.
  - The last digit of these functions, measured on Oracle Database Free 23.26.4 with 3000 arguments for each of the 14 functions (42000 values):

    | Library | Values with another last digit than Oracle's |
    | --- | --- |
    | C library of Linux (glibc 2.39) | 40 |
    | C library of Windows | not counted; `SINH(2d)` is `3.6268604078470186E+000`, Oracle's `3.626860407847019E+000` |
    | crate `libm` 0.2.16 | 2820, up to 3 units in the last place |
    | crate `pxfm` 0.1.30, rounded correctly | 0 to 8 for each function; SINH, COSH and TANH 1228 |
    | in use: `pxfm`, with SINH, COSH and TANH by the formulas of fdlibm from EXP of `pxfm` and EXPM1 of `libm` | 11: EXP 8 (`EXP(-0.6d)` is `5.488116360940265E-001` in Oracle, `5.4881163609402639E-001` here), SIN 2, COSH 1, by one unit in the last place |

    They are computed without the C library of the system. The 42000 values are the same, bit for bit, with fused multiply-add found at run time, compiled in, and without it (x86-64; ARM was not measured).
  - REMAINDER has the higher type of its two arguments, NaN where the divisor is 0 or the dividend an infinity: `REMAINDER(5.5d, 2.1d)` is `-8.0000000000000027E-001`, `REMAINDER(7f, 2)` `-1.0E+000`, `REMAINDER(5d, 0)` and `REMAINDER(Inf, 2)` NaN, `REMAINDER(5d, Inf)` `5.0E+000`. A remainder of 0 is +0, although its page gives it the sign of n2 (measured: `1 / REMAINDER(-4d, 2)` is Inf). GREATEST and LEAST with a numeric first argument take the argument with the highest numeric precedence and give that type, with NaN highest: `GREATEST(1, 2d)` `2.0E+000`, `GREATEST(0.1f, 0.1d)` `1.0000000149011612E-001`, `LEAST(1d, NaN)` `1.0E+000`; with a text first they give text (`GREATEST('1', 2d)` `2.0E+000`). NULLIF gives its first argument back when they differ: `NULLIF(0.1f, 0.1d)` `1.00000001E-001`.
  - BITAND of two binary numbers is a number (`BITAND(5d, 3d)` is 1); one which is no whole number of 32 bits is refused as not measured. With a PLS_INTEGER it is PLS-00307.
  - The character functions take a binary number as its text (`LTRIM(1.5d)` is `1.5E+000`). As a position or a number of characters it is refused.
- **Dates.** A DATE plus a BINARY_DOUBLE adds its days (`+ 0.1d` is 02:24:00). NaN is ORA-06502, an infinity ORA-01841.
- **Static SQL.** A variable of either type goes to the statement as its text form inside TO_BINARY_FLOAT or TO_BINARY_DOUBLE, so it is of its type there (`SELECT bd + 1 INTO v FROM DUAL` with `bd := 0.1d` is `1.1000000000000001E+000`). A column of either type comes as its text form, which gives the value back exactly. SELECT INTO a NUMBER of a NaN is ORA-03087 "unable to convert BINARY_FLOAT or BINARY_DOUBLE NaN (Not a Number) value to NUMBER", of an infinity ORA-01426. DBMS_SQL describes BINARY_FLOAT as type 100 (4 bytes) and BINARY_DOUBLE as 101 (8 bytes).
- **Refused.**
  - An infinity or a value of 1.0E+126 or more into a NUMBER: Oracle gives no error but a NUMBER which it shows as `~` (`NUMBER := BINARY_DOUBLE_INFINITY`, `:= 1e300d`, `TO_NUMBER(BINARY_DOUBLE_INFINITY)`, `ROUND(BINARY_DOUBLE_INFINITY, 1)`). So TO_CHAR with a format of such a value is refused too, although Oracle formats it (`TO_CHAR(1e300d, '9.9EEEE')`).
  - CAST of either type to a text or a BOOLEAN. To and from the numbers it goes.
  - TO_NUMBER of either type with a format; a TME format in TO_NUMBER.
  - BULK COLLECT of their columns, and their texts `Nan`, `Inf` and `-Inf` into a NUMBER other than by SELECT INTO, whose error depends on the type of the column.
  - Either type in USING of dynamic SQL.

<a id="plsql-math-functions"></a>

## PL/SQL: the numeric and math functions on Oracle Database Free 23.26

The interpreter follows SQL Language Reference 23, ch. 7, "Single-Row Functions", and its "Numeric Functions": ABS, CEIL, FLOOR, MOD, REMAINDER, POWER, ROUND, SIGN, TRUNC, SQRT, EXP, LN, LOG, GREATEST, LEAST, SIN, COS, TAN, ASIN, ACOS, ATAN, ATAN2, SINH, COSH and TANH (and LR 23, ch. 2, "SQL Functions in PL/SQL Expressions"). What the pages leave open was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/arithmetic_functions.toml, functions.toml, number.toml and sql_functions_more.toml.

- **Accuracy.** The manual gives 38 decimal digits for most numeric functions, 36 for the transcendental functions (COS, COSH, EXP, LN, LOG, SIN, SINH, SQRT, TAN and TANH) and 30 for ACOS, ASIN, ATAN and ATAN2. Oracle Free 23.26.4 returns 40-digit NUMBERs whose last digits are its own noise (measured: `EXP(2)` ends `...78132` where its value is `...781318`, `SIN(1)` ends `...9996233` where its value is `...9996226`); the interpreter computes with 220 decimal digits and rounds half away from zero to NUMBER (`EXP(2)` is `...781318`, `SIN(1)` is `...9996226`). The cases round to 30 decimal places where those digits differ, or use values whose 40 digits agree (`SQRT(2)`, `SQRT(3)`, `EXP(1)`, pi).
- **NULL and conversion.** A NULL argument gives NULL in every function, also GREATEST and LEAST. A text argument is converted to NUMBER (`SQRT('4')` is 2, `LOG('10', '100')` is 2); a text which is no number is ORA-06502 "character to number conversion error" at the line of the call; a DATE argument to a numeric function is PLS-00306 at the name of the function (`SQRT(DATE '2020-01-01')`), and a BOOLEAN too.
- **Domain errors in PL/SQL.** In a PL/SQL expression Oracle raises ORA-06502, not the ORA-01428 of SQL: SQRT of a negative number, LN of zero or a negative number, LOG with a base of 1, 0 or below, or a value of 0 or below, POWER of 0 to a negative fraction and of a negative number to a fraction, REMAINDER with a divisor of zero (without a detail), and ASIN or ACOS outside -1 to 1 and ATAN2(0, 0). ASIN, ACOS and ATAN2 raise ORA-06502 with ORA-06512 at "SYS.STANDARD" line 309, 303 and 315; the others have no package line. Uncaught, each has ORA-06512 at the line of the call and the Help line.
- **POWER and `**` with a fractional exponent.** Oracle computes a fractional exponent by exp(e * ln(n)) without rounding to the nearest digit: `POWER(4, 0.5)` is 1.999...99 and `POWER(9, 0.5)` is 3.000...01 there, and `2**0.5` ends ...7855 where the square root of 2 ends ...7857. The interpreter computes exp and ln with 220 digits and rounds to NUMBER (2, 3, ...7857), within the accuracy of the manual; cases round to 30 decimal places. `POWER(0, 0.5)` is 0; `POWER(10, 127)` and `POWER(2, 1000)` are ORA-06502 in PL/SQL (SQL gives ORA-01426 for POWER(10,127)).
- **REMAINDER.** n - m*N, with N the nearest integer to n/m, a half to the even one: measured `REMAINDER(5, 2)` is 1, `REMAINDER(7, 2)` is -1, `REMAINDER(-5, 2)` is -1, `REMAINDER(5, -2)` is 1. A divisor of zero is ORA-06502 without a detail.
- **Overflow, and large arguments of SIN and COS.** The manual says a result of 1.0 x 10^126 or more is an error (ORA-01426); Oracle Free's PL/SQL returns a corrupted NUMBER there without raising (measured: `EXP(300)` and `TANH(1e100)` compare greater than 1e125 and print `~`), and the interpreter gives ORA-01426 per the manual; the `EXP(300)` case has `oracle = false`. Oracle reduces an angle of 1e20 with too few digits (SIN(1e20) is `-0.6452512852657808442748...` there, against the true `-0.6452512852657808442058...`), and gives sin(1) for SIN(1e40); the interpreter reduces with 220 digits of pi, and the SIN(1e20) and SIN(1e40) cases have `oracle = false`. LN loses relative precision close to 1 too (measured: LN(1 - 1e-38) is -1.5267...e-38 there, against -1e-38), and its case has `oracle = false`.
- **ROUND, TRUNC and the functions already tested.** ROUND and TRUNC of a number follow the cases of functions.toml; ROUND and TRUNC of a date remain as in the date functions section. GREATEST and LEAST take the type of their first argument: measured `LEAST('10', 9)` is `'10'` as text, where `LEAST(2, '10')` is 2 as a number.

<a id="plsql-date-functions"></a>

## PL/SQL: functions of dates on Oracle Database Free 23.26

The interpreter follows chapter 7 of the SQL Language Reference 23 for ADD_MONTHS, LAST_DAY, MONTHS_BETWEEN, NEXT_DAY and the ROUND and TRUNC date functions (Table 7-19, "ROUND and TRUNC Date Functions"). What the pages leave open was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-20 and 2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/date_functions.toml.

- **Arguments and results.**
  - A date argument is a DATE, a TIMESTAMP or a text which the default format reads; a number is a NUMBER or a text (measured: `ADD_MONTHS(1, 1)`, `ADD_MONTHS(DATE '2020-01-01', DATE '2020-01-01')`, `ADD_MONTHS(DATE '2020-01-01', INTERVAL '1' DAY)`, `LAST_DAY(1)`, `MONTHS_BETWEEN(DATE '2020-01-01', 1)` and `NEXT_DAY(1, 'MON')` are PLS-00306 at the name of the function, with "Statement ignored"), and the other arguments are not BOOLEAN. A DATE given as the day of NEXT_DAY or as the format of ROUND compiles and is converted to text where it runs: `NEXT_DAY(DATE '2020-01-01', DATE '2020-01-01')` is ORA-01846, and `ROUND(date, date)` ORA-01821 (refused below with the other formats).
  - ADD_MONTHS, LAST_DAY, NEXT_DAY and ROUND and TRUNC of a TIMESTAMP give a DATE: the fraction of their second is dropped (`ADD_MONTHS(TIMESTAMP '2020-01-31 01:02:03.5', 1)` is 2020-02-29 01:02:03), and ROUND and TRUNC do not count it (`ROUND(TIMESTAMP '2020-01-01 11:59:59.6', 'DD')` is 2020-01-01 00:00:00, and with 'MI' that minute).
  - A NULL argument gives NULL; a NULL or empty format of ROUND and TRUNC is ORA-01899 (below).
- **ADD_MONTHS.** The number of months is truncated toward zero (1.9 is 1, -1.9 is -1). A date on the last day of its month, or a day which the month has not, gives the last day of the month (`ADD_MONTHS(DATE '2020-01-31', 1)` is 2020-02-29, `ADD_MONTHS(DATE '2020-02-29', 1)` is 2020-03-31, `ADD_MONTHS(DATE '2020-04-30', -2)` is 2020-02-29); another day keeps its number (`ADD_MONTHS(DATE '2020-02-28', 1)` is 2020-03-28). The time is kept, and `ADD_MONTHS(DATE '1582-10-15', -1)` is 1582-09-15.
- **LAST_DAY** gives the last day of the month, with the time; `LAST_DAY(DATE '1582-10-01')` is 1582-10-31.
- **MONTHS_BETWEEN.** Whole months if the days of the two dates are the same or both are the last day of their month (`2020-03-15` and `2020-01-15` are 2; `2020-03-31` and `2020-02-29` are 1); otherwise the whole months and the rest of the days counted in months of 31 days, with the times (`2020-03-15` and `2020-02-01` are 1.4516129032258064516129032258064516129; 2020-03-15 12:00:00 and 2020-01-15 are 2). The number has the digits of Oracle, and its sign is that of the first date less the second.
- **NEXT_DAY.** The first day after the date which has that day of the week; the same day is a week later (2020-01-31, a Friday, with 'fri' is 2020-02-07). The name is that of NLS_DATE_LANGUAGE AMERICAN, the default; its first three letters are enough, in any case, and what follows them is not read: 'fri', 'Friday ', 'FRIDAYX', 'FRIX' and 'THURSDAYS' are taken, and a CHAR value with trailing spaces too. Two letters or a number are ORA-01846. The time is kept.
- **ROUND and TRUNC of a date.** The format is read in any case; without one it is DD. The formats are those of Table 7-19 of the SQL Language Reference 23: CC and SCC; SYYYY, YYYY, YEAR, SYEAR, YYY, YY and Y; IYYY, IYY, IY and I; Q; MONTH, MON, MM and RM; WW; IW; W; DDD, DD and J; DAY, DY and D; HH, HH12 and HH24; MI. NULL or '' is ORA-01899 (bad precision specifier), and a format with a space after it is ORA-01898 (too many precision specifiers in date format model), as a CHAR(4) 'MM' has a space. Other texts are refused, as the pages do not tell what Oracle does with them: measured, ' MM' is ORA-01899, 'XX' (and a DATE as the format) ORA-01821, and 'MMDD' ORA-01898.
  - ROUND rounds up at the half: noon for DD, half an hour for HH, half a minute for MI; on the 16th of a month for MM; for Q, on the 16th of its second month and from the first day of its third month; on 1 July for a year; and in the 51st year of a century, whose first year is 1 (2051-01-01 is 2101-01-01, and 2050-12-31 is 2001-01-01).
  - The weeks round up after three and a half days, counted with the time (2021-01-07 12:00:00 to IW is 2021-01-11, 11:59:59 is 2021-01-04; 2021-08-18 12:00:00 to D is 2021-08-22). WW counts from 1 January, IW from Monday, W from the first day of the month, and DAY, DY and D from Sunday (NLS_TERRITORY AMERICAN, the default). TRUNC goes to the first day of the unit.
  - For IYYY, IYY, IY and I, ROUND goes from July of the year to the ISO year of the next year, else to the ISO year of the date (`ROUND(DATE '2021-01-01', 'IYYY')` is 2019-12-30, `ROUND(DATE '2020-12-31', 'IYYY')` is 2021-01-04, `ROUND(DATE '2027-01-02', 'IYYY')` is 2025-12-29, `ROUND(DATE '2015-06-30', 'IY')` is 2014-12-29).
  - Dates before 1583 (Julian calendar) and results after 9999 or before the year 1 are refused: measured, `TRUNC(DATE '0001-01-01', 'IW')` is 0001-12-27, and `ADD_MONTHS(DATE '9999-12-01', 1)` and `ROUND(DATE '9999-12-31', 'YYYY')` give a date which Oracle shows as ORA-01801 in TO_CHAR and with no error before.
  - ROUND of a date in a week cut short by the end of the year (WW) or of the month (W) is refused, because Oracle Database Free 23.26 gives it otherwise from call to call: measured in one block, `ROUND(DATE '2020-12-31', 'WW')` was 2020-12-30 and 2021-01-01, and `ROUND(TO_DATE('2021-01-31 23:00:00', 'YYYY-MM-DD HH24:MI:SS'), 'W')` was 2021-01-29 and 2021-02-01. TRUNC, and ROUND in a whole week, are the same each time.

<a id="plsql-subprograms"></a>

## PL/SQL: local subprograms on Oracle Database Free 23.26

The interpreter follows chapter 8 of the PL/SQL Language Reference 23 (Subprograms, Subprogram Declaration, Forward Declaration, Subprogram Parameters, Overloading Subprogram Names, RETURN Statement) for PROCEDURE and FUNCTION in the declare section of a block. What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/subprograms.toml.

- **The declare section.** Items (variables, types, exceptions and pragmas) come before the subprograms; a variable, a type or an exception after a subprogram is PLS-00103, expecting "begin function pragma procedure" (measured).
- **Parameters.**
  - An IN parameter which is a variable of the caller is that variable: a procedure which changes an outer variable is seen through its IN parameter (`v := 5` in `q(y IN NUMBER)` makes `y` 5). OUT and IN OUT are copies: the changes of an IN OUT parameter are seen in the caller after the return and not during the call; an OUT parameter is NULL at first and may be read.
  - An argument of an OUT or IN OUT parameter must be a variable which is not constant: a literal, an expression, a constant or an IN parameter is PLS-00363 at the argument, with the text Oracle shows ('1', '+(1, 2)', 'C', 'Y'). A variable in parentheses is an expression too.
  - The text of PLS-00363, by form (each in `crates/cobaltite-plsql/tests/cases/out_arguments.toml`, the same in AL32UTF8 and JA16SJIS):
    - Operators and functions: `-N` is '-(N)', `N <> 1` is '!=(N, 1)', `NOT B` is 'NOT(B)', `F(1)` is 'F(1)', a function `G` without arguments is 'G()', `T.COUNT` is 'COUNT(T)', `N IS NULL` is 'IS NULL(N)', `V NOT LIKE 'a%'` is 'NOT_LIKE(V, a%)'. Parentheses are shown: `(N)` is '(N)'.
    - '<expression>' for AND, OR, BETWEEN, IN, COALESCE and NULLIF; 'CASE expression' for CASE; the name of the type for CAST; ' NULL', with a blank, for NULL, and '<null>' for `''`.
    - Literals and datetimes: 'SYS_LITERALTODATE(2020-01-02)', 'SYS_LITERALTOTIMESTAMP(...)', 'SYS_LITERALTOTZTIMESTAMP(...)', 'SYS_LITERALTODSINTERVAL(1, DAY)', 'SYS_LITERALTOYMINTERVAL(1-2, YEAR TO MONTH)', 'SYS_AT_TIME_ZONE(TS, SYS_LOCAL)', ' SYS$EXTRACT_FROM(D, YEAR)'.
    - Attributes: '%ROWCOUNT' for `SQL%ROWCOUNT`, 'C%FOUND' for `C%FOUND`, '%BULK_ROWCOUNT', 'COUNT(%BULK_EXCEPTIONS)', '%BULK_EXCEPTIONS.ERROR_CODE'.
    - It is where the argument begins, but at the operator of a comparison and at the last name of a method or function without parentheses.
  - OUT and IN OUT may not have default expressions: PLS-00230 at the parameter, with no Statement ignored.
  - A wrong number or type of arguments is PLS-00306 at the call; a parameter given twice (by name, or by position and by name) PLS-00703 at the call; a positional argument after a named one PLS-00312 at the argument; a named argument which is no parameter PLS-00306. A function called as a statement is PLS-00221 at the call, and a procedure used as a value PLS-00222 at its name. A function without parameters, or whose parameters all have defaults, is its value without parentheses; one with a required parameter without parentheses is PLS-00306 (measured).
  - A default expression is evaluated where the call gives no argument.
- **Return.** `RETURN;` in a function is PLS-00503 at RETURN and has no Statement ignored; `RETURN` with a value in a procedure or in the anonymous block is PLS-00372 at RETURN with Statement ignored; `RETURN;` in the anonymous block ends it (measured). A value of another type is PLS-00382 at the value (measured: RETURN TRUE in a function returning NUMBER); a value which does not convert is ORA-06502 at the RETURN line, "character to number conversion error" (measured: RETURN 'abc').
- **Names and declarations.**
  - A forward declaration is paired with its body by its signature; one without a body is PLS-00328 at its name, with no Statement ignored. A second declaration of a name in the same block is PLS-00305 at the second declaration, with "PL/SQL: Item ignored" and the line of the first.
  - A subprogram declared later in the same declare section is not seen from an earlier one: a call of it is PLS-00313 ("'Q' not declared in this scope"); a call of a name declared nowhere is PLS-00201 ("identifier 'Q' must be declared"), in the anonymous block or in a procedure.
  - The name after END must be that of the subprogram: PLS-00113 at it ("END identifier 'Q' must match 'P' at line 2, column 13").
  - Overloads: see the next section but one, "PL/SQL: overloaded subprograms on Oracle Database Free 23.26".
- **Errors.**
  - An error of a subprogram which no handler takes adds the ORA-06512 line of each call: the raise, the call in the caller, and so on (measured: lines 4, 8 and 11). `RAISE;` in a handler of a subprogram puts its own line before the others, as in a block.
  - A function which ends without RETURN is ORA-06503, "PL/SQL: function returned without value", with the line of its last statement and then the line of the call (measured).
- **Not done yet, and refused:** NOCOPY parameters, OUT or IN OUT arguments which are a part of a record or a collection, and the forms of a subprogram declaration other than IS or AS with a body (DETERMINISTIC, LANGUAGE, EXTERNAL and the others).

<a id="plsql-stored"></a>

## PL/SQL: stored subprograms and packages on Oracle Database Free 23.26

The interpreter follows chapter 15 of the PL/SQL Language Reference 23 ("CREATE PROCEDURE Statement", "CREATE FUNCTION Statement", "CREATE PACKAGE Statement", "CREATE PACKAGE BODY Statement"), chapter 8 for their subprograms and chapter 7 ("Static SQL") for the statements of SQL of their bodies for the stored PROCEDUREs, FUNCTIONs and PACKAGEs which Pro*COBOL embeds (Pro*COBOL Programmer's Guide 23, 6-16, "Creating Stored Subprograms"), keeping them in the session of the connection which created them. What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21). The tests are tests/sessions.rs of crates/cobaltite-plsql and the Pro*COBOL programs apps/cobaltite-cli/tests/oracle/stored.cbl and storedsql.cbl, which run on Oracle Database, with the answers, and with the interpreter beside it, and agree byte for byte.

- **What is kept.** CREATE [OR REPLACE] [EDITIONABLE | NONEDITIONABLE] PROCEDURE, FUNCTION, PACKAGE and PACKAGE BODY go to the interpreter of `plsql = "interpreter"`, with or without connect; DROP PROCEDURE, FUNCTION and PACKAGE [BODY] take them away, and CALL of SQL runs a stored procedure or function (the target of CALL ... INTO gets the value of a function).
- **Errors.**
  - CREATE without OR REPLACE of a name which is there is ORA-00955, "name is already used by an existing object".
  - DROP of one which is not there is ORA-04043, "Object NAME does not exist." (with its period). DROP PACKAGE BODY of a package without a body is the same.
  - CALL of a subprogram which is not there is ORA-06576, "not a valid function or procedure name".
  - A CREATE PACKAGE BODY without its spec is refused: Oracle compiles it with errors (PLS-00304 and PLS-00201) and keeps an invalid body.
- **Packages.**
  - The variables declared in the spec are its variables of the session, which the blocks see as `package.name` and which keep their values from block to block; the subprograms of the body see them by their names, and the types, exceptions and subprograms of the package.
  - CREATE PACKAGE BODY compiles every subprogram of the body against the declarations of the spec and the body together; a subprogram of the spec without a body is PLS-00328 as a forward declaration.
- **Statements of SQL.** A stored subprogram and a package body run the static SQL of a block (SELECT INTO, INSERT, UPDATE, DELETE, MERGE, COMMIT, ROLLBACK, SAVEPOINT) through the same path: with a connection the database parses and executes it, without one the answers of the description of the input do. The CREATE resolves each statement once, in the scope of the text of its CREATE, and each call runs that resolution. The names of PL/SQL in a statement (parameters, local variables, package variables of the package body) are its bind variables, by their names in the `with` of an answer as well; the targets of SELECT INTO may be package variables, and a package member's SQL reads and writes them. A package's types, exceptions and variables are those of the scope of its subprograms, in their PL/SQL, their handlers and their SQL. A VARCHAR2 or CHAR of a declaration or parameter without a length is taken: 32767 bytes and 1 (measured: DECLARE X VARCHAR2; and a parameter P_NAME IN VARCHAR2 compile on Oracle Database Free 23.26.4).
- **Not done yet, and refused:** NOCOPY parameters, AUTHID and the other clauses of CREATE besides OR REPLACE and EDITIONABLE, a package body without its spec, the packages and types of a schema other than the block's session, and of the static SQL what a block refuses (columns and variables of types other than those it takes, and BULK COLLECT of RETURNING INTO).

<a id="plsql-overloads"></a>

## PL/SQL: overloaded subprograms on Oracle Database Free 23.26

The interpreter follows chapter 8 of the PL/SQL Language Reference 23 ("Overloading Subprogram Names", "Overload Errors"), chapter 9 ("Static Subprogram References") and chapter 15 ("CREATE PACKAGE Statement", "CREATE PACKAGE BODY Statement") for several PROCEDUREs and FUNCTIONs of one name in a block, in a package specification and body, and among the stored subprograms of a session. What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21). The cases are crates/cobaltite-plsql/tests/cases/overloads.toml, run on Oracle as well; tests/sessions.rs and the Pro*COBOL program apps/cobaltite-cli/tests/oracle/overload.cbl check the packages and stored ones, the latter against Oracle Database and with the interpreter beside it.

- **What is an overload, and what is a duplicate.**
  - Two declarations of a name are different overloads when their parameter lists differ in the number of parameters or their types or modes, or when a FUNCTION and a PROCEDURE have the same list, or when two FUNCTIONs differ only in their return type. All these compile (measured).
  - Two declarations of the same kind, return type, parameter types and modes are a duplicate: PLS-00305 at the second, "previous use of 'P' (at line N) conflicts with this use". In a block or a package body it is followed by "PL/SQL: Item ignored"; in a package specification it ends the compilation ("PL/SQL: Compilation unit analysis terminated", at line 0, column 0).
  - Overloads which differ only in a mode (IN, OUT, IN OUT) or only in the return type compile, but every call of them is ambiguous: PLS-00307 (measured for IN vs OUT and OUT vs IN OUT with a variable and a literal, and for functions returning NUMBER and VARCHAR2).
- **How a call chooses.**
  - Only PROCEDUREs are considered in a statement and only FUNCTIONs in an expression; where both have the same parameter list, `P(1);` runs the procedure and `x := P(1);` the function (measured).
  - Each overload must take the arguments by position or by name (`name => value`) with defaults for those left out. A candidate using a default competes with one which does not: `P(X NUMBER)` and `P(X NUMBER, Y NUMBER := 2)` both match `P(1)`, which is PLS-00307.
  - The choice follows the manual for the numeric types and the measurements for the rest.
    - The manual (PL/SQL Language Reference 19, ch. 8): overloads differ by the "data type family" of the parameters ("Overloaded Subprograms"); numeric parameters match "in this order: PLS_INTEGER (or BINARY_INTEGER, an identical data type), NUMBER, BINARY_FLOAT, BINARY_DOUBLE" ("Formal Parameters that Differ Only in Numeric Data Type"); "If there is more than one match, then compile-time error PLS-00307 occurs" ("Subprogram Overload Errors").
    - Measured: one parameter of each of nineteen types, two overloads of each pair of them, three and four overloads of the numeric types and of nine types; two parameters of six types and of the four numeric types; three overloads with two parameters (crates/cobaltite-plsql/tests/measured, test tests/overloads.rs).
    - The families: the numbers (PLS_INTEGER, NUMBER, BINARY_FLOAT, BINARY_DOUBLE); the texts, NVARCHAR2 too, with RAW and ROWID; CLOB with NCLOB; DATE, TIMESTAMP, TIMESTAMP WITH TIME ZONE, TIMESTAMP WITH LOCAL TIME ZONE, INTERVAL DAY TO SECOND, INTERVAL YEAR TO MONTH, BLOB and BOOLEAN each alone.
    - An overload which converts no argument to another family goes before one which does. So a text chooses RAW, not NUMBER.
    - Where the overloads which are left differ in a parameter by more than the numeric type, the call is PLS-00307 "too many declarations of 'P' match this call" at the call, with "PL/SQL: Statement ignored". So is a RAW or a text with overloads of RAW and VARCHAR2.
    - Else the numbers choose. A number takes its own type, else the nearest after it in the order above, else the nearest before it. A text is taken as a NUMBER, and a literal `1f` or `1d` is a BINARY_FLOAT or a BINARY_DOUBLE.
    - With several numeric parameters, the overloads in which the fewest arguments go to a type before their own are left, and of these the one is chosen which fits each argument at least as well as every other. Where none does, or two are the same, it is PLS-00307.
    - Three or more overloads follow the same rule.
    - What converts to another family: a number, a datetime, an interval and a CLOB to a text and back; a datetime to another; a RAW to a BLOB and back. Nothing else does, RAW and ROWID into one another neither: PLS-00306 "wrong number or types of arguments in call to 'P'".
    - Types outside these nineteen were not measured: a record or a collection goes only to a parameter of its own type, a cursor variable only to one of a cursor variable.
  - Examples, measured:
    - `NUMBER` and `VARCHAR2`: `1` chooses NUMBER, `'a'` chooses VARCHAR2, a DATE chooses VARCHAR2, NULL is PLS-00307.
    - `PLS_INTEGER` (and `BINARY_INTEGER`) and `NUMBER`: `1` chooses PLS_INTEGER, `1.5` chooses NUMBER, `'1'` chooses NUMBER; PLS_INTEGER and INTEGER with `1` choose PLS_INTEGER.
    - `INTEGER` and `NUMBER` are one type for overloads: `1`, `1.5`, a NUMBER variable and an INTEGER variable are all PLS-00307 (measured).
    - `CHAR` and `VARCHAR2` are one type: a CHAR or VARCHAR2 variable, a literal, a number or NULL is PLS-00307 with overloads of both.
    - `DATE` and `TIMESTAMP`: a DATE literal chooses DATE, a TIMESTAMP literal TIMESTAMP, and a text `'2020-01-01'` is PLS-00307; with NUMBER and DATE a text is PLS-00307.
    - A BOOLEAN matches none of NUMBER and VARCHAR2: PLS-00306.
  - An element of a collection, a field of a record and the value of a function have the type of their declaration, as a variable has (measured).
  - A CASE has the type of its results, NULL aside (PL/SQL Language Reference 19, ch. 2, "CASE Expressions"; measured). Of different numeric types it has the later one in the order above; a number with a text is a NUMBER, and a DATE with a text a DATE. A number with a DATE as its two results is PLS-00616 "type mismatch found at '1' among result expressions in a CASE expression".
  - NULL as an argument fits every parameter as well, so the other arguments choose: with `P(X NUMBER, Y NUMBER)` and `P(X VARCHAR2, Y PLS_INTEGER)`, `P(NULL, 1)` runs the second. Where they leave more than one, it is PLS-00307 (each pair of two parameters measured, tests/measured/overloads-null.txt).
  - An operation on two numbers has the later of their types, a text taken as a NUMBER. `/`, `**` and MOD of PLS_INTEGERs give a NUMBER, and `**` with a BINARY_FLOAT a BINARY_DOUBLE.
  - The functions of STANDARD, by measuring 1458 expressions (tests/measured/overloads-functions.txt; I is PLS_INTEGER, N NUMBER):

    | Function | Type |
    |---|---|
    | ABS, ROUND and TRUNC with one argument, NULLIF | that of the first argument |
    | ROUND and TRUNC with two | I for I, else N |
    | SIGN, INSTR, LENGTH, LENGTHC, LENGTH2, LENGTH4, REGEXP_COUNT, REGEXP_INSTR of a text, NLS_CHARSET_ID, NLS_CHARSET_DECL_LEN, SQLCODE, UID, the methods of a collection | I |
    | LENGTHB, ASCII, MONTHS_BETWEEN, TO_NUMBER, EXTRACT, SQL%ROWCOUNT, the functions of DBMS_LOB, the difference of two DATEs | N |
    | CEIL, FLOOR, SQRT | BINARY_FLOAT or BINARY_DOUBLE as the argument, else N |
    | EXP, LN, LOG, POWER, SIN, COS, TAN, ASIN, ACOS, ATAN, ATAN2, SINH, COSH, TANH | BINARY_DOUBLE with an argument of a binary number, else N |
    | MOD, REMAINDER, NANVL | the later type of the arguments, at least N |
    | NVL, GREATEST, LEAST, COALESCE | the later type of the arguments; NVL, GREATEST and LEAST with a text first are a text |
    | BITAND | I for two I, else N; of a PLS_INTEGER and a binary number it is PLS-00307 itself |
  - A parameter and the value of a function of CHAR or NCHAR have no length of their own (PL/SQL Language Reference 19, ch. 13, "Formal Parameter Declaration"; ch. 8, "Formal Parameters of Constrained Subtypes"): IN and RETURN have the length of the value, OUT and IN OUT that of the argument (by the manual, and measured). An argument IN which is a VARCHAR2 for a CHAR, or the reverse, is converted, so that the parameter is compared by its own type. For OUT and IN OUT with an argument of another type see [the search](#plsql-char-parameters).
  - A name with one subprogram is not overloaded: only the number and the names of the arguments choose it, and each argument is converted as in an assignment. A RAW or a ROWID for a NUMBER, a DATE or the other, and a number or a date for one of them, is PLS-00306, for OUT and IN OUT in both directions (measured).
  - Named arguments follow the names of each overload: with `P(A NUMBER, B VARCHAR2)` and `P(A VARCHAR2, B NUMBER)`, `P(A => 1, B => 'x')` and `P(B => 'x', A => 1)` choose the first; with `P(A NUMBER := 1, B NUMBER := 2)` and `P(A NUMBER, B VARCHAR2)`, `P(A => 1, B => 2)` chooses the first and `P(B => 'x', A => 1)` the second. Overloads whose parameters all have defaults make `P;` PLS-00307, while `P(2)` and `P('b')` choose NUMBER and VARCHAR2.
  - Parameter modes do not take part in the choice: overloads which differ only in mode are PLS-00307 for every call, and a literal for an OUT parameter of a chosen overload is PLS-00363 at the argument, as with one subprogram.
- **Packages.**
  - A specification declares the overloads and the body defines each by its signature; an overload of the specification without its body is PLS-00323 at the declaration of the specification: "subprogram or cursor 'P' is declared in a package specification and must be defined in the package body". (SQL*Plus prints it as a warning with USER_ERRORS at the specification's name; a dynamic CREATE OR REPLACE PACKAGE BODY through EXECUTE IMMEDIATE raises ORA-24344, "A compilation error occurred while creating an object".)
  - A subprogram declared only in the body is private: the body and its subprograms call it, and a call from outside is PLS-00302 "component 'HIDDEN' must be declared" at the name in the package.
- **Stored subprograms of a session.** Oracle Database keeps one standalone subprogram of a name: a second CREATE with another parameter list replaces it with OR REPLACE (one object in USER_OBJECTS) and, without OR REPLACE, is ORA-00955 "name is already used by an existing object". The interpreter keeps the overloads of different signatures in the session (CREATE OR REPLACE adds one of a new signature and replaces the one of the same signature); without OR REPLACE a name which is there is ORA-00955 as on Oracle Database. Resolution is as above.
- **Not done yet, and refused:** an argument of an overloaded name whose type was not measured: a CASE of a BOOLEAN and a number, and NVL, GREATEST and the like with NULL among their arguments (`P(NVL(NULL, 5))`) where PLS_INTEGER and NUMBER compete; an OUT or IN OUT parameter of CHAR or NCHAR whose argument is of another type, as no manual tells its length; the other parts of overloading not named here; NOCOPY, AUTHID, a package body without its spec, and the other refusals of subprograms.

## PL/SQL: exceptions on Oracle Database Free 23.26

The interpreter follows chapter 12 of the PL/SQL Language Reference 23 and the pages of chapter 14: Exception Declaration, Exception Handler, EXCEPTION_INIT Pragma, RAISE Statement, SQLCODE Function, SQLERRM Function. What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-20). The cases are in crates/cobaltite-plsql/tests/cases/exceptions.toml.

- **Where Oracle does otherwise than the manual.** The interpreter follows the manual, and each case is `oracle = false`.
  - An exception of a declaration of the outermost block: Example 12-16 shows it unhandled, "ORA-06512: at line 2". Oracle runs the handler of the same block (the example itself, measured). In a block in a block it goes to the enclosing block, as the manual tells.
  - RAISE_APPLICATION_ERROR with NULL as third argument: the manual replaces the stack unless it is TRUE. Oracle keeps it, as with TRUE.
  - EXCEPTION_INIT with -1000000: the manual allows only codes greater than -1000000. Oracle takes it. The interpreter refuses it, as no page tells what it does.
- **The error stack.**
  - The ORA-06512 line is that of the statement which raised the exception, where it begins: an error in the second line of an assignment is at the line of the assignment.
  - An exception goes through the blocks which do not handle it with that one line.
  - `RAISE;` adds its own line before the others: `ORA-06512: at line 8`, then `at line 5`.
  - An exception raised in a handler comes first, and the handled one with its lines follows. This holds for an exception of a block inside the handler and for `RAISE ZERO_DIVIDE` of the handled ZERO_DIVIDE.
  - RAISE_APPLICATION_ERROR with TRUE keeps the stack under it, and without it (or with FALSE) replaces it.
  - The errors -20000 to -20999 have no `Help:` line.
- **SQLCODE and SQLERRM.**
  - Outside a handler they are 0 and `ORA-0000: normal, successful completion`, also after a handler.
  - They are those of the innermost handler which runs, and come back to the outer one when an inner block's handler ends.
  - A user-defined exception without EXCEPTION_INIT is 1 and `User-Defined Exception`; unhandled it is ORA-06510.
  - SQLERRM gives at most 512 bytes. It keeps the detail of an error (`... value or conversion error: number precision too large`).
  - SQLERRM(n) takes a number or a text and rounds it (-1475.7 is ORA-01476). SQLERRM(NULL) is NULL, and -20000 to -20999 give `ORA-n: `.
  - The texts of SQLERRM(-code) of the predefined exceptions are those of Table 12-3, measured. DUP_VAL_ON_INDEX, INVALID_NUMBER and TOO_MANY_ROWS have empty inserts.
- **Errors of the compilation, and where Oracle tells them.**
  - `RAISE;` outside a handler is PLS-00367; RAISE of a variable PLS-00485 and of an undeclared name PLS-00201, at the name.
  - In handlers: OTHERS with other exceptions is PLS-00369, OTHERS not last PLS-00370, an exception in two handlers PLS-00483. These are at the WHEN. An undeclared name is PLS-00201 at the name, and a variable PLS-00485 where the variable is declared. The same exception twice in one handler is no error.
  - The first of these handler errors ends the compilation in the outermost block. In a block which is a statement, it is "Statement ignored" at the block, and the compilation goes on.
  - EXCEPTION_INIT: of an exception declared after it, PLS-00109 at its name; of a variable, PLS-00704 where the variable is declared, which ends the compilation; of -1403, 0 or a positive code other than 100, PLS-00701 where the exception is declared.
  - SQLCODE with an argument, and SQLERRM with two or with a BOOLEAN, are PLS-00306 at the name. `SQLCODE := 1` is PLS-00321. An exception as the value of an assignment is PLS-00382.
  - GOTO from a handler to the body of its block, or from the body into a handler, is PLS-00375. GOTO from a handler to a label of an enclosing block is allowed (the manual says so).
- **Refused, as Oracle does what no page explains:**
  - An exception raised in a handler inside another handler: Oracle gave ORA-01422 alone, with another insert and no line.
  - DUP_VAL_ON_INDEX, INVALID_NUMBER and TOO_MANY_ROWS raised by RAISE and not handled: Oracle gave `... number of rows (1)` and no line.
  - SQLERRM of a code which is no error of Oracle (` 99999: non-ORACLE exception `), a message of RAISE_APPLICATION_ERROR over 2048 bytes, and an exception in an expression other than the value of an assignment.
- **The texts of release 23** are those of 26. The Error Help pages of 26ai (reference/oracle/database-error-help) list 26ai, 21c and 19c, and none for 23ai.

<a id="plsql-char-parameters"></a>
## PL/SQL: the length of a CHAR parameter OUT or IN OUT

No manual tells the length which a parameter `OUT CHAR` or `IN OUT CHAR` has when its argument is not a CHAR, a VARCHAR2 for example: whether a value is blank-padded, and to what. So the interpreter refuses such a call by default: it is the point `UPL001` ([unspecified behaviour](../unspecified-behaviour.md#points-of-the-plsql-interpreter)). With a CHAR argument it takes the length of the argument.

- **Measured** at Oracle Database Free 23.26.4, the same at databases in AL32UTF8 and JA16SJIS: the length of the argument, also with IN OUT, where the value which goes in is padded too.

  | Argument | Length of `OUT CHAR` |
  |---|---|
  | CHAR(5) | 5 |
  | VARCHAR2(10) | 10 bytes |
  | VARCHAR2(10 CHAR) | 10 characters |
  | VARCHAR2(32767) | 32767 bytes |
  | NVARCHAR2(7), NCHAR(5) | 7 and 5 characters |
  | a bind variable | the size of the bind in the database character set |

  `OUT NCHAR` has the length of a VARCHAR2(10), an NVARCHAR2(7) and a CHAR(5) likewise.
- **Every text**, measured at the same databases: a parameter `OUT` or `IN OUT` of VARCHAR2 or NVARCHAR2 has the length of its argument too. The interpreter does so by default, as nothing is padded there.
  - A longer value is ORA-06502 "character string buffer too small" at the assignment in the subprogram, whose handler can take it.
  - An argument which is such a parameter itself passes on the length of its own argument, also between stored subprograms.

- **What the manuals say.**
  - The data type of a parameter "cannot include a constraint" (PL/SQL Language Reference 19, ch. 13, "Formal Parameter Declaration"); the argument does not inherit the size of a VARCHAR2 subtype (ch. 8, "Formal Parameters of Constrained Subtypes", Example 8-10). Neither names CHAR.
  - "In PL/SQL, there is no standard way to indicate the length of a raw or string parameter" (PL/SQL User's Guide 8.0.5, 10-14, on external procedures).
- **Manuals searched** for the length, size or padding of a formal parameter, of CHAR and of OUT: PL/SQL User's Guide 2.3, 8.0.5, 8.1.5, 8.1.6, 9.0, 9.2, 10.1 and 10.2; PL/SQL Language Reference 11.1 to 26; Pro\*COBOL Programmer's Guide 10.2 and 19c; Pro\*C 19c (embedded PL/SQL); OCI 19c; JDBC 19c and 23ai; DBMS_SQL 19c (COLUMN_VALUE_CHAR and VARIABLE_VALUE_CHAR have `OUT CHAR`, without a word on the length); Database Error Messages 10.2, 19 and 21.
- **Web**: Bing and Yahoo! JAPAN with five queries in English, Japanese and Chinese, as "PL/SQL OUT CHAR parameter length VARCHAR2 argument blank padded"; Google with one; DuckDuckGo gave no results page.
  - Opened: Stack Overflow 9957597, 39612014 and 48989507, Ask TOM 1542606219593, the README of JDBC 12.1 (bug on `OUT CHAR` with `%TYPE`), "CHAR versus VARCHAR2 Semantics" of 9.2. None tells it.

<a id="plsql-versions"></a>

## PL/SQL: the releases 19, 21, 23 and 26

The interpreter is for Oracle Database 19, 21, 23 and 26 (`kind = "oracle:V"`). Other releases are refused: the error help pages have the tabs of 26ai, 21c and 19c only, and the texts of 20c and of releases before 19 are not known. The texts of 19 and 21 were not measured on Oracle Database 19 or 21; they are those of the 19c and 21c tabs of the error help pages (docs.oracle.com/en/error-help/db/<error>/, fetched 2026-12-21) and of Database Error Messages 19 and 21 (reference/oracle/database-error-messages-19.pdf and database-error-messages-21.pdf). The texts of 23 and 26 are those of 26ai, measured on Oracle AI Database 26ai Free 23.26.4 (above).

- **Messages of 19 and 21.** The 19c and 21c tabs give the same texts to each other for the errors of the interpreter, and differ from 26ai for: ORA-00001, ORA-01001, ORA-01006, ORA-01008, ORA-01017, ORA-01410, ORA-01422, ORA-01428, ORA-01722, ORA-01830, ORA-01843, ORA-01898, ORA-04043, ORA-06502, ORA-06503, ORA-06513 and ORA-06532. `old_messages` in crates/cobaltite-plsql/src/run.rs gives them. The PL/SQL compiler messages (PLS-n) which the interpreter gives are the same in 19, 21 and 26ai; PLS-00854 to PLS-00863 are only of 21c (the extended iterators).
- **The `Help:` line** is only of 23 and 26: Database Error Messages 19 and 21 have no such line, and the 19c and 21c tabs of the error help pages have none either.
- **ORA-03056 and ORA-03057** are in Database Error Messages 21 and not in 19. For Oracle Database 19 the interpreter refuses a compilation error which in 21 and 26 is ORA-03056 or ORA-03057, as no page tells what 19 gives.
- **Features of 21c not in 19.** The extended iterators of FOR came with Oracle Database 21c (PL/SQL Language Reference 21, 1.1.1 and 5.2.2): stepped ranges (`BY`), single expression controls and `REPEAT`, collection controls (`VALUES OF`, `INDICES OF` and `PAIRS OF`), the stopping predicate `WHILE` and the skipping predicate `WHEN`, `MUTABLE` and `IMMUTABLE`, explicit iterand types, several controls, and a cursor variable or `REVERSE` in a cursor iteration control. Oracle Database 19 has only `FOR index IN [REVERSE] lower_bound .. upper_bound` and the cursor FOR loop of an explicit cursor or a query, which cannot be a cursor variable and has no `REVERSE` (PL/SQL Language Reference 19, FOR LOOP Statement, Cursor FOR LOOP Statement, Restrictions on Cursor Variables). The `OTHERS` selector of a qualified expression came with Oracle Database 21c, release 21.3 (PL/SQL Language Reference 21, 1.1.2; 19, `qualified_expression ::=`). For Oracle Database 19 the interpreter refuses a block which uses any of these: its syntax error of 19 is in no page and was not measured.
- **Reserved words** are the same 85 words in 11.2 to 26 (crates/cobaltite-plsql-base/src/reserved.rs; PL/SQL Language Reference 19, 21, 23 and 26, Table D-1).
- **Not measured.** Oracle Database 19 and 21 were not run here. The texts of 19 and 21 and the PLS-00103 of their parsers are therefore not measured; what a block refused for 19 gives in Oracle Database 19 is not reproduced. The lines of `SYS.DBMS_OUTPUT` and `SYS.DBMS_RANDOM` in ORA-06512 are those measured on 26ai.
- Tests: crates/cobaltite-plsql/tests/versions.rs, and `a_description_with_a_database` (crates/cobaltite-description).

<a id="plsql-static-sql"></a>
## PL/SQL: static SQL on Oracle Database Free 23.26

The interpreter follows chapter 7 of the PL/SQL Language Reference 23 (Description of Static SQL, Implicit Cursors), SELECT INTO Statement of chapter 14 and Appendix B (PL/SQL Name Resolution). What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-20). The cases are in crates/cobaltite-plsql/tests/cases/sql.toml; the interpreter runs them with its SQL on the same database, and agrees with Oracle in each.

- **Names.** A column hides a variable of its name (`WHERE N = N` is true for each row). A variable which is no column, also one with the label of its block (`B.N`), is a bind variable.
  - The interpreter has the database parse each statement with DBMS_SQL.PARSE, and makes a name a bind variable where the database tells ORA-00904, or ORA-00984 (`VALUES (K, T)`), at it.
- **SELECT INTO.** The pages call the targets undefined after an exception, and those of RETURNING INTO after a DML statement of no row (PL/SQL Language Reference 11.2, 19, 23 and 26, "Description of Static SQL", 23, 7-2; "RETURNING INTO Clause"), so what is measured here is the point `UPL002` at `measured`. Not without a row: Example 12-3 of 23 (12-8; the same in 11.2, 11-6, as Example 11-3, and in 12.1 to 26) gives the variable a value "for error message if next SELECT fails", and the handler of NO_DATA_FOUND displays this value in the results of the page. The page shows it for a SELECT INTO a variable of the block only. That a host variable, and the target of EXECUTE IMMEDIATE ... INTO, keep their value too is a measurement on Oracle Database Free 23.26.4 (crates/cobaltite-plsql/tests/cases/sql.toml), not told by a page.
  - No row: ORA-01403 with the line where the statement begins; the target is as it was, SQL%ROWCOUNT 0.
  - More than one row: unhandled, `ORA-01422: exact fetch returned more than the requested number of rows (1)` without an ORA-06512 line; handled, the target has the first row, SQL%ROWCOUNT is 1, and SQLERRM has the empty insert. A bind variable as a target is as it was, also where the block reads it, and also beside a variable; that of RETURNING INTO has the first row. EXECUTE IMMEDIATE ... INTO is the same as SELECT INTO.
  - A target which cannot take its value (ORA-06502) is as it was, and those before it have the new value, of SELECT INTO and FETCH, variables and bind variables.
  - A text into a NUMBER which it is not, or into a VARCHAR2 too short, is ORA-06502 as in an assignment; a DATE into a VARCHAR2 is in NLS_DATE_FORMAT (`31-JAN-24`).
  - A record target (`%ROWTYPE` or `TYPE RECORD`) gets the columns by position, converted as an assignment converts them: `SELECT NAME, ID, D INTO R` of a NUMBER, a VARCHAR2 and a DATE field with the columns of other types is ORA-06502 `character to number conversion error` at the line of the statement; a DATE column into a DATE field is read in NLS_DATE_FORMAT.
  - The fields of a record are as many as the columns of a SELECT INTO, and the targets of a scalar SELECT INTO as many as its columns: fewer columns are `PL/SQL: ORA-00913: too many values`, more are `PL/SQL: ORA-00947: not enough values`, at the token after the INTO list (`FROM`), with `PL/SQL: SQL Statement ignored` at the statement. A record with any other target of SELECT INTO is PLS-00494 at the statement, with `PL/SQL: ORA-03056: invalid expression in SELECT INTO clause` at the record and SQL Statement ignored at the statement (measured on Oracle Free 23.26.4).
- **SQL%ROWCOUNT, SQL%FOUND, SQL%NOTFOUND, SQL%ISOPEN.**
  - Before the first statement: NULL, NULL, NULL, FALSE.
  - After INSERT, UPDATE, DELETE: the rows processed; FOUND is TRUE with rows.
  - After COMMIT, ROLLBACK, ROLLBACK TO and SAVEPOINT: 0, and FOUND is FALSE.
  - After an error of the database (ORA-00001): 0.
- **Errors of the database.** ORA-00001 comes with the ORA-03301 line of its details and the ORA-06512 line of the statement; SQLERRM has both lines, SQLCODE is -1, DUP_VAL_ON_INDEX handles it.
- **Errors of the compilation.**
  - ORA-00904 of a name: `PL/SQL: ORA-00904: "NN": invalid identifier` at the name, then `PL/SQL: SQL Statement ignored` where the statement begins; the compilation goes on with the next statement. DBMS_SQL gives the same message and place.
  - A constant as a target: PLS-00403; an undeclared target: PLS-00201. Each comes with `PL/SQL: ORA-03056: invalid expression in SELECT INTO clause` at the target, and the statement is ignored.
  - `SQL%BOGUS`: PLS-00207 at the attribute, Statement ignored.
- **WITH, LOCK TABLE and SET TRANSACTION** (measured on 2026-12-21). DBMS_SQL.PARSE takes `WITH W AS (SELECT N FROM T) SELECT N FROM W` and DESCRIBE_COLUMNS gives its columns; it takes `LOCK TABLE T IN SHARE MODE` and `SET TRANSACTION READ ONLY` with no column.
  - `WITH ... SELECT ... INTO` gives its row and SQL%ROWCOUNT is 1; a variable of PL/SQL inside the WITH clause is a bind variable, as elsewhere.
  - LOCK TABLE: SQL%ROWCOUNT is 0 and SQL%FOUND FALSE.
  - SET TRANSACTION: SQL%ROWCOUNT is 0. As LR 23, 7-51 says, it must be first in a transaction: after an open transaction Oracle gives ORA-01453 "SET TRANSACTION must be first statement of transaction".
- **BULK COLLECT INTO** (LR 23, ch. 13, BULK COLLECT Clause, 13-26; measured on 2026-12-21). The cases are in sql.toml.
  - All the rows go into the collection; SQL%ROWCOUNT is their number. With no row no exception is raised: the collection is empty (COUNT 0), SQL%ROWCOUNT 0, SQL%FOUND FALSE and SQL%NOTFOUND TRUE.
  - The collection is replaced whole: an associative array loses the elements it had (a(5) and a(10) before two rows leave a(1) and a(2)); a null nested table is initialized.
  - The columns are converted to the element type as an assignment converts: a number into a collection of VARCHAR2, a text which is a number into one of NUMBER.
  - An associative array indexed by VARCHAR2 is PLS-00657 at the target, with `PL/SQL: ORA-03056: invalid expression in SELECT INTO clause` at it and `PL/SQL: SQL Statement ignored` at the statement. A target which is no collection is PLS-00497, at the statement for a scalar and at the target for a record, with ORA-03056 at the first target and `PL/SQL: SQL Statement ignored` at the statement.
- **RETURNING INTO** (LR 23, ch. 14, RETURNING INTO Clause, 14-157 to 14-160; measured on 2026-12-21). The cases are in sql.toml.
  - INSERT, UPDATE and DELETE with RETURNING expressions INTO variables put the values of the row into them, and SQL%ROWCOUNT is 1; a record target gets the fields of the row.
  - With no row the targets keep their values, SQL%ROWCOUNT is 0 and SQL%FOUND FALSE. A variable of PL/SQL in an expression of RETURNING is a bind variable.
  - More than one row: ORA-01422 `exact fetch returned more than the requested number of rows DML Returning: Too many rows` (the whole message, 99 characters), its changes are undone as those of a statement of PL/SQL which fails are, and the first row is in the targets. In its handler SQL%ROWCOUNT is 2 for UPDATE and DELETE, of two rows and of three, and 0 for MERGE; EXECUTE IMMEDIATE gives the same (measured on 2026-12-21 with Oracle AI Database 26ai Free 23.26.4, in SQL*Plus and in sql.toml and cursors.toml). Static MERGE with RETURNING INTO runs in Oracle 23.26.4 (measured) but stays refused by the parser.
  - At the compilation: an undeclared target is PLS-00201 and a constant is PLS-00403 at the target, each with `PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause` at the target and `PL/SQL: SQL Statement ignored` at the statement; too few or too many targets for the expressions of RETURNING is ORA-00947 or ORA-00913 at the semicolon after the statement, with SQL Statement ignored at the statement, and the same for a record whose fields are not as many as the expressions.
  - A record among more than one target is PLS-00494 `coercion into multiple record targets not supported` at the DML statement, with `PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause` at the first target and SQL Statement ignored at the DML statement (measured on 2026-12-21 with Oracle AI Database 26ai Free 23.26.4):
    - the same for `INTO r, x`, `INTO x, r`, `INTO r, s`, `INTO r, c` with a constant c, and `INTO r, zz` with zz not declared (no PLS-00201);
    - `RETURNING N INTO r, x` is PLS-00494, not ORA-00913: the records come before the count of the values;
    - in a FORALL the positions are those of the DML statement, not of FORALL;
    - `INTO zz, r` is PLS-00201 with ORA-03057 at zz alone: a wrong target before the record gives only its own errors;
    - in RETURNING BULK COLLECT INTO the same for a record or a collection of records among more than one target (`INTO r, xs`, `INTO xs, rc`, `INTO rc, rc2`, `INTO rc, zz`). `INTO x, rc` with a scalar x is PLS-00497 and PLS-00494 at the statement with one ORA-03057, and stays refused.
  - Refused: targets of types other than numbers, texts and dates (a DATE comes back as text in NLS_DATE_FORMAT).
- **RETURNING BULK COLLECT INTO** (LR 23, ch. 13, BULK COLLECT Clause and FORALL Statement; ch. 14, RETURNING INTO Clause and EXECUTE IMMEDIATE Statement; measured on 2026-12-21 with Oracle Free 23.26.4). The cases are in sql.toml.
  - Conclusion: as BULK COLLECT INTO of a query. Each collection gets the values of every row, converted to its element type, and is replaced whole.
  - Rows:
    - UPDATE of three rows: SQL%ROWCOUNT 3, SQL%FOUND TRUE, three elements in order.
    - No row: SQL%ROWCOUNT 0, SQL%FOUND FALSE, SQL%NOTFOUND TRUE, the collection empty.
    - An associative array loses the elements it had (a(5) and a(10) are gone).
    - A number goes into a collection of VARCHAR2, and a text which is a number into one of NUMBER. A PL/SQL variable in an expression of RETURNING is a bind variable.
    - DATE, RAW and BOOLEAN collections work.
    - INSERT ... SELECT with RETURNING is ORA-03049; INSERT ... VALUES gives one element.
  - Varrays:
    - More rows than LIMIT is ORA-22165 `given index [n+1] must be in the range of [1] to [n]`.
    - The varray keeps the n elements which fit (VARRAY(2) of three rows keeps 1 and 2).
    - The statement is undone (a DELETE of two rows into VARRAY(1) leaves both rows), and SQL%ROWCOUNT in the handler is still the rows which it processed (2).
    - A SELECT BULK COLLECT into a varray which is too small gives the same error and elements, with SQL%ROWCOUNT n.
  - FORALL:
    - The rows of all the iterations go in together (two DELETEs of one row: two elements, SQL%ROWCOUNT 2).
    - No row in any iteration empties the collection.
    - An iteration which fails (ORA-12899) stops the FORALL, and the collection gets the rows of the iterations before it (SQL%ROWCOUNT 1, one element).
    - An iteration which overflows a varray is ORA-22165: that iteration is undone, the earlier ones stay, and SQL%ROWCOUNT counts its rows too (two DELETEs into VARRAY(1): SQL%ROWCOUNT 2, one element, one row deleted).
  - EXECUTE IMMEDIATE:
    - `'... RETURNING N INTO :1' RETURNING BULK COLLECT INTO c` works with several rows, with USING, and with no row.
    - BULK COLLECT INTO of a DML string, without RETURNING, is ORA-01008.
  - At the compilation, in static DML:
    - A scalar target is PLS-00497 `cannot mix between single row and multi-row (BULK) in INTO list` at the start of the statement.
    - A record target is PLS-00497 at the target.
    - An associative array indexed by VARCHAR2 is PLS-00657.
    - An undeclared target is PLS-00201.
    - A constant is PLS-00308 `this construct is not allowed as the origin of an assignment` and PLS-00403.
    - Each comes with `PL/SQL: ORA-03057: invalid expression in RETURNING INTO clause` at the target, and `PL/SQL: SQL Statement ignored` at the statement.
    - Too few or too many targets is ORA-00947 or ORA-00913 at the semicolon.
  - At the compilation, in EXECUTE IMMEDIATE: PLS-00497 and PLS-00657 alone, at the target.
- **FORALL** (LR 23, ch. 13, FORALL Statement; ch. 14, FORALL Statement, 14-105 to 14-107; measured on 2026-12-21). The cases are in sql.toml.
  - The DML statement runs for each index; the iteration variable is used in it only as the subscript of a collection, `a(i)`, which is a bind array. SQL%ROWCOUNT is the rows of all the iterations.
  - An error stops the FORALL: the rows of the iterations before it stay, those after it do not run, and in its handler SQL%ROWCOUNT is the rows before it (measured: 1 of 3, where the second is a duplicate).
  - INDICES OF a sparse associative array and VALUES OF a collection of PLS_INTEGER give the indexes which they have.
  - The iteration variable in an expression is PLS-00430 at it, with PLS-00435 at the DML statement; a DML statement with no collection indexed by it is PLS-00435 alone.
  - SQL%BULK_ROWCOUNT(i) is an associative array of the rows of each iteration, keyed by the index of FORALL (10 .. 12 gives 10, 11 and 12); it stays after other statements of SQL, a later FORALL replaces it, an index outside its bounds is ORA-06532 `subscript outside of limit`, and before any FORALL it is ORA-06531 `Reference to uninitialized collection` (measured on 2026-12-21).
  - After an error which stops the FORALL (ORA-00001, ORA-01422, ORA-22165), SQL%BULK_ROWCOUNT is 0 for the iteration which failed and for those after it, and ORA-06532 outside the indexes (measured on 2026-12-21 with Oracle AI Database 26ai Free 23.26.4: 1, 0, 0 for the duplicate in the second of three).
  - **RETURNING INTO scalars or a record** (no BULK COLLECT; LR 23, ch. 13, FORALL Statement; ch. 14, RETURNING INTO Clause; the manuals do not say it; measured on 2026-12-21 with Oracle AI Database 26ai Free 23.26.4). Conclusion: the first iteration may give back one row, a later iteration none.
    - The first iteration: no row leaves the targets, one row goes into them, two or more are TOO_MANY_ROWS with the first row in the targets and SQL%ROWCOUNT 2, as a statement of its own.
    - A later iteration with a row is TOO_MANY_ROWS, also when the first had none (`nums(9, 1)`, and `(9, 8, 2)` at the third). Its changes are undone, the iterations before it stay, and the targets keep what the first iteration gave.
    - SQL%ROWCOUNT in the handler: the rows before it plus 1 for UPDATE and DELETE (also when that iteration has three rows), plus 0 for INSERT and MERGE. Examples: 2 for two UPDATEs of a row each, 1 for `nums(9, 1)`, 1 for two INSERTs.
    - A later iteration with no row is no error (`nums(1, 9)`: SQL%ROWCOUNT 1, the value of the first).
    - With SAVE EXCEPTIONS each iteration which raises it is saved with ERROR_CODE 1422 and counts no row; the others go on (`nums(1, 2, 9)`: ORA-24381, SQL%ROWCOUNT 1, one exception at index 2; `nums(9, 1, 2)`: two, at 2 and 3).
    - Unhandled: `ORA-01422: exact fetch returned more than the requested number of rows (1)` with no ORA-06512 line, as for SELECT INTO.
  - **SAVE EXCEPTIONS and SQL%BULK_EXCEPTIONS** (LR 23, ch. 13, FORALL Statement, Handling FORALL Exceptions After FORALL Statement Completes; ch. 14, FORALL Statement, 14-105 to 14-107; measured on 2026-12-21).
    - An error of an iteration is saved and the iterations go on. With one, ORA-24381 `error(s) in array DML` is raised after them with SQLCODE -24381, at the line of the FORALL; without one nothing is raised and SQL%BULK_EXCEPTIONS.COUNT is 0. Measured through OCI, an unhandled ORA-24381 ends the block without an error (SQL*Plus shows the error and the iterations which failed); the manual says it is raised, so that case has `oracle = false`.
    - SQL%BULK_EXCEPTIONS(i).ERROR_INDEX is the iteration counted from 1 (for `t(10, 1, 20, 2)` the errors are 2 and 4; for INDICES OF a sparse associative array with keys 100 to 400 they are still 2 and 4), and .ERROR_CODE its positive ORA code (1 for the duplicate). SQL%ROWCOUNT is the rows of the iterations which ended well (2 of 4).
    - Before any FORALL SQL%BULK_EXCEPTIONS.COUNT and `(i)` are ORA-06531; an index 0 or above COUNT is ORA-06532; a NULL index is ORA-06502 "NULL index table key value".
  - A range whose lower bound is above the upper bound (`FORALL i IN 5 .. 1`, or INDICES OF ... BETWEEN) does nothing at all: SQL%ROWCOUNT, SQL%FOUND, SQL%BULK_ROWCOUNT and SQL%BULK_EXCEPTIONS stay as they were (measured: a row updated before it stays, and SQL%BULK_ROWCOUNT(1) is still ORA-06531).
  - VALUES OF an empty collection runs no iteration: SQL%ROWCOUNT is 0, SQL%FOUND FALSE, SQL%BULK_ROWCOUNT is empty (an index is ORA-06532), and SQL%BULK_EXCEPTIONS.COUNT is 0.
  - **FORALL ... INDICES OF and VALUES OF** (LR 23, ch. 14, FORALL Statement, 14-106 and 14-107; measured on Oracle Free 23.26.4, 2026-12-21). The cases are in forall.toml.
    - At the compilation, each error is followed by `PL/SQL: Statement ignored` at the keyword INDICES or VALUES, and the DML statement is not checked (no PLS-00435): an undeclared name is PLS-00201 at the name; a variable which is no collection, and an associative array indexed by VARCHAR2, is PLS-00668 `Type of expression should be a collection type` at the name.
    - For VALUES OF: a varray of any element is PLS-00707 `unsupported construct or internal error [2645]` at VARRAY of its type; a collection whose element is other than PLS_INTEGER, BINARY_INTEGER or one of their subtypes (NUMBER, INTEGER, a record) is PLS-00667 `Element type of associative array should be pls_integer or binary_integer` at TABLE of its type. BINARY_INTEGER, NATURAL, SIMPLE_INTEGER and POSITIVE are accepted.
    - INDICES OF an associative array of records (with `a(i).n` in the DML statement), a sparse nested table and a varray BETWEEN are accepted; VALUES OF a sparse nested table of PLS_INTEGER skips the deleted elements.
    - An element which the collection does not have (no key of an associative array, a deleted element, past the end, index 0 of a varray, a collection not initialized) is ORA-22160 `element at index [i] does not exist` at its iteration: SQL%ROWCOUNT is the rows of the iterations before it (1, 1, 2, 0 and 0). A NULL value of VALUES OF is ORA-22160 `element at index [null] does not exist` after the iterations before it (SQL%ROWCOUNT 1). With SAVE EXCEPTIONS each is saved: ORA-24381, SQL%ROWCOUNT 2, ERROR_INDEX 2, ERROR_CODE 22160.
  - Refused: RETURNING INTO scalars in the DML statement (Oracle gives ORA-01422 DML Returning: Too many rows; RETURNING BULK COLLECT INTO is done, see above).
- **WHERE CURRENT OF** (LR 23, ch. 14, UPDATE Statement Extensions, DELETE Statement Extension; ch. 7, 7-53, SELECT FOR UPDATE and FOR UPDATE Cursors; SQL Language Reference 23, SELECT, FOR UPDATE Clause; measured on Oracle Free 23.26.4). The cases are in cursors.toml and tests/sessions.rs.
  - UPDATE and DELETE change the row of the last FETCH of an explicit cursor declared with FOR UPDATE, and SQL%ROWCOUNT is 1. The next FETCH moves to the next row; without another FETCH the same row is changed again; after COMMIT or ROLLBACK the current row is still changed.
  - Before a FETCH, or after a FETCH which got no row, it is ORA-01410 `The ROWID is invalid.`; of a cursor which is not open, or which was closed, ORA-01001 `cursor number is invalid or does not exist`, each with the ORA-06512 line of the statement.
  - At the compilation, at the cursor name: a cursor without FOR UPDATE is PLS-00404 `cursor 'C' must be declared with FOR UPDATE to use with CURRENT OF`, an undeclared name PLS-00201 and a cursor variable PLS-00413 `identifier in CURRENT OF clause is not a cursor name`; each has `PL/SQL: ORA-03058: "C": invalid cursor name in WHERE CURRENT OF clause` at the same place, then `PL/SQL: SQL Statement ignored` at the statement.
  - With a database the cursor query selects ROWID as an extra last column, which FETCH removes, and the statement is `ROWID = :placeholder` with that value. With answers the cursor query gives its columns, its ROWID is a placeholder, and the answer of UPDATE or DELETE has the statement as written (`WHERE CURRENT OF C`). A stored subprogram with this cursor and statement takes the same way (tests/sessions.rs).
- **Text binds of 8191 characters in static SQL** (measured on 2026-12-21 with Oracle Free 23.26.4; the client binds text as VARCHAR2(8191), 32764 bytes, see above). The cases are in sql.toml.
  - LENGTH(:1) of 8191 characters is 8191.
  - SELECT S INTO :1 and SELECT ROWID INTO :1 write into such a variable (their LENGTH is 3 and 18).
  - WHERE ROWID = :1 is ORA-01410 `The ROWID is invalid.`; WHERE DUMMY = :1 is ORA-01722 unable to convert 'X' to a number; and 8191 characters of '01-JAN-24' padded with spaces, assigned to a DATE variable, compare equal to DATE '2024-01-01'.
- **SELECT INTO with columns and targets of different counts** (measured 2026-12-21): more columns than targets is ORA-00947 `not enough values`, fewer ORA-00913 `too many values`, at the token after the targets (FROM, WHERE or the semicolon), with SQL Statement ignored at the statement.
- **Columns and variables of DATE, TIMESTAMP, RAW, ROWID and BOOLEAN** (LR 23, ch. 4, PL/SQL Data Types; measured on 2026-12-21 with Oracle Free 23.26.4). The cases are in sql.toml; stored subprograms take the same path (sessions.rs).
  - DBMS_SQL.DESCRIBE_COLUMNS gives 12 for DATE, 180 for TIMESTAMP, 23 for RAW, 11 for ROWID and 252 for BOOLEAN. SELECT INTO variables of those types and ROWID works: a DATE is 31-JAN-24, a TIMESTAMP equals its literal, RAW(3) holds A1B2C3 (LENGTH 6, its hexadecimal characters), ROWID has 18 characters and BOOLEAN true.
  - RAW(n) holds hexadecimal characters in upper case: RAW(3) := 'ABC' is 0ABC (LENGTH 4); more than 2n characters is ORA-06502 `raw variable length too long`. RAW to VARCHAR2 is its hex text; ROWID to VARCHAR2 is the 18 characters.
  - Variables of RAW, DATE and BOOLEAN in the WHERE clause of UPDATE, bound as those types, find the row.
  - RETURNING a DATE or RAW into a DATE or RAW variable gives the value back as text and converts it.
  - With answers the values come as texts and fit the variables in the same way (blocks_of_pl_sql_by_the_interpreter).
- **Errors of the compilation of SQL** (measured on Oracle Free 23.26.4, 2026-12-21). The cases are in sql.toml. Oracle tells these at the place and with the message of its error messages, while DBMS_SQL tells some at another place or with another text; the interpreter uses Oracle's line, column and message.
  - ORA-00942: `PL/SQL: ORA-00942: table or view does not exist` at the name of the table in SELECT, INSERT, UPDATE and DELETE. DBMS_SQL points at the name as well, but writes `"COBALTITE"."NO_SUCH_T"`.
  - ORA-00932: `expression is of data type X, which is incompatible with expected data type Y`, without the parenthesized expression of DBMS_SQL. In a comparison it is at the comparison (`=`, `<`, `IN`, `BETWEEN`, also for `D = N + 1` and `1 = (SELECT D ...)`, and in CASE WHEN); in the SET clause of UPDATE it is at the expression, as in DBMS_SQL.
  - ORA-00904, ORA-00984 and ORA-00918 are at the name or column, as in DBMS_SQL; ORA-22848 at the BLOB column; ORA-00934 at the group function; ORA-01790 at the column and ORA-01789 at SELECT; ORA-00947 and ORA-00913 of INSERT at VALUES or the table (of a subquery at its SELECT); ORA-00909 at the function; ORA-00925 at the table; ORA-00928 at the argument; ORA-00911 at `#`; ORA-02000 and ORA-00903 at the semicolon.
  - ORA-00923 of SELECT INTO without FROM is at the token after the targets when one follows (`SELECT N INTO v PLSQL_T` and `SELECT N INTO v NOFROM PLSQL_T`); with no token after them it is ORA-00904 at the name.
  - ORA-00936 is at the semicolon or token where the expression is missing; before FROM after INTO, ORA-00936 and ORA-00907 are at INTO, because the text without INTO makes DBMS_SQL point at FROM (`SELECT N, INTO v`, `SELECT COUNT(* INTO v FROM ...`).
  - ORA-03047 and ORA-03049 quote the statement as written up to the token, its first word in upper case, with the last 30 characters (not splitting a token) after `...` when longer: `...n into v from PLSQL_T whr ` (26 characters), `...n into v from PLSQL_T where n ` (30), `SELECT 1 from dual whr ` (no `...`).
  - ORA-00979 and ORA-00937 of GROUP BY are raised by Oracle at execution with ORA-06512, not as ORA-06550; DBMS_SQL rejects them at parse, so the interpreter lets the statement run and the database raises them.
  - Refused: the other errors of compilation, which no page explains; ORA-03047 and ORA-03049 of a CREATE PACKAGE, whose text comes from more than one declaration and is not the source of the statement.

### Static SQL of other types

LR 23, ch. 7, Description of Static SQL, and SQL Language Reference 23, ch. 2, Data Types (INTERVAL YEAR TO MONTH Data Type, INTERVAL DAY TO SECOND Data Type, NCHAR Data Type, NVARCHAR2 Data Type, UROWID Data Type); what no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/static_types.toml, run on Oracle and by the interpreter.

- **Type codes of DBMS_SQL.** INTERVAL YEAR TO MONTH is 182, INTERVAL DAY TO SECOND 183, NCHAR 96 with NATIONAL_CHARACTER 2, NVARCHAR2 1 with 2 (Pro*COBOL Programmer's Guide 10.2, Table 10-4 on 10-12), UROWID 208, CLOB and NCLOB 112, BLOB 113. DESCRIBE gives 182 with the precision of years, and 183 with the precision of days and the fractional seconds; a %ROWTYPE field of such a column takes them (YEAR(3) takes 123-4 and 1111-0 is ORA-01873, as an assignment to an INTERVAL YEAR(3) TO MONTH).
- **Intervals.** SELECT INTO, BULK COLLECT, FETCH and a cursor FOR loop put INTERVAL columns into INTERVAL variables, %ROWTYPE fields and collection elements; an INTERVAL variable in WHERE is bound as its text and finds the row. An INTERVAL column into a VARCHAR2 converts with the default format: `+01-02` and `+03 04:05:06.700000`.
- **NCHAR and NVARCHAR2.** SELECT INTO NCHAR(5) and NVARCHAR2(7) from NCHAR(5) `AB` and NVARCHAR2(7) `xy簇` gives `AB   ` (LENGTH 5) and `xy簇` (LENGTH 3, LENGTHB 6); into a VARCHAR2(10) and CHAR(10) gives `AB   ` (5) and `xy簇     ` (10 bytes of CHAR). National variables in WHERE find the row; BULK COLLECT into a table of NVARCHAR2 works; an NVARCHAR2(2) for `xy簇` is ORA-06502 `character string buffer too small`.
  - A %ROWTYPE field of an NCHAR or NVARCHAR2 column keeps the national kind: a record with an NVARCHAR2 field and one with an NCHAR field are compatible, and neither is compatible with one with a CHAR or VARCHAR2 field (PLS-00382, both ways, measured with `a := b` at the assignment). A field of an NCHAR(7) column is NCHAR(7) (LENGTHB 14 of `ab` padded).
- **UROWID** (SQL Language Reference 23, ch. 2, UROWID Data Type). SELECT INTO a VARCHAR2(100) gives the 18 characters of the rowid, equal to ROWID of the same row. Into a VARCHAR2(5), a CHAR(5), an NVARCHAR2(5) or a record field is ORA-06502 without `character string buffer too small` (unlike a ROWID column into a VARCHAR2(5) or a text too long, which have it). A UROWID variable is refused: it takes only a valid rowid, and `u := 'abc'` is ORA-01410.
- **LOBs.** SELECT INTO a VARCHAR2(50) from a CLOB `clob text` gives `clob text`, into a CHAR(12) `clob text   `, into an NVARCHAR2(50) from an NCLOB `nclob` gives `nclob`. Into a shorter VARCHAR2(3), a record field VARCHAR2(3) or NVARCHAR2(2) is ORA-06502 without its detail. A CLOB into a RAW is ORA-00932 (BINARY expected) at the compilation. A BLOB is refused by the interpreter: Oracle converts HEXTORAW('0A0B') into RAW(50) as `0A0B` and into RAW(1) as ORA-06502, and into a VARCHAR2 as its bytes as characters.
  - The interpreter has no LOB locator type for a column (DBMS_LOB is for the LOBs of a block): it refuses a BLOB column with that reason.
- **Records and collections in SQL** (LR 23, ch. 7, Description of Static SQL). A field `r.f` of a record variable and an element `c(i)` of a collection variable in an expression (WHERE, `WHERE N = c(1) AND N = r.N`) are values; the interpreter makes each a bind variable of the type of the field or element (before, it left them to the database and got ORA-00904 `"R"."N": invalid identifier`). A whole record (`WHERE N = r`) or an associative array (`WHERE N = c`) is PLS-00382 `expression is of wrong type` at its name, with no `PL/SQL: SQL Statement ignored`; a nested table or a varray of the block is PLS-00642 `local collection types not allowed in SQL statements` at its name; the compilation goes on after it (measured with a later error of PL/SQL).

<a id="plsql-cursors"></a>
## PL/SQL: cursors and dynamic SQL on Oracle Database Free 23.26

The interpreter follows chapter 7 of the PL/SQL Language Reference 23 (PL/SQL Cursors: Explicit Cursors, Explicit Cursor Attributes, Cursors that Accept Parameters, Cursor Variables), chapter 8 (PL/SQL Dynamic SQL, Native Dynamic SQL, EXECUTE IMMEDIATE Statement, Repeated Placeholder Names in Dynamic SQL Statements), chapter 13 (BULK COLLECT Clause) and the pages of chapter 14 (Explicit Cursor Declaration and Definition, Cursor Variable Declaration, OPEN Statement, OPEN FOR Statement, FETCH Statement, CLOSE Statement, Named Cursor Attribute, Cursor FOR LOOP Statement, EXECUTE IMMEDIATE Statement, RETURNING INTO Clause). What no page tells was measured on Oracle AI Database 26ai Free 23.26.4. The cases are in crates/cobaltite-plsql/tests/cases/cursors.toml; the interpreter runs them with its SQL on the database, and agrees with Oracle in each.

- **Cursor attributes.**
  - On an open cursor before the first fetch, `%ISOPEN` is TRUE, `%FOUND` and `%NOTFOUND` are NULL, and `%ROWCOUNT` is 0. After a fetch they are TRUE/FALSE and the rows fetched; after a failed fetch `%FOUND` is FALSE, `%NOTFOUND` TRUE, and `%ROWCOUNT` stays as it was.
  - On a cursor which is not open, `%ISOPEN` is FALSE and `%FOUND`, `%NOTFOUND` and `%ROWCOUNT` raise INVALID_CURSOR (ORA-01001); FETCH and CLOSE of a cursor which is not open do too.
  - OPEN of a cursor which is open is ORA-06511 with two ORA-06512 lines of the OPEN statement (measured).
- **Cursor variables.** A weak REF CURSOR and SYS_REFCURSOR open with a static query or a dynamic string `[USING ...]`; a cursor variable is reopened by OPEN FOR. After `cv2 := cv; OPEN cv; CLOSE cv;`, `cv2%ISOPEN` is TRUE while FETCH through `cv2` raises ORA-01001 (measured).
- **Strong REF CURSOR RETURN.**
  - `TYPE t IS REF CURSOR RETURN r`: `r` must be a record type; another type is PLS-00362 at REF with the compilation terminated, and an undeclared name is PLS-00201 at it with the compilation terminated (measured).
  - A static `OPEN cv FOR SELECT ...` checks the number of columns and whether each can be assigned to the matching field: PLS-00382 at the SELECT, with `PL/SQL: SQL Statement ignored` at OPEN. NUMBER and VARCHAR2 convert to each other, while DATE into NUMBER is PLS-00382; DATE into DATE and DATE into VARCHAR2 work (measured). A dynamic `OPEN cv FOR` a strong cursor is PLS-00455 at the cursor variable, with `PL/SQL: Statement ignored` at OPEN (measured).
  - Assignment and parameters: a weak cursor variable (including SYS_REFCURSOR) and a strong one fit each other; two strong types fit only when they are the same declared type, even with the same RETURN record (PLS-00382 at the value for an assignment or RETURN, PLS-00306 in a call; measured).
  - FETCH INTO a record with another number of fields than the RETURN record is PLS-00394 at FETCH with `PL/SQL: SQL Statement ignored` (measured).
- **BULK COLLECT in FETCH.**
  - `FETCH c BULK COLLECT INTO collections [LIMIT n]` replaces each target collection with the values of its column; nested tables, varrays and associative arrays by PLS_INTEGER work, also several targets. `%ROWCOUNT` counts all rows fetched so far. `%FOUND` is TRUE when exactly LIMIT rows were fetched, and FALSE when the cursor ended before LIMIT or when there is no LIMIT; `%NOTFOUND` is its opposite; an empty fetch leaves the collection empty with COUNT 0 and `%ROWCOUNT` unchanged (measured).
  - LIMIT must be a number greater than zero: a text literal or NULL is PLS-00438 at FETCH (`value in LIMIT clause: ' NULL'` or `'x' use is invalid`, with `PL/SQL: SQL Statement ignored` at FETCH); LIMIT without BULK is PLS-00439 at FETCH; at run time 0 or a negative number is ORA-06502 and a NULL variable is ORA-06500 (measured).
  - A scalar target is PLS-00497 at the target alone; an associative array by VARCHAR2 key is PLS-00657 at the target alone; a weak cursor variable whose query has another number of columns is ROWTYPE_MISMATCH ORA-06504 (measured).
  - `EXECUTE IMMEDIATE ... BULK COLLECT INTO ... [USING ...]` also works, SQL%ROWCOUNT is the rows; LIMIT there is a syntax error (PLS-00103). `OPEN FOR` a static query with BULK COLLECT or INTO is rejected by Oracle's SQL parser (ORA-03049), and the interpreter refuses it.
- **Cursor variable FOR loops.** `FOR r IN cv` over a strong cursor variable takes its RETURN record type; over a weak cursor variable an explicit iterand type (a record or a scalar such as NUMBER) is needed, else PLS-00859 at the cursor variable with Statement ignored at FOR (measured). A scalar iterand takes a one-column query, a record iterand needs as many fields as the query has columns; a mismatch is ROWTYPE_MISMATCH ORA-06504, which Oracle does not let any exception handler catch (measured, unlike FETCH). An unopened cursor variable is ORA-01001. After the loop a cursor variable stays open, with `%ROWCOUNT` the rows fetched and `%FOUND` FALSE after the final failed fetch (measured); an explicit cursor is closed.
- **Errors of the compilation.**
  - An undeclared cursor is PLS-00201 at its name with `PL/SQL: SQL Statement ignored`; a variable which is not a cursor is PLS-00456; OPEN of a cursor variable without FOR and OPEN FOR of an explicit cursor are PLS-00382; `c%BOGUS` is PLS-00208; `v%ISOPEN` of a non-cursor is PLS-00324.
  - Wrong cursor arguments are PLS-00306 at the cursor name (missing or extra), and a FETCH whose targets differ from the columns is PLS-00394 at the statement. A size in the type of a cursor parameter is PLS-00103 at `(` (measured).
  - FETCH into a record: a record among more than one target is PLS-00597 at the record (`expression 'R' in the INTO list is of wrong type`), with SQL Statement ignored at the statement; an explicit cursor or a strong cursor variable whose row has not as many fields as the record is PLS-00394 at FETCH (measured).
  - OUT and IN OUT in USING with INTO or OPEN FOR a string are PLS-00254 at the mode keyword, with `PL/SQL: Statement ignored` at the statement (measured).
  - `FOR r IN cv` over a weak cursor variable without an iterand type is PLS-00859 at the variable, with Statement ignored at FOR (measured).
- **Dynamic SQL.**
  - A SELECT without INTO never runs: SQL%ROWCOUNT is 0 and SQL%FOUND is FALSE (measured). DML and DDL return their row count; a dynamic PL/SQL block sets SQL%ROWCOUNT to 1 (measured).
  - Repeated placeholder names in a dynamic SQL statement are separate positional binds; in a dynamic PL/SQL block the same name is one bind variable (LR 23, ch. 8, "Repeated Placeholder Names in Dynamic SQL Statements"; measured).
  - A missing bind is ORA-01008 and an extra bind is ORA-01006 (measured).
  - An IN bind written by a dynamic block or bound at a RETURNING position is ORA-06536; an OUT bind read by the block or bound at an input position is ORA-06537. Oracle checks the modes before the block runs, also in an untaken branch (measured).
  - An uncaught error of a dynamic PL/SQL block has its own ORA-06512 line and then that of the enclosing EXECUTE IMMEDIATE (measured: ORA-01476 has two lines).
- **Dynamic DML RETURNING INTO.** More than one returned row assigns the first row to the target and raises TOO_MANY_ROWS; handled, SQLERRM is `ORA-01422: exact fetch returned more than the requested number of rows DML Returning: Too many rows`; unhandled, Oracle gives `... rows (1)` with no ORA-06512 line (measured). No row leaves the target unchanged and SQL%ROWCOUNT 0 (measured).
- **Cursor FOR loops with answers.** The columns of the implicit record come from DBMS_SQL describe with a database; with answers only, they come from an answer with `columns` (docs/using/input/interpreters.md, "The interpreter of PL/SQL"), and without one the loop is refused.
- **BULK COLLECT into collections of records** (LR 23, ch. 13, "BULK COLLECT Clause"; measured on Oracle Free 23.26.4, 2026-12-21). The cases are in bulk_records.toml.
  - `SELECT ... BULK COLLECT INTO` a collection of records, `FETCH ... BULK COLLECT INTO ... [LIMIT n]` and `EXECUTE IMMEDIATE ... BULK COLLECT INTO ... [USING ...]` give each row as one record of the collection, its fields by position, converted as an assignment converts them; nested tables, varrays and associative arrays by PLS_INTEGER replace their elements, and no row leaves the collection empty (`%ROWCOUNT` and `%FOUND` are those of the scalar BULK COLLECT).
  - A collection of records is the record target of SELECT INTO: fewer or more columns than its fields are ORA-00913 or ORA-00947 at the token after the INTO list; with another target of SELECT INTO it is PLS-00494 with ORA-03056 at it, with another target of FETCH PLS-00597 at it with SQL Statement ignored at FETCH, and with another target of EXECUTE IMMEDIATE PLS-00597 with Statement ignored. An explicit cursor or a strong cursor variable whose row has not as many fields as the record is PLS-00394 at FETCH (measured).
  - FETCH BULK COLLECT checks the column types of an explicit cursor against the elements or fields: NUMBER, DATE, RAW, ROWID and BOOLEAN into one another and BOOLEAN into a text are PLS-00386 at the first target with SQL Statement ignored at FETCH; a text goes into a NUMBER, a DATE, a RAW or a ROWID and converts when it runs, and NUMBER, DATE, RAW and ROWID go into texts (measured).
  - A cursor variable whose query has other columns than the targets: opened FOR a static query, ROWTYPE_MISMATCH ORA-06504 into collections of scalars; opened FOR a string, fewer columns are ORA-01007 `Reference to a variable not in SELECT clause.`, and more are ORA-00932 with no types into a collection of records; EXECUTE IMMEDIATE ... BULK COLLECT is ORA-01007 for fewer columns and ORA-00932 with no types for more (measured). Other combinations are refused.
  - At run time: more rows than a varray's limit is ORA-22165 `given index [N] must be in the range of [1] to [L]`, of scalars and records alike; a text or RAW too long, or a DATE into a short VARCHAR2, is ORA-06502 "Bulk Bind: Truncated Bind"; a NUMBER beyond the precision of its element or field is ORA-06502 "Bulk bind: Error in define" (measured).
  - Refused: a collection of records with a field which cannot take a column (a record, a collection); a column converted to or from BOOLEAN (a NUMBER is FALSE for 0 and TRUE otherwise, a BOOLEAN is 1 or 0 and TRUE or FALSE in a text, and texts true, yes, Y, on and 1 are TRUE, ORA-61800 for another text; measured), which is not done here; and a value which does not convert (ORA-01722 with ORA-03302 details, ORA-01858, ORA-01465 and ORA-61800 in Oracle).
- **Refused.** OPEN FOR of a static query with USING, BULK COLLECT or INTO (Oracle's SQL parser rejects them with ORA-03049).

<a id="plsql-host-tables"></a>
## PL/SQL: host tables in a block on Oracle Database Free 23.26

The interpreter follows "Host Tables and PL/SQL" of the Pro\*COBOL Programmer's Guide 10.2 (6-10 to
6-13): a host table passed to a block is a PL/SQL table of `INDEX BY BINARY_INTEGER`, whose elements
1 to n are those of the host table, and the block gives back as many elements as the PL/SQL table
has after it. What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21)
with dynamic SQL Method 2, `ARRAYLEN ... EXECUTE`, and the array binds of the database path
(crates/cobaltite-description/src/sql/oracle.rs); apps/cobaltite-cli/tests/oracle/hosttab runs with
the interpreter and with the database.

- **The types of the elements** are those of the binds before T0387, which binds a CHARF element as a
  CHAR of its bytes (19c, 6.6 GUID-F737A34F; the interpreter too since T0391): NUMBER for a numeric
  host table, CHAR(2000) for a PIC X (CHARF) one (Pro\*COBOL Programmer's Guide 10.2, 6-11, Table 6-1), VARCHAR2(8000) for
  PICX=VARCHAR2. A CHAR element keeps the length of the value which OCI gave it (`LENGTH(:1(3))` of
  "C" is 1) and of a copy from another element of the same table; an assignment of any other value
  pads it to 2000 characters.
- **An index outside 1 to n:** reading it is ORA-01403 no data found, with ORA-06512 at line 1;
  writing it is ORA-06513 "PL/SQL: index for PL/SQL table out-of-range for host language array",
  raised after the block ended (a handler of the block does not take it), and no bind variable is
  given back then.
- **Statements of SQL in the block** take `:1(i)` as a value (`SELECT LENGTH(:1(2)) INTO :2 FROM
  DUAL`), and `SELECT 42 INTO :1(1) FROM DUAL` takes it as a target.
- **OCI, not the manual:** a CHAR element after the first padded to 2000 characters while the first
  is not gives ORA-01405 "The fetched column returned a NULL value" at the end of the block, also
  for `SELECT ... INTO` an element after the first, and for a VARCHAR2 table. The interpreter keeps
  the semantics of PL/SQL there; the difference is open (T0008).

## PL/SQL: DBMS_OUTPUT on Oracle Database Free 23.26

The interpreter follows the chapter DBMS_OUTPUT of the PL/SQL Packages and Types Reference 23 ("PTR"). Where the chapter is silent, or says otherwise, it does what Oracle AI Database 26ai Free 23.26.4 did when measured on 2026-12-20. The cases are in crates/cobaltite-plsql/tests/cases/dbms_output.toml; what holds from block to block is in tests/sessions.rs.

- **The buffer is of the session.** Each connection of `[database] plsql = "interpreter"` has its own, and a new connection begins a new one.
  - A new session has it disabled: PUT_LINE, then GET_LINE, gives status 1 where nothing called ENABLE (measured in SQL*Plus without SET SERVEROUTPUT).
  - What one block puts, a later block gets; DISABLE holds for the later blocks.
- **Where Oracle does otherwise than the chapter.**
  - The parameter of PUT and PUT_LINE is `A`, not `ITEM`: `PUT_LINE(a => 'x')` runs, and `PUT_LINE(item => 'x')` is PLS-00306. Named arguments are refused.
  - "DBMS_OUTPUT Rules and Limits" says that the largest buffer is unlimited, but ENABLE(2000000) gives a limit of 1000000, as the ENABLE Usage Notes say.
- **Where the chapter is silent.**
  - ENABLE takes 2000 for a smaller size, and its text (`ENABLE('3000')`); a second ENABLE keeps the lines.
  - Only the bytes of the text count for the limit, not the ends of the lines: with ENABLE(2000), 2000 PUTs of one character fit, or 222 PUT_LINEs of 9.
  - Any GET_LINE, also one which gets nothing, makes the next PUT, PUT_LINE or NEW_LINE discard the lines not got and the line which PUT began.
  - PUT_LINE of NULL or '' is an empty line, which GET_LINE gives as NULL with status 0.
  - Disabled, GET_LINE gives NULL and 1.
  - Numbers, dates and intervals are put as text by their default formats.
  - GET_LINE into a NUMBER converts the line (`' 12 '` is 12; 'x' is ORA-06502 at the line of the call).
- **GET_LINES.** Its lines argument is DBMS_OUTPUT.CHARARR (TABLE OF VARCHAR2(32767) INDEX BY BINARY_INTEGER) or SYS.DBMSOUTPUT_LINESARRAY (VARRAY(2147483647) OF VARCHAR2(32767)).
  - numlines is rounded half away from zero; 0, a negative or NULL get nothing. The lines got are 1 to m of the collection; when fewer were there than asked, a NULL follows them at m+1, and when as many were there as asked there is none. The collection replaces the old one, and numlines gets m.
  - Disabled, m is 0 and the collection is empty. A GET_LINES with numlines 0 or less does not make the next PUT discard the older lines, as one with numlines more than 0 does.
  - A collection of another type is PLS-00306 at the call, and a literal numlines PLS-00363 at the literal.
- **Errors of the compilation**, each with "Statement ignored" at the call:
  - PLS-00306 at the name, for a wrong number of arguments or a BOOLEAN.
  - PLS-00363 at each literal for an OUT parameter of GET_LINE, with one "Statement ignored" after all of them.
  - PLS-00302 at a name which the package does not have; PLS-00221 for the package alone; PLS-00222 with the last name for a procedure called as a function.
  - A variable called as a function is also PLS-00222, as the variable hides the function of its name.
- **Errors raised inside the package**, with the ORA-06512 lines of SYS.DBMS_OUTPUT before that of the call:
  - The buffer full is ORA-20000 "ORA-20000: ORU-10027: buffer overflow, limit of N bytes", with package lines 32 and 145 (and 167 after them for PUT_LINE).
  - A line of more than 32767 bytes is ORA-20000 "ORA-20000: ORU-10028: line length overflow, limit of 32767 bytes per line", with lines 32 and 139 (and 167 after them for PUT_LINE).
  - GET_LINE into a variable too short is ORA-06502 "character string buffer too small" with line 222 and the Help line.
  - ORA-20000 has no Help line.

<a id="plsql-dbms-random"></a>

## PL/SQL: DBMS_RANDOM on Oracle Database Free 23.26

The interpreter follows the chapter DBMS_RANDOM of the PTR 23. Where the chapter is silent or says otherwise, it does what Oracle AI Database 26ai Free 23.26.4 did when measured on 2026-12-21. The cases are in crates/cobaltite-plsql/tests/cases/dbms_random.toml. The manual fixes the ranges and that a seed repeats a sequence, not the values; the generator here is SplitMix64, kept in the session.

- **VALUE** gives a NUMBER in [0, 1), as `DBMS_RANDOM.VALUE` or `VALUE()`. `VALUE(low, high)` gives a number in [low, high), also when low is greater than high (the bounds are swapped); `VALUE(5, 5)` is 5; a numeric text is converted (`VALUE('1', '2')`); a NULL bound gives NULL. **NORMAL** gives a NUMBER of the standard normal distribution, and **RANDOM** a BINARY_INTEGER in [-2^31, 2^31).
- **STRING(opt, len)** gives a string of len characters, with len rounded half away from zero; 0 or a negative gives NULL, and more than 4000 gives 4000 characters.
  - The option is a CHAR in any case: u or U A-Z (also the default for an unknown option or NULL), l or L a-z, a or A A-Z and a-z, x or X 0-9 and A-Z, p or P printable ASCII from 32 to 126. A number is taken as text (1 is the default).
  - A NULL length is ORA-06502 "PL/SQL: value or conversion error" inside SYS.DBMS_RANDOM at line 211, with the line of the call and the Help line after it; a text length which is no number is ORA-06502 "character to number conversion error" at the call.
- **SEED** has two overloads, a number and a text of at most 2000 bytes. The same seed gives the same sequence; `SEED(1.5)` is `SEED(2)` (rounded); a text seeds by its characters. A text longer than 2000 bytes is ORA-06502 "character string buffer too small" inside SYS.DBMS_RANDOM at line 26. `INITIALIZE(n)` seeds and gives the same sequence as `SEED(n)`; `TERMINATE` leaves a generator which initializes itself again on the next call.
- **Compilation errors**, each with "Statement ignored" at the call: PLS-00306 at the name for a wrong number or type of arguments (VALUE with one argument, NORMAL(1), RANDOM(1), STRING(TRUE, 2), SEED(TRUE), TERMINATE(1)); PLS-00307 at the name for `SEED(NULL)`, which both overloads take; PLS-00222 at the name for SEED called as a function; PLS-00302 at the component for a name DBMS_RANDOM does not have. Called as a statement, VALUE is PLS-00306 and NORMAL, RANDOM and STRING are PLS-00221 with their name. Without parentheses in an expression, VALUE, NORMAL and RANDOM are their value, STRING is PLS-00306 at STRING, and SEED is PLS-00306 at SEED.
- **Not done yet, and refused:** the other packages; UTL_RAW and DBMS_LOB are in the next sections.

<a id="plsql-utl-raw"></a>

## PL/SQL: UTL_RAW, HEXTORAW and RAWTOHEX on Oracle Database Free 23.26

The interpreter follows chapter UTL_RAW of the PTR 23, and HEXTORAW and RAWTOHEX of the SQL Language Reference 23. Where the pages are silent or differ, it does what Oracle AI Database 26ai Free 23.26.4 did when measured on 2026-12-21. The cases are in crates/cobaltite-plsql/tests/cases/utl_raw.toml, run on Oracle as well. A RAW is its hexadecimal characters in upper case in `Value::Text` (the `RAW(n)` variable of static SQL, at most 32767 bytes).

- **HEXTORAW(c) and RAWTOHEX(r).** Hex digits in either case, odd length with a 0 in front (`HEXTORAW('ABC')` is 0ABC); empty text or NULL is NULL; a number or date is its default text; HEXTORAW of a RAW gives it back; RAWTOHEX takes text as its hex characters (`RAWTOHEX('abc')` is 0ABC); named arguments are `c` and `r`. Invalid hex is ORA-06502 "PL/SQL: value or conversion error: hex to raw conversion error" at the call, with no SYS.UTL_RAW line; RAWTOHEX of more than 16383 bytes is ORA-06502 "character string buffer too small". `LENGTH(HEXTORAW('A1B2'))` and LENGTHB are 4; UTL_RAW.LENGTH is 2.
- **Casts to and from texts.** CAST_TO_RAW(c) takes the bytes of text in the database character set (UTF-8: 'é日' is C3A9E697A5), a number or date as its text, a RAW as its hex characters, and gives NULL for NULL or empty. CAST_TO_VARCHAR2(r) decodes UTF-8 (C3A9 is 'é', a NUL byte is kept); CAST_TO_NVARCHAR2(r) decodes AL16UTF16 big-endian. Bytes which are not valid UTF-8 or AL16UTF16 are refused (Oracle keeps bytes which are not valid UTF-8 in a VARCHAR2, which a text of UTF-8 cannot).
- **Bytes.** LENGTH, SUBSTR, REVERSE, CONCAT of 0 to 12 RAWs, BIT_AND, BIT_OR, BIT_XOR, BIT_COMPLEMENT, COMPARE, COPIES, OVERLAY, TRANSLATE, TRANSLITERATE and XRANGE are the chapter's pages.
  - SUBSTR: negative pos from the end, 0 as 1, pos and len rounded; pos outside or len 0, negative or beyond is VALUE_ERROR at line 380. REVERSE of NULL or empty is at line 307.
  - CONCAT ignores NULL and empty items, gives NULL when none is left, and more than 32767 bytes is ORA-06502 "raw variable length too long" at line 216. BIT_AND, BIT_OR and BIT_XOR take the length of the longer operand and copy its tail; a NULL or empty operand gives NULL. BIT_COMPLEMENT is the complement of every byte.
  - COMPARE pads with the first byte of pad (default 00) and gives 0 or the 1-based position of the first difference; NULL and empty are of length 0. COPIES rounds n half away from zero; n below 1 or more than 32767 bytes is at line 290, and n beyond 32 bits is ORA-01426 with line 290.
  - TRANSLATE maps each byte by its first place in from_set, drops one whose place has no byte of to_set, and copies the rest; NULL or empty of r, from_set or to_set is at line 258. TRANSLITERATE keeps the length, replaces a byte of from_set (default 00 to FF) which has no byte in to_set by the first byte of pad (default 00), and is at line 269 for NULL or empty r.
  - OVERLAY pads target with the first byte of pad (default 00) to pos-1 and to pos-1+len, writes the first len bytes of overlay padded with that byte, and rounds pos (default 1) and len (default the length of overlay); NULL or empty overlay, target NULL, pos below 1, len below 0 or a result over 32767 is at line 281. XRANGE gives the inclusive range of first bytes from start_byte (default 00) to end_byte (default FF), wrapping from FF to 00.
- **Binary casts.** CAST_FROM_BINARY_INTEGER and CAST_TO_BINARY_INTEGER: BIG_ENDIAN is 1, LITTLE_ENDIAN 2, MACHINE_ENDIAN 3 (little endian here); a number is rounded half away; CAST_TO takes 1 to 4 bytes (more is at line 406) and fills the high bytes with 0; an endianess outside 1 to 3 is at line 416 and 406; a value outside 32 bits in CAST_FROM is ORA-01426 at the call; a NULL number, raw or explicit endianess gives NULL.
  - CAST_FROM_NUMBER uses the binary form of a NUMBER (0 is 80, 1 C102, -1 3E6466, 123.45 C202182E, -123.45 3D644E3866); CAST_TO_NUMBER of bytes which are not a NUMBER is at line 388.
  - CAST_FROM_BINARY_FLOAT and CAST_FROM_BINARY_DOUBLE are the IEEE bits of the value; CAST_TO_BINARY_FLOAT and CAST_TO_BINARY_DOUBLE take the first 4 or 8 bytes (fewer is at lines 426 and 446) and give the decimal which TO_CHAR gives after conversion to NUMBER (1.5, .100000001, .10000000000000001); an endianess outside 1 to 3 is at lines 436 and 456 for the FROM ones. NaN and infinity from bytes are refused.
- **CONVERT(r, to_charset, from_charset).** AL32UTF8 or UTF8, WE8ISO8859P1 and US7ASCII: E9 in WE8ISO8859P1 gives C3A9 in AL32UTF8 and back; an unknown character set is ORA-06502 at line 327; other character sets are refused.
- **Compilation errors**, each with "Statement ignored" at the statement (and where the call begins): PLS-00302 at the component for a name UTL_RAW does not have (CAST_FROM_RAW); PLS-00306 at the call for a wrong number or family of arguments, once per bad positional argument and once for a bad named one; PLS-00703 at the call for a named argument twice; PLS-00312 at the argument after a named one; PLS-00226 for the package as a value; PLS-00221 with the last name for the package or a function as a statement; PLS-00306 for RAWTOHEX of a number or HEXTORAW with no argument.
- **Refused:** CAST_TO_VARCHAR2 of bytes which are not UTF-8, CAST_TO_NVARCHAR2 of odd or invalid AL16UTF16, BINARY_FLOAT and BINARY_DOUBLE values which are NaN or infinite, character sets other than those above, and BINARY_FLOAT or BINARY_DOUBLE values as arguments of CAST_FROM_BINARY_FLOAT and CAST_FROM_BINARY_DOUBLE.

<a id="plsql-session-functions"></a>

## PL/SQL: USER, UID, SYS_CONTEXT and SYS_GUID on Oracle Database Free 23.26

The interpreter follows USER, UID, SYS_CONTEXT (with Table 18, "USERENV Parameters") and SYS_GUID of chapter 7 of the SQL Language Reference 23. What the pages leave open was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21). The cases are in crates/cobaltite-plsql/tests/cases/session.toml, run on Oracle as well; those with `database = true` run the interpreter with the database too.

- **The values.** With a database the interpreter asks it (`SELECT USER FROM DUAL`, `UID`, `RAWTOHEX(SYS_GUID())`, `SYS_CONTEXT(:1, :2)`). Without one they come from `[database.session]` (input.md). Two are derived, as the manual names the same user: SESSION_USER is USER and SESSION_USERID is UID ("The name of the session user (the user who logged on)" and "The identifier of the session user", Table 18; USER and UID name the session user). No other parameter is derived: CURRENT_USER and CURRENT_SCHEMA change in definer's rights units and with ALTER SESSION, so they are not the session user by any page.
- **The parameters of USERENV.** The names of Table 18, each measured: 91 are taken. CURRENT_SQLn is CURRENT_SQL1 to CURRENT_SQL7 (0 and 8 are ORA-02003). CONNECTION_CLASS, in the table, is ORA-02003 on 23.26.4. Any other name is ORA-02003 "invalid USERENV attribute", with `ORA-06512: at "SYS.STANDARD", line 476` without a length and line 544 with one. The attribute is not trimmed (`' CURRENT_SCHEMA '` is ORA-02003); its case does not matter.
- **The namespace.** USERENV in any case; `' USERENV '` and a namespace which has no context give NULL in a database. Without a database another namespace is refused: its contexts are created in the database.
- **The length** (third argument, default 256 bytes):
  - It is converted first: `SYS_CONTEXT(NULL, 'X', 'x')` and `SYS_CONTEXT('USERENV', 'NOPE', 'x')` are ORA-01722.
  - ORA-01722 names a character: `'x'` names x, `2.6` names the point, `'3 '` the space; a number beyond 32 bits names its first character (`'2147483648'` names 2, `1e10` names 1). Spaces before it and a sign are taken (`' 3'`, `'+3'`). The message is `ORA-01722: unable to convert string value containing 'c' to a number: ` with a space at the end, then `ORA-03302: (ORA-01722 details) invalid string value: t`, then line 544 of SYS.STANDARD. SQLERRM has the first line only.
  - NULL gives NULL. 1 to 4096 keep that many bytes; 0, a negative number and 4097 give NULL. The manual says 1 to 4000, with the default for other values; PL/SQL on 23.26.4 does not do that.
  - NULL namespace or attribute gives NULL, after the length is converted.
- **SYS_GUID** is a RAW of 16 bytes: `LENGTH(v)` of a `RAW(16)` is 32, as of its hexadecimal characters. Into a VARCHAR2 it is 32 hexadecimal characters; into a `RAW(15)` it is ORA-06502 "raw variable length too long"; into a NUMBER, a DATE or a CLOB it is PLS-00382.
- **Compilation errors**, each with "Statement ignored" at the statement:
  - PLS-00306 at the name for an argument to USER, UID or SYS_GUID, for SYS_CONTEXT with one or four arguments, with a BOOLEAN, without parentheses, or with `length =>` (only `namespace =>` and `attribute =>` are named, in any order).
  - PLS-00221 for any of them as a statement; PLS-00321 for `USER := 'x'`; PLS-00382 for UID into a DATE and SYS_CONTEXT into a BOOLEAN.
  - SESSION_USER and CURRENT_SCHEMA alone are PLS-00201: they are parameters, not functions.
  - A local variable named USER hides the function. STANDARD.USER and SYS.STANDARD.USER are the function.
- **At run time:** USER into a NUMBER is ORA-06502 "character to number conversion error", into a VARCHAR2 too short "character string buffer too small".

<a id="plsql-time-zones"></a>

## PL/SQL: time zones on Oracle Database Free 23.26

The interpreter follows the SQL Language Reference 23 ("SQL LR"): "Datetime and Interval Data Types" (2-18 to 2-21), "Datetime/Interval Arithmetic" (Table 2-5, 2-23), "Datetime Expressions" (AT TIME ZONE), "TIMESTAMP Literals" (2-67), the format elements TZH, TZM, TZD and TZR (Table 2-18, 2-97 to 2-100) and EXTRACT (7-220); the functions CURRENT_TIMESTAMP, LOCALTIMESTAMP, SYSTIMESTAMP, SESSIONTIMEZONE, DBTIMEZONE, TZ_OFFSET, FROM_TZ and SYS_EXTRACT_UTC of chapter 7; and PL/SQL Language Reference 23, ch. 3. What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-21), in a new session and after `ALTER SESSION SET TIME_ZONE = '+02:00'` and `'-03:30'`. The cases are in crates/cobaltite-plsql/tests/cases/timezone.toml (run by Oracle too) and crates/cobaltite-plsql/tests/sessions.rs (the sessions at `+02:00` and `-03:30`).

- **Time zones of a session.** A new session has SESSIONTIMEZONE `+00:00` and DBTIMEZONE `+00:00`. A block reads both from the database once, when its text has a word of time zones; without a database they are `+00:00`. A session set to another offset is read too.
- **Offsets only; regions need the time zone file of the database, which the interpreter does not have.**
  - Oracle Database Free 23.26.4 has `timezlrg_46.dat` (version 46, `V$TIMEZONE_FILE`).
  - Measured: `TIMESTAMP '2024-07-10 03:30:00 US/Eastern'` has TZH:TZM `-04:00`, TZD `EDT` and TZR `US/EASTERN`, and `TZ_OFFSET('US/Eastern')` is `-05:00` on 2026-12-21: the offset of a region is a question to that file, and so is which names exist (`TZ_OFFSET('Foo/Bar')` is ORA-01882).
  - So the interpreter refuses a region (a zone text which begins with a letter) where its offset is wanted: a TIMESTAMP literal, a text converted to TIMESTAMP WITH TIME ZONE, FROM_TZ, TZ_OFFSET, AT TIME ZONE, and a session or database time zone region (SESSIONTIMEZONE and DBTIMEZONE themselves still give their text). The refusal gives the reason.
- **Offsets of a literal:** `[+|-]h:m` of one or two digits each, from `-15:59` to `+15:00`; anything else is PLS-00166 at TIMESTAMP (`+05`, `05:00`, `+05:60`, `+001:00`, `+16:00`). `TIMESTAMP '2024-01-01 00:00:00+5:3'` without a blank is `+05:03`; `-00:00` is `+00:00`.
- **Offsets of a text** (TZ_OFFSET, FROM_TZ and AT TIME ZONE give the same for each):
  - Taken: blanks before, a sign or none, blanks, the hours, blanks, a colon and the minutes, each of any number of digits: `05:00`, ` +05:00`, `+ 05:00`, `+05 :00` and `+001:00` are offsets, `5:3` is `+05:03`, `0:30` `+00:30`, `12:5` `+12:05`, `-0:0` `+00:00`. TZ_OFFSET writes the offset as `+05:00`.
  - Errors: an hour above 15 is ORA-01874 (`+16:00`); minutes above 59, above 0 with a positive 15, or left out are ORA-01875 (`+15:01`, `15:01`, `+5:`; `-15:59` is taken); something after the minutes is ORA-01878 (`+05:00 `, `+05:00:00`, `+05:30x`); hours without a colon are ORA-01861 (`5`, `+5`, and a number: `TZ_OFFSET(1)`, `a AT TIME ZONE 1`); a text which begins with neither a sign, a digit nor a letter is ORA-01882 (`*`, `:30`).
  - Other forms were not measured and are refused.
- **Values and precision.**
  - A TIMESTAMP WITH TIME ZONE holds a wall clock and its offset; a TIMESTAMP WITH LOCAL TIME ZONE holds the instant in UTC and shows in the session's time zone; a TIMESTAMP holds a wall clock without a zone.
  - A variable writes the digits of its precision (a TIMESTAMP(3) WITH TIME ZONE variable writes three, and so does its CAST to VARCHAR2); an expression writes nine (a sum, a function, AT TIME ZONE, a CAST to a datetime, a literal with or without a zone). FF without digits in TO_CHAR writes nine digits, TO_CHAR without a format the digits of the value. A value is rounded to the precision of the variable it goes into.
  - A TIMESTAMP(0) of any kind is written without the decimal point (`01-JAN-24 12.00.01 AM`, `... AM +03:00`).
  - The default format of a TIMESTAMP WITH TIME ZONE is NLS_TIMESTAMP_TZ_FORMAT `DD-MON-RR HH.MI.SSXFF AM TZR`; of a TIMESTAMP WITH LOCAL TIME ZONE and of a TIMESTAMP `DD-MON-RR HH.MI.SSXFF AM`, the session's wall clock for WITH LOCAL TIME ZONE.
- **Conversions.**
  - TIMESTAMP WITH TIME ZONE := a DATE or a TIMESTAMP takes the wall clock and the session's offset; := TIMESTAMP WITH TIME ZONE keeps its offset; := TIMESTAMP WITH LOCAL TIME ZONE takes the session's wall clock and offset.
  - TIMESTAMP := a TIMESTAMP WITH TIME ZONE is its wall clock; := TIMESTAMP WITH LOCAL TIME ZONE is the session's wall clock. A DATE takes the same wall clock.
  - TIMESTAMP WITH LOCAL TIME ZONE := a DATE or a TIMESTAMP is the instant in the session's zone; := TIMESTAMP WITH TIME ZONE the instant of its offset.
  - A text into a TIMESTAMP WITH TIME ZONE is read by `DD-MON-RR HH.MI.SSXFF AM TZR`, and without a zone takes the session's (`-03:30` in a session at `-03:30`). A text into a TIMESTAMP WITH LOCAL TIME ZONE is read by the format of a TIMESTAMP in the session's zone; with a zone it is ORA-01830, also in a CAST.
- **Comparisons and arithmetic.**
  - A comparison of any two of DATE, TIMESTAMP, TIMESTAMP WITH TIME ZONE and TIMESTAMP WITH LOCAL TIME ZONE is by the instant, a DATE or a TIMESTAMP in the session's zone (`2024-03-10 01:30:00 +05:30` = `TIMESTAMP '2024-03-09 20:00:00'` in a session at `+00:00`).
  - A text compared with a TIMESTAMP WITH TIME ZONE is read by its default format (`TIMESTAMP '...' +05:30 = '10-MAR-24 01.30.00.000000 AM +05:30'`); with a TIMESTAMP WITH LOCAL TIME ZONE as a text into one (`l = '10-MAR-24 03.30.00.000000 AM'` is TRUE in a session at `+02:00` for `l` of 01:30 UTC).
  - A TIMESTAMP WITH TIME ZONE plus or minus an interval keeps its zone, and a TIMESTAMP WITH LOCAL TIME ZONE its kind; a TIMESTAMP plus days is a DATE of the wall clock (`2024-03-10 01:30 +05:30` plus 1 is `11-MAR-24`).
  - The difference of two datetimes is an INTERVAL DAY TO SECOND of their instants (`a - l` is `-000000000 05:30:00.000000000` for `a` at `+05:30` and `l` at `+00:00` of the same wall clock; `l - t` is `-000000000 03:30:00.000000000` in a session at `-03:30`).
- **Functions.**
  - SESSIONTIMEZONE, DBTIMEZONE, SYSDATE, CURRENT_DATE, CURRENT_TIMESTAMP, LOCALTIMESTAMP and SYSTIMESTAMP take no argument, with or without empty parentheses (`SESSIONTIMEZONE()` and `DBTIMEZONE()` compile); `CURRENT_TIMESTAMP(3)` is PLS-00306 at its name in PL/SQL. CURRENT_TIMESTAMP is a TIMESTAMP WITH TIME ZONE in the session's zone, LOCALTIMESTAMP a TIMESTAMP, SYSTIMESTAMP a TIMESTAMP WITH TIME ZONE, all with nine digits.
  - SYSDATE and SYSTIMESTAMP are the clock and the zone of the operating system of the database server, not DBTIMEZONE; CURRENT_DATE, CURRENT_TIMESTAMP and LOCALTIMESTAMP are that instant in the zone of the session (SQL Language Reference 19, ch. 7). The interpreter asks the database for each; without a database it takes the clock of the machine at `+00:00`. An answer which is no time with an offset is refused. Tests: `the_time_is_that_of_the_system_of_the_database`, and at Oracle `the_time_of_the_interpreter_is_that_of_the_database`.
  - A name SYSDATE of the block, a variable or a subprogram, goes before the function. With the prefix STANDARD or SYS.STANDARD it is the function.
  - FROM_TZ(timestamp, zone) gives a TIMESTAMP WITH TIME ZONE of that offset with the wall clock of the timestamp (its own for WITH TIME ZONE, the session's for WITH LOCAL TIME ZONE, a text by the format of a TIMESTAMP).
  - SYS_EXTRACT_UTC(datetime) gives the instant as a TIMESTAMP with nine digits; a DATE or a TIMESTAMP in the session's zone, a text by the default format of WITH TIME ZONE.
  - TZ_OFFSET(zone) gives the offset as text.
  - TZ_OFFSET, FROM_TZ and SYS_EXTRACT_UTC of a NULL argument are NULL, and so are `NULL AT TIME ZONE '+01:00'` and AT TIME ZONE NULL.
  - AT TIME ZONE gives a TIMESTAMP WITH TIME ZONE of the same instant in that zone, a DATE or a TIMESTAMP being in the session's zone; AT LOCAL is the session's zone. In a session at `-03:30`: `t AT TIME ZONE '+01:00'` of `2024-03-10 01:30:00` is `06:00 +01:00`, `a AT TIME ZONE SESSIONTIMEZONE` is `a` at `-03:30`, `a AT TIME ZONE DBTIMEZONE` at `+00:00`.
  - Compile errors of AT TIME ZONE, at the expression: a number or a BOOLEAN zone is PLS-00306 "wrong number or types of arguments in call to 'SYS_AT_TIME_ZONE'", a text PLS-00307 "too many declarations of 'SYS_AT_TIME_ZONE' match this call".
- **EXTRACT.**
  - Of a TIMESTAMP WITH TIME ZONE, YEAR to SECOND are the fields of the instant in UTC (`2024-03-01 01:30:00 +05:30` has month 2, day 29 and hour 20); TIMEZONE_HOUR and TIMEZONE_MINUTE those of its offset with the sign in both (`-3` and `-30` for `-03:30`); TIMEZONE_REGION and TIMEZONE_ABBR are `UNKNOWN` and `UNK`.
  - Of a TIMESTAMP WITH LOCAL TIME ZONE they are those of the session's wall clock and offset (in a session at `+02:00`, TIMEZONE_HOUR 2 and HOUR 3 for 01:30 UTC).
  - Of a TIMESTAMP or a DATE, a TIMEZONE_* field is PLS-00656 "field 'TIMEZONE_HOUR' not available in input argument" at the field, also of LOCALTIMESTAMP.
- **TO_CHAR.**
  - Of a TIMESTAMP WITH TIME ZONE: TZH writes the sign and two digits of the hours (`+05`, `-03`, `-00`), TZM two digits of the minutes without the sign, TZR the offset `+05:30`, and TZD nothing.
  - Of a TIMESTAMP WITH LOCAL TIME ZONE: TZR writes the session's offset and TZD nothing; TZH and TZM are ORA-01821.
  - Of a TIMESTAMP: TZR writes `+00:00` whatever the session's zone, TZD nothing; TZH and TZM are ORA-01821. Of a DATE all four are ORA-01821.
  - A vertical bar `|` in a datetime format is nothing, in TO_CHAR and TO_DATE (`'MI|SS'` writes `3000`); the other ASCII characters which are not letters are written as they are.
- **CAST.** Between DATE, TIMESTAMP, TIMESTAMP WITH TIME ZONE, TIMESTAMP WITH LOCAL TIME ZONE and text by the conversions above. A CAST to the type of its operand (TIMESTAMP WITH TIME ZONE to TIMESTAMP WITH TIME ZONE, TIMESTAMP to TIMESTAMP) is PLS-00382 at the operand; a precision in the type of a CAST (`TIMESTAMP(3) WITH LOCAL TIME ZONE`) is PLS-00103.
- **ROUND and TRUNC** of a TIMESTAMP WITH TIME ZONE or WITH LOCAL TIME ZONE give a DATE of the wall clock (TRUNC of `2024-03-01 01:30 +05:30` is 01-MAR-24, whose UTC instant is in February).
- **TIMESTAMP(10) WITH TIME ZONE** is PLS-00260 "Datetime/Interval constraints must be in range (0 .. 9)" at the precision.
- **Refused:** the time zone regions (above, with the reason), and the forms of an offset text which were not measured.

<a id="plsql-dbms-lob"></a>

## PL/SQL: DBMS_LOB on Oracle Database Free 23.26

The interpreter follows chapter DBMS_LOB of the PL/SQL Packages and Types Reference 23 ("PTR") for the temporary internal LOBs of a block. Where the chapter is silent, or says otherwise, it does what Oracle AI Database 26ai Free 23.26.4 did when measured on 2026-12-21. The cases are in crates/cobaltite-plsql/tests/cases/dbms_lob.toml.

- **The LOBs of a block.** A variable of CLOB, BLOB, NCLOB or BFILE is a locator; uninitialized, it is NULL. The interpreter keeps the units of an internal LOB in the variable itself (bytes of a BLOB, characters of a CLOB or NCLOB), so the LOBs it has are those a block makes.
  - CREATETEMPORARY makes an empty temporary LOB in a CLOB, BLOB or NCLOB variable, replacing what the variable had (also while that LOB is open). The cache is a BOOLEAN: NULL is ORA-06502 without a detail. dur is SESSION (10) or CALL (12), the default SESSION; another value is ORA-21560 at position 3, and a NULL dur ORA-06502.
  - A CLOB or NCLOB variable takes a VARCHAR2 or a text literal as a temporary LOB of its characters (`c := 'abc'`), a BLOB variable a RAW (`b := HEXTORAW('0AFF')`). The other way a CLOB or NCLOB goes into a text and a BLOB into a RAW, also as arguments of IN, OUT and IN OUT parameters and as values of functions (PL/SQL User's Guide 10.2, Table 3-1, "Implicit Conversions"; each pair measured). A BLOB and a text are PLS-00382.
    - A value of more than 32767 bytes is ORA-06502 without a detail; a shorter one which does not fit has the detail "character string buffer too small", a RAW "raw variable length too long".
    - NULL and EMPTY_CLOB() are NULL as a text. A temporary LOB which is empty is a text of no characters: NULL in a VARCHAR2, blanks in a CHAR(n).
    - A LOB which FREETEMPORARY freed is ORA-22275 "invalid LOB locator specified" there.
    - `||` with a CLOB on either side gives a new temporary CLOB, which can be longer than 32767 bytes (SQL Language Reference 19, ch. 4, Concatenation Operator). With an NCLOB or a national text it is an NCLOB (ch. 7, CONCAT, "equivalent to the concatenation operator"). A CLOB without characters beside a NULL gives a CLOB of length 0, not NULL; a freed one is ORA-22275.
    - A CLOB or an NCLOB which is NULL beside `||` leaves the other operand. Its type is still a CLOB, so it does not go where a CLOB does not convert, as into a NUMBER.
    - The CLOB of `||`, and any CLOB, goes where a VARCHAR2 is wanted: DBMS_OUTPUT.PUT_LINE (PL/SQL Language Reference 19, ch. 9, Example 9-16), the message of RAISE_APPLICATION_ERROR, UTL_RAW.CAST_TO_RAW, HEXTORAW, SEED and STRING of DBMS_RANDOM, a parameter of a cursor and an element of a collection. A BLOB goes where a RAW is wanted, also into RAWTOHEX, up to 16380 bytes (PL/SQL Language Reference 19, ch. 2).
    - EXECUTE IMMEDIATE and OPEN FOR take a CLOB or an NCLOB, also one longer than 32767 bytes (PL/SQL Language Reference 19, ch. 14). A freed one is ORA-22275.
    - EMPTY_CLOB() and EMPTY_BLOB() are LOBs which are not NULL. In DBMS_LOB they have the length 0 and are not open; what would change one is ORA-22275, also OPEN with LOB_READWRITE, CLOSE ORA-22289 and READ ORA-01403. OPEN read-only and CREATETEMPORARY take one, and FREETEMPORARY leaves it as it is.
    - TO_CLOB and TO_NCLOB take a text, a number, a date, a RAW (its hexadecimal characters), a CLOB or an NCLOB, and TO_BLOB a RAW, a text of hexadecimal characters or a BLOB. They give a new LOB, of NULL a NULL (SQL Language Reference 19, ch. 7). That of a CLOB by TO_CLOB, or of an NCLOB by TO_NCLOB, is as open as its argument; the others are not open. A BOOLEAN, and for TO_BLOB a CLOB or a number, is PLS-00306.
    - RAWTOHEX of a BLOB without bytes is NULL.
    - LENGTH and INSTR take a CLOB or an NCLOB, INSTR also as the substring, and count characters (SQL Language Reference 19, ch. 7). A character beyond U+FFFF counts as two. LENGTH of an empty CLOB is 0, and of a BLOB its bytes. INSTR from the position 0 is 0, an occurrence below 1 ORA-01428, a NULL argument NULL, and a BLOB PLS-00306. A freed LOB is ORA-22275.
    - A CLOB or an NCLOB compares as a nonpadded text in the database character set (SQL Language Reference 19, ch. 3, Comparison Operators, LIKE Operator; PL/SQL Language Reference 19, ch. 3, Comparison Operators). Measured on Oracle Database Free 23.26.4:
      - With a CHAR, a VARCHAR2, an NVARCHAR2, a CLOB or an NCLOB: C = 'banana' TRUE, C = 'banana ' FALSE, C < 'c' TRUE, Q = 'abc' TRUE, empty locators equal. So it does in IN, BETWEEN, LIKE (value or pattern) and as the selector of a CASE. A NULL locator or a NULL literal gives NULL, and a freed LOB is ORA-22275.
      - A comparison operator takes a RAW as its hexadecimal characters and a ROWID as its characters (PL/SQL User's Guide 10.2, Table 3-1): `C = HEXTORAW('41')` is TRUE for the CLOB '41'.
      - With a number, a BOOLEAN, a BLOB, a DATE, a TIMESTAMP, an INTERVAL, a cursor variable, a record or a collection, a comparison operator is PLS-00306 at the operator.
      - IN, BETWEEN and CASE take only a text, a CLOB or an NCLOB beside a CLOB. With another type on either side, also a RAW or a ROWID, IN and NOT IN are PLS-00383, BETWEEN PLS-00392, and the CASE expression and statement PLS-00615, each where the first value or the selector begins, whose text the message has (`C`, `1`, `(C)`, `||(C, 1)`, `UPPER(C)`). One such element of a list is enough: `C IN ('1', TRUE)`.
      - A BOOLEAN there gives the same errors with a number or a text as the first value: `1 IN (TRUE)`, `V BETWEEN TRUE AND '1'`. As the first value beside a NUMBER or a VARCHAR2 it is compared after a conversion (`TRUE IN (1)` is TRUE), which is refused as not done yet; beside a PLS_INTEGER or BINARY_DOUBLE variable it is the same error.
      - LIKE takes a number, a date, an INTERVAL, a RAW and a ROWID as its text, on either side and also beside a VARCHAR2: `C LIKE 1` is TRUE for the CLOB '1', and FALSE with a BINARY_DOUBLE, whose text is 1.0E+000. A BOOLEAN, a BLOB, a BFILE and a cursor variable are PLS-00306 in call to 'LIKE'.
      - Not measured, and refused before the block runs: a record or a collection beside a CLOB or a BOOLEAN in IN, BETWEEN and CASE, and LIKE of one.
    - The character functions take a CLOB or an NCLOB, and those which support LOBs give one (SQL Language Reference 19, ch. 7). Measured:
      - UPPER, LOWER, NLS_UPPER, NLS_LOWER, SUBSTR, REPLACE, TRIM, LTRIM, RTRIM, LPAD, RPAD, CONCAT, REGEXP_SUBSTR and REGEXP_REPLACE give a LOB of its kind. CONCAT is `||`, an NCLOB with an NCLOB or a national text.
      - A LOB result without characters is an empty LOB, not NULL: UPPER(EMPTY_CLOB()), TRIM of blanks, REPLACE(C, 'banana', '') and SUBSTR past the end have the length 0. SUBSTR with a length below 1 is NULL, and so is a function of a NULL CLOB.
      - UPPER and LOWER of a CLOB and of an NCLOB use the case mapping of the national character set: UPPER of the CLOB 'ɐ' is 'Ɐ', where UPPER of the VARCHAR2 'ɐ' is 'ɐ'.
      - TO_CHAR (character), INITCAP, NLS_INITCAP, TRANSLATE, SOUNDEX, COMPOSE, DECOMPOSE, NLSSORT, GREATEST and LEAST convert a CLOB to a VARCHAR2 first, ORA-06502 when it is longer than 32767 bytes (measured of TO_CHAR, INITCAP, NLS_INITCAP, TRANSLATE, SOUNDEX, GREATEST and LEAST; the others by the same conversion, PL/SQL User's Guide 10.2, Table 3-1). INITCAP, NLS_INITCAP, TRANSLATE, SOUNDEX, COMPOSE and DECOMPOSE of an NCLOB give a national text (LENGTHB(TRANSLATE(Q, 'R', 'S')) of 'Robert' is 12). GREATEST and LEAST of a CLOB and a number are PLS-00306.
      - SUBSTR counts a character beyond U+FFFF as two, as LENGTH and INSTR do. The first half of one alone (SUBSTR(G, 2, 1) of 'a😀b') has the length 0.
      - ASCII takes a CLOB or an NCLOB. A freed CLOB is ORA-22275, but REGEXP_COUNT of one is NULL.
      - Refused as not measured: SUBSTR which cuts a character beyond U+FFFF otherwise, or from before the first character; LPAD and RPAD of a LOB without characters, to less than 1 or to more than 1000000 characters; GREATEST and LEAST of a CLOB with a date; the other REGEXP functions of a freed CLOB. LPAD and RPAD of characters other than ASCII are refused as for a text.
    - LENGTHC, LENGTH2, LENGTH4, INSTRC, INSTR2, INSTR4, SUBSTRC, SUBSTR2 and SUBSTR4 take a CLOB, against the exceptions of their pages (SQL Language Reference 19, ch. 7, LENGTH, INSTR, SUBSTR). Measured:
      - Of 'a😀b', LENGTHC is 3, LENGTH2 4 and LENGTH4 3, and INSTRC of 'b' is 3, INSTR2 4 and INSTR4 3. SUBSTRC(C, 1), SUBSTR2(C, 1) and SUBSTR4(C, 1) are 'banana'.
      - LENGTHB, INSTRB and SUBSTRB of a CLOB or an NCLOB are ORA-22998 in AL32UTF8 and JA16SJIS. In another database character set they are refused as not measured.
      - LENGTHB of a BLOB is its bytes, and LENGTHC of a BLOB is PLS-00306.
      - SUBSTRC, SUBSTR2 and SUBSTR4 convert the CLOB to a VARCHAR2 first (an NCLOB to an NVARCHAR2) and give one: ORA-06502 when it is longer than 32767 bytes, also for `SUBSTRC(C, 1, 5)`, and NULL without characters.
    - A CLOB where it does not convert (PL/SQL User's Guide 10.2, Table 3-1) is an error of the compilation, also that of `||` or TO_CLOB, and also where it is NULL:
      - PLS-00382 at the value for an assignment, a default, a field, RETURN and a CAST, such as one to NUMBER or DATE.
      - PLS-00306 for a parameter, a function such as ABS, IS NAN, AT TIME ZONE, the error number of RAISE_APPLICATION_ERROR and arithmetic. For arithmetic it is at the start of the expression, its parentheses included.
      - PLS-00862 for a bound of FOR.
    - A CAST takes a CLOB to VARCHAR2, NVARCHAR2, CHAR and CLOB.
    - A BLOB beside `||`, also a NULL one, is PLS-00306 at the start of the expression.
    - Not done yet, and refused:
      - A CLOB beside `||` whose type is not known before it runs, as of a CASE.
      - EMPTY_CLOB and EMPTY_BLOB without parentheses, which Oracle takes.
      - TO_CLOB of a BLOB, and TO_CLOB and TO_BLOB with a character set or a MIME type.
      - In DBMS_LOB, a variable of VARCHAR2 or RAW where the subprogram changes the LOB, which Oracle changes.
    - Tests: `tests/cases/lob_functions.toml`, `dbms_lob.toml`, `utl_raw.toml` and `dbms_random.toml`.
  - Assignment of one LOB variable to another copies its value, its kind (CLOB and NCLOB are one character kind) and its openness at the assignment: `c := a` of an open `a` is open, and after `b := a` opening `a` or writing to `b` does not show in the other. A BFILE cannot be assigned. APPEND of a LOB to itself doubles its value.
  - FREETEMPORARY frees a temporary LOB; the variable is not NULL (IS NULL is FALSE), its locator is invalid, GETLENGTH and ISOPEN raise ORA-22275, and a second FREETEMPORARY does nothing.
  - A procedure with a NULL locator raises ORA-06502 with the detail "invalid LOB locator specified: ORA-22275"; a function with a NULL locator gives NULL, but ISOPEN(NULL) is the same ORA-06502 (measured). BFILE variables have no locator which a block can make, and their functions give NULL.
- **Subprograms.** Amounts, offsets and lengths are bytes for BLOBs and characters for CLOBs and NCLOBs; offsets start at 1; a NULL number argument of a procedure is ORA-06502 without a detail.
  - GETLENGTH gives the length (0 for an empty temporary LOB); ISOPEN gives 1 or 0; OPEN with 1 (LOB_READWRITE) opens read-write and every other integer (0, 2, -1) opens read-only, without an error; a second OPEN is ORA-22293 and CLOSE of a LOB which is not open is ORA-22289 (with two spaces after `perform`, as Oracle prints it). Writing (WRITE, WRITEAPPEND, APPEND, COPY, ERASE, TRIM) to an open READ ONLY LOB is ORA-24823.
  - READ reads at most amount units at offset into the buffer (RAW for a BLOB, VARCHAR2 for a CLOB or NCLOB; the implicit conversions between RAW and VARCHAR2 apply, a BLOB read into a VARCHAR2 giving hexadecimal characters), gives the count read in amount, and stops at the end of the LOB. An offset past the end raises NO_DATA_FOUND and leaves amount and the buffer as they were (the manual says amount becomes 0). When the units left are more than the buffer holds: an amount within the LOB is ORA-06502 "character string buffer too small", and one beyond the LOB is ORA-21560 at position 2; when the units left fit the buffer, an amount beyond the end reads them all without an error.
  - WRITE writes amount units of the buffer (amount must not exceed the buffer, or the buffer's length in other words) at offset, filling a gap with spaces (CLOB, NCLOB) or zero bytes (BLOB) and extending the LOB; WRITEAPPEND adds amount units at the end. An amount below 1, above 32767 or beyond the buffer is ORA-21560 at position 2; an offset below 1 is ORA-21560 at position 3. The buffer, and the pattern of INSTR, take what converts to a VARCHAR2 for a CLOB (a CLOB, a national text, a number, a datetime) and to a RAW for a BLOB (PL/SQL User's Guide 10.2, Table 3-1). READ takes a RAW as a BLOB and a text as a CLOB, as its LOB is IN. READ into a variable of another type than VARCHAR2, CHAR and RAW is not done yet.
  - APPEND adds the whole of a source of the same kind (CLOB and NCLOB together). COPY copies amount units from src_offset to dest_offset, stops at the end of the source without an error (also when src_offset is past it: nothing is copied), fills a gap in the destination, and copies the part it takes as it was before the copy, so overlapping ranges of one LOB copy correctly.
  - ERASE overwrites units from offset with spaces or zero bytes and does not shorten the LOB; the actual number erased is returned in amount. An offset past the end changes nothing and leaves amount as it was. TRIM cuts the LOB to newlen (0 empties it; trimming an empty LOB to 0 is no error); newlen greater than the length is ORA-22926, and a negative newlen ORA-21560 at position 2.
  - SUBSTR gives at most amount (default 32767) units from offset, as VARCHAR2 for a CLOB or NCLOB and RAW for a BLOB; it gives NULL when an argument is NULL, amount is below 1 or above 32767, offset is below 1, or offset is past the end. INSTR finds the nth occurrence of a pattern from offset and gives its 1-based position, or 0 if not there; it gives NULL when an argument or the pattern is NULL or empty, or offset or nth is below 1 (the SQL INSTR's negative offsets are not taken); an offset past the end gives 0. COMPARE compares up to amount units at offset_1 and offset_2 and gives 0 when they are equal, -1 or 1 when the first is less or greater (by the first unit which differs, a shorter one being less), and NULL when a locator or a number is NULL or not valid (amount below 1, offset below 1).
  - The constants are those of PTR 23, DBMS_LOB Constants: CALL 12, SESSION 10, LOB_READONLY 0, LOB_READWRITE 1, FILE_READONLY 0 and LOBMAXSIZE 18446744073709551615. An untyped NULL for a LOB parameter with several overloads is PLS-00307 (GETLENGTH(NULL), OPEN(NULL, 1)).
  - Errors of the range of an argument are ORA-21560 "ORA-21560: argument at position N is null, invalid, or out of range": READ amount 2, offset 3, buffer 2; WRITE amount 2, offset 3; WRITEAPPEND amount 2; ERASE amount 2, offset 3; COPY amount 3, dest_offset 4, src_offset 5; TRIM newlen 2; CREATETEMPORARY dur 3.
- **Errors of the compilation**, each with Statement ignored at the call: PLS-00306 at the name for a wrong number or type of arguments (APPEND and COPY with BLOB and CLOB mixed, CREATETEMPORARY of a BFILE, a number for a LOB); PLS-00307 at the name for an untyped NULL of several overloads; PLS-00363 at a literal or constant for an IN OUT or OUT parameter (WRITE('abc', ...), TRIM('abc', ...)); PLS-00221 at the name for a function called as a statement, and PLS-00222 for a procedure called as a function; PLS-00226 at the name for the package as a value; PLS-00302 at a component which is not there.
- **A locator of Pro*COBOL as a bind variable.** Pro*COBOL binds a SQL-CLOB locator host variable of a block, and DBMS_LOB reads its LOB: measured on Oracle Database Free 23.26.4, `DBMS_LOB.SUBSTR(:L, 10, 1)` gave the text of the LOB, SQLCODE 0 (Pro*COBOL Programmer's Guide 10.2, 6-6, 13-5 to 13-8). The interpreter refuses it, as the LOB of the locator is that of the description of the input or of the database, and not a LOB which the interpreter holds; the message says so and gives pages 13-5 to 13-8.
- **Not done yet, and refused:** BFILE locators (BFILENAME, FILEOPEN, FILECLOSE, LOADFROMFILE and the like), persistent LOB locators of SQL, the other subprograms of DBMS_LOB (ISTEMPORARY, CONVERTTOBLOB, LOADCLOBFROMFILE, GETOPTIONS and the rest), which are no PLS-00302.

<a id="plsql-records"></a>
## PL/SQL: records and collections on Oracle Database Free 23.26

The interpreter follows chapter 6 of the PL/SQL Language Reference 23, chapter 5 (Using %ROWTYPE), and the pages of chapters 13 and 14: Record Variable Declaration, Collection Variable Declaration, Collection Method Invocation, Qualified Expression, %TYPE Attribute, %ROWTYPE Attribute, SELECT INTO Statement, FETCH Statement, RETURNING INTO Clause, BULK COLLECT Clause. What no page tells was measured on Oracle AI Database 26ai Free 23.26.4 (2026-12-20, and 2026-12-21 for %ROWTYPE). The cases are in crates/cobaltite-plsql/tests/cases/collections.toml, records.toml and rowtype.toml, and Oracle gives what each of them says.

- **Where the manuals differ, Oracle follows the older one.** LR 23 says DELETE(m, n) deletes the elements from m to n "if both m and n exist". The PL/SQL User's Guide 10.2 (Using Collection Methods) says: "If m is larger than n or if m or n is null, DELETE(m,n) does nothing". Oracle agrees with 10.2: DELETE(-10, 2) deletes the elements 1 and 2, and DELETE(2, NULL) nothing.
- **What the methods do with NULL and with indexes which are no integers.**
  - An index is rounded: `a(1.6)` is `a(2)`, EXISTS(3.6) is EXISTS(4).
  - EXISTS(NULL) is FALSE; PRIOR(NULL) and NEXT(NULL) are NULL; TRIM(NULL), EXTEND(NULL), EXTEND(1, NULL) and DELETE(NULL) do nothing.
  - EXTEND of a nested table of NOT NULL elements appends a NULL element.
  - `a('')` of an associative array indexed by VARCHAR2 makes a key, which FIRST gives as NULL.
  - The keys of VARCHAR2 are in the binary order of their bytes: `' '`, `'10'`, `'5'`, `'A'`, `'a'`.
- **Run-time errors.**
  - ORA-06531 for an element or a method of a null varray or nested table, LIMIT and TRIM(0) too; EXISTS is FALSE.
  - ORA-06532 for an index below 1 or beyond the limit of a varray, a constructor with more elements than the limit, EXTEND past it, and EXTEND(n, 0).
  - ORA-06533 for an index beyond the count, TRIM of more elements than there are, and EXTEND(n, i) with i beyond the count.
  - ORA-01403 for a deleted element, a missing key, and EXTEND(n, i) with i deleted.
  - ORA-06502 "NULL index table key value" for a NULL index, "associative array key violates its type constraints" for a key too long, "character to number conversion error" for a text index of an array indexed by PLS_INTEGER, and no detail for TRIM(-1) and EXTEND(-1). ORA-01426 for an index of 2147483648.
  - The value is evaluated before the index: `a(5) := 1 / 0` is ORA-01476.
- **Equality of nested tables** is TRUE if the elements pair off equal, FALSE if the counts differ or no pairing avoids an unequal pair, and NULL otherwise ("one-to-one correspondence", SQL Language Reference 23, Comparison Conditions). A null nested table compared with any is NULL. CHAR elements are compared blank-padded.
- **Records.**
  - `x := NULL` makes each field NULL, also a NOT NULL field; an associative array field becomes empty, and a nested table field null.
  - A new element of an associative array of records has the initial values of the fields.
  - A qualified expression with fewer values, and `r()`, leaves the other fields at their initial values. OTHERS is converted to each field: `r(OTHERS => 'x')` with a NUMBER field is ORA-06502.
  - %TYPE takes the type and NOT NULL, not the initial value.
- **%ROWTYPE.** LR 23, ch. 5, "Using %ROWTYPE"; ch. 6, "Declaring Items using the %ROWTYPE Attribute"; ch. 7, "Cursor Variables and %ROWTYPE"; ch. 14, "%ROWTYPE Attribute", "Record Variable Declaration". Measured on Oracle Free 23.26.4 (2026-12-21).
  - `T%ROWTYPE` of a table or view, `c%ROWTYPE` of an explicit cursor, and `v%ROWTYPE` of a cursor variable are records whose fields have the names and types of the columns of `SELECT * FROM T` or of the cursor's query (aliases included): NUMBER with its precision and scale, VARCHAR2 and CHAR with their lengths, DATE, TIMESTAMP with its fractional precision, RAW with its length, ROWID and BOOLEAN (DBMS_SQL type codes 180, 23, 11 and 252, measured). An unknown table is PLS-00201 at its name, then `PL/SQL: Compilation unit analysis terminated` at line 0, column 0; a field which the record does not have is PLS-00302 at it, with Statement ignored. A weak REF CURSOR or SYS_REFCURSOR has no row type: `v%ROWTYPE` is PLS-00320 at the variable and ends the compilation.
  - Without a database, the columns of `SELECT * FROM T` and of a cursor's query come from an answer with `columns` of the description of the input (docs/using/input/interpreters.md, "The interpreter of PL/SQL"); without such an answer a %ROWTYPE is refused with the reason. A cursor's columns are described at the first %ROWTYPE which needs them.
  - Two records of %ROWTYPE, or of a cursor FOR loop, are compatible when their fields have the same kinds in the same order, whatever their names, lengths, NUMBER precision, CHAR or VARCHAR2, or table; a RECORD type with the same field kinds is compatible with a %ROWTYPE, while two TYPE RECORD types stay incompatible (LR 23, ch. 6, "Data Type Compatibility", "Assigning One Record Variable to Another"). A difference of field count or of NUMBER and VARCHAR2 is PLS-00382 at the value, with Statement ignored at the statement.
  - SELECT INTO, RETURNING INTO and FETCH INTO put a row into the fields of a record by position, converted as an assignment converts them; the errors of the number of fields and of a record among other targets are those of static SQL and cursors above. An INSERT ... RETURNING of a DATE field reads it in NLS_DATE_FORMAT. A weak cursor variable's FETCH into a record of a row with other columns is ORA-06504 at the line of FETCH.
  - ROWID is a type of its own (measured on Oracle Free 23.26.4, 2026-12-21; cases in rowtype.toml): a ROWID and a VARCHAR2 go into each other, also as fields of %ROWTYPE records, while a ROWID into a RAW and a RAW into a ROWID are PLS-00382, and a cursor%ROWTYPE with a ROWID field is not compatible with a record with a RAW field.
  - SELECT INTO a column of a type which does not fit is `PL/SQL: ORA-00932: expression is of data type X, which is incompatible with expected data type Y` at the column in the SELECT list, with SQL Statement ignored: a ROWID column into a RAW field (RAW is named BINARY), a RAW or NUMBER into a ROWID, a DATE or TIMESTAMP into a NUMBER, RAW or ROWID, a BOOLEAN into a DATE or RAW. A TIMESTAMP column goes into a DATE field, a DATE column into a TIMESTAMP field at midnight.
- **Errors of the compilation, and where Oracle tells them.**
  - PLS-00306 at the method name: DELETE(n) of a varray, EXTEND and TRIM of an associative array, a procedure method in an expression, EXISTS without an index. As statements they are at the start of the statement; a function method as a statement is PLS-00221 there. EXISTS(TRUE) is PLS-00306 where the expression begins.
  - PLS-00306 at the operator for `=` of varrays, associative arrays, records and nested tables of records; at the operand for IS NULL of a record.
  - PLS-00382 at the value: a collection or record of another type, NULL into an associative array or a NOT NULL element or field, a scalar into a collection or record and the other way, and a BOOLEAN index.
  - PLS-00567 at the NULL in a constructor of NOT NULL elements; PLS-00537 at VARRAY for a limit of 0; PLS-00410 at the first of two fields of one name. These end the compilation.
  - PLS-00302 at an unknown field or method; PLS-00487 at the name after the dot for a field of a scalar, but at the variable in %TYPE; PLS-00330 for a field of a type name; PLS-00218 for a NOT NULL field without an initial value; PLS-00305 at the second of two types of one name.
  - Qualified expressions of records: PLS-00306 at the type for too many values or an unknown name, PLS-00312 at a positional value after a named one, PLS-00703 at the type for a name twice.
- **Refused:**
  - IS NULL of an associative array and `=` of a collection and NULL: LR 23 forbids both ("Collection Comparisons"), and Oracle takes them (IS NULL of an associative array is FALSE).
  - `a(1)(1)` of a collection of scalars, which Oracle tells as PLS-00224.
  - A %ROWTYPE of a table whose column is not a NUMBER, VARCHAR2, CHAR, DATE, TIMESTAMP, RAW, ROWID or BOOLEAN, a number or a text into a BOOLEAN field (Oracle converts it), and a %ROWTYPE without an answer with `columns`.
  - A type name which is neither of the block nor in Appendix E (PL/SQL Predefined Data Types), as it can be a type of the database; Oracle gives PLS-00201 where there is none.

<a id="plsql-transactions"></a>
## PL/SQL: what a failed block and a CREATE do to the transaction

Question: what is left in the database of a block which fails, and what CREATE and DROP of a unit do to the transaction.

Conclusion: a block is one statement, which leaves nothing where it fails; CREATE and DROP commit, also where they fail.

- Searched: PL/SQL Language Reference 19, chapter 12, tells only of a subprogram which fails, whose work PL/SQL does not roll back; SQL Language Reference 19, COMMIT: "Before any syntactically valid data definition language (DDL) statement, even if the statement results in an error".
- Measured on Oracle Database Free 23.26.4; the tests compare the interpreter with it (`a_block_which_fails_leaves_nothing_as_in_the_database`, `create_and_drop_of_units_commit_as_in_the_database`):

| Case | Left |
| --- | --- |
| A CALL which NO_DATA_FOUND (also as code 100) ends | no error (ODPI-C, JDBC); all its rows, but no value of an OUT parameter or INTO; in a block, or with another error, as the next line (`UPL003`) |
| A block or CALL which fails | the rows before it; after a COMMIT or ROLLBACK in it, only what follows that is undone |
| A block of EXECUTE IMMEDIATE which fails, handled by the outer block | the rows of the outer block |
| A local subprogram which fails, or a FORALL before a missing element, handled | all rows |
| A savepoint set in the block, `ROLLBACK TO` it after the failure | no error; the rows before the block |
| `ROLLBACK TO` a savepoint of the program in the block, then a failure | the rows before that savepoint |
| CREATE or DROP, also with ORA-00955, ORA-04043 or errors of the compilation | the rows before it, committed |
| CREATE without a name, ORA-04050 | nothing is committed |

- A unit with errors of the compilation: CREATE gives the warning ORA-24344, CALL ORA-06575, a block PLS-00905 with the schema and `Statement ignored`; a package without its body ORA-04067, with an invalid one ORA-04063, both with ORA-06508.

Question: whether a CALL of SQL ends with ORA-01403 where its subprogram ends with a NO_DATA_FOUND which no handler took (`UPL003`).

Conclusion: no manual tells it. Oracle Database Free 23.26.4 gives no error.

- Manuals: SQL Language Reference 9.2, 19 and 26, CALL (no word on exceptions; the examples `CALL emp_mgmt.remove_dept(162)` and `CALL ... INTO` show none); PL/SQL Language Reference 11.1 to 26, "Unhandled Exceptions", where the exception goes to "the invoker or host environment, which determines the outcome", and the table of predefined exceptions (NO_DATA_FOUND, ORA-01403, SQLCODE +100); PL/SQL User's Guide 10.x and Language Reference 11.1, where NO_DATA_FOUND "is used internally by some SQL functions to signal completion", said of functions in a query only; Pro\*COBOL Programmer's Guide 8.0.3 to 26, English and Japanese (6.8.2.2, CALL; E.6, CALL (Executable Embedded SQL)); Pro\*C 19; Precompilers 1.8; Error Messages, ORA-01403 and ORA-06503.
- Examples: those of the chapter "Calling Stored Subprograms", whose block handles `WHEN NO_DATA_FOUND`, and `reference/oracle/procobol-samples`: none has a CALL which NO_DATA_FOUND ends.
- Web (Bing, Yahoo! JAPAN, DuckDuckGo; English, Japanese, Chinese; Google gave no results page without a check): no page of Oracle tells it. Pages of others see the same as the measurement: shift-the-oracle.com/sqlplus/tutorial/call-execute-plsql.html (EXECUTE gives ORA-01403, CALL does not), blog.csdn.net/nzbing 120044373, juejin.cn 7263000483345563703.

<a id="plsql-territories"></a>
## PL/SQL: the default formats of a territory

Question: by which formats a block converts dates and numbers without a format.

Conclusion: by those of the session, which NLS_LANG and ALTER SESSION set (Database Globalization Support Guide 19, chapter 3). No manual lists the values of the territories; examples give those of the table "By a manual". The rest is the point `UPL004`.

| By a manual | Where |
| --- | --- |
| AMERICA: DD-MON-RR, DD-MON-RR HH.MI.SSXFF AM, the same with TZR, `.` `,`, $ | 2 Day Developer's Guide 19, "About Initial Values of NLS Parameters"; the date also Database Concepts 19, "Tables and Table Clusters" (the standard date format); the characters and $ also Globalization Support Guide 19, Example 3-5 |
| JAPAN: `.` `,` | 2 Day Developer's Guide 19, Example 7-2; its currency symbol is printed as another character |
| GERMANY: `,` `.`, €, the week begins with Monday | Globalization Support Guide 19, Example 3-6 and Table 3-6 |
| FRANCE: `,` as the decimal character | Globalization Support Guide 19, "NLS_TERRITORY" |

- Searched: Database Globalization Support Guide 19, chapter 3 and appendix A; Database Reference 19, NLS_TERRITORY, NLS_DATE_FORMAT, NLS_TIMESTAMP_FORMAT, NLS_TIMESTAMP_TZ_FORMAT, NLS_NUMERIC_CHARACTERS, NLS_CURRENCY ("derived from NLS_TERRITORY"); 2 Day Developer's Guide 19, chapter 7; SQL Language Reference 9.2, 19, 23 and 26, TO_DATE (an example in KOREAN) and Format Models; PL/SQL Language Reference 11.1 to 26; Pro\*COBOL Programmer's Guide 19c.
- Not evidence: the table of local conventions of the 2 Day Developer's Guide 19, "About Date and Time Formats". It is of countries, not of territories: UK has dd/mm/yyyy and China yyyy-mm-dd there, and Oracle has DD-MON-RR for both. Example 7-3 shows a date of FRANCE, but not its format.
- Web: Yahoo! JAPAN answered in English, Japanese and Chinese (NLS_TERRITORY with the territories and their formats, with and without `site:docs.oracle.com`): the pages above, and blogs which show single values. Bing gave only pages of the name Oracle, DuckDuckGo and Google asked for a check of the browser.
- The first day of the week of AMERICA is in no manual found; a blog has 1 for Sunday, as measured.
- The field which L puts before a number is of ten bytes of the database character set, not characters (measured): TO_CHAR(5, 'L9') has 9 blanks before ¥ and 8 before € in AL32UTF8.
- Measured on Oracle Database Free 23.26.4 with ALTER SESSION SET NLS_TERRITORY; the format of TIMESTAMP WITH TIME ZONE is that of TIMESTAMP and ` TZR`:

| Territory | Date | Time | Decimal and group | Currency | `D` of a Sunday |
| --- | --- | --- | --- | --- | --- |
| AMERICA | DD-MON-RR | HH.MI.SSXFF AM | `.` `,` | $ | 1 |
| JAPAN | RR-MM-DD | HH24:MI:SSXFF | `.` `,` | ¥ | 1 |
| CHINA | DD-MON-RR | HH.MI.SSXFF AM | `.` `,` | ￥ | 1 |
| UNITED KINGDOM | DD-MON-RR | HH24.MI.SSXFF | `.` `,` | £ | 7 |
| GERMANY | DD.MM.RR | HH24:MI:SSXFF | `,` `.` | € | 7 |
| FRANCE | DD/MM/RR | HH24:MI:SSXFF | `,` and a blank | € | 7 |

- With `,` as the decimal character: `1.5` and `1.5d` are `1,5` and `1,5E+000` as text; `'1.5'` is no number (ORA-06502) and `'1,5'` is one; `.` and `,` in a number format stay as they are, `D` and `G` go by the session; an INTERVAL keeps its point.
- A DATE or TIMESTAMP column goes into a variable of that type with its time, fraction and century, whatever the formats of the session are; into a VARCHAR2 by the format, with as many digits of the fraction as the column has.
- With NLS_LANGUAGE JAPANESE or GERMAN the names of months and days, AM, and the messages of errors are in that language.

<a id="plsql-host-variable-in-out"></a>

## A host variable in USING IN OUT of EXECUTE IMMEDIATE

Conclusion: refused by the interpreter at the default, point `UPL005`, and so is a bind variable there in a block of EXECUTE IMMEDIATE. The manual returns the new value ("IN OUT", PL/SQL Language Reference 23, ch. 14, EXECUTE IMMEDIATE Statement), and Oracle Database Free 23.26.4 leaves the old one until a statement which ran gave the variable a value in another place; from then on the program gets what the variable has at the end.

| Block, with `:1` = `abc` or NULL | In the block after it | The program gets |
| --- | --- | --- |
| `EXECUTE IMMEDIATE 'BEGIN :A := NVL(:A, ''none'') \|\| ''!''; END;' USING IN OUT :1` | `abc!`, `none!` | `abc`, NULL |
| the same with `:A := ''xyzxyz''` | `xyzxyz` | `abc` |
| the same, and `:1 := 'after'` behind it | | `after` |
| `USING OUT :1` | `x` | `x` |
| `USING IN OUT V`, then `:1 := V` | `none!` | `none!` |
| a local procedure with an IN OUT parameter, `P(:1)` | `none!` | `none!` |
| `:1 := :1`, `P(:1)` of an IN OUT parameter, SELECT INTO, FETCH INTO or USING OUT, before or after it | | what it has at the end |
| an assignment in a branch, loop, handler or procedure which does not run, also `IF 1 = 0` | | `abc` |
| an assignment which ends with an error, SELECT INTO of no row or too many, a procedure which raises | | `abc` |
| `USING IN OUT :1(2)`, an element of a host table | | the new value |
| an EXECUTE IMMEDIATE with `USING IN OUT :A` in the text of another one with `USING IN OUT V` | the new value | V as the program above, in each of these cases |
| the same with `USING OUT V`, `USING IN V` | | ORA-06537, ORA-06536 |

- Measured with a text by OCI (ODPI-C) and SQL*Plus, in AL32UTF8 and JA16SJIS alike, with PLSQL_OPTIMIZE_LEVEL 0 to 3 for the branches.
- Searched for the difference, and not found:
  - PL/SQL User's Guide 9.2 and 10.2 (Native Dynamic SQL, Example 7-3) and PL/SQL Language Reference 11.1, 11.2, 12.1, 12.2, 18, 19, 20, 21, 23 and 26 (EXECUTE IMMEDIATE Statement): "passes its initial value to dynamic_sql_stmt and stores a value that dynamic_sql_stmt returns". The examples give variables of the block, never a host variable.
  - Pro*COBOL Programmer's Guide 9.2, 10.2, 19c and 26: nothing of USING IN OUT.
  - Web, Yahoo! JAPAN in English, Japanese and Chinese ("USING IN OUT" with EXECUTE IMMEDIATE, host variable, value not returned): the pages above, Ask TOM, shift-the-oracle.com, CSDN and ithome.com.tw with variables of the block. Bing gave other subjects, DuckDuckGo no answer.
