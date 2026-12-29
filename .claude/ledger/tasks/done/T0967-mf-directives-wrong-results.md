---
id: T0967
title: Micro Focus directives - wrong results without a message: RETURN-CODE by reference, INIT-BY-TYPE, CASE, KEYCHECK
short: MF 指令：悄悄出错的结果
state: merged
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-t0896-audit-mf-directives
branch: t0967-mf-directives-results
depends: [T0896]
claims: [RETURN-CODE, DEFAULTBYTE, CALL names, KEYCHECK in interp, java, native]
progress: 100
batch: 293
---

## Brief

1. RETURN-CODE passed BY REFERENCE has the wrong byte order (HRCDRHCDIR5S, GUID-A34A0AD2): S9(9) COMP of the callee sees 16777216 for 1. 2. INIT-BY-TYPE does nothing with DEFAULTBYTE"0", CHARSET"EBCDIC", MS (GUID-FC6FFD2F). 3. CALL "s" finds S on platform unix though CASE is the default (HRCDRHCDIR1R); calls-128 pins the wrong behaviour. 4. KEYCHECK: OPEN with fewer or more alternate keys gives 00 for 39 (HRCDRHCDIR3Z). 5. STICKY-LINKAGE"1" loses the parameter at an ENTRY without USING. 6. BOUND checks each subscript, not the composite one only. run, compiled, Java. Details with page, expected and place: section Defects of tasks/T0896-audit-mf-directives.md; the rows are in design/cases/mf-directives.tsv of that branch and go from defect to ok.

## Log
- 06:46 on 3140a204a plus this code, not committed: directive_cases, 354 programs in three ways, 2 differed: MDR-328 (the row, its DISPLAY; corrected since, not run again) and MDR-131 in Java. Right in the ways of their rows: 090, 113, 114, 116, 223, 326, 329; 131 in run and compiled.
- 06:50 the machine ended before the tests of cobaltite-interp ran. Not run: interp, java, llvm, compile, call_cases, the new test the_guide_on_results_..., docs tests, clippy, precheck.

- 09:02 the points of the review, by writing only (nothing compiled, no test run): 1 `keep_links_to_copies` in cobaltite-ir programs.rs, used by java lib.rs and llvm emit.rs: a program is refused only where a copy can reach it (its own CALL, a program in between which passes it on, a CALL whose name is in an item); told in directive-results.md, options.md, option-effects.md (en, zh, ja). 2 tests of both refusals for "1": compile.rs (t0216 cases), java micro_focus.rs, interp mf_run_time_directives.rs, rows MDR-445 to 448. 3 a table of tables cannot be an SQL host array: refused before the run ("O needs 2 subscripts, not 1"; ":R, as it has groups in it, or a table in a table", seen with the binary of main), so `last` never meets `composite_limit`; test `a_table_of_tables_is_no_host_table` (run, compile, java).
- 09:02 patch ~/.cobaltite/patches/batch294/t0967.patch, whole tree on 3140a204a; it holds t0896-review2.patch too (do not apply both).

State of each defect (the code is in the worktree, uncommitted; the stash ed6eb4bcc is an older part of it, not needed):
| Defect | State |
| --- | --- |
| 1 RETURN-CODE by reference | done; `return_code` in rules.rs of cobaltite-ir, `is_register_code` |
| 2 INIT-BY-TYPE with X"00" | done; `cleared` in lower.rs, the SQLCA in sql.rs |
| 5 STICKY-LINKAGE"1", ENTRY | done; `keeps_links_at_entries`; a link kept to a copy BY CONTENT is refused |
| 6 BOUND | done in run and compiled (`composite_limit`, `cbl_subscript`); Java has arrays and checks each: MDR-131 stays a defect in Java |
| 17 index in Java | done; data.rs |
| 18 NOIOCONV in Java | right on batch 292 already (MDR-223), no code of mine |
| 3 CASE | not begun, see Needs a decision |
| 4 and 25 KEYCHECK, NOKEYCHECK | not begun, see Needs a decision |

Needs a decision:
- KEYCHECK (MDR-220, 330, 353, 354): an indexed file is a plain sequential file with no keys in it. To give 39 the file has to keep them, a header before the records as ORDERS has now. Then files written from now on cannot be read as plain sequential ones; a file without a header has unknown keys and is taken as today. The other way is a second file beside it. Both change what users find on disk, in run, compiled and Java.
- CASE (MDR-095): HRCDRHCDIR1R (2.1 on) has CASE as the default on UNIX, cyadir of Server Express 4.0 SP2 has NOCASE everywhere, and HRCDRHCDIR3F says that names of programs without quotes are in upper case. With CASE as the default FOLD-CALL-NAME would be refused on UNIX (UDI005), and calls-128 changes: CALL "s" no longer finds S.
- 2026-12-29 12:48 PM: closed, in main with f47693b34. Left: CASE as the default on UNIX: T0997; KEYCHECK done by T0695.

## Time

- 2026-12-29 06:17 → 06:20, 06:43 → 06:53 runtime-engineer
- 2026-12-29 06:58 → 07:06: time of the rows of T0896, in that file
- 2026-12-29 08:55 → 09:02 runtime-engineer (points of review 1)

## Result

## Notes for others
- 2026-12-29 09:02 runtime-engineer, for a41397d589ed4ec25 (koopa-rs-join-directives-294): take t0967.patch, which holds T0896's second round. New rows MDR-445 to 448. Still for the join: a place with T0968's `reach` has to skip `composite_limit` (NOBOUND, run and compiled); the check of RDW per subscript speaks against the composite rule; rows for a table of tables with NOBOUND and with RDW.
- To run: directive_cases (with the_guide_on_results_...), design_cases, manual_pages, docs_contents, compile, call_cases, cobaltite-interp, cobaltite-java, cobaltite-llvm, clippy, precheck.

## Notes for others (pm, 2026-12-29)
Taken in too: defects 17 (INIT-BY-TYPE, MDR-113, 114) and 18 (NOIOCONV with WRITE FROM a number, MDR-223) of T0896. 16 (OLDNEXTSENTENCE in Java) is corrected by T0927.

## Decisions (pm, 2026-12-29 06:51)

- 3 (CASE on UNIX) is T0997: researched first, needs the platform like P64.
- 4 and 25 (KEYCHECK, NOKEYCHECK) go to T0695, which decides the format of our indexed files; the rows stay `defect` until then.
- T0967 ends with 1, 2, 5, 6, 17. It waits for a machine: directive_cases, interp, java, llvm, compile, call_cases, guide test, precheck.

## Review 1

Return by reading; points under **T0967** and Conflicts in `tasks/T0968-mf-directives-valid-refused.md`, last review.
