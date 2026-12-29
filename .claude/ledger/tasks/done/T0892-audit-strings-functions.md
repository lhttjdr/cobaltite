---
id: T0892
title: Audit of finished work - STRING, UNSTRING, INSPECT, reference modification, intrinsic functions
short: 补查：字符串和函数
state: merged
commits: [0bf37efc9]
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0892-audit-strings-functions
branch: t0892-audit-strings-functions
depends: []
claims: [design/cases/strings-functions.tsv]
size: M
estimate_h: 2
actual_min: 40
progress: 100
updated: 2026-12-29 12:48
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: STRING, UNSTRING, INSPECT in all forms, with overflow, pointers and overlapping items; reference modification at its limits; intrinsic functions, national data included.

## Cases

`design/cases/strings-functions.tsv`, 282 rows (STF-001 to STF-282), pages of VC 11.0 ja, and of older releases where the row says so: 221 ok, 17 refused, 24 defect, 20 unsettled. Programs: `apps/cobaltite-cli/tests/strings_cases.txt`, driver `strings_cases.rs`. Design page: `design/strings-functions.md`.
Run with `run` of the main checkout's binary (00:53): all 282 do what their row says is seen today. Never compiled or run: the driver, the compiled programs, Java, check, lint, graph. The columns compiled and java say `not looked at`; the first pool run writes them (`COBALTITE_WRITE_CASES=1`), and what it leaves as `?` is a finding. Not committed for this reason.

## Defects

Seen with `run` of the older binary. Between it and batch293 (6392beb6e) the diff of the files concerned (ir `strings.rs`, `functions.rs`, `operands.rs`, interp `strings.rs`, runtime `functions.rs`) has nothing on these points; the causes named were read in batch293. S = silent wrong result, V = valid code refused or stopped, A = what the page forbids is accepted, M = message.

1. **S, INSPECT evaluates subscripts late** (STF-242, 243, 244; HRLHLHPDF90C: "once, at the start of the statement"). `INSPECT T(I) TALLYING I FOR ALL "A" REPLACING ALL "A" BY "x"` on ABAAZZ, I = 1: gives ABxxZZ, page xBAAZZ. `TALLYING I ... N(I) ...` adds to the wrong counter (002 for 200), and so does BY T(I)(2:1). Cause: `Tally` and `Replace` are two operations, each evaluates its places itself (`ir/src/strings.rs` inspect, `interp/src/strings.rs` tally, replace). The same order is likely in native and Java.
2. **S, NUMVAL-F takes an exponent without a sign** (STF-196; GUID-5166B535, HRLHLHPDF790): `NUMVAL-F("1.5E3")` gives 1500, while TEST-NUMVAL-F of the same text gives 5, not conforming.
3. **V, a fraction as start or length stops the run** (STF-112; HRLHLHCLANU045F005: a fixed-point result is cut). `A(5 / 2:1)` ends with `A(0:1) is not within its 6 characters`; page: A(2:1). The message shows a 0 which the program does not have. Cause: `to_integer().unwrap_or(0)` in `interp/src/lib.rs:2207`, `native/src/lib.rs:969` and `native/src/calls.rs:333`; Java not looked at.
4. **V, UNSTRING into COMP, COMP-3, COMP-5** (STF-041; HRLHLHPDFC0B, rule marked MF: any numeric usage which MOVE takes): "has to have USAGE DISPLAY here" (`ir/src/strings.rs`, `receiver`).
5. **V, INSPECT ... TRAILING**, TALLYING and REPLACING (STF-098, 099; HRLHLHPDF90C, format 5): "not supported".
6. **V, NUMVAL and NUMVAL-C with DECIMAL-POINT IS COMMA** (STF-162; HRLHLHPDF710, 711): "not supported".
7. **V, E and PI refused as UAR012** (STF-136, 137; HRLHLHPDF70F, 715): the pages give the value to 18 digits, so the text of UAR012 ("none of which tells their digits") is wrong for these two.
8. **V, INSPECT TALLYING of a function** (STF-096; HRLHLHPDF90C: identifier-1 is a sending item, and function identifiers are named in the general rules): "not supported".
9. **A, STRING into a group** (STF-220; HRLHLHPDFC07: elementary).
10. **A, UNSTRING with COUNT IN or DELIMITER IN without DELIMITED BY** (STF-067; HRLHLHPDFC0B).
11. **A, REVERSE of a number** (STF-198; HRLHLHPDF71A: alphabetic, alphanumeric or national).
12. **A, POINTER too small for the size of the receiver and 1** (STF-034; HRLHLHPDFC07; UNSTRING has the same rule, not tried).

