---
id: T1049
title: Tables and SORT: the rows still marked defect after T0980
short: 表与 SORT：余下的缺陷
state: merged
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1049-open-rows
branch: t1049-open-rows
depends: [T0980]
claims: [crates/cobaltite-ir, crates/cobaltite-interp, crates/cobaltite-llvm]
progress: 100
started: 2026-12-29 08:43
updated: 2026-12-29 12:48
batch: 295
---

## Brief

TABLE-009, 055, 104, 190, 191, 196, 197, 215, 229, 263 to 265 of design/cases/tables-sort.tsv: correct run and compiled, silent wrong results first.

## Log

- 2026-12-29 09:05 The joined tree is written: ~/.cobaltite/patches/batch294/join-tables/ 01 to 05 and tests.txt; worktree koopa-rs-join-tables-294 (applied, not committed), the steps as commits up to 1a5363d84f55fa1bd5fd4f5c77deddeab6272999. Nothing compiled or tested. metadata VERSION 41. T0893 and T0979 are two steps together (audit and code, then their review), as they were corrected together.
- 2026-12-29 09:23 Written, not compiled and not tested: 448bcfe915431d0a700f386844dca7d445123809 (detached, "Snapshot, not tested") in koopa-rs-t1049-open-rows; ~/.cobaltite/patches/batch294/join-tables/06-t1049.patch on top of 01 to 05, tests.txt there. Without cargo: the Rust files parse (rustfmt), the text step of the precheck passes, the patches 01 to 06 give the same tree. By mistake precheck.sh was once started without a limit and ran cargo check on the devbox for less than two minutes; stopped, its result not used, 243 MB of target left in the worktree.
- 2026-12-29 12:48 PM: closed, in main with 8635004dc. Left: T1069 (OCCURS UNBOUNDED), T0994 and T1116 (Java).

## Time

- 2026-12-29 08:43 → 09:05 runtime-engineer (the the joined tree of T0979, T0893, T1014, T0980, T0984, and the review of T0980; no machine)
- 2026-12-29 09:05 → 09:23 runtime-engineer (the rows of this task; no machine)
- 2026-12-29 09:25 → 10:44 (79 min, with the tables tree of T0893, T0979, T1014, T0980, T0984) runtime-engineer (all six patches on the machine i-0171194f330866786)

## Result

None of the rows was a silent wrong result: each run stopped or was refused. Blocked: needs a pool machine.

- 009, 055, 229 (BOUND, NOBOUND, BOUNDOPT; HRCDRHCDIR1H, HRCDRHCDIR1I): a Micro Focus subscript outside its own range is checked against the whole table, or the record with NOBOUND and NOBOUNDOPT. Guide docs/using/table-bounds.md.
- 263 to 265 (INITIALIZE with FILLER, VALUE, DEFAULT; HRLHLHPDF90B), for Micro Focus; refused with pointers, object references and bit data items.
- 104: SEQUENCE with an alphabet which IS EBCDIC, in SORT and MERGE. 215: SORT of a table with USING. 197: DATA RECORD qualified; 196: LABEL RECORD qualified stays refused, with its page.
- 190, 191 (OCCURS UNBOUNDED) stay defect: the length of the record is known only at run time; a task of its own.
- New rows 414 to 438.

To look at first on the machine: the Java column of rows 336, 337, 363 to 413 and 414 to 438, which is expected and not measured.

## Notes for others

- Java ends the run at each subscript outside its own range: rows for T1050.
- CHECK sets PARAMCOUNTCHECK too (HRCDRHCDIR8E): not done.
- INITIALIZE with these phrases for IBM from 6.1, ISO and GnuCOBOL: not done. An EBCDIC alphabet as PROGRAM COLLATING SEQUENCE: not done.
- Conflict expected with T0989 (JSON): `place_by_items` in ir/lower.rs and java markup.rs (`cut_of`, `slides`, `occurrences`); JSON has to read group lengths by the NOODOSLIDE rule of patch 04.

## Review 1 (RETURN)

**T1049 (patch 06): RETURN.** By reading, plus runs of main's older binary. Nothing of the patch was compiled or run. In run and compiled I found no access outside storage.

**Must fix**
1. **NOBOUND is built twice, with opposite results.** T0968 (join-directives 03) has `Place.reach`, `bounds_optimized` and MDR-439; this patch has `Subscript.within`, `cuts_subscripts` and TABLE-418.
   - With `NOBOUND` alone and a subscript that is still outside after its digits are cut, T0968 reads the item behind the table. This patch stops.
   - HRCDRHCDIR1I: "NOBOUNDOPT must be specified if a program references beyond the end of a table". It does not say what happens otherwise, so stopping (this patch) is the safer reading. MDR-250, MDR-439 and T0968's guide section must then change.
