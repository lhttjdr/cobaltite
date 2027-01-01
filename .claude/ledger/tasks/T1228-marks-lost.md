---
id: T1228
title: "Marks of undefined bytes are lost: CANCEL forgets all of them; RETURNING after ON EXCEPTION or ACCEPT ... FROM ENVIRONMENT (Micro Focus)"
short: "未定义字节的标记丢失：CANCEL 后、RETURNING 后"
state: merge-queue
priority: high
size: M
estimate_h: 4.5
batch: 311
depends: [T0048]
claims: []
progress: 100
updated: 2027-01-01 06:43
kind: code
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

Found by T0048 slice 1 (task file, Notes for others). Undefined bytes are then shown in silence. Beside it: a GLOBAL file stops every CALL, also of a program that is not contained; a record with OCCURS DEPENDING ON passed BY REFERENCE stops after a shorter record (LR p. 206).
- From T1125 (2026-12-30): before SORT, MERGE, RETURN, screen, message and report statements, FREE, SET pointer UP BY and CANCEL all marks of the program go, so a later use is silent. Rule: a mark goes only where and when a value is stored (design/checks-of-operations.md, section 5). CALL RETURNING after ACCEPT … FROM ENVIRONMENT (Micro Focus) and INVOKE: not covered by T0048.
- Also (T1125, review 6): XML PARSE (End::XmlEvent; XP.cbl) and PERFORM of a section with parameters (SaveFrame, RestoreFrame; PS1.cbl) let all marks go; programs in ~/.cobaltite/scratch-moved/T1125.

## Log

- 2027-01-01 02:16 pm: at work (agent and precheck in the pool seen at 02:01); final design 0b93facde6 of t1273 sent

