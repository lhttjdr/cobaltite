---
id: T0842
title: PL/SQL interpreter - LENGTH, INSTR and || of a CLOB, and math of binary numbers
state: review
priority: medium
owner: procobol-engineer
size: M
estimate_h: 1.5
actual_min: 168
progress: 95
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0842-plsql-part2
branch: t0842-plsql-part2
depends: [T0840]
updated: 2026-12-28 03:05
claims: [cobaltite-plsql]
commits: [e31e013c5, 935e75899]
---

## Brief

From T0840: the refusals named in the docs that programs use most. The interpreter carries out LENGTH, INSTR and || of a CLOB, and the math of BINARY_FLOAT and BINARY_DOUBLE which it still refuses. Start with the list of what is refused in docs/evidence/plsql.md and in the messages of crates/cobaltite-plsql/src. The manual is the specification (PL/SQL Language Reference, SQL Language Reference); measure at both databases (AL32UTF8 and JA16SJIS) what it leaves open. What stays open is refused with a case. Docs in en, zh, ja.

## Time

- 2026-12-27 18:19 → 18:21 procobol-engineer (2 min, reading; then the corrections of T0851 and T0852)
- 2026-12-27 18:25 → 18:33 procobol-engineer (8 min)
- 2026-12-27 18:40 → 18:58 procobol-engineer (18 min, second author: corrections after the review)
- 2026-12-27 19:04 → 19:09 procobol-engineer (5 min, second author: points A to E of the second review)
- 2026-12-27 19:10 → 19:14 procobol-engineer (4 min, second author: the point of the third look)
- 2026-12-27 20:00 → 20:57 procobol-engineer (33 min of 57, shared with the two other tasks)
- 2026-12-27 21:01 → 21:05 procobol-engineer (4 min)
- 2026-12-28 01:26 → 03:00 procobol-engineer (94 min)

## Log

- 2026-12-27 15:08 procobol-engineer: file written as the coordinator asked; the estimate is a first guess.
- 2026-12-27 18:33 procobol-engineer: first part written (code, tests, docs in en, zh, ja), nothing compiled or run. 60%: the EC2 run, the probe and the second part are left.
- 2026-12-27 18:33 procobol-engineer: needs EC2. Tests: `cargo test --locked --no-fail-fast -p cobaltite-plsql`; `-p cobaltite-rules --test manual_pages`; `cargo check --locked --workspace --tests`. With Oracle: tests/plsql_oracle.rs of cobaltite-description runs the new cases against the database.
- 2026-12-27 18:33 procobol-engineer: the counts of what is not done in casts_and_literals.rs (81 to 56) and overloads.rs (52 to 36) are worked out from the measured files, not from a run.
- 2026-12-27 18:33 procobol-engineer: to measure in both containers: patches/T0842-probe-1.sql (443 lines of results). First to look at: SIGN(0d), SQRT(-1d) and ROUND of halves, where the code follows the page or one measured value; W(C || 'x').
- 2026-12-27 18:58 procobol-engineer (second author): the 8 points of the review, by reading only; nothing compiled or run.
  1. `||` with an NCLOB or a national text is an NCLOB (SQL LR 19, CONCAT); two cases, comments, evidence en/zh/ja.
  2. CAST_TO_RAW, HEXTORAW, SEED take a CLOB. The same fault in siblings: STRING of DBMS_RANDOM, every VARCHAR2 and RAW parameter of UTL_RAW, RAWTOHEX of a BLOB, elements of constructors, parameters of cursors, iterands.
  3. Buffer and pattern of DBMS_LOB take what converts (CLOB, NCLOB, national text, number; BLOB for a BLOB); a case each. Also a RAW for a BLOB parameter. READ into a CLOB or NVARCHAR2 is refused, no PLS-00306.
  4. EMPTY_CLOB(), EMPTY_BLOB(), TO_CLOB, TO_NCLOB, TO_BLOB are done. 18 other functions of SQL and 32 subprograms of DBMS_LOB are refused as not done, not PLS-00201 / PLS-00302. lob_conversions.toml runs EMPTY_CLOB() as a text.
  5. Evidence and comment: "no page" only for the last digits of EXP, LN, SIN; POWER, REMAINDER, GREATEST, LEAST, NULLIF "not done yet", a case each.
  6. A LOB which is NULL beside `||` leaves a text, as on main; one case runs all the programs named. EXECUTE IMMEDIATE and OPEN FOR take a CLOB (sessions.rs, a_clob_opens_a_cursor); so does the message of RAISE_APPLICATION_ERROR.
  7. Internal errors with a comment.
  8. IN, BETWEEN, LIKE, CASE: a case each, with a message of its own.
