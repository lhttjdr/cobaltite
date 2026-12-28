---
id: T0891
title: Audit of finished work - MOVE, arithmetic, numeric formats, ROUNDED, SIZE ERROR, editing
short: 补查：MOVE 和算术
state: ready-to-merge
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0891-audit-move-arithmetic
branch: t0891-audit-move-arithmetic
depends: []
claims: [design/cases/move-arithmetic.tsv, design/move-arithmetic.md, apps/cobaltite-cli/tests/arithmetic_cases.rs, apps/cobaltite-cli/tests/arithmetic_cases.txt]
size: M
estimate_h: 2
actual_min: 55
progress: 100
started: 2026-12-29 01:24
updated: 2026-12-29 02:19
finished: 2026-12-29 02:19
commits: [2e1a95f52]
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: MOVE between all categories; ADD to COMPUTE with ROUNDED and SIZE ERROR, intermediate precision; DISPLAY, COMP, COMP-3, COMP-5, COMP-X, floating point; signs; TRUNC, NOTRUNC, IBMCOMP; numeric editing and de-editing; comparison of unlike items. Micro Focus first.

## Cases

## Defects

`num-NNN` is the row of `design/cases/move-arithmetic.tsv`; its whole program with the expected output is in `apps/cobaltite-cli/tests/arithmetic_cases.txt`. Who corrects one writes `right` for `wrong` there and `ok` in the table; `COBALTITE_CASES=num-199,num-200` runs only these. Page texts: ED 2.1 en, those marked * also read in ED 10.0 ja.

### Silent wrong result

1. **run and compiled: NOTRUNC, no size error by the picture.** `$SET NOTRUNC`, `01 A PIC 99 COMP VALUE 13. ADD 150 TO A ON SIZE ERROR DISPLAY "E" NOT ON SIZE ERROR DISPLAY "N" END-ADD`: N and A = 163; expected E and 13. "Regardless of the setting of any directive, an arithmetic statement gives the size error condition if the result has more decimal digits than specified in the PICTURE" (HRLHLHCLANU939*). All five statements; NOT ON SIZE ERROR alone is carried out too. num-199 200 201. Cause: `Number::put` with `checked` asks the bytes for `holds_bytes()` (crates/cobaltite-runtime/src/number.rs:770). Without the phrase 163 is right (HRLHLHCLANU940, num-146). The same usage serves TRUNC(BIN) of IBM and binary-truncate of GnuCOBOL: the correction is for Micro Focus only. Java refuses NOTRUNC.
2. **All three ways: PIC X(n) COMP-X or COMP-5 moved to PIC X has the digits of the bytes, not those of the page.** X(2) COMP-X VALUE 12 to X(6): `00012 `, expected `0012  `; X(4): 10 digits, expected 9; X: 3, expected 2. "equivalent to specifying an integer item with 2, 4, 7, 9, 12, 14, 16 or 18 decimal digit positions" (HRLHLHPDF40Q). DISPLAY already follows it (`digits_shown`), MOVE does not (`digits_held`). num-024 205. What a value of more digits (65535 in X(2)) gives is told by no page.

### Valid code refused or stopped

