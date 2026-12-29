---
id: T0917
title: Audit of finished work - data description entries and the structure of programs
short: 补查：数据定义和程序结构
batch: 295
state: merged
priority: high
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1003-295
branch: t1003-295 (second commit, on T1003)
depends: [T0889]
claims: [apps/cobaltite-cli/tests/data_cases.rs, apps/cobaltite-cli/tests/data_cases.txt, design/cases/data-descriptions.tsv, design/data-descriptions.md, design/open-forms/data-description.txt, apps/cobaltite-cli/tests/structure_cases.rs, apps/cobaltite-cli/tests/structure_cases.txt, design/cases/program-structure.tsv, design/program-structure.md, design/open-forms/program-structure.txt]
size: M
estimate_h: 3
progress: 100
---

## Brief
Method: tasks/T0872-audit-other-areas.md, "How an audit is done". Lists design/open-forms/data-description.txt (about 310 forms) and program-structure.txt (about 330). Forms go off the list when rows name them (design/README.md, "Forms").

## Cases
Table design/cases/data-descriptions.tsv (branch, uncommitted), rows DAT-001 to DAT-361: 175 ok, 113 defect, 68 refused, 5 unsettled (DAT-054, 087, 088, 151, 326). Rows of review 1: 324 to 361. Which rows had a test before was not looked for. Programs in apps/cobaltite-cli/tests/data_cases.txt; made by /home/demo/.cobaltite/t0917/gen.py from rows1.py to rows6.py there: change the rows there, not the files.

## Defects
Seen with the binary of main of 00:53. The diff from it to batch293 (6392beb6e) in semantics, ir and grammars was read: only DAT-302 (`**`, B-AND, B-OR, B-XOR in level 78) is changed by it and stands as ok, by reading. Still to be run on batch293. Pages: Enterprise Developer 2.1 en unless named. S = silent wrong result, F = what the page forbids is executed without a word, V = valid code refused, M = message.

1. No defect (T1061: BWZSTAR is the default, tzv1742953130986 of VC 12.0, HRCDRHCDIR1L): **S, BLANK WHEN ZERO with asterisks** (DAT-108; HRLHLHPDF404: the asterisks override). Zero in `PIC **** BLANK WHEN ZERO` shows `[    ]`, page `[****]`; run, compiled, Java. Runtime `edit.rs` (`zero_fill`, `edit_by_symbols`), Cobol.java about 3566.
2. **S, SET TO TRUE of a JUSTIFIED item** (DAT-324; HRLHLHPDFC03 places the literal by the rules of VALUE, where JUSTIFIED does not count, HRLHLHPDF40R). `E PIC X(4) JUST`, 88 EE "AB": `SET EE TO TRUE` gives `[  AB]`, page `[AB  ]`, and `IF EE` is false after it. Run, compiled, Java.
3. **F, with an effect on the result**: MOVE to a CONSTANT item (DAT-273, GUID-7F6B6B3B ED 10.0 ja; CONSTANT at level 02: 274); REDEFINES past other storage (121, HRLHLHPDF40K); level 78 with LENGTH OF a group not complete, gives the full 4 (211), or of a later name (212; both HRLHLHPDF40R); PICTURE of a group is dropped (186, HRLHLHPDF40G); OCCURS 5 TO 2 (199) and DEPENDING ON an item with decimals (200, HRLHLHPDF40F).
4. **F, the other rules of the pages**, each a check in semantics and a refusal of the three ways:
   - USAGE (HRLHLHPDF40Q): 023, 052, 062, 063, 064, 065, 073, 074, 075. SIGN (HRLHLHPDF40M): 099, 321. JUSTIFIED (HRLHLHPDF40B): 103, 104, 105. BLANK WHEN ZERO: 109.
   - REDEFINES and RENAMES (HRLHLHPDF40K, 40L): 122, 133, 134, 135. VALUE (HRLHLHPDF40R): 138, 139, 140, 145, 223, 238. Level 88: 169, 170, 174, 175.
   - EXTERNAL and GLOBAL (HRLHLHPDF402, 409, 40A, 306): 240, 241, 242, 248, 249, 255. GROUP-USAGE: 265, 266. PROPERTY in a program: 282.