- 2026-12-27 18:58 procobol-engineer: probe-1 has 109 more lines (NULL BLOB beside `||`, ROUND of halves, SIGN of zeros, and what the new code takes from a page only). No commit before it is read.
- 2026-12-27 18:58 procobol-engineer: needs EC2: `cargo check --locked --workspace --tests`; `cargo test --locked --no-fail-fast -p cobaltite-plsql`; `-p cobaltite-parser --test plsql` (it parses the cases); `-p cobaltite-rules --test manual_pages`; with Oracle `tools/oracle-test.sh` (cases_of_plsql_by_oracle in cobaltite-description/src/sql/oracle.rs; the name plsql_oracle.rs above is wrong); probe-1 in both containers.
- 2026-12-27 19:09 procobol-engineer (second author): points A to E and the two minor ones, by reading only; nothing compiled or run.
  - A. The arm of `||` in cast_taken comes before those of a variable; a case has all four forms with a NULL CLOB and NCLOB.
  - B. READ takes a RAW as a BLOB and a text as a CLOB (IN). A variable which is no LOB for a LOB IN OUT is refused at compilation (WRITEAPPEND, WRITE, TRIM ...).
  - C. A CLOB where it does not convert is refused as not measured: arithmetic, sign, functions and packages for any CLOB; assignment, parameter, CAST, FOR bound for one which is no variable. The PLS errors measured of a variable stay.
  - D. A BLOB beside `||` is refused at compilation, also where it is NULL. **It stops programs which ran on main with a NULL BLOB.**
  - E. ROWIDTONCHAR cites SQL LR 19, ch. 7. TREAT and VALIDATE_CONVERSION are refused as not done (also their AS, which was a PLS-00103). ORA_HASH, STANDARD_HASH and VSIZE stay PLS-00201: SQL LR 19, ch. 7 has them under "Encoding and Decoding Functions", which LR 19, ch. 2 excepts, and the User's Guide 10.2 excepts VSIZE by name. Whether the error is PLS-00201 or PLS-00204 the probe tells.
  - Minor: RAWTOHEX(EMPTY_BLOB()) is refused, with a case; the TO_DSINTERVAL case has one bind.
- 2026-12-27 19:09 procobol-engineer: cases which change with the probe (81 more lines): lob_functions.toml "the CLOB of || into a NUMBER ..." to "a comparison of a CLOB with a BOOLEAN is refused" (17), "a CAST of the CLOB of || to ..." (5), "a NULL BLOB in ..." (2), "a CAST of the CLOB of || to a DATE"; dbms_lob.toml "a CLOB as the buffer for a BLOB is refused" to "WRITE to a VARCHAR2 is refused" (6); utl_raw.toml "RAWTOHEX of a BLOB without bytes"; binary_float.toml ROUND of halves and SIGN of 0. A measured error replaces the refusal.
- 2026-12-27 19:14 procobol-engineer (second author): the point of the third look, by reading only; nothing compiled or run. "Not measured" comes only where the number of arguments is right and the CLOB itself does not fit (`clob_not_taken` in functions.rs, utl_raw.rs and packages.rs, `unmeasured` in dbms_lob.rs, the loop over the parameters in run.rs); else PLS-00306.
  - Overloaded names (`clob_without_overload` in run.rs): refused only where the CLOB alone keeps an overload from fitting. Where several overloads fit, PLS-00307 as before, without a refusal.
  - 7 cases: LENGTH(C, 1), SUBSTR(C, TRUE), P(C || 'x', TRUE) single and overloaded, P(C || '1') overloaded (refused), WRITEAPPEND(D, TRUE, C), CAST_TO_RAW(C, 1). probe-1 has them too, as its last 7 lines. T0842.patch renewed (23 files).
