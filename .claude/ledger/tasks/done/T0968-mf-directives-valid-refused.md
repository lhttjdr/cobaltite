---
id: T0968
title: Micro Focus directives - valid code refused, and three wrong messages
short: MF 指令：有效代码被拒绝
state: merged
priority: high
size: S
estimate_h: 4
owner: grammar-engineer
worktree: ../koopa-rs-t0968-mf-directives-refused
branch: t0968-mf-directives-refused
depends: [T0896]
claims: [directives in crates/cobaltite-grammars, cobaltite-rules]
progress: 100
batch: 294
---

## Brief

Six entries, three of them examples of the pages: CONSTANT EXP_DATE (2024), $set fdclear between two SELECTs, rdw-table (0); and 3 defects of messages. Details with page, expected and place: section Defects of tasks/T0896-audit-mf-directives.md; the rows are in design/cases/mf-directives.tsv of that branch and go from defect to ok.

## Log
- 2026-12-29 06:20 grammar-engineer: started, without a machine. Mine: defects 7 to 15 of T0896 (groups B and C); T0967 has group A, 17 and 18.
- 2026-12-29 06:43 runtime-engineer (T0896): the rows are corrected in 3140a204a (branch t0896-audit-mf-directives); yours besides 7 to 15: defects 20 to 24 and 26 of T0896 (MDR-168 to 170, 065 to 072, 272, 274, 028, 076, 287, 342, 337, 338).
- 06:47 written, never compiled or tested, uncommitted in the worktree (moved forward to 3140a204a, the rows after review 1; copy of the state before that: git stash 04d48d72cf62759e02456a84272d2234d1e3bb92, to drop after the commit).
  - Done in the code: defects 7 to 15, 20 (OPEN EXTEND with NOOPTIONAL-FILE gives 35), 24 (BOUNDOPT: only the last digits count), 26 (COMP-6"1" is COMP, HRLHLHDRMF01U909 of ED 2.1; refused where null bytes fill it, as the side is not told).
  - Not started: 21 (UAR001), 22 (UDI033), 23 (NATIVE"EBCDIC" alone, ODOOSVS = UDI014, IDENTIFIERLEN"30"). 21, 22 and ODOOSVS reopen registered points; NATIVE"EBCDIC" and IDENTIFIERLEN"30" are ordinary work not begun.
  - MDR-169 now has RM DISPLAY"CONSOLE": with RM alone DISPLAY needs a screen.
  - Next, with a machine: check --tests of the workspace; COBALTITE_WRITE_OPTIONS_DUMP=1 for tests/options_dump/hashes.tsv (new fields and the COMP-6 and missing-for-update rules) and read its diff; rules, parser, semantics, interp, java, native; cli directive_cases, file_cases, guide_directives, design_cases; manual_pages, docs_contents; golden full (Directives.kg); NIST sample; syntax_diagram_overview; precheck; commit.
- 06:48 coordinator: defects 21 to 23 are T0993, defect 19 is T0994; the side of the null bytes of COMP-6"1" is searched on the web too. Waits for a machine.
- 06:59 grammar-engineer: COMP-6"1" with the bytes of compatibility-guide-32 written (untested, uncommitted): up to 10 digits the number fills the bytes of RM/COBOL; from 11 digits a null byte before the item (`null_byte_before`, layout and start values). MDR-433 now a result, new MDR-443 (null byte) and 444. Refused, as the page does not have them: 11 digits or more with OCCURS or as the record of a file, and more than 18 digits. The evidence section is the one of 9e6393163; mine is taken out.
- 2026-12-29 09:22 grammar-engineer: the three points of review 1 are written, never compiled or tested; ~/.cobaltite/patches/batch294/t0968.patch (all of the task, on 3140a204a).
  - 1: a redefinition of the item alone has no null byte; one of another kind of item, and a group which starts with such an item and redefines one alone, are refused (MDR-460 to 462, model test).
  - 2: all 119 pages gone through; 30 directives count from their `$SET` on (`COUNTS_BY_PLACE`, MDR-465 to 504). Still refused within a program, for a task: CASE, FLAG, FLAGAS, SAA, OOCTRL; SWITCH-TYPE and REMAINDER behind the first statement; RETRYLOCK mixed for one file (MDR-487, 490 to 494, 496, 502, `defect`). P64: `refused`.
  - 3: MDR-463 (file record), 464 (19 digits), 497 and 498 (IDXFORMAT at SORT and MERGE).
  - 4: LOCAL-STORAGE has the byte (it is reset from the start values); records of files and EXTERNAL have not, told in the docs.