5. **V, common code first**: level 78 with LENGTH OF or START OF a qualified or subscripted name does not parse (203, 206, 298, 299; HRLHLHPDF40R); USAGE of a group with nonnumeric items in it (051, HRLHLHPDF40Q); no PICTURE, only VALUE (188, HRLHLHPDF402); an item after a variable table without ODOSLIDE (195, HRLHLHPDF40F), with it only in Java (196); level 88 of COMP-1 (173); SET TO FALSE (166, 167; known in the docs, see T0988); INITIALIZE to VALUE in the Linkage Section (284, HRLHLHPDF90B); ANY LENGTH (260, HRLHLHPDF403).
6. **V, rarer**: table VALUE FROM (156 to 160); external floating-point (151 to 153, HRLHLHPDF40G); FLOAT-SHORT, FLOAT-LONG (028, 031); RENAMES of a level 66 (130); Thread-Local-Storage (252); LENGTH OF a floating-point literal (303, ED 7.0 en); control literals `C""` (309, VC 12.0 en); USAGE BIT only in run (077, 268).
7. **M, "the length of X is not known"** where the usage or clause is not supported (067 to 070, 233, 261 to 263, 267, 278 to 281): it has to name the usage.
8. **Crash, `java` and `check --for java`: RENAMES of a level 77** (DAT-355; HRLHLHPDF40L, MF allows it): panic in `crates/cobaltite-java/src/places.rs:114`, "no entry found for key"; `check --json` gives no JSON. Run and compiled are right.
9. **V, found by review 1**: numeric VALUE of an edited item (328; corrected by T0916); a table DEPENDING ON in an element of another one, the group as a whole (361; its elements work, 327); NEXT less START OF an item before it (207); a literal N of two bytes in Java (310); ANY LENGTH in an outermost program from 7.0 on (353). "Not yet" rows are defects too: 067 to 070, 269, 270, 277, 311 to 313.
10. **F, found by review 1**: 329 to 335, 337, 356 to 358. On `MF:VC-2.1`, what later editions added: 338 to 343, 345 to 347, 349 (level 78 with parentheses, SIZE OF, LENGTH OF a literal, EXCLUSIVE OR, AND NOT, DATE-COMPILED; BINARY (n); POINTER-32; POINTER TO; CONSTANT).
11. **S, `analyze --dialect MF` with sources and no project** (not a row): lengths by other rules, S9(1) COMP 2 bytes, page and `layout` 1; right with a cobaltite.toml. The cause was not looked for in batch293.

### Second half: structure of programs (2026-12-29 09:50)
Table design/cases/program-structure.tsv, STR-001 to STR-203: 107 ok, 56 defect, 38 refused, 2 unsettled (022, 023). 291 of 357 forms named, 66 on the open list (classes, constraints, attributes, XML-SCHEMA, screens, reports). Page design/program-structure.md. Seen with the binary of main of 00:53. Rows are made by /home/demo/.cobaltite/t0917/st (gen2.py write): change them there.

Older tests which hold a part of it: prototypes 040 to 043 (interp micro_focus_prototypes.rs), currency 109 to 122 (interp currency_signs.rs, java micro_focus.rs), switches 084 to 088 and 201 (interp and java micro_focus.rs, mf_run_time_directives.rs, cli compile.rs), SYMBOLIC 093 to 096 (interp micro_focus.rs, rm_cobol.rs, semantics model.rs), RECURSIVE 202 (java recursion.rs, interp micro_focus.rs), CALL-CONVENTION 127 (micro_focus_conventions.rs), CURSOR 203 (unspecified_screens.rs). No older test by name for the others.