- 2027-01-01 02:01 pm: engineer at work; decision P16 and the passed design 0b93facde6 (t1273) sent at 01:58
- 2026-12-31 22:15 task-investigator: study written: studies/T1228.md (after T1125: RETURNING and SET UP BY done; open are 22 operations and 2 ends which forget all marks, INITIALIZE with FILLER, and Java which forgets unknown bytes too: wrong result with Pro*COBOL and HOSTFD, q_cancel). GLOBAL and OCCURS DEPENDING ON proposed for T1184. Programs in ~/.cobaltite/scratch-moved/T1228/p.
- 2026-12-31 22:15 pm: decisions: refusals of GLOBAL and OCCURS DEPENDING ON go to T1184; the loss in Java (Pro*COBOL, EXEC SQL marks after CANCEL) in slice A; slice B in this task; 4 h, after T1125, before T1263 and T1340.
- 2026-12-31 23:12 feasibility-checker: study passed, see "Checked" in studies/T1228.md
- 2026-12-31 23:13 pm: study passed; slice A also: DISPLAY at a position asks as DISPLAY does; FREE and ALLOCATE INITIALIZED take their marks (valid program stops today). ACCEPT at a position stays, told in the guide. 4.5 h with slice B (INITIALIZE, also REPLACING).
- 2026-12-31 23:38 internal-designer: design in branch t1228 (097793083b, on t1125-checks-3), worktree koopa-rs-t1228: design/checks-of-operations.md section 5, rows CHK-169 to 202. Slice A: stored_into without Option; forget_own, own_watched, forget_changed, end_forgotten, forget_reads, Cobol.forget go; stores which define first: RETURN, ACCEPT at a position, the frame, forget(gone). Slice B: INITIALIZE only by its pieces. Not in the study, now in the design: LOCAL-STORAGE of the next call stops a valid program (CHK-178); Java shows undefined bytes in a section with parameters, HOSTFD (CHK-186) and after INITIALIZE of a record with a NULL (CHK-199); Java has to carry at RELEASE FROM (CHK-177); ACCEPT at a position, reports, a CD and PERFORM with parameters keep a program from carrying (CHK-172, 183).
- 2026-12-31 23:38 internal-designer: later tasks build on it. T1340: marks made in LOCAL-STORAGE at each entry go with forget(gone) and with the frame; Java has to add marks to Area.saved and restore. T1263: marks made at RETURN stay until the next RETURN defines the record; made after that define. T1273: WRITE after INITIALIZE of a record with FILLER stops (CHK-193) until its warning takes the place of the stop.
- 2026-12-31 23:48 internal-designer: after return 1 (495aa13ae4): P15: what finds an item of a screen statement is asked where it is found, by one list (`finds`) for all statements; CHK-203 to 208.
- 2026-12-31 23:51 runtime-engineer: code begun; batch308 joined into t1228 (61b6111022), clean
- 2027-01-01 00:25 runtime-engineer: code, guide (en, zh, ja) and 64 case programs written, not committed. First pool run: 55 of 70 programs right, the rest were the programs themselves but for one: Java shows the rest of a shorter record in a line of a report (CHK-172b, c), as the operations of a report stand at no statement; corrected with one helper for sections and reports. Two rows of the design cannot be reached and are changed: OCCURS DEPENDING ON and a subscripted CURSOR are refused for the screen before the run (CHK-203, 205). Second run (interp, java, results_of_run, cli) begun. Progress 70: steps code, cases, guide done; open: suites, results, precheck, self-check.
- 2027-01-01 01:20 runtime-engineer: committed 5e29308fb8 (code, guide, rows), 678790ab67 (batch308 again), 196355ba8a (comments). Session stopped by the usage limit 00:36 to 00:51.
- 2027-01-01 02:53 runtime-engineer: P16 done, c06ab17678: goes on, and is told, in run, compiled, Java; rows, design, guide follow it. Precheck ok against e7adb9f6de, suites 0 failed.
- 2027-01-01 04:25 runtime-engineer: return 1 (P17) answered, a695bba1b6: a statement which reads its receiver and stores into it takes the marks of what it stores and no others, one function in run and compiled (Marks::put_back) and its like in Java; design section "What a statement reads and stores"; CHK-254 to 262, MQI-052, 053. Found beside the review: STRING and a POINTER outside of the text in Java, FREE in run, the CBL_ routines which change in place, Hobj and Hconn, INITIALIZE which fills nothing.
- 2027-01-01 06:43 runtime-engineer: return 2 (P18) answered, 1743032329: an INITIALIZE which fills nothing is an operation of its own, PassOver, which asks for nothing (CHK-263); INSPECT copies its item only where it has a mark. 7cb5f5e297 was committed with a red test of cobaltite-ir and is replaced by it; no branch had it.
- 2027-01-01 07:23 runtime-engineer: return 3 (P19) answered, 08ee347790: PassOver is out; an INITIALIZE which fills nothing does nothing and a use behind it stops, as on main. All 124 programs of the task were run with main: selfcheck/T1228-logs/on-main.tsv; the guide corrected by it.
- 2027-01-01 07:49 runtime-engineer: return 4 (P20) answered, 687db0733b, words and CHK-197: Micro Focus from Net Express 4.0 to 6.0 has as-receiver by its version; guide, design, on-main.tsv.
- 2027-01-01 09:26 runtime-engineer: tests alone, a53230bb3e: `--- told nothing`, the count in CHK-190 to 193, CHK-258 with V(3) again.

- 2027-01-01 10:40 runtime-engineer: correction for delivery 311 on b311-fastinit (4bf6445d69): FASTINIT copies the FILLER items of a table with the marks of undefined bytes in run, compiled and Java (cobaltite_ir::undefined::first_element_copy; Marks::kept, cbl_first_element_take, Cobol.copyMarks); rows CHK-267 to 271 and 10 cases in checks_cases.txt, each red on 12c03f7067 (controls.log), initialize_of_micro_focus and initialize_of_tables_with_filler extended. file_cases 46/0, interp initialize 1/0, java initialize 2/0, table-254/255/257 1/0, cobaltite-llvm 2/0; precheck --no-tests --batch main ok (tests.log, precheck.log). gate.py submit T1228 code accepted (returns of code: 4); the defect belongs to T1228, which had passed.
- 2027-01-01 11:20 runtime-engineer: return 1 of the correction answered on b311-fastinit (3b7fd24343): first_element_copy for every area (for.area == to.area), Java all_uses -> undefined::used, copy uses rawText and Cobol.copyMarks copies undefined and unknown marks; rows CHK-272 to 277 (LINKAGE USING, GLOBAL, EXTERNAL, BASED, SQL NULL host group, HOSTFD pointer REPLACING); docs translation/java.md and guide HOSTFD wording en, zh, ja; controls-return.log; file_cases 46/0, interp initialize 1/0, java initialize 2/0, table-254/255/257 1/0, llvm 2/0 (tests.log); precheck --no-tests --batch 12c03f7067 ok (483 s, rules 46/0, results ok).

