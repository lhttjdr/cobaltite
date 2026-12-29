---
id: T1001
title: Micro Focus - NATIVE EBCDIC alone: comparisons and sort keys in the order of EBCDIC
short: MF：NATIVE EBCDIC 比较顺序
state: merged
priority: high
size: S
estimate_h: 7
actual_min: 106
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1001-ebcdic
branch: t1001-ebcdic
depends: [T0993]
claims: [comparisons, SORT, functions of cobaltite-ir, runtime, java]
progress: 100
batch: 297
updated: 2026-12-30 03:13
---

## Brief

The rows are in design/cases/mf-directive-values.tsv (worktree koopa-rs-t0993-mf-points), corrected by the review in tasks/T0993. Evidence: docs/evidence/micro-focus.md in 9e6393163. Order of HRLHLHACHA01; HIGH-VALUE is above all (HRLHLHPDF205).

## Log
- 2026-12-29 PM: decisions on studies/T1001.md: one table with the point for NATIVE and SORT SEQUENCE; `|` belongs to the point; three slices, this task is slice 1, the others follow when it is designed; web search before the point is registered; at `unguaranteed` code page 37 with the warning.
- 09:31 manual-researcher: rows classed, 10 rows added (file below). No code.

- 2026-12-30 00:19 internal-designer: design of slice 1 committed (d2ad2a80b, t1001-ebcdic): design/mf-native-ebcdic.md, rows MDV-032, 118, 120 to 122, 125, 168, 171 to 173 rewritten, 164 to 167, 169, 170 joined from the patch, 200 to 237 new; evidence #mf-native-ebcdic-web (real browser). Point UDI084. Row 173 is split: its SQL part is 237. No code, no cargo.
- 2026-12-30 00:32 internal-designer: the six points of review 1 corrected (141135cf9). 131, 166, 206, 230 rewritten, 238 to 253 new (the range in row-ids.md ends at 237). New leaf `MayBeBetween` in the IR for THRU. No code, no cargo.
- 2026-12-30 00:44 internal-designer: the four points of review 2 corrected (1d52c1751): 242 and 253 rewritten, 254 to 258 new (row-ids.md ends at 253). No code, no cargo.
- 2026-12-30 01:47 runtime-engineer: slice 1 coded and committed (0ae76dfb2). First run 7 of 143 cases red: six faults of the cases (words, lower-case names, a class written wrongly), one of a unit test; no fault of the code found. MDV-259 new (HOSTFD), within the range of row-ids.md. MDV-118 and 173 tell now what happens in words of ours: the WRITE is "writing I (i) failed with the status 21", and Java refuses ACCEPT FROM COMMAND-LINE.
- 2026-12-30 01:56 runtime-engineer: the 59 programs of results.tsv in no test any more: none is a lost test. 57 are the guide itself (24 whole pages, 33 message tables of directives.md in en, zh, ja), which corpus.rs takes as programs since they have the word PROGRAM-ID; 2 are the programs of the old refusal in ebcdic.rs::not_yet. No test is cut or without programs that was not before.

## Time
- 2026-12-29 09:15 → 09:31 manual-researcher (T1003, T1001 and T1000 together, search and tables), see T1003

- 2026-12-30 00:05 → 00:19 internal-designer (14 min)

- 2026-12-30 00:24 → 00:32 internal-designer (8 min, return 1)
- 2026-12-30 00:33 → 00:44 internal-designer (return 2; with a stop by the usage limit in it, about 6 min of work)
- 2026-12-30 00:45 → 01:47 runtime-engineer (code, 62 min, with waits for the pool)

## Result

- Commit 0ae76dfb2 in t1001-ebcdic (base 4df51b4d7). Meta::VERSION 50.
- Rows of slice 1: `ok`, in the three ways; Java `no` for 131, 173 (ACCEPT; its DISPLAY part is mdv-173b), 229 and 255; 237 `read` for compiled. Rows of slices 2 and 3 have their case as `no` with the words of the refusal.
- Guide: "The order of characters with NATIVE"EBCDIC"" in docs/using/directives.md; three rows in its table of messages.

## Notes for others