Lines for the lists:
- **T1061, silent wrong or stops:** STR-015, 016: PROGRAM-ID ... AS: the outside name is not found by CALL, the inside one is (HRLHLHPDFX02).
- **T1062, valid but refused:** 002, 003 (no Identification Division; no graph either); 039 (no Procedure Division); 044, 045 (functions of the user, T0966); 046, 047 (no header before the Environment Division or Configuration Section as the first one); 059, 060, 095 (EBCDIC as collating sequence and in SYMBOLIC); 062 (Java: SORT of a table with the sequence of the program); 088, 134, 201 (switches with several programs, compiled and Java); 110 to 112 (Java: currency strings); 129 (CURSOR and CRT STATUS qualified); 137, 138 (REPOSITORY); 165, 166 (ADDRESS OF PROGRAM); 189 (CHAIN with CHAINING); 197, 198 (EXEC of a text-name).
- **T1063, forbidden but executed:** 017, 024, 027 (AS, COMMON, two programs of one name); 032, 033, 036 (end markers); 055, 056 (SEGMENT-LIMIT); 090; 097 to 102 (SYMBOLIC); 108 (CLASS); 122 (one PICTURE SYMBOL twice); 128 (CALL-CONVENTION 65536); 130, 131 (CRT STATUS, CURSOR sizes); 136 (Configuration Section in a contained program); 149, 152 (names); 177, 181 to 183 (segments); 194 (Local-Storage in a contained program); 200 (section with a parameter on MF:VC-2.1).
- **Messages which mislead:** 004, 025, 035, 037, 158.

## Time
- 2026-12-29 08:16 → 2026-12-29 09:05 runtime-engineer (49 min)
- 2026-12-29 09:06 → 2026-12-29 09:32 runtime-engineer (26 min)
- 2026-12-29 09:46 → 10:44 runtime-engineer (58 min), T0916, T1003 and T0917 in one tree
- 2026-12-29 10:44 → 10:48 runtime-engineer (4 min), T0916 docs and T1003
- 2026-12-29 11:08 → 11:12 runtime-engineer (4 min), T1003 and T0917 onto 13602f916, code only

## Log
- 2026-12-29 11:25: review points 1 to 7 done, NOT RUN since: STR-026 with a Local-Storage Section is a defect, new defects STR-204 (RECURSIVE in a contained program) and STR-205 (in one which contains another), all three for T1063 (seen to run with the binary of 00:53); STR-023 refused; STR-035 told "is not a program"; both design pages. Point 7: data_cases ran on 13602f916 at 11:18, 328 and all `no` rows among them.
- 2026-12-29 11:20: on i-00fed5add32d3fd2d: cargo check --workspace --tests of T1003 with T0917: exit 0, no warnings; hashes.tsv written anew (16 rows) and its test 1/1; data_cases 3/3, after DAT-309 (control literals C"") went to ok: the only row of both tables which batch 294 changed. STR-122 passes.
- 2026-12-29 11:20: DAT-054 (F: NULL needs ISO2002"2") and DAT-108 (blank, BWZSTAR) corrected to ok by T1061's evidence, read on the pages. NOT RUN since.
- 2026-12-29 11:12: on 13602f916 in /home/demo/Workspaces/koopa-rs-t1003-295, staged with T1003, not committed, no test run there. Copy: ~/.cobaltite/patches/batch294/t0917-on-t1003.patch (after t1003-on-13602f916.patch). Still to do on a machine: data_cases (batch 294 may have put defects right: such rows go to ok), STR-122.
- 2026-12-29 09:05: list data-description.txt from 331 to 65 forms; the 65 are classes, screens, reports, communication, sort files, PROPERTY and like. program-structure.txt (357 forms) is not begun. Test file, table and page written; nothing compiled, no test run, nothing committed.
- 19 rows cite HRLHLHPDF40Q and 40R of ED 7.0 en. `tests/pages/editions.tsv` of batch293 does not have them in that edition, that of T0997 does: `design_cases` fails until T0997 is merged.
- 2026-12-29 09:32: paused for T1003 (order of the PM). Review 1 is answered in full, nothing compiled. Second half: 203 rows of programs run with the old binary, 107 ok, 56 defect, 38 refused, 2 unsettled; 291 of 357 forms named. To do: `python3 gen2.py write` in /home/demo/.cobaltite/t0917/st, design/program-structure.md, the defects here, the diff of batch293 for them.