3. **COMP, COMP-3, COMP-5 and COMP-X compared with a text, a group or SPACE / HIGH-VALUE.** `IF A = "0012"`, A PIC 9(4) COMP: "only an integer with USAGE DISPLAY can be compared with characters". "[MF] Numeric and nonnumeric operands can be compared when their usage is not the same. The numeric operand is treated as if it were moved to a USAGE DISPLAY item of the same size" (HRLHLHPDF60C*). num-174 175 206 to 210. crates/cobaltite-ir/src/conditions.rs:1069. Common in real programs. Likely also EVALUATE, SEARCH WHEN and PERFORM UNTIL, which use the same conditions (not run).
4. **A numeric literal as VALUE of a numeric-edited item.** `01 A PIC ZZ9.99 VALUE 12.5`: "only a number can have a numeric VALUE". "[MF] If the item is numeric edited, the value can be a numeric literal ... the same as if the numeric literal were moved" (HRLHLHPDF40R*, lhpdf40r of SE 4.0 SP2). num-098 204. crates/cobaltite-ir/src/lower.rs:1799, for the Report Writer reports.rs:757 (not run).
5. **MOVE ALL "12" to a number or edited item.** "N is a number, which cannot receive this constant". "All dialects within this COBOL implementation fully support this obsolete ALL literal syntax" (HRLHLHCLANU014F004). num-040 202 203. crates/cobaltite-ir/src/statements.rs:2492.
6. **De-editing an item whose characters do not fit its picture stops with error 163.** Expected zero: "If the data item contains data which does not conform to the edited picture, zero is moved to the target" (HRLHLHPDFA02*). num-063.
7. **MOVE "1.5" or MOVE "abc" to a number stops with "this is not a valid number" after the program has begun**; expected zero in the item, beside an error of the compiler: "an error is reported, and zero moved to the target" (HRLHLHPDFA02*). `check` has only a remark (DAT007), and `check --json --for run` tells 0 refusals. num-034. The reviewer decides whether the run goes on with zero or is refused before it starts; to stop in the middle is neither.
8. **`cobaltite java` panics in a debug build: MOVE of a PIC 9(38) COMP-3 without VALUE.** "attempt to multiply with overflow", number.rs:390: 39 half bytes in an i128; `run` does the same when the unused half byte is not zero (x"99...9f"). A release build has no overflow check: not run there, the number could be wrong without a word. No row, as the result depends on the build. Program: `01 B PIC 9(38) COMP-3. 01 A PIC 9(38). MOVE 1 TO B MOVE B TO A`.

### Invalid code accepted, wrong message

9. **MOVE of an index-name or index data item to a number is carried out** (the occurrence number is moved); "may not be specified as an operand of a MOVE statement" (HRLHLHPDFA02). `check` has only the remark PRT001. num-233.
10. **Java: spaces in COMP-3** give "0x2020 is not a packed number", without place, name and error 163, which `run` and compiled programs tell. num-195. Also Java for num-063: "'abcdef' is not what its picture shows", without 163.

### Features not there (state refused)

External floating-point pictures (num-096 097, HRLHLHPDF40G) and B-AND, B-OR, B-XOR, B-NOT (num-158, HRLHLPDF603S002), in all three ways. For them no user document that says "not yet" was found by a search of docs/ for the words.

### Accepted without a word, no page settles it

- The sign of a negative number which is cut to zero in an edited item: no sign is shown (num-103).
- MOVE of more than the bytes of COMP-X and COMP-5 hold: the low bytes are kept (num-228).

## Time
- 2026-12-29 01:24 → 2026-12-29 02:19 runtime-engineer (55 min)

## Log
- 2026-12-29 01:24 runtime-engineer: started; reading the pages of MOVE, arithmetic, PICTURE, USAGE and TRUNC.

- 2026-12-29 01:35 runtime-engineer: table of 198 rows written from the pages, each with a program; first run on the pool machine.

- 2026-12-29 02:19 runtime-engineer: 2e1a95f52; arithmetic_cases 2/2, manual_pages 3/3, precheck ok (304 s). The test was seen to fail when a right row was marked wrong, a defect was marked right and a refused row was marked right.

