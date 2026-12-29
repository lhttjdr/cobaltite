---
id: T0993
title: Micro Focus - FP-ROUNDING and DE-EDIT 1; case table of five directives
short: MF：FP-ROUNDING、DE-EDIT 与案例表
state: merged
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0993-294
branch: t0993-294
depends: [T0968]
claims: [rules of these directives, UAR001, UDI033, UDI014]
progress: 100
batch: 295
---

## Brief

Defects 21 to 23 of T0896 (table there): FP-ROUNDING with floating items (UAR001), DE-EDIT"1" (UDI033), ODOOSVS (UDI014), NATIVE"EBCDIC" alone, IDENTIFIERLEN"30". Research first (manual-researcher), then implement what the pages settle and keep the rest registered.

## Log
- 06:55 research done, commit 9e6393163 (docs/evidence/micro-focus.md, seven sections from #mf-fp-rounding). Implementation not started; state back to planned for the owner.
- 06:59 grammar-engineer: case table and design page written, uncommitted (design_cases not run): design/mf-directive-values.md, design/cases/mf-directive-values.tsv (MDV-001 to 040). An area of their own, as the branch lacks mf-directives.md, which T0967 and T0968 change. SC28-6483-2 pp. 169-172 read for the ODOOSVS rows. For the PM: the first example of FP-ROUNDING stores into COMP-1 (UAR001), see the page's last lines.
- 07:05 grammar-engineer: stores into COMP-1/COMP-2 decided (PM: the example of the page runs at the default): MDV-001, 002, 004 changed, MDV-041 to 047 new, section "Stores into COMP-1 and COMP-2" of the design page. Integer digits checked by a script for values up to 6 digits (nearest and cut, COMP-1): no difference; with one decimal there are (1.10). Table ready for review, uncommitted, design_cases not run. Found: MOVE through a floating-point item is not under UAR001; main shows 8.6 for 8.7 -> COMP-1 or COMP-2 -> PIC 9V9.
- 07:10 grammar-engineer: review 1 worked in, all 14 findings and the missing rows: 153 rows (MDV-001 to 153: 130 defect, 15 no-test, 5 ok, 3 refused), design page, evidence (NATIVE order, [ ] ^, IDENTIFIERLEN in UTF-8, DE-EDIT receivers, ODOOSVS sorting), NUM-286 narrowed to contents with a point. Store rules 1 to 4 kept. Read besides: SC28-6483-2 pp. 374-376: RETURN INTO "should never be used", RETURN computes as READ (figure 152). Uncommitted, design_cases not run. For the code of T1002: option-effects (en/zh/ja) and lower.rs count characters for 30 and 31 also in UTF-8. For T0993: MF.toml takes FP-ROUNDING "COBOL370" and "ISO2002" at every release and not "COB370" (2.1 to 4.0).
- 11:57 runtime-engineer: FP-ROUNDING and DE-EDIT"1" written in koopa-rs-t0993-294 (base batch294, 569d9b11d), uncommitted, NEVER COMPILED: no machine today. Only rustfmt syntax and field counts of the tables checked. The old worktree koopa-rs-t0993-mf-points is superseded. ODOOSVS, NATIVE and IDENTIFIERLEN are T1000 to T1002. Row MDV-041 had a wrong example: 1.1 + 1 is stored alike in COMP-1; now 0.2 + 1. New rows MDV-154, 155.
- 13:50 runtime-engineer: the two points of the review answered, commit 3dee48d22 on 2c0303c23 (T1122). 1: FROM/USING of the SCREEN SECTION and ACCEPTREFRESH follow DE-EDIT"1"; ACCEPT of an edited screen item into a number is UDI033 (MDV-157, 158; de_edit_1_on_the_screen_udi033_hrlhlhpdf50c_hrlhlhpdf501). 2: FP-ROUNDING"COB370" from level 11 to 4.0 (MDV-066, 155, 156). Found on the way: a use of a COMP-1 item whose name ends in digits (`J2`, `K22`) was not seen, so UAR001 was not asked: names of several tokens are joined now (floating_stores.rs, with_name). Refusal of an edited item after GIVING is at GOBACK, EXIT PROGRAM and STOP RUN, not CALL (MDV-154 and docs corrected). interp + ir: 1835 passed; precheck ok, 26 changed results told in the commit. three_ways of the directive, arithmetic and guide cases: 1260 programs, only mdr-450 (T1116). A whole three_ways run is left to the batch.
- 2026-12-29 14:05 rebased on ef52c13c6: 0f878ccb8. The guide names `"VSC2"` for ENTCOBOL, MVS and OS390 before level 12 (en, zh, ja), run by fp_rounding_by_version_hrcdrhcdir8r at LEVEL-11 and LEVEL-12. 26 programs changed, told under 17 whole names; the message says both. Precheck against ef52c13c6 ok.

## Time
- 2026-12-29 12:47 → 13:50 runtime-engineer (with T1122 in between)
- 2026-12-29 06:48 → 06:55 manual-researcher (research, worktree koopa-rs-t0993-mf-points)
- 2026-12-29 06:58 → 06:59 grammar-engineer (table and page, no machine)
- 2026-12-29 07:01 → 07:05 grammar-engineer (stores into COMP-1/COMP-2, no machine)
- 2026-12-29 07:05 → 07:10 grammar-engineer (review 1 into the table, no machine)
- 2026-12-29 11:40 → 11:57 runtime-engineer (code, tests, tables, docs; no machine; start estimated)

## Common run (one machine)

Worktree /home/demo/Workspaces/koopa-rs-t0993-294, precheck base 569d9b11d. In this order:
1. `cargo check --locked --workspace --tests`
2. write: `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options::dump`; `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified`; copy back crates/cobaltite-rules/tests/options_dump/hashes.tsv and crates/cobaltite-java/src/Unspecified.java, and read the diff of the first: only DE-EDIT and FP-ROUNDING may change, apart from the new setting in every hash.
3. `cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-runtime -p cobaltite-ir -p cobaltite-interp -p cobaltite-java`
4. `cargo test --locked --no-fail-fast -p cobaltite-cli --test directive_cases --test arithmetic_cases --test guide_directives --test compile --test unspecified --test table_cases --test strings_cases`
5. three_ways in full, then `tools/dev/precheck.sh 569d9b11d`

## Result

Research (evidence: docs/evidence/micro-focus.md in the branch). To implement, with the tests that pin it:

1. FP-ROUNDING, #mf-fp-rounding: the choice round/cut is settled; UAR001 stays for the digits of COMP-1/COMP-2 items and storing back. Tests: the two examples of HRCDRHCDIR8R (MDR-065 to 072). The first example has a COMP-1 receiver: only the fixed-point receiver is settled there; whether it may run by default although UAR001 covers storing into COMP-1 is for the owner/PM.
2. DE-EDIT"1", #mf-de-edit: only contents all digits (30456 against 00034, HRCDRHCDIR2K), sending to an integer unsigned item. All else stays UDI033, refused at run time by content or as now.
3. ODOOSVS, #mf-odoosvs: settled for MOVE to the object, MOVE to its group, READ, arithmetic. Stays refused (UDI014): use before the first change, change through REDEFINES/RENAMES, by CALL, ACCEPT, STRING and the like. Rests on IBM SC28-6483-2, which the Micro Focus page only refers to ("OS/VS COBOL compatible processing"); the PM may want to confirm that this counts. Tests: SALARY-HISTORY (p. 169), RECORD-1/TABLE-3 at READ, group MOVE to REC-1 (old length, then new), GROUP-ITEM-1 (p. 172).
4. NATIVE"EBCDIC" alone, #mf-native-ebcdic-alone: "1" > "A" (MDR-028), SORT without COLLATING SEQUENCE, indexed keys stay ASCII. Pages HRCDRHCDIR4I, HRLHLHPDF204, HRLHLHPDF205. ALPHABET IS EBCDIC in PROGRAM COLLATING SEQUENCE is refused today for the same order. Bytes outside ASCII: not told, stay refused.
   IDENTIFIERLEN"30", #mf-identifierlen-short: cut, not refuse (GUID-E0DE015B, MDR-287); same first 30 characters = same name.
5. COMP-6"1", #mf-comp-6-binary: null bytes on the left. Tests: 9(5) 1234 = 00 04 D2, S9(6) 123456 = 01 E2 40 (compatibility-guide-37), 9(11) has 5 + 1 bytes, REDEFINES of the item alone begins after the null byte (compatibility-guide-32). COMP-6"2": 123 = 01 23 (BKRTRFDATAS043).

Docs to correct then: option-effects.md (ODOOSVS "None of these ... says which changes count"; IDENTIFIERLEN; NATIVE"EBCDIC" without CHARSET; COMP-6), unspecified-behaviour.md UDI014 and UDI033, options.md, design/cases.

New pages for reference/: ~/.cobaltite/patches/batch294/reference/visual-cobol-12.0-en/ (six) and ibm/ (two texts from the Internet Archive, OCR).

### Implementation (runtime-engineer, 2026-12-29, not compiled)

- FP-ROUNDING: values by release; stores into COMP-1/COMP-2 run at the default where the nearest and the cut number cannot be told apart (`floating_stores.rs`, rules 1 to 4 of design/mf-directive-values.md), else UAR001.
- DE-EDIT"1": the digits as they stand, in run, compiled and Java; UDI033 before the run or at the MOVE.
- Doubt: "ENTCOBOL", "MVS", "OS390", "COB370" at level 12 rest on REUZE 6.0d (rhcdir8r) and the likeness to PERFORM-TYPE and RECMODE; cyadir of Server Express 4.0 SP2 and 5.1 has VSC2 and OSVS only. rhcdir8r of Server Express is to be read when the mirror answers again (525 today).
- Affected (docs/using/directives.md#values-which-came-with-a-later-version, en/zh/ja, test fp_rounding_by_version_hrcdrhcdir8r): refused now, taken before: FP-ROUNDING"COBOL370" before 5.0, "ISO2002" before 2.2 Update 2, "ENTCOBOL", "MVS", "OS390" up to level 11.

## Notes for others

- Join: T0968 (MF.toml) and T1003 (moves.rs, floating.rs) touch the same files.

## Decision (pm, 2026-12-29 06:55)
ODOOSVS: the Micro Focus page refers to the processing of OS/VS COBOL, so IBM's OS/VS COBOL guide SC28-6483-2 counts as evidence for it; cite both pages. Research: 9e6393163 in t0993-mf-points.

## Review 1 (RETURN)

T0993 case table: returned. 14 findings, then the missing rows. I read the pages of VC 11.0 ja, SC28-6483-2 pp. 169-172, 305 and 374, and SC28-1939-02 pp. 139 and 167. Nothing was built.

These values are right as worked out again: MDV-001, 002, 004, 005, 006, 007, 011, 014, 015, 016, 017, 019, 025, 029, 030.

Findings

**Refused although pages settle it**

1. **MDV-023** (object in the linkage section, refused before the run).
   - SC28-1939-02 p. 167 gives the valid OS/VS program: `MOVE REC-AMT-CNT TO REC-AMT-CNT`, then `MOVE VAR-RECORD TO WS-RECORD-HOLD`.
   - Must be: the counter is *never computed* at entry. A MOVE to the object, also from itself, computes it. Only a use before that is `UDI014`, at its use. A row that refuses the example of its own page is a defect.
2. **MDV-022, INITIALIZE.**
   - HRLHLHPDF90B: it acts as implicit `MOVE sending TO receiving` for each elementary item. With p. 169 ("a move to it"), INITIALIZE of the object, or of a group that has the object but no table, is a change.
   - Under ODOSLIDE, which ODOOSVS sets, the same page forbids INITIALIZE of an item whose description has DEPENDING ON. That is an error of the program with that page, not `UDI014`.
   - Split the row by statement.
   - Doubt: for ACCEPT, STRING and CALL, stopping the whole program also stops those which do `MOVE N TO N` afterwards. A state "unknown until the next counted change", refused at the use, loses less.
3. **MDV-009** (DE-EDIT"1", receiver with a sign, decimals or editing).
   - HRCDRHCDIR2K covers "another numeric-edited item, or a numeric item". HRLHLHPDFA02 says the de-edited value is then moved by the normal rules: aligned at the point, positive sign for an unsigned sender.
   - With all-digit contents the value is 30456, so S9(5) gives +30456, 9(5)V99 gives 30456.00, ZZ,ZZ9 gives 30,456. Only the contents are open. If you keep the refusal, the row must say why HRLHLHPDFA02 does not decide.
4. **MDV-033** ("does not tell"). Pages do tell:
   - HRLHLHPDF205: HIGH-VALUE and LOW-VALUE are the highest and lowest character of the program's sequence.
   - HRLHLHPDF712 and HRLHLHPDF706: ORD and CHAR use the program's sequence, the native one without ALPHABET. So `ORD("A")` is 194 and `CHAR(194)` is "A".
   - Open is only which byte HIGH-VALUE is in ASCII data.
   - MDV-032 as written would refuse `IF KEY < HIGH-VALUES` (X"FF" is outside ASCII), which every match-merge has. The page settles that comparison: nothing is above HIGH-VALUE.

**Wrong expected value or source**

5. **MDV-027** ("spaces, special characters, small letters, capital letters, digits"). HRLHLHPDF204 has no such list; it is from the forum post, and it is wrong for some characters. By HRLHLHACHA01:
   - `~` (A1) is between r and s, `\` (E0) between R and S.
   - `{` (C0) is before A and `}` (D0) between I and J. The table of 11.0 prints `(` and `)` there; `option-effects.md` has the reason for the braces (HRLHLHCLANU933).
   - Must be: the order of HRLHLHACHA01, tested with exact characters.
6. **Design, "a table of the places of the 128 ASCII characters".** HRLHLHACHA01 (VC 11.0 ja) gives no EBCDIC place for `[`, `]` and `^`; AD, BD, BA, BB and B0 are empty. They need another cited page, or the same refusal as MDV-032.
7. **IDENTIFIERLEN"30" and "31" in a UTF-8 source** (MDV-034, 035, 039; design "Data and states"; the evidence section).
   - GUID-E0DE015B: "If the identifiers are UTF-8 encoded, then integer indicates number of bytes". So 30 and 31 are bytes there, and characters only for ASCII, UTF-16 and SHIFT-JIS/EUC.
   - `lower.rs:1098` counts characters for both. MDV-039 also applies to 30 and 31.
8. **MDV-040** (`ours:`, name in CALL not cut) says nothing of PROGRAM-ID, whose name is a user-defined word. If PROGRAM-ID is cut and the literal is not, a CALL of a 35-character name no longer finds its program. No page settles it. It must be a registered point (refused by default, plus a non-default row), not a choice in a `defect` row.

**FP-ROUNDING**

9. **MDV-001 and 002 against the decision.** "What F holds is UAR001" and the Refusals line "or as a receiver whose value is stored" still stop the page's example.
   - Must say: runs at the default, N is 9 or 8. Say also how far the decision reaches: only literals and fixed-point senders, F stored but not read? Reading F stays `UAR001`.
   - The code already does this at `unguaranteed`: `micro_focus.rs::floating_receiver_rounds_all_receivers_uar001_hrcdrhcdir8r`. So `no` in all columns needs "refused at the default".
10. **The page's second example is missing** (`COMPUTE N = +7.6E0`). It is the only one that separates "OSVS" from NOFP-ROUNDING; with MDV-002 alone, "OSVS" done as NOFP passes. It runs and is tested today: `micro_focus.rs::rounding_after_floating_point`.

**Rows that cannot tell right from wrong**

11. **MDV-011, 012, 014, 017.** The length at the change equals the length at the use, so a program that ignores "when" passes. MDV-012 shows nothing at all.
    - MDV-012 must follow MDV-016: the object gets non-numeric contents by a group MOVE, then `MOVE SALARY (5)`, then the group's length is still the old one.
    - MDV-017 and 018 need ODOOSVS without ODOSLIDE written, so that the default (no slide) fails.
12. **MDV-013** at the first READ: a level 01 whose object is not numeric was never computed, so its use is `UDI014` (p. 171), not "keeps its length". The row needs two READs with different record types. The object must also lie in the fixed part of every level 01 of the FD (p. 172).
13. **MDV-026 and 031** expect the default, so they pass when NATIVE is ignored. In the same program 026 needs an order that differs, and 031 the reverse, `CHARSET"ASCII" NATIVE"EBCDIC"`, which gives EBCDIC. MDV-028 holds two results; split it.

**Other rows**

14. **State and neighbours.**
    - MDV-006 is `no-test`, but `NUM-055` tests it in all three ways; name that test.
    - `NUM-286` (`zz9.99`, "how the number is read") must be narrowed to contents with a point, or it contradicts MDV-005.
    - MDV-035 needs HRLHLHCLANU045F001 for the uniqueness rule; the directive's page names no error. HRLHLHPDF306 says a name never referred to need not be unique.
    - MDV-008: a picture that can never be all digits (`.`, `,`, `/`, `CR`, `+`) can be refused before the run, so nothing executes. Only Z, `*`, 0 and the like need the run-time check.

Missing rows (situation | expected | source)

**FP-ROUNDING**
- `COMPUTE N = +7.6E0` with VSC2, COBOL370, OSVS | 8 | HRCDRHCDIR8R
- the same with ISO2002, NOFP-ROUNDING, no directive | 7 | HRCDRHCDIR8R
- NOFP-ROUNDING, `COMPUTE N M ROUNDED F = 7.7 + 1` | N 8, M 9 | HRCDRHCDIR8R
- `$SET FP-ROUNDING"VSC2"` between two COMPUTEs | 8, then 9 | HRCDRHCDIR8R ($SET any)
- VSC2, a result of 999.6 into PIC 999 beside F, with and without ON SIZE ERROR | rounded before the size check: size error, N keeps its value | HRCDRHCDIR8R and the page of SIZE ERROR
- ADD, SUBTRACT, MULTIPLY, DIVIDE GIVING, and CORRESPONDING, with a floating receiver | rounded as in COMPUTE | HRCDRHCDIR8R ("arithmetic statement")
- DIVIDE with REMAINDER and a floating literal | refused, as today | name the existing test
- ARITHMETIC"OSVS" with each value | refused, as today | HRLHLPDF603S005
- MDV-003 at `UAR001=unguaranteed` | runs with the warning, rounded by the table | HRCDRHCDIR8R
- "ISO2002" at 2.1 to 2.2 U1, and "COBOL370" and "COB370" at 4.0 and 5.0 | by the parameter list of each release | HRCDRHCDIR8R of each edition

**DE-EDIT"1"**
- all-digit contents to 9(3), 9(7), COMP, COMP-3 | 456, 0030456, 30456 | HRCDRHCDIR2K, HRLHLHPDFA02
- PIC Z(5) with 12345, and with a leading space | 12345; `UDI033` at the MOVE | HRCDRHCDIR2K
- MOVE CORRESPONDING, READ INTO, INITIALIZE REPLACING NUMERIC BY an edited item | as MOVE | HRLHLHPDFA02, HRLHLHPDF90B
- edited sender to PIC X, and a group MOVE | bytes unchanged, never `UDI033` | HRLHLHPDFA02

**ODOOSVS**
- the object gets more than the maximum by a MOVE to its group | the length is still computed and reaches into the next record (p. 172); decide whether to run or refuse | SC28-6483-2 p. 172
- object 0 or negative | not told: point
- object COMP, COMP-3 and S9: what conforms | p. 170 list
- MOVE to another level 01 of the same FD that covers the object | an implicit redefinition: as MDV-021 | p. 169, 305
- READ at end; READ INTO a group with its own object | state each
- SORT USING/GIVING with DEPENDING ON in the SD | refused: "may use an incorrect length" | p. 374; with INPUT and OUTPUT PROCEDURE it runs
- RETURN, RELEASE, and WRITE and REWRITE of a variable record | the record length takes the counter; RETURN as READ is not told
- SUBTRACT, MULTIPLY, DIVIDE (GIVING, REMAINDER), COMPUTE, MOVE CORRESPONDING, PERFORM VARYING, SET, SEARCH VARYING on the object | counted or `UDI014`, one row each
- EXEC SQL INTO and EXEC CICS INTO or SET on the object | `UDI014`
- a REDEFINES of the object that is only read; CALL BY CONTENT of the object | must run
- EXTERNAL object | `UDI014` (in the design, no row)
- size error on ADD to the object | object and counter keep their values
- DIALECT"OSVS" and "DOSVS", which set ODOOSVS | what runs now, and what else still refuses them | HRCDRHCDIRBA
- $SET ODOOSVS after the first line | refused | HRCDRHCDIR8Z
- graph and check of a program with ODOOSVS | output, or `unknown`

**NATIVE"EBCDIC"**
- 88 level with THRU, and EVALUATE THRU | by the EBCDIC order | HRLHLHPDF204 (condition-name)
- SEARCH ALL with an alphanumeric key | the table is ordered in EBCDIC | HRLHLHPDF40F, KEY IS by the comparison rules
- SORT keys: a group, a numeric DISPLAY key, a descending key | alphanumeric by the order, numeric by value
- numeric item against alphanumeric, and unequal lengths (space padding) | EBCDIC order
- FUNCTION MAX, MIN, ORD-MAX, ORD-MIN | the order, each with its page
- ALPHABET with literals ("A" THRU "Z", ALSO, numeric literals), and ALPHABET IS EBCDIC | native positions; EBCDIC order | HRLHLHPDF205
- DBCS and national items | order unchanged | HRLHLHDBCS0ZU902, HRLHLHEDBC0T
- contained program; clause only in the outer program | inherited | HRLHLHPDF204
- START and READ NEXT on an indexed file, and SORT GIVING an indexed file | keys in ASCII order; sequence error on writing if it applies | HRCDRHCDIR4I
- EBC-COL-SEQ"2" with NATIVE"EBCDIC" | refused | GUID-AFB39961
- MDV-032 at the default and at a non-default level, and its Java and compiled result

**IDENTIFIERLEN**
- two items the same after the cut, neither used | valid | HRLHLHPDF306
- UTF-8 and Shift_JIS source, a kanji name around 30 | bytes; characters | GUID-E0DE015B
- a name of exactly 30, 31, 62 and 128, and one more | not cut; cut
- EXTERNAL items and files, ASSIGN names, PROGRAM-ID, ENTRY | point (finding 8)
- COPY REPLACING and REPLACE with long names | whole words or cut: not told, state it
- 88 levels, index names, mnemonic names, host variables in EXEC SQL, two paragraphs that become one | as MDV-037
- MOVE CORRESPONDING where two names match only after the cut | they correspond, or refused
- XML GENERATE and JSON GENERATE of a cut name | refused (in the design, no row)
- graph and check: a cut name is one node, and messages show the written name
- the directive at 2.1 to 2.2 U2 | `MF.toml` has it since VC-2.1, but the page is here only from 2.3: cite the 2.2 list (HRCDRHCDIR0W) and look for 2.1
- $SET after the first line, for NATIVE and IDENTIFIERLEN | refused | HRCDRHCDIR4I, GUID-E0DE015B

**Proposed line for `cases.md`:** "A directive about when something is computed: the row needs a state where the value at the change and the value at the use differ."

Files read:
- /home/demo/Workspaces/koopa-rs-t0993-mf-points/design/mf-directive-values.md
- /home/demo/Workspaces/koopa-rs-t0993-mf-points/design/cases/mf-directive-values.tsv
- /home/demo/Workspaces/koopa-rs-t0993-mf-points/docs/evidence/micro-focus.md
- /home/demo/Workspaces/koopa-rs-t0993-mf-points/crates/cobaltite-interp/tests/micro_focus.rs (from lines 2460, 2480, 5558, 5582)
- /home/demo/Workspaces/koopa-rs-t0993-mf-points/crates/cobaltite-ir/src/lower.rs (line 1098)

## Accepted (pm, 2026-12-29 07:11)
The table of 153 rows is the base of T0993, T1000, T1001 and T1002. Two new registered points agreed: the place of a character in the order of NATIVE"EBCDIC" (with MOVE HIGH-VALUES), and long names in PROGRAM-ID, CALL, CANCEL, ENTRY, EXTERNAL and ASSIGN.

## Review 2 (RETURN)

Read only; nothing was built. "Run" = main's `cobaltite run` of Dec 29 00:53, older than all three trees. What Java does in b294 is from reading the diff, not from a run.

| Task | Verdict |
| --- | --- |
| b294-fix-rest, f206bc639 | **RETURN** |
| T0993, uncommitted on 569d9b11d | **RETURN**, two points |
| T0758 and T1087, uncommitted on 938f819da | **PASS** by reading |

b294-fix-rest: RETURN

**1. Java now stops programs which run carries to the end, and says "T is used" when it is not.**
- Cause: `given_before` (/home/demo/Workspaces/koopa-rs-b294-fix-rest/crates/cobaltite-java/src/missing.rs:231) checks every place of each operation in the statement's first block. `later` holds only operations of later blocks. For a CALL, `is_always_used` guards this case and the CALL is refused. The first program has no such guard.
- Each line below is the only statement between `DISPLAY "in"` and `DISPLAY "after"`, with `USING Q T`, W "x", K 0. Run reaches `after` in all of them:

| Statement | Run | File |
| --- | --- | --- |
| `SET P TO ADDRESS OF T` | null address | u6 |
| `IF ADDRESS OF T = NULL DISPLAY "null"` (the usual test for a missing parameter) | `null` | u9 |
| `UNSTRING W DELIMITED BY "," INTO A T` | T not reached | u1 |
| `STRING "abcdef" T DELIMITED BY SIZE INTO A`, also with ON OVERFLOW | overflow before T | u2, u3 |
| `COMPUTE C = 1 / K + Q ON SIZE ERROR …` | the phrase | u5 |
| `DIVIDE 1 BY K GIVING C Q ON SIZE ERROR …` | the phrase | u5b |

- Files: `/tmp/claude-1000/s/124976812947/scratchpad/b294/u*.cbl`. The old Java translates u1, u5, u6 and u9 (I read the output), so these are not refusals.
- Remedy: ADDRESS OF a parameter is no use, in statements and conditions. Operations which are not `is_always_used` get `mayBeGiven`, or better a check at the real place. Plain uses such as `COMPUTE C = 6 / Q` must keep `given`, as the new test expects. `is_always_used` counts `Point` as always used, so check the address case for CALLs too.

**2. A use which is not seen: Java still goes on without a word.**
- `SELECT F … FILE STATUS T`, T a missing parameter, `OPEN INPUT F` (u10): run ends with "T is used, but the program was called without it".
- `operation_places` has no arm for OPEN, so no check is made. Look at RELATIVE KEY, ASSIGN and the like too.
- The new line in docs/using/java-calls.md:27 (en, zh, ja) says the run ends where a parameter is used, which is false here.

**What you asked about**
- LENGTH OF and FUNCTION LENGTH: run goes on. I found nothing in the diff that stops Java, but no test has them.
- INITIALIZE: run ends there too, so stopping is right.
- `IS OMITTED` in the first program: run refuses it with its own message; no change found.
- Passing T on to a program that does not exist, with ON EXCEPTION: run goes on, the old Java refuses to translate it. No change.
- With a description: `main` sets the number given, and every parameter has its field. I found no fault. Programs called by another keep their own number.
- **`mayBeGiven` does not stop before anything runs.** It stops at the statement, after earlier output; its own test expects `in`. The guide says so. But `READ F INTO T AT END …` on an empty or missing file, which ran before, now ends as "not supported". The guide should name READ INTO, the common case.

**Tables (notes)**
- The three `sorted#*`, `sorting#*` and `binary_sequential_in_a_sort…#*` lines are wider than needed. They accept any difference of messages in every program of those tests, also later ones. Use the ids, as the other lines do. The fourth `*` (`first_program_without_a_parameter_it_need_not_use…`) covers one program and is fine.
- not_yet.tsv: `" which is shorter than its "` and `" parameters of its page: "` are short texts. Each comes from one place today (crates/cobaltite-rules/src/libraries.rs:191 and :168), so the causes hold.

T0993: RETURN

1. **DE-EDIT"1" is ignored without a word in the SCREEN SECTION.**
   - HRLHLHPDF501: at ACCEPT the data is moved to the TO or USING item, and "conversion and de-editing are done if necessary". HRLHLHPDF50C: FROM moves data to the screen item.
   - These moves do not go through `move_to`: /home/demo/Workspaces/koopa-rs-t0993-294/crates/cobaltite-ir/src/screens.rs:670 and :1038, and `move_item` in crates/cobaltite-interp/src/screens.rs:108. They still follow the picture.
   - Example: `$SET DE-EDIT"1"`, `05 PIC ZZZZ9 TO N`, ACCEPT; or `05 PIC 9(5) FROM A` with A `909V99` holding 30456, which gives 00034 and not 30456. Before, the directive was refused as a whole.
   - Remedy: the same rule there, or UDI033 before the run, with a row and a test.
2. **`FP-ROUNDING"COB370"` is refused up to level 11 with a reason its own book contradicts.**
   - The message, the evidence page and MF.toml say that cyadir up to level 11 has only VSC2 and OSVS. The dialect table in cyadir of Server Express 2.0 and 2.0.11 SP1 has `FP-ROUNDING"COB370"`, and so has our own list (crates/cobaltite-rules/directive-sets/MF.toml:905-912, for SX-2.0 and SX-2.2).
   - Take it from Server Express 2.0 on. cyadir of 4.0 SP2 has it too, which is better evidence for level 12 than the likeness to PERFORM-TYPE. ENTCOBOL, MVS and OS390 I did not find there, so their doubt stays as the author names it.

Checked, nothing found:
- The four store rules for COMP-1 and COMP-2.
- MOVE, CORRESPONDING, READ INTO and INITIALIZE with DE-EDIT"1" alike in the three ways.
- UDI033 tested at default and other levels.
- Old expectations: the marks went from `wrong` to `yes`, the outputs are unchanged.
- Compile errors.
- `Unspecified.java` and hashes.tsv still have to be regenerated (step 2 of the author's list).

T0758 and T1087: PASS by reading

The points of the last review are answered:
- **T0758:** `+0007` in the test. DISPLAY and STRING with items between long literals are split (SRL-008).
- **T1087:** rows are now CALLS-680 to 695, with no clash in the worktrees I searched. Graph and run take the same name for `X"535542"` in GC, IBM and Fujitsu (GRF-089). Refusals name the source of their dialect, and the guide names GC and IBM.

The runs in the task file are still needed before the commit.

Proposed line for cases.md: "A check put before a whole statement: which operands does the statement not reach (UNSTRING with few fields, STRING overflow, SIZE ERROR, ADDRESS OF), and which uses have no place in the list (FILE STATUS, keys)?"

## Review 3 (PASS)

T0993, 3dee48d22 on 2c0303c23: **PASS** by reading (nothing built; I did not see the author's test counts). Nothing holds it up. Paths under /home/demo/Workspaces/koopa-rs-t0993-294.
1. **DE-EDIT"1" on the screen: answered.** FROM and USING go through `move_to` (crates/cobaltite-ir/src/screens.rs:676): 30456, or UDI033. ACCEPT of an edited item into a number is refused before the run (:1089), to PIC X it runs. Compiled uses the same IR but has no screen test of it (MDV-157/158 say `read`); Java has no screens. SOURCE of a report also uses `move_to` (reports.rs:1530).
2. **FP-ROUNDING"COB370": answered.** I compared the values with every HRCDRHCDIR8R here (ED 2.1 to 11.0), cyadir and mcdire. COB370 from level 11 to 4.0, COBOL370 from 5.0 and ISO2002 from 2.2 U2 all fit; en, zh and ja say the same.
3. **Names ending in digits: right.** `with_name` (floating_stores.rs) joins the tokens and errs only towards asking UAR001; K-1, K22 and K-22 are tested.
4. **Who gets another result: complete**, one remedy missing. docs/using/directives.md:113 (ENTCOBOL, MVS, OS390 before level 12) says only "refused". Add: write `"VSC2"`, which rounds the same. The guide test does not run this row; only options.rs does.
5. **Changed results: the samples hold.** The message names 17, not 26. MDR-065 to 072, 272 and 274 give the values of the pages. The three generated ones are integers within 7 or 15 digits, so exact. NUM-286 stays refused.

Notes for later (my marks):
- COBOL370 is refused at 2.1 to 4.0 on Japanese pages only. For PERFORM-TYPE the English 3.0 PU12 page has COBOL370 where the Japanese has COB370 (docs/evidence/micro-focus.md:575), so valid code may be refused; PERFORM-TYPE has the same doubt. C6 M2 R6 G0 U6.
- ENTCOBOL, MVS and OS390 at level 12 rest on REUZE 6.0d; cyadir of Server Express 4.0 SP2 to 5.1 lacks them (told in MF.toml). C2 M1 R4 G0 U6.
- No test of DE-EDIT"1" with a report SOURCE, nor of the screen in a compiled program. C2 M1 R4 G0 U6.
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