## State 2026-12-29 10:44
Tests, tables and pages are written, not committed, in the tree of T1003 (koopa-rs-t0916-stack; same patch); batch 295, one commit after T1003. Last run of data_cases: 2 passed, 1 failed (STR-122, corrected since, not run again). Two cells with a space at the end, which design_cases refused, are corrected. The files are edited by hand now; the generators in ~/.cobaltite/t0917 are out of date.

## Result
Not finished: needs a machine, then a commit. To run: cargo check --tests of cobaltite-cli (warnings); `-p cobaltite-cli --test data_cases`; `-p cobaltite-rules --test design_cases --test every_form --test manual_pages`; precheck. Then program-structure.txt.

For T1061 (wrong results): DAT-324 (new), DAT-355 (new, crash in Java and check); DAT-054 leaves it, it is unsettled and needs a registered point.
For T1062 (valid, refused): DAT-207, 310, 328 (T0916), 353, 361; 067 to 070, 269, 270, 277, 311, 312, 313.
For T1063 (forbidden, executed): DAT-329 to 335, 337, 356 to 358; by release (MF:VC-2.1) 338 to 343, 345 to 347, 349.
For a registered point (no task yet): DAT-054, DAT-088, DAT-151.

## Review 1 (RETURN)

T0917, first half (DAT-001 to 323): **RETURN**. I read all 77 defect rows, DAT-087, all refused rows and most ok rows against the pages. "Tried" means `run` with the binary of 00:53; I did not run compiled or Java. Pages are ED 2.1 en unless named. Nothing changed. Rows not named below: no objection.

**Wrong or unsupported expected results**
1. DAT-291 hides a silent wrong result. It declares `E PIC X(4) JUST`, 88 EE "AB", but never sets it. Tried: `SET EE TO TRUE` gives `[  AB]`. HRLHLHPDFC03 places the literal by the rules of VALUE, and 40R says JUSTIFIED does not count there: `[AB  ]`. Needs a defect row of its own, class S.
2. DAT-054 (pointer NULL without VALUE): pages disagree. 40R [ISO2002] says NULL. 40R also says "undefined" without VALUE, and HRLHLHCPRO01U052 with HRCDRHCDIR2L fills such Working-Storage with DEFAULTBYTE, default 32. Make it unsettled or a registered point, not class S. Tried: Local-Storage is also not NULL.
3. DAT-088 ("covers its bytes, not the slack"): 40N says the unused positions are included in "the character positions redefined when this data item is the object of a REDEFINES clause". HRLHLHCLANU936 points the other way. Unsettled. The program also never tests the slack.
4. DAT-151: its own source 40G lists VALUE as invalid for external floating-point; 40R [MF] allows it, without naming the class of literal. Unsettled.
5. DAT-207 is a defect, not refused. `NEXT - START OF X1` does not depend on where the records start; by HRLHLHEXAM0B NEXT is the second byte of x1, so 0001. Tried: without the REDEFINES the same expression runs (0010).
6. DAT-310 is refused only because settings are missing. Tried: with `$SET DBCS"3"` and `--encoding Shift_JIS` it shows 亜亜. "Only for IBM" is wrong, and HRLHLHDBCS01S013 describes only the prefix G.
7. Doubt, DAT-155, 194 and 294 (current length of the group): 40F also says that with NOODOSLIDE, the default, groups with the table "are considered as always having the maximum number of occurrences". The [ANS85] rule and HRLHLHCLANU020 support the rows; weigh the sentence and record it.