- 2026-12-27 20:57 procobol-engineer: first part measured (patches/T0842-probe-1 to -4) and committed: no refusal as not measured is left for a CLOB; it is PLS-00382, 00306 or 00862 as in Oracle. Found by the Oracle suite and corrected: SQRT(-0) and TRUNC(-0.5) are 0, TO_CLOB of a CLOB is as open as it, PLS-00306 of a cursor call is at the name of the cursor. plsql tests and Oracle cases (both sets) green. The second part (EXP, LN, POWER, GREATEST ..., comparisons and UPPER of a CLOB) is not started, as told.
- 2026-12-27 21:05 procobol-engineer: the point of the review of e31e013c5, in 935e75899. input_lob alone would have been wrong: FREETEMPORARY leaves the locator as it is (GETLENGTH 0 after it), and OPEN fails only with LOB_READWRITE (patches/T0842-probe-5 and -6, both sets the same). 16 cases. plsql tests, manual_pages and the Oracle cases in both sets green.

- 2026-12-28 01:25 pm: batch 290, code first; dispatched, the box is off.
- 2026-12-28 01:26 procobol-engineer: second part started, code first (no box). Read probe 1 (all of it in both sets) and the pages of SQL LR 19 for the second part.
- 2026-12-28 03:00 procobol-engineer: second part written, not compiled:
  - BINARY_FLOAT and BINARY_DOUBLE: EXP, LN, LOG, POWER, ATAN2, SIN, COS, TAN, ASIN, ACOS, ATAN, SINH, COSH, TANH, REMAINDER (IEEE remainder through fmod then adjustment, type of higher precedence), GREATEST/LEAST with numeric precedence, NULLIF, ROUND/TRUNC to digits (NUMBER through binary::to_number). New helper binary::remainder. Values from probe 1.
  - CLOB comparisons: nonpadded text in database charset, with text/CLOB/NCLOB, IN/BETWEEN/LIKE/CASE selector; PLS-00306 for number/BOOLEAN/BLOB; unmeasured other types refused (one message). Helper text_order/compared_text in run.rs; compile branch in op_types.
  - Character functions of CLOB/NCLOB: UPPER, LOWER, NLS_UPPER, NLS_LOWER, SUBSTR, REPLACE, TRIM, LTRIM, RTRIM, LPAD, RPAD, CONCAT, REGEXP_SUBSTR/REPLACE return LOB; TO_CHAR (character), INITCAP, NLS_INITCAP, TRANSLATE, SOUNDEX, COMPOSE, DECOMPOSE, NLSSORT convert via text() at most 32767 bytes (ORA-06502); LENGTHC/2/4 and INSTRC accept CLOB (measured); LENGTHB/INSTRB ORA-22998 in multibyte sets (measured), US7ASCII refused not measured; ASCII and regexp take CLOB; freed LOB ORA-22275; empty LOB result refused not measured; SUBSTR* (B/C/2/4) and INSTR2/4 of CLOB refused not measured; SUBSTR with a char > U+FFFF refused not measured; LPAD/RPAD > 1e6 refused. family() gives LOB result types for overloads.
  - Tests: new cases in binary_float.toml and lob_functions.toml (all expected values from probe 1 or pages; 15+...); casts_and_literals count 56 -> 7 refused (49 CLOB lines now checked against measured values); overloads count 36 -> 5 not_done (26 binary + 5 CLOB lines now checked). No counts checked by run yet.
  - Docs updated en/zh/ja (evidence/plsql.md binary + CLOB, using/input/interpreters.md).
  - Probe C:/Users/lhttjdr/.cobaltite/patches/T0842-probe-7.sql written (265 lines, new items: REMAINDER/LOG/POWER/ATAN2/BITAND types and edges, ROUND/TRUNC digits with binary/text, GREATEST/LEAST/NULLIF types, all character functions of CLOB result types and values, empty/NULL/freed, comparisons with other types and Japanese in JA16SJIS, long CLOB LPAD/TO_CHAR/INITCAP/SUBSTR, NCLOB functions). Not run.