## Result
242 rows: 211 ok, 21 defect (9 causes; a tenth, number 8, has no row), 3 refused, 7 unsettled. All rows are run by `arithmetic_cases` in run, compiled and Java (output, message, zero or non-zero status), the defects and unsettled ones too; `the_table_has_the_cases` ties the table to the programs. No product code changed.
Rows without a test before: not matched row by row. Measured instead: for 21 rows no test cited any of their pages (HRLHLHDPF60RU032, HRLHLHCLANU036 and 939, HRLHLPDF603U007 and others). No test covered the defects, as the suites were green with them.
About 12 expected results of the first draft were my own mistakes (counts of digits, places of a floating sign) and were corrected against the page after a run, not copied from the output.
check was run on the first 224 rows: no false problem for a valid one. lint gave no crash. graph was called with wrong arguments and so was not tried.
Not covered: GnuCOBOL, IBM and other dialects (the pool has no cobc); older levels of Micro Focus; MF options which only existing tests have (COMP, SPZERO in detail, ARITHMETIC"OSVS" beyond one row, HOST-NUMMOVE beyond one row); COMP-1 and COMP-2 with UAR001 accepted; the exact exit status where a run stops; Windows; release builds.
arithmetic_cases takes about 190 s on the shared pool machine.

## Notes for others
- `check` is silent or has only a remark where run refuses: a number with decimals to PIC X (num-026 027), MOVE SPACE to a number (num-030), a number with decimals compared with a text (num-177).
- CHECKDIV"COBOL370" ends with "division by zero" without the number 048 of its page (HRCDRHCDIR1U), num-139.
- `2 ** (3 ** 2)` is refused as UAR004 although the exponent is always an integer (num-223).

## Review 1 (RETURN)

T0891 review of 2e1a95f52: RETURN (table only; T0915 can go on with points 1 to 5)
By reading. I also ran three small programs with main's built binary (`run` only); nothing in the worktree changed.
The expected values of defects 1, 2, 3 and 10 are right. What is missing are neighbour rows and sources; without them, correction 2 can make a new silent error.

**Touching 1, 2, 3 and 10**

1. **Defect 2 (num-024, 205): a value with more digits than the picture has no row.** This is the main risk.
   - No page gives the result. If MOVE simply takes the digits of HRLHLHPDF40Q, X(2) COMP-X 65535 to PIC X changes from `65535` (today) to `5535`, without a word.
   - The same loss exists today: PIC 99 COMP-X 163 to X gives `63`, and NOTRUNC PIC 99 COMP 163 gives `63` (both run). Cause: `% power(self.digits)` in number.rs:573.
   - Add `unsettled` rows for X(n), 9(n) COMP-X/COMP-5 and NOTRUNC COMP, and a registered point after the search. The comparison of defect 3 needs the same rows.
2. **Defect 2, levels.**
   - X(1) to X(8) have 2, 4, 7, 9, 12, 14, 16, 18 digits in every edition read, from COBOL for UNIX 5.0 and Object COBOL 4.1 to VC 12.
   - Later editions (seen in ED 7 to 10 ja, VC 10 and 12 en) go to X(16), but list 17 numbers for 16 sizes. X(9) to X(16) therefore need rows as `unsettled`, or the choice in `digits_of_alphanumeric` stated.
3. **Defect 1 (num-199 to 201): right.**
   - HRLHLHCLANU939 has the sentence from Object COBOL 4.1 to VC 12. HRLHLHCLANU940 does not contradict it: its 163 is without a phrase.
   - num-201 does not show A. By the project's rule `not-on-size-error-alone = "no-phrase"` and page 940 it is 163 (today's run stores 163 too, but wrongly shows N). Add it, or the correction may leave 13.
   - Missing rows:
     - NOTRUNC ADD 250 without a phrase: 7 in Object COBOL 4.1, SE 2.0 and NX 3.0 to 4.0; "undefined results" in SE 4.0, NX 5.0 and later.
     - A already beyond the picture (MOVE 163, then ADD 1 with ON SIZE ERROR).
     - IBMCOMP; REMAINDER; ROUNDED; CORRESPONDING.
4. **Defect 3 (num-174, 175, 206 to 210): right.**
   - The sentence of HRLHLHPDF60C is in the same words from COBOL for UNIX 5.0 and Object COBOL 4.1 to VC 12. I did not find it in our copy of SE 4.0 SP2 (`lhpdf60c.htm` is not there).
   - Doubt: num-174 line 2 (negative COMP-3). "Moved to a USAGE DISPLAY item" could keep the sign. The first rule of the page plus HRLHLHPDFA02 supports "sign not moved"; write that reason down.
   - Missing rows: X(4) COMP-X (9 digits), LOW-VALUE, ALL literal, P items, a COMP-3 number with decimals (must stay refused), EVALUATE, SEARCH, PERFORM UNTIL.
