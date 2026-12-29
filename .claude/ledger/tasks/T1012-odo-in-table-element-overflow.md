---
id: T1012
title: IBM: a table element with OCCURS DEPENDING ON whose object is in the same element crashes
short: IBM ODO crash in a table element
state: review
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1094-flaky
branch: t1094-flaky
depends: []
claims: [crates/cobaltite-semantics]
progress: 95
batch: 295
---

## Brief

cobaltite run --dialect IBM ends with a stack overflow for a table element that holds C OCCURS 1 TO 3 DEPENDING ON N with N in the same element. Program: /tmp/claude-1000/s/124976812947/scratchpad/t0884r/odo2.cbl (copy in ~/.cobaltite/patches/batch294/t1012). Seen on main before T0884 only. Find what the Language Reference says about the object inside the element, then run it or refuse it with the page; never crash. Try run, compile, java, check and graph.

## Cases

Settled by pages, so refused, no point: the object of DEPENDING ON "cannot be subscripted" and "cannot be variably located" (Enterprise COBOL 6.4 LR, PDF p. 233; 3.4 LR, PDF p. 215); "must have a fixed location" and must not lie in the range of the table (HRLHLHPDF40F, ED 7.0 en, VC 11.0 ja).
The circle in the code: the place of N needs the length of an element of T, that the number of C, which is N.

| Case | Expected |
| --- | --- |
| N and C DEPENDING ON N in an element of T, OCCURS 3 (IBM, GC, MF with ODOSLIDE); T used, G used, N(1) used | refused before the run, at the name after DEPENDING ON |
| the same, N in a group of the element; T itself with DEPENDING ON | the same |
| DEPENDING ON N(1) | the same |
| two tables, each with the number of the other | the same, never a crash |
| no statement uses it, also in the LINKAGE SECTION | runs (known limit of design/tables-and-linkage.md) |
| MF without ODOSLIDE | as now: N needs a subscript; not used: runs |
| N before the table T, in the same group; valid neighbour | runs |
| run, compile, java, check --for run | the same message; check alone and analyze do not crash |

## Log

- 2026-12-29 pm: moved up, now: a crash (class A).

## Time

- 2026-12-29 13:21 → 2026-12-29 13:32 manual-researcher

## Result

Commit b41158447 (branch t1094-flaky, on 986f272ba of T1094). Refused at the name after DEPENDING ON, in run, compile, java and `check --for`: "N cannot have a number of occurrences, as it is in a table whose occurrences differ in length by an OCCURS DEPENDING ON". IBM, GC, and MF with ODOSLIDE. check alone and analyze come to their end.

- Tests: programs.rs `numbers_in_a_table_of_varying_occurrences_hrlhlhpdf40f` (IBM, GC, forms), check_for.rs `a_number_in_the_element_of_its_table_hrlhlhpdf40f` (each command; MF with ODOSLIDE). Rows TLK-014 to 017.
- cobc 3.2: refuses the form by default, takes it with -std=ibm and mf, where the manuals forbid it.
- precheck against 42d812b12: ok (143 s). table_cases 2/2, compile `circular` 1/1, java pointers `circular` 1/1 were run before the last change, which was of tests and texts only.

## Notes for others

- Not refused, as on main: DEPENDING ON N(1) where no circle closes. The IBM page says that no name in the clause can be subscripted, and cobc 3.2 has a syntax error for N(1).
- check alone says nothing of it, as of the other tables of design/tables-and-linkage.md, "Known limits".