- 2026-12-29 09:30 grammar-engineer: joined tree with T0896, T0967, T0968, T0993 written, never compiled: worktree koopa-rs-join-directives-294 (uncommitted, on 6392beb6e), patches and commands in ~/.cobaltite/patches/batch294/join-directives/ (tests.txt).
  - By meaning: a place with a `Reach` is not under `composite_limit`; with RDW and several subscripts only all together are checked (`BeyondTable::RecordWordOfSeveral`); MDR-449 (NOBOUND), 450 and 451 (RDW) with a table of tables.
  - `Program::old_next_sentences` of batch 293 is replaced by `settings_at`; MDR-080 and 473 are `ok` in Java too.

- 2026-12-29 10:20 grammar-engineer: joined tree of T0896, T0967, T0968, T0993 (table) on the tables tree with T1049, whose subscript design stays. The run found defects of T0968's code: RETRYLOCK by place never saw a READ (the search left the PROCEDURE DIVISION out), SWITCH-TYPE"2" within a program kept the switches of each program. Corrected. Java takes the last digits of BOUNDOPT (MDR-342, TABLE-419, 441). Java `no` now: MDR-443, 504, 506 (new, ZEROS and a group of varying length).
- 2026-12-29 10:50 grammar-engineer: merge of T1049, T0896, T0967, T0968, T0993 with batch294 (01b71fc74) and the tables tree (e328ef310): `cargo check --workspace --tests` clean at 10:48; the case suites run. 11:00 holds if they are green. TABLE-436 and `dialect_questions` are corrected (three rules: types.composite-subscripts, types.initialize-phrases, types.sort-by-ebcdic-alphabet).
- 2026-12-29 10:53 grammar-engineer: STATE of the merge: compiles, no warnings; red: NUM-362 (B-OR in a subscript is read as a name: stays refused) and call_cases (being looked at); directive, file, graph and table cases still run; not committed yet.
- 2026-12-29 10:58 grammar-engineer: STATE: with batch294 134c70be9 it does not compile yet (cobaltite-rules tests/probe.rs); the state before (01b71fc74 and tables e328ef310) compiled. Red there and corrected, not run again: NUM-362, nine RETURN-CODE cases of call_cases, every_row_has_its_program; open: graph_cases cases_of_the_table, table_cases. Green: directive_cases. 881366b63 and cc1a57c89 are taken in now.
- 2026-12-29 11:04 grammar-engineer: STATE: the merge with batch294 cc1a57c89 and tables 881366b63 compiles, no warnings; the six case suites and rules, graph, ir, semantics, runtime run now.
- 2026-12-29 11:08 grammar-engineer: STATE: merge commit 8b499bf2e (branch join-directives-294; parents cc1a57c89, 168a62865, 881366b63) compiles, no warnings; its case suites still run.
- 2026-12-29 11:14 grammar-engineer: on 8b499bf2e: rules, graph, ir, semantics, runtime: 50 test binaries ok, 0 failed when stopped (not all had run); graph_cases 8/8; directive_cases 5 of 416 rows differ (Java does them now), arithmetic_cases NUM-343, call_cases calls-589 and 591, table_cases 8 of 453; file_cases not finished. 8815b9a87 corrects all but calls-589, 591, table-051, 347 (STRING INTO a group, which T1056 refuses by HRLHLHPDFC07); it was not compiled or run.
- Still refused within a program: CASE, FLAG, FLAGAS, SAA, OOCTRL; SWITCH-TYPE and REMAINDER behind the first statement; RETRYLOCK mixed for one file; P64.
- 2026-12-29 12:48 PM: closed, in main with dd791fb64. Left: CASE, FLAG, FLAGAS, SAA, OOCTRL within a program, SWITCH-TYPE and REMAINDER behind a statement, RETRYLOCK mixed (MDR-487, 490 to 494, 496, 502) (now in found.md).

## Time
- 2026-12-29 06:19 → 06:47 grammar-engineer (writing, 28 min, no machine)
- 2026-12-29 06:55 → 06:58 grammar-engineer (writing, 3 min, no machine)
- 2026-12-29 08:56 → 09:30 grammar-engineer (review 1 and the joined tree, 34 min, no machine)
- 2026-12-29 09:52 → 11:14 grammar-engineer (joined tree, i-0171194f330866786)

## Result