- 2027-01-01 10:53 rules-reviewer: return 5, 4bf6445d69: first_element_copy limits the copy to Area::Own, so a table in a LINKAGE USING parameter / GLOBAL of outer / EXTERNAL / based is still treated as a use (run and compiled still stop at INITIALIZE with "FILLER is used..." after ACCEPT; HRLHLHPDF90B has no section restriction; design silent, no where-dimension in matrix/cases). Java undefined.rs not-all-followed branch uses all_uses (undefined::uses, no as_moved): INITIALIZE REPLACING DATA-POINTER BY ADDRESS OF ... with a Fill and marks is refused by Java translation naming FILLER while run/compiled run. Java unknown marks (EXEC SQL host variable group covering the table, UNSAFE_NULL, NULL) stop at the copy via Area.text() checkUnknown and copyMarks defines(to) clears them, while run/compiled carry them. translation/java.md en/zh/ja still says the copies are copies of characters. Selfcheck "uses/used_at exclude its source" is false for uses; "no Java unknown mark for FILLER" is false (ranges over root); refusal/Result say shorter-record programs stopped at INITIALIZE though controls.log shows they passed in run/compiled on 12c03f7067 (red only Java). Precheck ran against main aac62680f, not base 12c03f7067; guide row HOSTFD shorter-record "told once as above" omits that it stops (CHK-269b).

## Time
- 2026-12-31 23:50 → 2027-01-01 02:53 runtime-engineer: 168 min for T1228 and T1207 together, without the pause 00:36 to 00:51
- 2027-01-01 02:59 → 2027-01-01 04:25 runtime-engineer: 86 min (return 1, P17; about 20 of them waiting for a machine)
- 2027-01-01 04:41 → 05:04 runtime-engineer: 23 min (return 2, P18)
- 2027-01-01 05:52 → 2027-01-01 06:43 runtime-engineer: 51 min (the same after the usage limit; most of it runs, two of them lost to a full disk and an ended machine)
- 2027-01-01 06:48 → 2027-01-01 07:23 runtime-engineer: 34 min (return 3, P19)
- 2027-01-01 07:28 → 2027-01-01 07:49 runtime-engineer: 22 min (return 4, P20)
- 2027-01-01 08:55 → 2027-01-01 09:26 runtime-engineer: 31 min (return of the unit, tests alone; most of it waiting for machines)
- 2027-01-01 09:45 → 2027-01-01 10:40 runtime-engineer: 55 min (correction for delivery 311 on b311-fastinit)
- 2027-01-01 10:54 → 2027-01-01 11:30 runtime-engineer: 36 min (return 1 of the correction: every area, Java used and unknown marks, docs)

## Result