**State and marks**
8. DAT-302: `yes` for run, compiled and Java was never measured. `HOLDS` in gen.py sets it; the binary refuses all four constants. Run it on batch293 first.
9. Valid code refused as "not yet" stands as `refused` with `yes`: 067-070, 269, 270, 277, 311, 312, 313. The same case is `defect` with `no` in 028, 031, 252 and 260, and design/README.md defines `no` as "refused there as not yet". Use one rule. The national rows 072, 264 and 275 are right as refused (the pages are silent on display and comparison).
10. DAT-264 stops at the literal `N"AB"`, not at GROUP-USAGE. Take the literals out.

**Program does not test its title**
11. DAT-294 "an ODO table within a table DEPENDING ON" has one plain table. Tried: the real nested form is refused, though 40F [OSVS][VSC2] allows it. That is a missing defect, class V.
12. DAT-323 names Local-Storage; the program has only Working-Storage. DAT-041 and 042 say "range" but stop at 18 digits.
13. Sources: DAT-282 cites 402, which forbids nothing; the rule is in HRLHLHPDF40H. DAT-218's `+0007` needs HRLHLHPDF80D.

**Missing rows, tried, defects today**
14. V: numeric literal as VALUE of an edited item (`PIC ZZ9.99 VALUE 1.5`) is refused; 40R [MF] allows it, as does Server Express 4.0 SP2 (lrpdf4). Common code, so high.
15. F, executed without a word:
   - EXTERNAL in Thread-Local-Storage (304); EXTERNAL with THREAD-LOCAL (402)
   - JUSTIFIED on COMP (40Q); SIGN on a group without a signed item (40M)
   - VALUE of a group with a SYNC item (40R); level 88 `5 THRU 5` (40R: must be less)
   - REDEFINES below level 01 of an item with a variable table (40K)
   - TYPEDEF at level 77 (40P: only 01; our message of DAT-226 says "01 or 77")
16. Editions: parentheses in level 78 (DAT-214, page of 7.0) also run with `MF:VC-2.1`, where 40R of 2.1 says "No parentheses can be used". SIZE, EXCLUSIVE OR, BINARY(n) and CONSTANT also run there and are not in the 2.1 text. No row has an older level.

**Missing rows, no defect seen or not tried**
17. POINTER with SYNC and IBMCOMP (HRLHLHCLANU944; refused today, like DAT-087); COMP(n) with IBMCOMP rounded up (7.0; tried, right); COMP of 19 to 38 digits and COMP-X of X(9) to X(16) with INTLEVEL"4"; RENAMES of a level 77 (tried, right); CONSTANT with COMP-1, REDEFINES or without VALUE (GUID-7F6B6B3B); Local-Storage in a nested program (306); ANY LENGTH in an outermost program (403: 2.1 forbids it, 7.0 allows it).

**Open list**: all 267 forms taken off have a row naming them, and a word check found their keywords in the programs. Only `N DBCS-character-1 ...` rests on a bad row (point 6).

For cases.md: "an item or level 88 declared in a case program and never used: was its check dropped because the result was wrong?"

### Answer to review 1 (2026-12-29 09:22)
All 17 points done, in rows6.py. 1: 291 without E, 324 new. 2, 3, 4: unsettled; 325 has the settled half of 054. 5: 0001. 6: option `--encoding` in the case file, 310 holds in run and compiled. 7: design page, Decisions. 8: 302 has no program and only `yes` for the interpreter test which exists; its forms are back on the open list until it is run on batch293. 9: defect with `no`. 10 to 13: corrected. 14: 328. 15: 329 to 335, 337. 16: 338 to 352, case option `--dialect MF:VC-2.1`. 17: 326, 354 to 360; Local-Storage in a nested program stands in program-structure.tsv.
Forms on the open list: 69.

## Review 2 (RETURN)

T1078-v2: **PASS**. T1065: **PASS on the code** (one word in a row fails a test). T1080: **PASS**. T1099: **RETURN**, small: the page supports the main rule; the EXTERNAL file is the open point.
By reading, plus 2 small programs with main's binary of 00:53. No test of either patch has run, so all four still need a commit with test counts.