## Notes for others
- 2026-12-29 09:02 runtime-engineer (T0967), for a41397d589ed4ec25: the points of T0967 are done, patch ~/.cobaltite/patches/batch294/t0967.patch (holds t0896-review2 too); what is left for the join is under Notes in the T0967 file.
- 2026-12-29 07:06 runtime-engineer (T0896), for a41397d589ed4ec25: rows changed: MDR-169 has `rm display"console"`, 250 `nobound noboundopt`; 146, 147, 149, 314 are now `defect` (no task yet); 282 to 284 `ok` with `dbcs"3"` and `--- encoding shift_jis`; every `stops` needs `--- told`, `told-java` where Java has its own words. Not committed yet.
- 2026-12-29 06:48 pm: blocked: written, waits for a machine (golden full). 21 to 23 are T0993, defect 19 is T0994.
- 2026-12-29 06:55 pm: COMP-6"1": null bytes on the left (compatibility-guide-32 and -37 of HP MPE/iX 5.0; docs/evidence/micro-focus.md in 9e6393163, branch t0993-mf-points). The refusal of PIC 9(7) becomes a result.

## Review 1 (RETURN)

**T0968: RETURN. T0967: RETURN.** By reading; "old binary" = main's build, run by me. Nothing of either branch has been compiled or run.

**T0968**
1. Must-fix, wrong result without a message: cobaltite-semantics/src/layout.rs:433 (and :338) adds the null byte of COMP-6"1" to redefinitions too. `05 B PIC 9(11) COMP-6. 05 C REDEFINES B PIC 9(11) COMP-6.` puts B at 1 and C at 2, so C reads shifted bytes and the group grows. compatibility-guide-32: the redefinition of the item alone starts at the item. Correct or refuse it, also for `C` as a group which starts with such an item; row and test (MDR-443 has only `PIC X(5)`).
2. Must-fix, valid code still refused: `$SET RDW` within a program ("not before the first program", old binary; the branch does not change it). HRCDRHCDIR95 has "$SET: 任意". The same for RESTRICT-GOTO, DECLARE and NOBWZSTAR. No row has them, while design/mf-directives.md says only directives behind their page's place are refused. Do them, or give them `defect` rows and a task. My sweep of the 119 "任意" pages of VC 11.0 stopped at CASE, so go through the rest.
3. Must-fix, refusal without a test at its place: COMP-6"1" of 11 digits or more as the record of a file (layout.rs:180). More than 18 digits is only tested as layout `?`, not by its message in a run. IDXFORMAT at SORT/MERGE (sorting.rs:47, 58): I saw no test of the new SELECT/statement mismatch there.
4. Minor: the null byte is set at the start only in the program's own storage, not in file records, EXTERNAL or LOCAL-STORAGE; say so or refuse. MDR-217, 250, 342, 439 are `ok` with Java `no` (told in the guide).
5. No fault found: MFSYNC, COMP-6"2"/"3", BOUNDOPT digits, FDCLEAR, CONSTANT, EXTEND 35, compatibility README in 3 languages. Not checked: BOUND, MFSYNC and COMP-6"1" by release/LEVEL; zh/ja of the guide line by line.

**T0967**
1. Must-fix: java/src/lib.rs:563 and llvm/src/emit.rs:577 refuse the whole run for STICKY-LINKAGE"1" + parameters + ENTRY as soon as any program passes any copy. MAIN calls SUB and ENT, then `CALL "PRT" USING "hello"`: the old binary runs and compiles it correctly (a/ent/hello) and translates it to Java. Look only at copies passed to that program; otherwise tell it in directive-results.md (3 languages), which does not name it.
2. Must-fix: no test reaches these two refusals for "1" (compile.rs:1803 has only "2").
3. Doubt: with `last` given, compiled code checks each subscript singly; try a table of tables as an SQL host array in run and compiled. MDR-131 stays a defect in Java (told).
4. CASE (T0997) and KEYCHECK have no code here, so nothing contradicts T0695. At that merge these go out of date: MDR-220, 221, 330, 353, 354, FILES-040 to 042, 284, 285, design/mf-directives.md:63, design/files.md:66, options.md:263-266, compatibility/README.md:146, Java's NO_KEY_CHECK.

**Conflicts** (trial merge of the uncommitted files): directive_cases.rs 1, directive_cases.txt 2, interp lib.rs 1, llvm emit.rs 2, native lib.rs 2, runtime statements.rs 1, mf-directives.tsv 6, mf-directives.md 1; docs and Java merge clean. By meaning: T0967's `composite_limit` ignores NOBOUND, so a place with T0968's `reach` must skip it in run and compiled; RDW's per-subscript upper check contradicts the composite rule. Add a row for a table of tables with NOBOUND and with RDW.

**cases.md**: "bytes added before an item: also try an item of the same kind that redefines it"; "a directive made valid anywhere: list every page with the same $SET line".
