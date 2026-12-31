---
id: T1395
title: "Graph: the id of a program changes when a COPY and then an INCLUDE between two programs are missing (program:PROGRAM/PB)"
short: "流程图：两个程序之间的 copybook 缺失时，后一个程序的编号会变"
state: blocked
wait_reason: "改法已验证可行；设计等 T1390 的代码（改同一处语法）"
priority: high
size: M
estimate_h: 6
depends: [T1306, T1390]
claims: [crates/cobaltite-parser/, crates/cobaltite-graph/]
sprint: 2027-01-01
---

## Brief

- Where a COPY and then an INCLUDE are missing between two programs, the parser makes a program PROGRAM of them and nests the next program in it: its id is `program:PROGRAM/PB`, with the books there `program:PB`. The user's indexer keys by program: a missing book looks like one program gone and another new. Found by T1306, older than it.
- Done: the id of a program does not depend on books missing outside of it; incremental runs with the book coming and going give no deletion of PB; rows beside GRI-052 and 053; the guide sentence on this limit goes.

## Log

- 2027-01-01 08:36 feasibility-checker: study PASS, points 1 to 8 of studies/T1395.md "Feasibility" binding. 648 of 648 sources give one id; golden full 0 differ. A2 refuted: with the grammar alone a program behind a missing INCLUDE runs without a word (point 1). `format` moves IDENTIFICATION DIVISION to column 12 behind a COPY, today already (point 6). T1390 first. New estimate 6 h. Open: 73 against 74 result lines of the crate tests, NIST compiled and Java, three_ways.

- 2027-01-01 07:04 runtime-engineer: study in studies/T1395.md, 648 sources tried. Wider than the brief: the CALL to PB is lost too, PB without IDENTIFICATION DIVISION is not there at all and nothing says so, and an INCLUDE in front loses all that follows. M, about 5 h, a change of the grammar.

- 2027-01-01 05:04 runtime-engineer (read only, on t1306 b0271d34d; nothing tried for this task): **the search of T1306 does not answer it.** It decides where an edge `COPIES` starts and which statements are listed; the program PROGRAM and the nesting stay, and with them the id.
  - Where it comes from: `programDefinition` in `crates/cobaltite-grammars/kg/Cobol.kg` (from line 175). COPY statements alone before a heading go into the identification division of the next program (`(copyStatement)+`), so its id stays (GRI-052, ONE). COPY and then INCLUDE match an environment division instead, then a nested `sourceUnit` takes PB (tree of `btw.cbl`: sourceUnit PROGRAM / environmentDivision, sourceUnit PB). `program_ids_sized` in `crates/cobaltite-graph/src/ids.rs` writes the parent before the name.
  - Correcting the id alone is not enough, by reading: PB has a `parent` in the model, which also decides which CALL can name it (`within` of the summary, `is_seen_inside`), the ids of coverage and what it inherits from the program around. The nesting has to go in the grammar or where the model is made (`units` in `crates/cobaltite-semantics/src/build.rs`).
  - Usable from T1306: `Walk::leave_programs` in `crates/cobaltite-graph/src/inclusions.rs` tells a program which has no word of its own but IDENTIFICATION DIVISION. It is in the graph crate; for the model it has to move to semantics.
  - Neighbours for the rows: INCLUDE alone before a heading is not parsed at all (GRI-034), so PB is missing there; COPY before IDENTIFICATION DIVISION and FUNCTION-ID or CLASS-ID gives a vertex PROGRAM beside the function or class, which keeps its id (GRI-054). A vertex PROGRAM which comes and goes with the book is the other half of the brief.
  - Size: a change of the grammar needs golden full, so more than S if it is done there.

## Time

- 2027-01-01 07:00 → 2027-01-01 07:04 runtime-engineer (study)
- 2027-01-01 07:04 → 2027-01-01 08:36 feasibility-checker (much of it waiting for the pool)

## Result

## Notes for others