5. **Defect 10 (num-195), also num-194: result right, source too weak.**
   - HRLHLHDPF60RU033 says "undefined ... may be detected" and gives no number. Cite HRRTRHRTSW0E (VC 8.0 and 11.0 ja: switch F, on by default, all numeric items, error 163).
   - It holds for intermediate code and CHECKNUM only; the default is NOCHECKNUM (HRCDRHCDIR1V). Say so in the row.

**Defects 4 to 7 and 9**

6. **num-034, decision: go on with zero, and report an error before the run. Do not refuse.**
   - HRLHLHPDFA02 gives the value ("an error is reported, and zero moved to the target"), in the same words from COBOL for UNIX 5.0 to VC 12. A value only makes sense if the program runs.
   - The severity is on no page I found. By default only S-level errors stop intermediate code from running (switch E, COBOL for UNIX 5.0, system-reference-2-25).
   - The row tests neither the message nor "abc", an edited target, "-5", " 12" or "". "-5" stops today as well.
7. **num-098, third item: not supported.** `PIC Z,ZZ9- VALUE -1234` conflicts with a syntax rule of the same page (HRLHLHPDF40R): a signed literal needs a signed numeric item. Take it out or make it `unsettled`. The 12.5 part and num-204 are right.
8. **num-202, COMP-3 half: doubt.** The page repeats ALL to the "character positions" of the item; for COMP-3 it does not say digits or bytes. num-040 and 203 are right. Missing: a target with decimals.
9. **num-063: right**, for DE-EDIT"2". DE-EDIT"1" ignores the picture (HRCDRHCDIR2K) and has no row.
10. **num-233: right, too narrow.** An index data item as sender and as receiver is accepted too (run); no row.

**States and sources**

11. **num-139 must be `defect`.** HRCDRHCDIR1U names run-time error 048; the row only looks for "zero", and the audit's own note says 048 is missing.
12. **num-138, 147, 148 and 220 are `ok` on pages that say unpredictable or undefined.** For num-138 the page even says that the program continues. Stopping is our policy: a registered point or `unsettled`, as cases.md asks. For num-220 the F switch does not help, as the sender is PIC X.
13. **num-223 should be `defect`.** `2 ** (3 ** 2)` is settled: parentheses first (HRLHLPDF603U007), 40-digit register (HRLHLPDF603S005), so 0512. num-224 stays `unsettled`.
14. **No row names an edition**, which cases.md asks for. It matters for the rows with more than 18 digits (num-066, 123, 125, 126, 214): ED 2.1 allows 18 by default and 38 only with INTLEVEL"4" (HRLHLHPDF40G); ED 10 allows 38.
15. **num-196 names HOST-NUMCOMPARE but only runs a MOVE.** It needs a comparison.
16. **Refused rows (num-096, 097, 158):** I read the picture rules for 096 and they fit; I did not check 097 and 158 against their pages. Other unsettled rows (num-103, 160, 163, 228): the state can stay.

**Other missing cases:** a negative arithmetic result in COMP-X (HRLHLHCLANU943 covers only non-arithmetic statements).

Sample: I read the programs of about 75 rows, most of them `ok`, edges first. Apart from the points above I found no `ok` value that contradicts its page. I did not recompute every editing row.

Proposed lines for cases.md:
- "A rule that gives an item fewer digits than its bytes hold: a row with a value beyond those digits, in MOVE and in comparison."
- "A row whose page names an error number looks for the number, not for a word of the message."

Needs: PM to pass points 1 to 5 to T0915 now; the author corrects 6 to 16 in the table.