- 2026-12-28 03:00 procobol-engineer: needs EC2. Commands: `cargo check --locked --workspace --tests`; `cargo test --locked --no-fail-fast -p cobaltite-plsql`; `-p cobaltite-parser --test plsql`; `-p cobaltite-rules --test manual_pages`; with Oracle `tools/oracle-test.sh` (cases_of_plsql_by_oracle; casts/overload counts; new cases against Oracle). Run probe-7 in both containers AL32UTF8 and JA16SJIS (tools/oracle-db.sh / oracle-test pattern from probe-1) and compare for the refused not-measured items (SUBSTRB/C/2/4, INSTR2/4, empty results, long CLOB errors, comparisons with DATE/RAW/INTERVAL/record, freed LOB error, Japanese compare).
- 2026-12-28 03:00 procobol-engineer: single-byte database charset branch of byte_lob_words (US7ASCII -> not measured) is tested by no case; only JA16SJIS/AL32UTF8 reach ORA-22998. Probe-7 does not cover US7ASCII. Also docs claim INITCAP/NLS_INITCAP/SOUNDEX/COMPOSE/DECOMPOSE/NLSSORT return VARCHAR2; probe-7 checks W(...) types; if Oracle differs tests/docs need adjust.

## Result

First part. Patch: C:/Users/lhttjdr/.cobaltite/patches/T0842.patch (23 files, on 07a061646 + T0851 + T0852; the three apply in this order), also uncommitted in the worktree. Not compiled.
- `||` with a CLOB is a new temporary CLOB (SQL LR 19, ch. 4), also longer than 32767 bytes; it goes into variables, DBMS_OUTPUT.PUT_LINE and DBMS_LOB. LENGTH and INSTR take a CLOB or an NCLOB.
- ABS, CEIL, FLOOR, ROUND, TRUNC, SQRT and SIGN of one BINARY_FLOAT or BINARY_DOUBLE.
- A comparison of a CLOB (`C = 'abc'`) was PLS-00306, though PL/SQL has it (LR 19, ch. 3); now it is refused as not done.
- What no page tells is refused, each with a case in cases/lob_functions.toml or cases/binary_float.toml.
Second part, after the probe: EXP, LN, SIN and the like, POWER, LOG, REMAINDER, GREATEST, LEAST, NULLIF, ROUND and TRUNC to digits; comparisons and the other text functions of a CLOB; the refusals which the probe settles.
Programs which ran on main and stop now, each refused as not measured: with a NULL CLOB `C || '1'` into a NUMBER, for a parameter of a number, in arithmetic, with ABS and the like, in CAST to a number, in a bound of FOR, as the error number of RAISE_APPLICATION_ERROR; `-C` of a NULL CLOB; a NULL BLOB beside `||`. The user guide (docs/using/input/interpreters.md) has the message and the way by a VARCHAR2, and a case runs it.

Second part. Patch: C:/Users/lhttjdr/.cobaltite/patches/T0842-2.patch (13 files, on main cee675998), also uncommitted in the worktree; not compiled. Probe: C:/Users/lhttjdr/.cobaltite/patches/T0842-probe-7.sql (not run).
- BINARY_FLOAT/BINARY_DOUBLE: EXP, LN, SIN, COS, TAN, ASIN, ACOS, ATAN, SINH, COSH, TANH, POWER, LOG, ATAN2, REMAINDER, GREATEST, LEAST, NULLIF, ROUND/TRUNC to digits. Values and last digits as probe-1; REMAINDER through fmod + adjustment (oracle exact; probe value matches).
- CLOB/NCLOB: comparisons, IN, BETWEEN, LIKE, CASE selector as nonpadded text in the database character set (PLS-00306 with number/BOOLEAN/BLOB; other types refused not measured). UPPER, LOWER, NLS_UPPER, NLS_LOWER, SUBSTR, REPLACE, TRIM, LTRIM, RTRIM, LPAD, RPAD, CONCAT, REGEXP_SUBSTR/REPLACE return LOB; TO_CHAR (character), INITCAP, NLS_INITCAP, TRANSLATE, SOUNDEX, COMPOSE, DECOMPOSE, NLSSORT convert to VARCHAR2 (<=32767 bytes); LENGTHC/2/4 and INSTRC measured; LENGTHB/INSTRB ORA-22998; ASCII and REGEXP take CLOB; freed ORA-22275; empty LOB results, SUBSTRB/C/2/4, INSTR2/4, SUBSTR with >U+FFFF, LPAD/RPAD >1e6 and unmeasured comparisons refused with a way around. Tests in binary_float.toml and lob_functions.toml; casts_and_literals (2484, 7), overloads (1458, 5). Docs en/zh/ja updated.
- Not compiled or run: EC2 needed (commands in Log). Cannot commit while untested.