**T1099: the page and the results**
- HRLHLHCPRO01U052 (ED 2.1) says it plainly: "internal data items in the File Section are initialized in accordance with the setting of the DEFAULTBYTE Compiler directive". This holds at the first call and after CANCEL. INIT-BY-TYPE is for Working-Storage only. So spaces by default are right and bytes 0 were wrong.
- OPEN: no page says that it changes the area, and the patch does not change it there.
- READ at end: the area is undefined after it, and it stays as it was. After AT END on an empty file it now shows spaces, not X"00".
- WRITE of a partly set record: the unset rest is written as spaces (FILES-733).

1. **EXTERNAL files keep bytes 0 without a word, and the reason given does not hold.** Program: `FD F EXTERNAL. 01 R PIC X(4).`, then `IF R = LOW-VALUES`. It is true today, and the patch leaves `first: 0` for `of_file: true` in lower.rs.
   - The evidence calls this "not settled". But cyadir of Object COBOL 4.1 and Server Express 2.0, cited in the same section, says "each otherwise undefined byte of the **Data Division**". That includes the File Section, EXTERNAL or not.
   - An older book counts where the current ones are silent. So use the DEFAULTBYTE byte there too, with a row and a test. If you read the pages otherwise, it needs a registered point; a silent 0 is neither.
2. **FILES-733 has `java` = `yes`, but the only test named is compile.rs, which runs run and compiled.** Add the fixture to a Java test, or name three_ways.
3. **No row for an SD record.** Main shows LOW-VALUES there, and by the code it becomes spaces. The page says "File Section", so that is right, but it needs a case.
4. **Guide, docs/using/status.md (en, zh, ja):**
   - The WRITE row says "`REST` is spaces in the file". Its test is ORGANIZATION SEQUENTIAL only. Say what a LINE SEQUENTIAL file gets, where trailing spaces and X"00" are treated differently, and test it.
   - Add the test `IF R = LOW-VALUES` after AT END on an empty file: true before, false now.
5. MF-run.toml, comment at `data-without-value`: it still says "It is for WORKING-STORAGE, with its EXTERNAL records". Add the record areas and HRLHLHCPRO01U052.

**T1065**
1. **design/cases/calls.tsv, CALLS-624: `java` is `refused`.** That word is not allowed there (`WAYS` in design_cases.rs: yes, read, no, n/a, not looked at), so `design_cases` fails. Write `no`; Java refuses EXTINDEX in places.rs:48.
2. The points of review 1 are done:
   - Object references are null in run, compiled and Java, also in tables and at level 01, with a test in each way.
   - Pointers are in the guide with old, new and what to do.
   - java.md and national-dbcs.md are corrected in three languages, and `X"202020"` is back.
   - design/calls.md says that the first program decides.
3. ISO2002"2" would make pointers null (HRCDRHCDIR3V), but the directive is refused, so nothing is missing.

**T1080**: the line taken out of three_ways/differences.tsv stays unproven until three_ways runs with a javac that has the this-escape lint. The IBM half is T1100.

**T1078: `check_occurrence`**
- It now checks the subscripts, then the OCCURS DEPENDING ON count, then the part against the occurrences which are there. That is the order of `within` in run (interp lib.rs), with the same text.
- It also covers an argument which the program reads. My doubt of review 1 is settled, with a compile fixture and Java cases for IBM and MF.
- An OCCURS DEPENDING ON inside another table is not checked by it, but Java refuses such a group at translation (tried with IBM, and with MF and ODOSLIDE). So nothing is silent there.
- BY VALUE, INVOKE and WHENEVER ... DO CALL have tests now, and the guide says what to do in three languages.

**For the join:** T1065 rewrites row CALLS-600, and T1078 adds its rows directly behind the old one. Expect a conflict there; keep T1065's text ("IBM: ...").

Proposed line for cases.md: "A new start value or rule for record areas: FD, SD, EXTERNAL file, SAME RECORD AREA, and what each organization writes of it."
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
