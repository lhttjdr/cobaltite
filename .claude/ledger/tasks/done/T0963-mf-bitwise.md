---
id: T0963
title: Micro Focus - B-AND, B-OR, B-XOR, B-NOT in COMPUTE are refused
short: MF 位运算 B-AND 等
state: merged
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: ../koopa-rs-t0963-b294
branch: t0963-b294
depends: []
claims: [expressions in crates/cobaltite-ir and runtime]
progress: 100
started: 2026-12-29 06:26
updated: 2026-12-29 12:48
batch: 295
---

## Brief

HRLHLPDF603S002 (ED 2.1) gives results: 2 B-OR 4 = 6; B-NOT 2 = 65533 (2 bytes); 2 B-XOR 4 + 1 = 7; 2 B-AND 2 = 2. Research since which release, precedence and sizes, then grammar, run, compiled, Java. Evidence and program of each: /home/demo/.cobaltite/patches/examples/micro-focus.tsv and the task file of T0950. Try each on the newest build first (T0950 used an older one).

## Evidence

Read, no program of Micro Focus was run. State `defect` = the page gives the result and we refuse today ("not supported: N2 B-OR N3", in run, compiled and Java; checked with the build of the main checkout). `worked out` = computed from the rules of the page.

**Conclusion**
- **Release**: described first in Server Express 4.0 SP2, Mainframe Express 3.0, Net Express 5.0 and Server Express 5.0 (`lhpdf603`), and in every later release. The chapter of Net Express 4.0 and Server Express 4.0 SP1 (both level 12) has none, nor have Net Express 3.0 and Server Express 2.2. The words are reserved from MF11 on, so level 11 and these two products reserve them without a description. `XML GENERATE` in `Cobol.kg` has the same limit already: `MF<12 MF=NE-4.0 MF=SX-4.0-SP1`.
- **Operands**: COMP-5, COMP-X, numeric literals.
- **Size**: that of the largest item; the smaller one is moved, so its value counts. For AND, OR and XOR of integers which are not negative the size makes no difference to the value; only B-NOT needs it.
- **Sign**: not told. All examples have items without a sign.
- **Shifts**: native COBOL has none.
- The grammar has the operators in the right order already (`arithmeticExpression` of `Cobol.kg`, from its line 9260 on); what is missing is after it.