## Review

- 2026-12-27 18:39 reviewer: **RETURNED**, first part (T0842.patch, by reading; nothing compiled or run). Lines are those of the worktree, in crates/cobaltite-plsql.
  1. **"No page tells the type" is wrong for an NCLOB and a national text beside `||`.** SQL LR 19, ch. 7, CONCAT: "CONCAT(CLOB, NCLOB) returns NCLOB", so do (NCLOB, NCHAR), (NCLOB, CHAR) and (NCHAR, CLOB), and "This function is equivalent to the concatenation operator (||)". Both are to be done with an NCLOB as the result: `concatenated_lob` (run.rs:2096; a national text beside a CLOB too), `concatenated_clob` (run.rs:8177), the two cases of lob_functions.toml, the comments, the evidence in en, zh and ja.
  2. **New false PLS-00306.** `C || 'x'` is now of the family Lob, which `utl_raw::accepts` (utl_raw.rs:281) and `takes` for HEXTORAW (functions.rs:373) do not have. `UTL_RAW.CAST_TO_RAW(C || 'x')` was "not supported yet" on main (and ran with C NULL); now it is PLS-00306. The parameter is a VARCHAR2, into which a CLOB converts (User's Guide 10.2, Table 3-1). `CAST_TO_RAW(C)` and `HEXTORAW(C)` have the same fault on main. The VARCHAR2 overload of DBMS_RANDOM.SEED (packages.rs:544) too.
  3. **The buffer and the pattern of DBMS_LOB take `C || 'd'` but not `C`.** `buffer_class` (dbms_lob.rs:256): `composite::type_of` gives Some(Lob) for a variable, so `Other`: `DBMS_LOB.WRITEAPPEND(D, 3, C)` and `DBMS_LOB.INSTR(D, C)` are PLS-00306 (on main too). By the same Table 3-1 they convert. A case for each.
  4. **EMPTY_CLOB() and TO_CLOB() are PLS-00201 "must be declared"** (run.rs:5420; on main too), though Oracle has them; Example 9-16, which the patch cites, has `|| TO_CLOB(...)`. Do them or refuse them as not done. The evidence tells what EMPTY_CLOB() is as a text, and no case runs it (the case in lob_conversions.toml:13 only names it).
  5. **"No page tells their last digits or how they take NaN" is too wide** (evidence en, zh, ja; comment functions.rs:465). REMAINDER: NaN for n1 = 0 or n2 = infinity, a half to the even N, the sign of a zero. GREATEST and NULLIF: the argument "with the highest numeric precedence", and that type is returned. POWER: a BINARY_DOUBLE. Say "not done yet" for these; "no page" only for the last digits of EXP, LN, SIN and the like.
  6. **Programs which run right on main and stop now are not named in the Result.** With C NULL, `C || 'x'` was a text on main: `UPPER(C || 'x')`, `IF C || 'x' = 'x'`, `EXECUTE IMMEDIATE C || '...'`, `RAISE_APPLICATION_ERROR(-20001, C || 'x')` ran, and are refused now. The last says "whose error was not measured" (run.rs:7477), but it is valid. EXECUTE IMMEDIATE and OPEN FOR take a CLOB (LR 19, dynamic_sql_stmt: "CHAR, VARCHAR2, or CLOB"): `for_varchar2` or the text of the CLOB at run.rs:9958 and 10191 does it.
  7. **Refusals no program reaches**: binary.rs:254 (a value of another type) and binary.rs:274 (another function), as functions.rs:462 lets only the seven names and a binary value through. Make them internal errors with a comment (rules/testing.md).
  8. **Comparisons other than the six operators have no case**: `C IN ('abc')`, `C BETWEEN`, `C LIKE`, `CASE C WHEN 'abc'` are refused when they run, by other messages (run.rs:8088 and LIKE). The docs say a comparison of a CLOB is refused; one case each.
  - Doubts, for the probe: a NULL BLOB beside `||` gives the other operand, though the docs say a BLOB there is refused (on main too); ROUND of halves rests on one measured value (2.5d), the cases also claim 3.5f and -2.5d; SIGN(0d) is by the page only. No commit before the probe settles these.
  - Right by reading: no compile error found. Counts: 81 - 9 LENGTH(L) - 9 INSTR(L, '1') - 7 SIGN(F) = 56; 52 - 14 - 2 = 36. ABS, CEIL, FLOOR, TRUNC, SQRT, SIGN, LENGTH and INSTR agree with their pages of SQL LR 19. The expected values of the new cases, worked out by hand, are right. zh and ja say the same as en, no task ids, no history. The compatibility table needs no change (◐, "does part of the language yet"). The patch is what the worktree has.

- 2026-12-27 19:04 reviewer: **RETURNED**, second look (renewed T0842.patch, 22 files, by reading; nothing compiled or run). Lines are those of the worktree, in crates/cobaltite-plsql.
  - The 8 points: 1, 2, 4, 5, 7 and 8 are done. 3 is done for buffers and patterns, but see B. 6 is done but for CAST, see A.
  - **A. CAST of `||` to a text is still refused, and a new case must fail.** run.rs:2747-2748 match every CLOB and NCLOB before the new arm for `||` (2751). `CAST(C || 'n' AS NVARCHAR2)` with C a CLOB, and `CAST(Q || 'd' AS VARCHAR2)` with Q an NCLOB, give None and are refused at compilation, also where the LOB is NULL (ran on main). The case "a CLOB which is NULL beside || leaves a text, which goes where a text goes" has the first form, so none of its results is reached. Put the `||` arm before the two.
  - **B. A RAW or a national text as the LOB parameter of DBMS_LOB now compiles and then raises ORA-06502 "invalid LOB locator".** `arg_class` (dbms_lob.rs:233) takes them, but `require_lob` (517) and `set_lob_place` (587) want a LOB.
    - `DBMS_LOB.READ(R, ...)` with R a RAW: the parameter is IN, so by Table 3-1 it converts. READ (736) does not convert it as GETLENGTH does. A VARCHAR2 fails so on main too.
    - `DBMS_LOB.WRITEAPPEND(R, 1, ...)`, WRITE, TRIM and the others with an IN OUT LOB: no page or measurement has this error. Refuse as not done, or measure. No case and no probe line has either form.
  - **C. The exception of point 6: the pages do not support exactly these errors.** Table 3-1 says only that a CLOB does not convert to a number; it names no PLS number. Measured, for a CLOB *variable* only: assignment to NUMBER, PLS_INTEGER, DATE, RAW is PLS-00382, a parameter PLS-00306 (lob_conversions.toml), CAST to the numeric types PLS-00382 (measured/casts.txt). Arithmetic and ABS of a CLOB are not measured at all. For `||` the probe has only `U := C || '1'` with C not NULL. Missing lines, each with C and with the NULL E:
    - `U := E || '1'`; `I := C || '1'` (PLS_INTEGER); a NUMBER parameter without overload given `C || '1'`;
    - `(C || '1') + 1`, `1 + (C || '1')`, `-(C || '1')`, `ABS(C || '1')`, and plain `C + 1`, `-C`, `ABS(C)`;
    - `CAST(C || '1' AS NUMBER)`, AS INTEGER, AS PLS_INTEGER, AS BINARY_DOUBLE;
    - `(C || '1') = 1`; `DBMS_LOB.APPEND(D, R)` with a RAW R (the Result says PLS-00306); B's two forms.
    Until then refuse them as not measured, or keep the errors and mark them so; do not commit them as Oracle's. Unary minus has no check for a LOB, so `-(C || '1')` differs from `(C || '1') + 1`. Only the assignment has a case; arithmetic, ABS and CAST to a number need one each.
  - **D. A NULL BLOB beside `||` still gives the other operand**, while the evidence says no page tells it. It must be refused, or measured first; the probe has the lines.
  - **E. Names.** All 32 of DBMS_LOB are on its page of PTR 19. All 18 of SQL are in SQL LR 19, ch. 7, and none is in the exceptions of LR 19, ch. 2. ROWIDTONCHAR is not in Table 2-4 of the User's Guide 10.2, which its case cites: cite SQL LR 19, ch. 7 there. Doubt: VSIZE and TREAT are in Table 2-4, and VALIDATE_CONVERSION, ORA_HASH and STANDARD_HASH are not among the exceptions of LR 19, but src has none of them, so they stay PLS-00201; probe or refuse.
  - Minor: `RAWTOHEX(EMPTY_BLOB())` gives NULL without a page or a case; the TO_DSINTERVAL case has two binds and uses one.
  - Right by reading: the quotes of HEXTORAW, RAWTOHEX, EMPTY_CLOB, TO_BLOB, TO_NCLOB, LIKE and dynamic SQL; the other expected values; docs en, zh and ja say the same, without history or task ids. No compile error found, but only `cargo check` on EC2 shows that.

- 2026-12-27 19:10 reviewer: **RETURNED for one small point**, third look (renewed patch, 23 files; A to E and the new refusals only, by reading; nothing compiled or run).
  - A, B, D and E are done. C is done but for the point below. The probe has the missing lines, for C and for the NULL E.
  - E: right. SQL LR 19, ch. 7, names DECODE, DUMP, ORA_HASH, STANDARD_HASH and VSIZE as the encoding and decoding functions, and LR 19, ch. 2 excepts that group; the User's Guide 10.2 excepts VSIZE by name. PLS-00201 or PLS-00204 is for the probe.
  - The messages are plain: "whose error was not measured", with the way around it. No valid program is caught: each check stands behind an error already found, but for the sign, which no CLOB has.
  - **To do: the refusal blames a CLOB which is right where another argument is wrong.** `unmeasured_clob_argument` (run.rs:4168) takes the first CLOB of a call which failed for any reason, and `unmeasured_clob_value` at 4443, 4448 and 4522 every argument. `LENGTH(C, 1)`, `SUBSTR(C, TRUE)`, `UTL_RAW.CAST_TO_RAW(C, 1)` and `P(C || 'x', TRUE)` with P(VARCHAR2, NUMBER) are a plain PLS-00306, but say "a CLOB or an NCLOB where it does not convert". `dbms_lob::unmeasured` does the same for a buffer: `WRITEAPPEND(D, TRUE, C)`. Refuse only where the CLOB itself does not fit its parameter (`takes`, `unassignable`, `scalar_fits`) and the number of arguments is right; else keep PLS-00306. A case for `LENGTH(C, 1)` and for `P(C || 'x', TRUE)`.

- 2026-12-27 20:56 pm: the first part goes into batch 289; the second part is paused by the user.

### Commit e31e013c5 against the reviewed patch (2026-12-27 21:01): RETURNED, one point

By reading, beside the outputs of the probes 1 to 4; nothing was built or run.

1. **The locator of EMPTY_CLOB() or EMPTY_BLOB() in FREETEMPORARY and CLOSE has another result than Oracle and than the docs.** `require_lob` (crates/cobaltite-plsql/src/dbms_lob.rs:522) gives ORA-22275 for every such locator, and both procedures call it (lines 710 and 731).
   - Probe 3, X CLOB := EMPTY_CLOB(): `DBMS_LOB.FREETEMPORARY(X)` runs (`=done`), and `DBMS_LOB.CLOSE(X)` is ORA-22289. Here both are ORA-22275, so FREETEMPORARY stops a valid block.
   - docs/evidence/plsql.md:891 (zh and ja :875) has the results of Oracle; no case tests them.
   - To do: `input_lob` in place of `require_lob` at these two lines (a freed LOB and a NULL keep their errors), and cases for FREETEMPORARY, CLOSE, READ (ORA-01403), CREATETEMPORARY and COPY of X. What X is after FREETEMPORARY was not measured.

Can wait:
- The same line of the docs says that what changes one is ORA-22275; only WRITEAPPEND has a case, not WRITE, TRIM, ERASE, OPEN, APPEND and COPY (measured, and right by reading).

Right by reading: the PLS-00382, 00306 and 00862 of a CLOB with their places, CAST, TO_CLOB, TO_NCLOB, TO_BLOB and their openness, LENGTH, INSTR, `||`, dynamic SQL, RAISE_APPLICATION_ERROR, VSIZE, and the math with the signs of zero agree with the probes. What Oracle takes and is not done says so. en, zh and ja say the same.

- 2026-12-27 21:43 pm: the first part merged with batch 289, main 3d3c97cf4; the rest is paused by the user.