- Found, not of this task (no NATIVE in it): CLASS-CONTROL before IDENTIFICATION DIVISION. `run` and `check` end with 0, show nothing and tell nothing, and no statement of the program is executed. Smallest program: `class-control. k is class "k". identification division. program-id. M. procedure division. display "A" goback.`

### Each row: settled or a point (manual-researcher, 2026-12-29 09:31)

New rows MDV-164 to 173 in `~/.cobaltite/patches/batch294/mdv-odoosvs-native.tsv`, to be joined to `mf-directive-values.tsv` by its owner. Pages in English of VC 12.0: `dju1742953132410_2` (NATIVE), `pvj1742953131703_2` (EBC-COL-SEQ), `zvn1742953023759` (table), `plo1742952417452` (SPECIAL-NAMES), `dgg1742953024410` (OBJECT-COMPUTER).

| Rows | State |
| --- | --- |
| 025, 026, 028 to 031, 033, 115, 116, 119, 124, 126 to 129, 131 to 134; new 164, 165, 166 (first half), 167 | settled by the pages |
| 027, 117, 118, 121, 123, 130; new 173 | follow from the pages |
| 032, 122, 125; new 166 (second half), 168, 171, 172 | the new point |
| 120; new 169, 170 | ours |

- **The EBCDIC column of VC 12.0 agrees with the 48 older editions compared**, from Object COBOL 4.1 on, but for the way they print X"4A", X"60", X"C0" and X"D0"; Server Express 2.0 and 2.2 (ja) have blanks at nine special characters. Object COBOL 4.1 and Net Express 3.0 (lracha) print the braces at X"C0" and X"D0": cite them for `{` and `}`.
- **`|` has no single place:** X"4F", X"6A" and X"FA". It belongs to the point, beside `[`, `]`, `^` and the bytes above X"7F" (168).
- **"." is printed twice**, at X"4B" and X"70"; X"4B" is meant (169). Do not build the order by a search for the character.
- **FS, GS, RS, US** are IFS, IGS, IRS and IUS at X"1C" to X"1F"; the "FS" at X"22" is another character (170).
- **Missing before:** SYMBOLIC CHARACTERS and CLASS with THRU or a number take the native order too (164 to 167).
- **Groups with COMP or COMP-3 as sort keys (171)** are common and stop by the point where such a byte decides.

## Research (manual-researcher, 2026-12-29, 09:32 to 10:02 for T1000, T1001, T0929, T0947 and T0945 together)

- Evidence `#mf-odoosvs-native-guides` (8a6fee193, t0997-mf-research); rows in ~/.cobaltite/patches/batch294/mdv-odoosvs-native.tsv.
- Changed: MDV-122 and 172: HIGH-VALUES is X"FF" (article 33342 of the vendor; HRLHLHCLANU014F004), no longer the new point. The author of t0993's evidence drops "which byte HIGH-VALUE is".
- 2026-12-29 16:00 pm: no agent works on it; back to planned for batch 296, what is written stays as recorded above.

## Review 1 (RETURN)

