---
id: T1049
title: Tables and SORT: the rows still marked defect after T0980
short: 表与 SORT：余下的缺陷
state: blocked
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1049-open-rows
branch: t1049-open-rows
depends: [T0980]
claims: [crates/cobaltite-ir, crates/cobaltite-interp, crates/cobaltite-llvm]
progress: 70
started: 2026-12-29 08:43
updated: 2026-12-29
batch: 294
---

## Brief

TABLE-009, 055, 104, 190, 191, 196, 197, 215, 229, 263 to 265 of design/cases/tables-sort.tsv: correct run and compiled, silent wrong results first.

## Log

- 2026-12-29 09:05 The joined tree is written: ~/.cobaltite/patches/batch294/join-tables/ 01 to 05 and tests.txt; worktree koopa-rs-join-tables-294 (applied, not committed), the steps as commits up to 1a5363d84f55fa1bd5fd4f5c77deddeab6272999. Nothing compiled or tested. metadata VERSION 41. T0893 and T0979 are two steps together (audit and code, then their review), as they were corrected together.
- 2026-12-29 09:23 Written, not compiled and not tested: 448bcfe915431d0a700f386844dca7d445123809 (detached, "Snapshot, not tested") in koopa-rs-t1049-open-rows; ~/.cobaltite/patches/batch294/join-tables/06-t1049.patch on top of 01 to 05, tests.txt there. Without cargo: the Rust files parse (rustfmt), the text step of the precheck passes, the patches 01 to 06 give the same tree. By mistake precheck.sh was once started without a limit and ran cargo check on the devbox for less than two minutes; stopped, its result not used, 243 MB of target left in the worktree.

## Time

- 2026-12-29 08:43 → 09:05 runtime-engineer (the the joined tree of T0979, T0893, T1014, T0980, T0984, and the review of T0980; no machine)
- 2026-12-29 09:05 → 09:23 runtime-engineer (the rows of this task; no machine)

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