- **Done:** each statement takes the marks of what it stores; forget_own, own_watched, forget_changed, end_forgotten, forget_reads, Cobol.forget are gone. Rows CHK-152 to 154 and 169 to 208: 64 programs, run, compiled and Java where it has the statement.
- **Commits (branch t1228):** 5e29308fb8, 678790ab67 (join), 196355ba8a, 50afee04b8 (told results, no file; on top of T1207), c06ab17678 (P16), a695bba1b6 (P17), 1743032329 (P18), 08ee347790 (P19), 687db0733b (P20), a53230bb3e (tests).
- **Not in the design, changed there:** a line of a report in Java showed the rest of a shorter record too (CHK-172b, c), same cause as the argument of a section; one helper `defined_before_part`. OCCURS DEPENDING ON and CURSOR within the ACCEPT are refused for the screen before the run, so CHK-203 and 205 have other forms. `List::found` keeps its own walk, as it notes what is only read as a number.
- **Affected:** programs which use undefined bytes after SORT, CANCEL, FREE, XML PARSE, a report, a section with parameters or on the screen went on and now stop. After INITIALIZE which leaves the bytes as they were (FILLER, index data item, pointer, REPLACING) they go on as before, and now tell a warning, run.data.undefined-bytes (P16; CHK-190 to 193); docs/using/other-results.md, "Undefined bytes after SORT, CANCEL, INITIALIZE and other statements" (en, zh, ja), with the ways out, tested. Of the programs in the tests three newly stop, CHK-152, 153 and 154, the rows whose defect this corrects (XML PARSE, a PERFORM with parameters, CANCEL, and then a use of undefined bytes); 5 name SR in place of R in the message. All in Changed-results.
- **Tests:** selfcheck/T1228-logs. **Docs:** other-results.md, national-dbcs.md, native.md in three languages; design/checks-of-operations.md.
- **Rows changed in the code step:** CHK-190 to 193 (P16: goes on, and is told), 198 (nothing told), 203 and 205 (other forms), 170 and 207 (texts). CHK-190 and 192 have one part more each with HOSTFD, which stops as before; 192 also CBL_CHECK_FILE_EXIST, which reads the whole name.
- **Rows of P17:** CHK-254 to 263, MQI-052 and 053 (row-ids.md has 209 to 253 for T1273). SORT of a table and ACCEPT ... FROM ENVIRONMENT are not in Java.
- **For T1273:** the line names both items, `cobaltite_runtime::undefined::passed_text(name, item)`: "W is used, with bytes which INITIALIZE of R left as they were, ...". Its rows which tell the line follow this text.
- **Correction for delivery 311 (b311-fastinit, 4bf6445d69 and 3b7fd24343):** FASTINIT copies the FILLER items of the first table element with their marks of undefined bytes and of bytes not known, also those of ACCEPT ... FROM ENVIRONMENT and of a NULL, in run, compiled and Java (HRLHLHPDF90B): CHK-267 to 277, 17 cases. One rule for every area: WORKING-STORAGE/FILE, LINKAGE USING parameter, GLOBAL, EXTERNAL, BASED (CHK-272 to 275); Java all_uses uses undefined::used (CHK-277), the copy reads rawText and Cobol.copyMarks copies both kinds of marks (CHK-276). If the first FILLER is undefined all are and the use is told as at 2.3 (with HOSTFD it stops at that use, UFI041); if the first has a value, later elements get it and nothing is told. Guide other-results.md, translation/java.md, both en, zh, ja, and design/checks-of-operations.md corrected. Rows 267, 268, 270, 271 and 272 to 275 say java no and defect because their ACCEPT programs are not in Java (the rest go in Java); 269, 276, 277 are ok. Controls: controls.log (10 cases and both initialize suites red on 12c03f7067; only the four ACCEPT cases stopped run/compiled at INITIALIZE, the rule-file and HOSTFD cases were red in Java alone); controls-return.log on 4bf6445d69: CHK-272..275 run/compiled FILLER is used, 276 Java G1 not known, 277 Java FILLER shorter. Logs tests.log, precheck.log, matrix location lines.
- **Affected (correction):** Micro Focus 3.0 on with FASTINIT which INITIALIZE a table with a FILLER after ACCEPT ... FROM ENVIRONMENT stopped at the INITIALIZE with "FILLER is used, but ACCEPT ... FROM ENVIRONMENT left it undefined" (also for a LINKAGE USING parameter, GLOBAL, EXTERNAL or BASED table); now they go on, and with HOSTFD they stop at the use of the group naming it (UFI041). Java no longer refuses a shorter record with INITIALIZE REPLACING DATA-POINTER, and no longer stops at a copy whose source is not known from a NULL. docs/using/other-results.md (en, zh, ja), "Undefined bytes after SORT, CANCEL, INITIALIZE and other statements" (the HOSTFD stop is named) and "FILLER which INITIALIZE leaves", and docs/translation/java.md (en, zh, ja) say so.
- **Open:** ACCEPT at a position shows undefined bytes; GLOBAL and OCCURS DEPENDING ON in a CALL (T1184).