T1001 slice 1 (d2ad2a80b): **RETURN**. Two findings block, the rest are small. The order, the ranges and the sort hold. All in the first round; compiled and Java by reading only.
1. **MDV-230 cannot hold, nor the national half of MDV-131.** MF refuses every `USAGE NATIONAL` item before the run (`crates/cobaltite-ir/src/national.rs:107`, DAT-072; tried with run on main's binary, also with `DBCS(3) NSYMBOL"NATIONAL"`). "Equal and greater, as without NATIVE" contradicts that. Make them the refusal or drop them. MDV-131, DBCS half: Java refuses DBCS items (comment in `crates/cobaltite-java/src/texts.rs`), and the row does not say so.
2. **The refusals before the run give no way out**, neither in the three texts nor in the guide plan (design lines 147-149, 170). This includes `CLASS "0" THRU "9"`, whose result is certain. Name a remedy for each and test it:
   - CLASS: `"0123456789"` as a literal (`IS "0123456789"` runs on main today).
   - `SORT ... SEQUENCE` of an EBCDIC or NATIVE alphabet: leave the phrase out.
   - Symbolic character: `IN` a STANDARD-1 alphabet (MDV-206).
   - The guide must also say that the STANDARD-1 remedy for UDI084 gives ASCII order, so another result.
3. **THRU stops where every reading agrees.** `ir` lowers level 88 `"[" THRU "5"` to `>= "[" and <= "5"`. For `"9"` the first half asks UDI084, though the second is false by every reading. The decision "each relation is asked alone" names only a written `OR`. Ask a THRU as one question, or state this as a decision; either way add a row for level 88 and for EVALUATE.
4. **The text of `code-page-37` is not true for the bytes that were moved.** With `unguaranteed`, `CHAR(66)` gives X"C9" where code page 37 has X"FF"; X"B0" and X"B1" are moved too. Say so in the value text and add a row for ORD or CHAR at that level.
5. **To guess in Java:** `Order.position` lets characters above 255 through; `lowest` and `highest` have 256 characters, so `charAt` would throw. Say what `inOrder` and `ord` do there.
6. **Indexed files (small):** ASCII keys are right by HRCDRHCDIR4I. But prnals 7.9.3, which the design cites, lists "writing data to indexed files" among the areas affected. Record why the later page wins.
Checked and right: the list of 124 against HRLHLHACHA01 (11.0 ja) and 256 different places, by script; the neighbour check (ranges are intervals, so it finds exactly the undecided sorts); HIGH/LOW-VALUES, unequal lengths, MAX/MIN, NOT, SEARCH ALL, SUPPRESS; results of the new rows recalculated, MDV-226's count of 5 too. UDI084 is free in the worktrees. Size is fine for one reading.
Outside the task: none.

## Review 2 (RETURN)

T1001 design, round 2 (141135cf9): **RETURN**. Points 1, 2, 4, 5 and 6 are answered. The remaining faults are in the THRU part. Read, plus trials with run and `ir` on main's binary; compiled and Java by reading.
1. **MDV-253 contradicts the design and MDV-228.** `may_be_between` says yes, then `X >= SPACES` goes through `compare_mixed`. A `>=` is never `defined` (`conditions.rs:1444`), and X"81" against X"20" is undecided, so UDI084 stops it, as 228 expects. Correct the row, or give the rule that makes it run. `Order.mayBeBetween(subject, low, subject, high)` also has no place for the DBCS space or for SPACE as `null`, so Java cannot do this row.
2. **`NOT a THRU b` as `not(and(…))` changes `ZEROLENGTHFALSE`.** For a group of length 0, `EVALUATE G WHEN NOT LOW-VALUES THRU HIGH-VALUES` takes OTHER today (tried): `ir` puts `not Length = 0 and` before each half, and every such comparison is false (HRCDRHCDIR7G). With step 3 the WHEN would be taken. Step 2 names only HOST-NUMCOMPARE as what stands in front. Keep today's `or` behind the question, or keep the length test outside the `not`; add a row.
3. **Row 242: its way out is not in the message**, which was the PM's condition. The text names only STANDARD-1; "the single value first" stands only under Decisions. **For single values one question is as cheap:** with the native order, `named_condition` puts the values without THRU before the ranges. They are literals asked by `=`, so only the order of the `or` changes; row 242 then runs and needs no way out. Several ranges (`"[" THRU "5" "1" THRU "3"` for `"2"`) would need a second leaf, "certainly between": not as cheap, so keep the PM's decision there, with the way out in the message and a row.
4. **To guess for `MayBeBetween`:** (a) how `cbl_may_be_between` is told that `high` is absent, and gets the DBCS space of each half; (b) an invalid number is now met first in the leaf, so say that it names the item as `Texts` does (`not_valid` in the interpreter, `name` in `cbl_compare`); (c) `condition` in Java's `data.rs` ends in `_ => {}`, so a forgotten leaf gives no compiler error and the checks for missing arguments and unbounded tables vanish: add a row with a LINKAGE parameter that was not passed.
Checked and right: steps 1 to 5 and the table of "A range"; constant folding (`constant` and `is_without_items` list every leaf, so the compiler asks for the new one); check, lint and graph need nothing. `leaves` = false is right. Every way out in the alphabet table, the class, the symbolic character and STANDARD-1 has a row that runs it (206, 245 to 249, 251, 252). Rows 131, 166, 230, 238 to 241, 243, 244 and 250 recalculated.
Outside the task: none.
- 2026-12-30 03:13 pm: pushed with the first part of batch 297 (6a6b5bda6).
