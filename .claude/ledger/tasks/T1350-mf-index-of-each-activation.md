---
id: T1350
title: "Micro Focus: the index of a table in LOCAL-STORAGE or LINKAGE is shared by the activations of a recursive program"
short: "Micro Focus、IBM：递归程序中表的索引、PERFORM TIMES 的计数、节函数的结果被各层共用"
state: running
priority: high
size: M
estimate_h: 5
owner: internal-designer
worktree: koopa-rs-t1350
branch:
parent: T1047
depends: []
after: []
claims:
  - crates/cobaltite-ir/src/lower.rs
  - crates/cobaltite-java/src/data.rs
  - crates/cobaltite-interp/src/lib.rs
  - design/control-flow.md
  - design/cases/control-flow.tsv
  - apps/cobaltite-cli/tests/control_cases.rs
  - apps/cobaltite-cli/tests/control_cases.txt
progress: 0
batch: -
kind: code
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

Root 3 of studies/T1047.md (assumption A10): the counter of an index is never in the storage of one activation. Prove it with a program first. Run, compiled and Java.

- **Rows:** MUF-167, its half for programs; new rows in the table of the design.
- **Pages:** HRLHLHPDF40F (ED 7.0 en), tables 1 and 2, NOREENTRANT
- **Left out:** Functions: T1352.
- Ground: main after delivery 308. Guide in three languages.

## Log

- 2027-01-01 11:27 internal-designer: return of design (P11 to P13) answered in f4d7ff5508 on t1350: design/control-flow.md "An index which was not SET in this call" and rows CTL-387 to 393, 415 to 424. An index of each call has no value until the call gives it one; the bytes before SET (0 for IBM, the byte of DEFAULTBYTE for MF) are ours (pages call it undefined: HRLHLHCPRO01U052, HRLHLHPDF306, HRLHLHPDF40F; IBM LR 6.4 p. 74); a use goes on and is told by run.data.undefined-bytes with the words of the index and the remedy, tell_at with the place; a subscript outside the table and SEARCH stop the run; a subscript inside a long table (OLDINDEX 8224) is told; indexes_without_set at compile time, so a program which SETs each index first pays nothing; CTL-392/393 grounds on pp. 74, 203 with ours. Trials in selfcheck/T1350-logs/state-of-an-index.log (51 uses, MF and IBM, run and compiled), instructions.log and same-binary.log (valgrind counts; same binary with and without the look), all raw output of the pool runs from T1350d. Guide: selfcheck/T1350-guide.md. Docs tests green; gate.py proof whole. Submitted for design review.

- 2027-01-01 05:57 task-investigator: study written, studies/T1350.md, for T1350 and T1351 together. Index shared in run, compiled and Java, MF and IBM. Same root (`Program::local` in cobaltite-ir), no task yet: the count of PERFORM TIMES and the held result of a section function, run and compiled. Proposed: take both in (D1), 4 h instead of 3, claims + ir/statements.rs, ir/sections.rs, java/recursion.rs. Programs which keep an index of a LINKAGE table over CALLs change (keep.cbl). No web search in this session.

- 2027-01-01 06:00 pm: decisions on studies/T1350.md: D1 (a) TIMES and the result of a section belong to this task, one list for every hidden place (4 h), so that a place not in the list cannot be made; D3 (a) an index before SET starts as at the first CALL today, nothing told here (T1340 has the marks). Affected programs that never call themselves (keep.cbl) are told in the guide.

- 2027-01-01 07:11 feasibility-checker: study PASS, points 1 to 8 of studies/T1350.md "Feasibility" binding; selfcheck/T1350-points.md. A2 refuted for TIMES (SaveFrame), a section which performs itself in an inner activation is wrong today too. No cost for programs which never call themselves. 5 h.

- 2027-01-01 08:35 internal-designer: design in t1350, 440117dd53, 560418fa59, 407cab191f: design/control-flow.md "What each call of a program or method has of its own", rows CTL-373 to 401. Claims to add for the code: ir (calls, held, prototypes, statements, sections, searching, activations, any_length, objects, functions, cics, dli, screens, pointers, nested, markup, reach, lib), semantics (index_is_of_each_call, is_recursive), runtime/statements.rs, native (lib, programs, args, described, pointers), llvm (emit, inline), java (places, recursion, Cobol.java), graph/again.rs. Guide: selfcheck/T1350-guide.md.

## Time

- 2027-01-01 11:17 → 2027-01-01 11:27 internal-designer, design return P11 to P13 (the design and trials of 08:38 to 10:00, before the provider change, are in T1350d and the worktree)

- 2027-01-01 05:58 → 2027-01-01 07:11 feasibility-checker (T1350, T1351 and T1397 together; about half of it waits for the pool)

- 2027-01-01 04:51 → 2027-01-01 05:57 task-investigator (study, both tasks together: 21 min of work, stopped by the usage limit about 05:05 to 05:50)

- 2027-01-01 07:11 → 2027-01-01 08:35 internal-designer, loop 1 design (together with T1351; more than half of it waits for the pool)

## Result

## Notes for others