After review 1:
- 1 holds for STF-243 only; STF-242 and 244 are `unsettled` (docs/evidence, searched NE 3.0 to VC 12.0).
- V, UNSTRING into edited items (STF-217, 249), UNSTRING of a function (STF-274), COMP-1 as start and length (STF-261): T1055.
- A, UPPER-CASE, LOWER-CASE and TRIM of a number (STF-257 to 259), UNSTRING with a POINTER too small (STF-260): T1056.
- A, INSPECT CONVERTING with a character twice up to 6.0 (STF-251), and STF-106 (TRAILING with two characters, refused only because TRAILING is not supported): INSPECT, T1054.
- M, `YEAR-TO-YYYY(4, 9000)` names the wrong argument: "4 is not a valid argument".

Points for a decision, `unsettled` in the table:
- Items which share storage in STRING, UNSTRING, INSPECT: undefined by the pages, run without a word (STF-036, 070, 107, 108, 250): T1045.
- UNSTRING rule 21 against rule 22 (ANS85) on when subscripts are evaluated (STF-071, 248): ours is rule 21.
- STRING with the pointer as subscript (STF-246, 247), and with a pointer of 0 where nothing is moved (STF-037): no page.
- UAR012 also refuses MEAN, MEDIAN and MIDRANGE where the result is exact (STF-146), and `--unspecified UAR012=unguaranteed` changes nothing, so SQRT and the like have no way at all for MF.

Not covered: rows do not name `forms`, so `design/open-forms/strings-functions.txt` still has its 682 lines; ANSI85 and OSVS restrictions on reference modification; dynamic-length items; CHAR-NATIONAL; the pages of JVM, BS2000 and ACU.

## Time

- 2026-12-29 08:16 → 08:47 runtime-engineer
- 2026-12-29 09:06 → 09:15 runtime-engineer (review 1)

## Log

- 2026-12-29 08:47 runtime-engineer: pages read, 248 programs written and run with `run`, table, page and driver written.

- 2026-12-29 09:15 runtime-engineer: the 21 points of review 1 are in the table (282 rows), the design page and the driver. Patch `~/.cobaltite/patches/batch294/t0892/t0892-review1.patch`, whole, on 6392beb6e. For the PM: the line for cases.md proposed at the end of review 1 is right as it stands.
- 2026-12-29 12:48 PM: closed, in main with 0bf37efc9. Left: STF-096, 098, 099, 106, 243, 251 are T1054.

## Result

## Review 1 (RETURN)

T0892 review by reading: **RETURN**.

Scope: I read all 248 programs against their pages, the national rows (201-205) more lightly. The older binary was used for about 20 trials and for the Java translation of 148-248 (not 179-191, nor rows refused in all three ways). Java marks of 001-147 and all compiled marks are unchecked. All pages are VC 11.0 ja unless named. Rows not named here: I found no contradiction with their page.

**Wrong or unsupported expected results**
1. STF-217 (UNSTRING into an edited item refused, `ok`): on HRLHLHPDFC0B, syntax rule 4 [rocket] (marked [MF] in ED 2.1 en) replaces rules 2 and 3. It forbids editing only for identifier-2 and -3, not for identifier-4. By the rule STF-041 rests on, this is valid code refused: `defect`, priority V. It is missing from the defect list.
2. STF-036 (STRING, sender = receiver): HRLHLHDPF60RU031 calls overlap undefined only when the items are NOT defined by the same data description entry. Here they are the same, so "the result is undefined" is not what the page says. HRLHLHPDFC07 moves one character at a time, which could give XXXX; we show XXB. Restate the row, and add one with two different entries (REDEFINES).
3. STF-238: HRLHLHPDF710/711 say a non-integer result of NUMVAL and NUMVAL-C is in floating-point form. 123456789.123456789 exact to 18 digits is therefore not supported: `unsettled`. The same sentence is on MAX, MIN, SUM, RANGE and REM (70T, 70X, 71F, 718, 719); no row or design line mentions it.
4. STF-090, second half (CONVERTING "BB"): HRLHLHPDF90C of VC 2.3 U2, 5.0 and 6.0 and ED 2.1 en forbids the same character twice in literal-4. The "syntax rules for format 4" section is missing from 7.0 on. Split the row by release.
5. STF-102 and 109: equal length and the size of a figurative constant in CONVERTING stand only in that same section. The cited 11.0 page does not have them; cite VC 6.0.
6. STF-242 and 244 (format 3, reported as defect 1, S): the page says "evaluated once at the start", but also that format 3 runs as two successive INSPECT statements, which supports today's result. The conflict is not mentioned; search further or mark `unsettled`. STF-243 (format 1) is a sound defect.
7. STF-209: HRLHLHCLANU045F005 does not name class DBCS. The right page is HRLHLHDBCS01S010; the result is right.
8. STF-245: no page tells what a too-small counter gets, so the source does not support `ok`. The title says "the run stops", the result "refused"; it does stop at run time (a DISPLAY before it is shown).
9. STF-160 (`7db`): the diagram on HRLHLHPDF710 has only CR and DB in capitals. Lower case has no source (doubt).