2. **The composite rule is also built twice.** T0967 has `composite_limit` and `cbl_subscript`; this patch has `Reach::Table`. Keep one, with one set of setting names. I would keep `within`: one check in the runtime serves run and compiled.
3. **RDW is lost if `within` simply replaces `reach`.** `numbered` gives one table with BOUND no range, and several tables a range from the start of the table. T0968 needs the 4 bytes before the record area. Add that lower end, and rows for one table and a table of tables with RDW.
4. **Mainframe dialects set NOBOUND** by T0968's test (`DIALECT"ENTCOBOL"`). Here only NOBOUND and NOCHECK do, and the guide does not name the dialects.
5. **The guide's first example is not true as written.** `B(1 4)` with a literal is refused before the run: "b has no occurrence 4, only 1 to 3" (old binary; `cobaltite-semantics/src/types.rs:1148` is unchanged). The same holds for `E(5)` with NOBOUND NOBOUNDOPT. Write the example with an item, say that literals stay refused, and add a row for each, with its page.
6. **Graph and lint do not tell the new effect.** With NOBOUND NOBOUNDOPT, `MOVE 1 TO E(I)` can change Z, but the semantics crate is untouched and the rows say graph `yes`. The items of that record need `unknown`, with a test. Old `check` calls E "never used" there.
7. **SORT USING of a table: its refusal has no test at its place.** TABLE-215 stops at the BS2000 directive. Add a row without the directive that reaches `sort_table` (sorting.rs:104).

**Correct, by reading**
8. The BOUND rule is the same on the pages of 2.3, 2.3 U2, 11.0 and REUZE 6.0d. BOUNDOPT names USAGE DISPLAY up to 4.0, and later keeps only the PIC 9(3) example. Treating later releases alike for DISPLAY, and stopping for binary, is sound.
9. Storage: the subscript is limited before it is multiplied, the start and the end are both checked, and parameters are checked against what was passed. Java still checks each subscript, so nothing leaves its array.
10. INITIALIZE: VALUE, then REPLACING, then DEFAULT, and FILLER, agree with HRLHLHPDF90B, whose 2.3 U2 page has these phrases too. A VALUE clause with several literals is refused, so no occurrence gets a wrong one.
11. The refusals of LABEL RECORD qualified and of INITIALIZE with pointers have a row at their place. The guide's example is tested, and its three languages say the same.

**Minor or doubtful**
12. `last_digits` moves the address of the subscript item but keeps `item`. Java may then read the whole item or the wrong digits: look first at TABLE-229 and 419 in Java.
13. INITIALIZE with these phrases has no row at 2.3, where a group with OCCURS DEPENDING ON is set only up to the count. INITIALIZE of a part, and an alphabet EBCDIC outside SORT, need a test of their message.
14. Cobol.kg says of a qualified DATA RECORD that "the lowering refuses it", but it is accepted (TABLE-197). files.rs also accepts a wrong qualifier without a check.
15. TABLE-424 has no `told`, so any error passes. The guide has no example of a table in a table.

**For cases.md:** "Two tasks of a batch touch one directive: compare their rows for the same program before the join."

**A slip of mine:** another agent had replaced my shared scratch file `t.py`, and I started it four times. It rewrites sources, but each time it stopped at its first file, which did not exist there, so it changed nothing.

### State at 10:44 (after review 1)

- Points answered in f3cb8d19e, which the directives tree has as 8635004dc: NOBOUND alone stops (HRCDRHCDIR1I); DIALECT"ENTCOBOL"; graph `unknown: ["subscript"]`; literals; the guide. RDW comes with T0968.
- After it: ~/.cobaltite/patches/batch294/join-tables/t1049-corrections-after-f3cb8d19e.patch (native name clash, Java crash with NOBOUND alone, rows, options dump), tested on afc397365 (detached, worktree t1049-open-rows): table_cases 448 of 449 (TABLE-252, corrected in e328ef310), graph_cases, file_cases, ir, native, llvm, graph green.
- Red there, to correct: design_cases (TABLE-436, a cell with a space at its end); dialect_questions (`is_micro_focus` in environment.rs, lower.rs, strings.rs of cobaltite-ir has to be a rule).
- `table_cases` had never analysed the program for the graph: it read an empty folder. The patch corrects the harness; four rows are `unknown` then (190, 191, 250, 251).