**Cases** (form of `design/README.md`; ids and columns to be fitted to the area's table)

```tsv
id	situation	expected	source	run	compiled	java	test	state
BIT-001	N2 PIC XX COMP-5 = 2, N3 PIC XXXX COMP-5 = 4, N1 PIC 9(9): COMPUTE N1 = N2 B-OR N3	6	HRLHLPDF603S002 (ED 2.1 en), xm0i7mmT6SRu4sTHKImiUQ (VC 11.0), d2qVQfunM6pOOH13U6Vd4A (VC 12.0): example of ED 2.1; those of 11.0 and 12.0 have n1 for n3, a slip	no	no	no		defect
BIT-002	The same items: COMPUTE N1 = B-NOT N2	65533: the size of the item (2 bytes), without a sign	HRLHLPDF603S002 (ED 2.1 en), xm0i7mmT6SRu4sTHKImiUQ (VC 11.0), d2qVQfunM6pOOH13U6Vd4A (VC 12.0): example	no	no	no		defect
BIT-003	The same items: COMPUTE N1 = N2 B-XOR N3 + 1	7: + comes before B-XOR	HRLHLPDF603S002 (ED 2.1 en), xm0i7mmT6SRu4sTHKImiUQ (VC 11.0), d2qVQfunM6pOOH13U6Vd4A (VC 12.0): example; HRLHLPDF603U007 (ED 2.1 en), 3vJulV6IiNNG6rwOOvyK~w (VC 11.0), ZxK3Yknjde0~SzAgUiwQ6w (VC 12.0)	no	no	no		defect
BIT-004	The same items: COMPUTE N1 = N2 B-AND 2	2: a numeric literal is an operand	HRLHLPDF603S002 (ED 2.1 en), xm0i7mmT6SRu4sTHKImiUQ (VC 11.0), d2qVQfunM6pOOH13U6Vd4A (VC 12.0): example	no	no	no		defect
BIT-005	The same items: IF N2 B-AND N3 = N2	false, as 2 B-AND 4 is 0 and N2 is 2: nothing is displayed	HRLHLPDF603S002 (ED 2.1 en), xm0i7mmT6SRu4sTHKImiUQ (VC 11.0), d2qVQfunM6pOOH13U6Vd4A (VC 12.0): example of ED 2.1; the result is worked out, the page does not print it	no	no	no		defect
BIT-006	N2 = 2, N3 = 6: IF N2 B-AND N3 = N2	true: the relation comes after B-AND	the same example with a value which makes it true; worked out	no	no	no		defect
BIT-007	B-EXOR in place of B-XOR	the same as B-XOR	HRLHLPDF603S002 (ED 2.1 en), xm0i7mmT6SRu4sTHKImiUQ (VC 11.0), d2qVQfunM6pOOH13U6Vd4A (VC 12.0): "B-XOR and B-EXOR are equivalent"	no	no	no		defect
BIT-008	Order without parentheses: 1st unary + - B-NOT, 2nd **, 3rd * /, 4th + -, 5th B-AND, 6th B-XOR B-EXOR, 7th B-OR; literals: 1 B-OR 2 B-XOR 3 B-AND 6	1: 3 B-AND 6 = 2, 2 B-XOR 2 = 0, 1 B-OR 0 = 1 (from left to right it would be 0)	HRLHLPDF603U007 (ED 2.1 en), 3vJulV6IiNNG6rwOOvyK~w (VC 11.0), ZxK3Yknjde0~SzAgUiwQ6w (VC 12.0); the value is worked out	no	no	no		defect
BIT-009	4 B-OR 1 * 2 and (4 B-OR 1) * 2	6 and 10	HRLHLPDF603U007 (ED 2.1 en), 3vJulV6IiNNG6rwOOvyK~w (VC 11.0), ZxK3Yknjde0~SzAgUiwQ6w (VC 12.0); worked out	no	no	no		defect
BIT-010	Operators of one level: 7 B-XOR 2 B-XOR 1	4, from left to right (any order gives it)	HRLHLPDF603U007 (ED 2.1 en), 3vJulV6IiNNG6rwOOvyK~w (VC 11.0), ZxK3Yknjde0~SzAgUiwQ6w (VC 12.0): "from left to right"	no	no	no		defect
BIT-011	N3 B-AND B-NOT N2 with N3 = 6 (4 bytes), N2 = 2 (2 bytes)	4: B-NOT gives 65533 in 2 bytes, which is moved to 4 bytes	HRLHLPDF603S003 (ED 2.1 en), 1yBXC8TBJVY7UD_ofdX_EA (VC 11.0), U_6VwXdQ2~KhOGXCg2hF0Q (VC 12.0): a unary operator may follow a binary one; HRLHLPDF603S002 (ED 2.1 en), xm0i7mmT6SRu4sTHKImiUQ (VC 11.0), d2qVQfunM6pOOH13U6Vd4A (VC 12.0): sizes; worked out	no	no	no		defect
BIT-012	B-NOT (N2)	as B-NOT N2: 65533	HRLHLPDF603S003 (ED 2.1 en), 1yBXC8TBJVY7UD_ofdX_EA (VC 11.0), U_6VwXdQ2~KhOGXCg2hF0Q (VC 12.0): "(" may follow a unary operator	no	no	no		defect
BIT-013	B-NOT - N2, B-NOT B-NOT N2, - B-NOT N2	an error: a unary operator may not follow a unary one	HRLHLPDF603S003 (ED 2.1 en), 1yBXC8TBJVY7UD_ofdX_EA (VC 11.0), U_6VwXdQ2~KhOGXCg2hF0Q (VC 12.0)	no	no	no		refused
BIT-014	Operands of different size: N2 = 2, N3 = 65536 + 4: N2 B-OR N3	65542: the smaller is moved to an item of the size of the larger	HRLHLPDF603S002 (ED 2.1 en), xm0i7mmT6SRu4sTHKImiUQ (VC 11.0), d2qVQfunM6pOOH13U6Vd4A (VC 12.0); worked out	no	no	no		defect
BIT-015	COMP-X and COMP-5: X2 PIC XX COMP-X = 258, N3 PIC XXXX COMP-5 = 1: X2 B-OR N3	259: the smaller is moved, so its value counts and not the order of its bytes	HRLHLPDF603S002 (ED 2.1 en), xm0i7mmT6SRu4sTHKImiUQ (VC 11.0), d2qVQfunM6pOOH13U6Vd4A (VC 12.0): mixed types; worked out	no	no	no		defect
BIT-016	COMP-5 and COMP-X by digits (PIC 9(4) COMP-5 = 2): B-NOT	65533: the size of the storage counts, not the digits	HRLHLPDF603S002 (ED 2.1 en), xm0i7mmT6SRu4sTHKImiUQ (VC 11.0), d2qVQfunM6pOOH13U6Vd4A (VC 12.0): "the size of the largest item used"; worked out	no	no	no		defect
BIT-017	Other sizes, B-NOT 0 of PIC X, X(4), X(8) COMP-5; also 9(6) COMP-5 of 3 bytes with NOIBMCOMP	255, 4294967295, 18446744073709551615; 16777215	HRLHLPDF603S002 (ED 2.1 en), xm0i7mmT6SRu4sTHKImiUQ (VC 11.0), d2qVQfunM6pOOH13U6Vd4A (VC 12.0); worked out	no	no	no		defect
BIT-018	A level 78 and H"nn" as an operand	as the literal of the same value: ITEM B-OR 78-NAME	GUID-73D86CCB (ED 11.0 ja), an example for CICS: compute x = x B-OR 78-lk-uxc-TRUE-on-start (form only)	no	no	no		defect
BIT-019	The result into a receiver which is smaller, edited, signed or ROUNDED, with ON SIZE ERROR	as any COMPUTE stores its value	COMPUTE; the bitwise pages say nothing else	no	no	no		defect
BIT-020	Where an arithmetic expression may stand besides COMPUTE and IF: EVALUATE, UNTIL, WHEN, subscript, reference modification	the value of the expression	HRLHLPDF603S002 (ED 2.1 en), xm0i7mmT6SRu4sTHKImiUQ (VC 11.0), d2qVQfunM6pOOH13U6Vd4A (VC 12.0): "can be used in arithmetic expressions"	no	no	no		defect
BIT-021	An operand which is DISPLAY, COMP, COMP-3, COMP-1 or COMP-2: N2 B-AND D1 (PIC 9(4))	an error which names the operand and its usage: only COMP-5, COMP-X and numeric literals	HRLHLPDF603S002 (ED 2.1 en), xm0i7mmT6SRu4sTHKImiUQ (VC 11.0), d2qVQfunM6pOOH13U6Vd4A (VC 12.0): "can only be used ... with COMP-5, COMP-X or numeric literal operands". The rule wins over the examples of 11.0 and 12.0, which have the DISPLAY item n1 as an operand and values that do not fit together (6 needs n1 = 4)	no	no	no		refused
BIT-022	A signed item or a negative value as an operand (S9(4) COMP-5 = -2; B-NOT of a signed item; - N2)	refused: whether the temporary item has a sign is told nowhere	searched, see below	no	no	no		unsettled
BIT-023	B-NOT of a literal, of a level 78, or of an arithmetic result (B-NOT 3, B-NOT (N2 + 1))	refused: the size is that of "the largest item used" and there is no item	searched, see below. display (b-not 3) in "Operators - in COBOL and Java" (GUID-D846BEBD; lpi1742953087283 of VC 12.0) is managed COBOL and has no result	no	no	no		unsettled
BIT-024	An operand with decimals: PIC 9(3)V9 COMP-5, 1.5, or a quotient N2 / 4	refused: what the bits of it are is told nowhere	searched, see below	no	no	no		unsettled
BIT-025	An arithmetic result as an operand, not negative and an integer (N3 + 1)	its value; AND, OR and XOR of such values do not depend on the size	HRLHLPDF603S002 (ED 2.1 en), xm0i7mmT6SRu4sTHKImiUQ (VC 11.0), d2qVQfunM6pOOH13U6Vd4A (VC 12.0): example N2 B-XOR N3 + 1	no	no	no		defect
BIT-026	The words as names of data items below level 11	names: the words are reserved from MF11 (LANGLEVEL 11) on	lrares of Net Express 3.0; FS3BfOSjm3z70o3SWTOicQ (VC 11.0)	yes	not looked at	not looked at		no-test
BIT-027	B-LEFT, B-RIGHT (shifts) in COMPUTE of native COBOL	a syntax error, as today: no page of native expressions has them	HRLHLPDF603S003 (ED 2.1 en), 1yBXC8TBJVY7UD_ofdX_EA (VC 11.0), U_6VwXdQ2~KhOGXCg2hF0Q (VC 12.0); only in OPERATOR-ID (GUID-13A76989, iFM518wi~skPo14d3sFu8Q) and in managed COBOL (HUcnAvhCszBiGmhjd64oMg, GUID-D846BEBD, enum values in 6wPq9WkOb7s6Fi6sey757w)	no	no	no		refused
BIT-028	B-SHIFT-L, B-SHIFT-R, B-SHIFT-LC, B-SHIFT-RC	not Micro Focus: in no page and in no table of reserved words	all tables of reserved words up to 12.0	no	no	no		refused
BIT-029	Order in managed COBOL (JVM, .NET)	not for native programs: its page lists b-right b-left, b-or, b-xor, b-and, **, * /, + -, which contradicts the native order	GUID-CF8F85BD (ED 11.0 ja), HUcnAvhCszBiGmhjd64oMg (VC 12.0)	no	no	no		refused
BIT-030	Level 78 with B-AND, B-OR, B-XOR	done already: LVP-005 of design/cases/mf-level-78.tsv; from left to right without LEVEL78-PREC	x8Z6XLzodKj7q_Fs5M9XZQ (VC 11.0)	yes	not looked at	not looked at		ok
```

**Not told by any page** (three rows `unsettled`): the sign of the temporary item, the size of a literal or of an arithmetic result under B-NOT, operands with decimals. Two items of the same size, one COMP-5 and one COMP-X, are not told either: "the smaller operand is moved" has no smaller one there; taking the values, as for other sizes, is a reading of ours.

**Searched**
- `reference/micro-focus`, all HTML, for the operators in either case: the pages in the table, the iterator example `if i b-and 1 = 0` (GUID-A1AEE158, managed), `HRLHLHPDF910` and GUID-653C3E8B (BOOLEAN-OF-INTEGER, items of USAGE BIT, another statement format).
- The routines "as if" which the operators work, CBL_AND, CBL_NOT, CBL_XOR (VC 12.0 PJCQqicIncqpVa0OC3yY2w, yZszGkM66BegkFyN8CMKRg, 7UfQnxMp6JZrMRiooPPyoA; `prcblr.htm` of Server Express 4.0 SP2): bytes from the left, no word of sign.
- Titles of the compiler messages (`vcedmessages-12.0-en/toc.json`): only COBCH0759 "Illegal use of logical operator" is near.
- WebSearch, English and Japanese, no browser: only copies of the same pages. `HHPTCHPTIP05` of VC 3.0 (programming tips), which it named, was not read: microfocus.com answers 403, and the certificate of amc.rocketsoftware.co.jp could not be verified from here.

## Log
- 2026-12-29 05:27 manual-researcher: section Evidence written (pages, cases, what no page tells); no code, state unchanged.
- 2026-12-29 06:36 runtime-engineer: written, not compiled, not tested, not committed (unstaged in the worktree; the index is T0983). `crates/cobaltite-ir/src/bitwise.rs`, `NumberFunction::Bits`, `Cobol.bits`; limit by version in `Cobol.kg`; points UAR014 to UAR016; rows NUM-158 (the "true" of it was wrong: 2 B-AND 4 is 0) and NUM-309 to NUM-322; guide `docs/using/bitwise.md`.
  - Choices: BINARY-LONG UNSIGNED and the like are taken as COMP-5 (HRLHLHPDF40Q); every item inside a computed operand has to be COMP-5 or COMP-X too; items over 8 bytes and ARITHMETIC"OSVS" refused.
  - To run: parser `--test dialects --test diagrams`, ir, interp `--test micro_focus`, java `--test unspecified --test micro_focus`, rules (all), cli `--test arithmetic_cases --test guide_strict`, golden full (grammar).
- 2026-12-29 09:04 runtime-engineer: review 1 done, all eight points, not compiled. Patch ~/.cobaltite/patches/batch294/t0963.patch on 6392beb6e, worktree ../koopa-rs-t0963-b293.
  - Codes UAR016 to UAR018, rows NUM-341 to NUM-361 (NUM-309 to 340 left for T0916 and others).
  - `B-NOT (A B-OR B)` has the size of its largest item (`bytes_of`); a literal larger than the items is UAR017 under B-NOT and with B-OR, B-XOR.
  - Found besides: `number::with_policy` used a name which is gone since T0877; now `running::with_policy`, that of the running program.
  - 127 bits: reached by `1 B-AND E * E` with 8 bytes (NUM-360). Negative operand at `unguaranteed` and `measured` in three ways: in the guide test.
  - To run: as above, and cli `--test guide_strict`.
- 2026-12-29 10:33 runtime-engineer: review 2 done, commit 7009540b5 (branch t0963-b294) on batch294 13384fc3d. Computed operands above the largest item used are UAR017 at the statement (NUM-363 to 367; B-AND when its result is); CBL_AND and the like run in the test of the guide.
  - i-0171194f330866786, that commit: check of the workspace without warnings; cli arithmetic_cases 4, guide_strict 5; all of ir, runtime, rules; interp micro_focus; java unspecified, micro_focus; parser dialects, diagrams: 1151 passed, 0 failed. Docs tests of rules again on the final text: 34 passed. precheck text finds nothing. Not run: golden full (Cobol.kg), flow_trace and three_ways on this commit.
  - NUM-362: a bitwise operator in a subscript is valid (arithmetic-expression-1, HRLHLHCLANU045F002) and refused, as each arithmetic subscript but name + or - number is, also `E(J * 2)`.
- 2026-12-29 12:48 PM: closed, in main with 7009540b5. Left: bitwise operators in subscripts (NUM-362): T1107.

## Time
- 2026-12-29 06:26 → 2026-12-29 06:36 runtime-engineer
- 2026-12-29 09:00 → 2026-12-29 09:04 runtime-engineer (after review 1)
- 2026-12-29 09:20 → 2026-12-29 10:33 runtime-engineer (with T0983 and T1046: joint tree, tests, review 2)

## Result

B-AND, B-OR, B-XOR, B-EXOR and B-NOT run in run, compiled and Java; points UAR016 to UAR018. Commit 7009540b5.

## Notes for others
- The marks MF<12 in the expressions of `Cobol.kg` and the rows of `names_elsewhere.tsv` are what T0849 asks for; `micro_focus_bitwise_operators_by_version_hrlhlpdf603s002` has names at levels 9 and OC-4.1. Its other versions (2.3, 4.0 as programs that run) are not tried.
- 2026-12-29 06:36 pm: blocked: written, not compiled; the pool has reached the money of 2026-12-29. Next: test and commit T0983 first, then T0963 (grammar: golden full too).
- 2026-12-29 06:51 pm: T0916 (775de3eff) has UAR014 and UAR015 and the rows NUM-297 to 313. Yours become UAR016 to UAR018 and NUM-314 to 327: code, tests, tables, docs (en, zh, ja), Unspecified.java.

## Review 1

Return by reading; points under **T0963** in `tasks/T0983-cics-handle-abend-reset.md`, last review.

## Review 2 (RETURN)

Batch 294, four reviews by reading only (nothing compiled or run): **2 PASS, 2 RETURN**, both returns small.

**T0983, c36179a1a: PASS.** The three points of review 1 are answered: RESET inside the exit program in run and compiled (CHA-016, 017), the docs, and the used exit around a contained program (CHA-019). Tests named: 564 passed, 0 failed.

**T0963, 5b4bffc11: RETURN.** The eight points of review 1 are answered. The task file names no test counts for this commit; please add them.
1. **False once merged with T1021.** `docs/using/strict.md` (en, zh, ja) says `cobaltite run` does not have CBL_AND, CBL_OR, CBL_XOR and CBL_NOT and stops with `there is no program "CBL_AND"`. 6d62cb777 of join-library-294 executes all four (`crates/cobaltite-rules/src/libraries.rs`, `EXECUTED`). The test `the_routines_for_bits_are_not_there_hrlhlpdf603s002` (`apps/cobaltite-cli/tests/guide_strict.rs`) pins the old message and will fail in the merged tree. Fix at the merge: drop the sentence, and let the test run the four CALLs.
2. **An unsettled result without a word (missed before).** `crates/cobaltite-ir/src/bitwise.rs`, `bitwise`/`is_beyond`, looks only at literals.
   - Program: `01 N PIC XX COMP-5 VALUE 2. COMPUTE R = N B-OR (N + 70000)` gives 70002 silently, while `N B-OR 70000` is refused as UAR017.
   - HRLHLPDF603S002 gives the result "the size of the largest item used", here 2 bytes. `design/move-arithmetic.md` itself says no page tells what happens to the high bits.
   - The guide's row for computed operands says to change "nothing, if it is never negative".
   - Needed: UAR017 at the statement when a computed operand of B-OR or B-XOR does not fit the largest item, in run, compiled and Java, with a row and the guide. The page's own `N2 B-XOR N3 + 1` must still run.

**T1043, 229070ae9 and 563a19c93: PASS.** UDT065 is tested at its place, at the default, `measured` and `unguaranteed`, in run, compiled and Java. The FDCLEAR correction agrees with HRLHLHPDFC0E. Tests named: 1076 passed, 0 failed. Notes:
- `docs/dialects/compatibility/oo-micro-focus.md` (en, zh, ja): the STATIC bullet was put between UDT058 and its "Test …" line, so that line now stands under STATIC. Move it at the merge.
- The graph's `static` is tested for LOCAL-STORAGE only (DFL-580), not for OBJECT or INITIAL.

**T1021, 474d46e4b: RETURN.** BKPPPPLIBRS092 supports both new rules: only characters 0-128 change, and "No size checking is done". Retiring UCA043 is right. The task file calls the tests green but gives no counts for this commit.
1. **A changed character without a word.** `leads(encoding)` (`libraries.rs`) gets the encoding of the source. With no `--encoding` that is `None`, so UTF-8, and no byte counts as the first of two.
   - Program: ASCII source, no `--encoding`, item with X"8341" ("ア", for example read from a Shift_JIS file), `CALL "CBL_TOLOWER"`. It becomes X"8361" ("ヂ"), with no UCA042. 6d62cb777 refused it.
   - `docs/using/library-routines.md` (en, zh, ja) says such a character stops the run.
   - The rows cover Shift_JIS (MLT-035) and ISO-8859-1 (MLT-076), not the default.
   - Proposal: with no encoding set, ask UCA042 where a letter that would change follows a byte above 127 and the bytes are not valid UTF-8. "é" in UTF-8 then still runs. Rust and Java alike, one row at the default and at `unguaranteed`, and one sentence in the guide on `--encoding`.
2. What stays open for DBCS (a second byte that is a letter which would change) is otherwise drawn correctly. The point is asked before anything is stored, in Rust and Java.

**Proposed for cases.md:**
- "A rule that depends on the encoding of the source: also with no encoding set, and data in another encoding than the source."
- "A limit on a literal operand: the same value computed."

No comparison with vendor compilers was added.