**Rows that do not test what they say**
10. Java marks contradicted by the older binary. Marked right but refused: 195, 206-209, 232, 234, 238. Marked refused but translated: 156. 196 is `wrong` in Java, but is really refused (no NUMVAL-F). The driver accepts any failure as `wrong`, so 162 and 196 pass for another reason; `wrong` should also state what is seen today.
11. STF-168 and 169: LENGTH and BYTE-LENGTH run today; only LENGTH-AN is refused. Working behaviour (COMP-3, group, DEPENDING ON) is hidden in a `refused` row. Split them.
12. STF-106: refused only because TRAILING is not supported at all; `trailing "A"` gets the same message. Not `ok`. STF-205 likewise: its message is about national items being only for IBM, not about mixed classes.
13. STF-236: the title says LENGTH, but the program has none. `DISPLAY FUNCTION LENGTH(a)` is refused today. HRLHLHPDF792 [ISO2002] allows an integer function wherever an integer item may stand: add a row, probably a defect.
14. design/strings-functions.md: rule 22 of UNSTRING is marked [ANS85], not "for Micro Focus" (the task file has the same error). Known limits for Java lack DBCS items, a MOVE within one item, and the characters of a number with decimals (`n(1:12)` in 238).

**Missing cases**
15. UPPER-CASE, LOWER-CASE and TRIM of a number: accepted today; same defect as STF-198 (HRLHLHPDF70S, 71H, GUID-9DE0BF67).
16. UNSTRING with a POINTER too small for size + 1: tried, `pic 9` for `x(20)` is accepted; same defect as STF-034 (HRLHLHPDFC0B, rule for identifier-7).
17. Reference modification with a floating-point start or length: rounded, not cut (HRLHLHCLANU045F005); COMP-1 is refused today with UAR001. Also a part with subscript ALL.
18. Length 0 with SSRANGE"3" is allowed at run time (HRCDRHCDIR6Q); STF-126 has only the default.
19. A floating-point argument for an integer function (HRLHLHCLANU045F004); year + argument-2 outside 1700-9999 (HRLHLHPDF71K, 70B, 70D); ALL over a table with 0 occurrences (HRLHLHPDF791; stops today); NUMVAL over 18 digits.
20. UNSTRING of a function: refused today, no row. UNSTRING into a group: runs, no row.
21. Releases: rows cite 11.0 only. TRIM, NUMVAL-F, HEX-OF and BYTE-LENGTH have pages from 6.0, TEST-DATE-YYYYMMDD from 7.0, UUID4 from 8.0; no row or link tests the level before.

**Defects confirmed against their pages**: STF-034, 041, 067, 096, 098, 099, 112, 136, 137, 162, 196, 198, 220, 243. **Unsettled, agreed**: 037, 070, 071, 107, 108, 231, 246, 247, 248. STF-037 and STF-016 rest on the same sentence of HRLHLHPDFC07; say why they differ.
Proposed line for cases.md: "A rule taken from the newest page: is its section also in the older editions, and did a section vanish?"

**09:31**: table corrected after the review (patch batch294/t0892/t0892-review1.patch, on 6392beb6e). Blocked: needs a machine for the columns compiled and java. To run: strings_cases (COBALTITE_WRITE_CASES=1 writes the ways), design_cases, every_form, manual_pages, docs_contents, json, unspecified; packages cobaltite-rules, -runtime, -semantics, -ir, -interp, -java, -llvm, -native; parser diagrams; clippy; precheck. Generated there: crates/cobaltite-java/src/Unspecified.java (COBALTITE_WRITE_UNSPECIFIED=1), crates/cobaltite-rules/tests/options_dump/hashes.tsv (COBALTITE_WRITE_OPTIONS_DUMP=1).

## Tests of the commit

i-00fed5add32d3fd2d: strings_cases 2 (282 cases, each run, compiled and in Java), design_cases 4, docs_contents 3, manual_pages 3: 0 failed. No whole precheck and no clippy (DEADLINE.md: none before 10:50); its text step: nothing found.
