---
id: T0884
title: Compiled programs - GOBACK GIVING of an item which is not COMP-5; GIVING T(I) with an I the callee changes
short: 编译版 GOBACK GIVING
state: in-progress
priority: high
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0884-given-back
branch: t0884-given-back
depends: [T0866]
claims: []
size: M
estimate_h: 2
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

Defects 2 and 6 of T0869 (`tasks/T0869-audit-calls.md`, "## Defects": program, output, expected result and page of each).

- Defect 6 is in run and compiled programs; Java is right. T0868 has only the exit status.
- Done for a defect: its rows of design/cases/calls.tsv are `ok` and its programs in apps/cobaltite-cli/tests/call_cases.txt run (`wrong` becomes `yes`), with the neighbour cases added; docs in three languages where they say something of it.
- One commit for each defect.

## Cases

design/cases/calls.tsv; new rows there.

## Log

- 2026-12-29 02:52: worktree on the tip of batch291 (7d853ed41). Written, not built, not committed:
  - A of "Review 2" of T0866: `%only(MF GC) hexadecimal` at the three places, H"07" in the GC lists of the three tests.
  - Defect 2 and B: a compiled program moves what came back by the description of what was given (`moves_area_from` in emit.rs), so characters, edited items, parts and pointers do what run does; `refuse_characters_given` is gone. Program `compile/giving-moved-mf.cbl`, test `characters_given_back_to_return_code_need_a_number_hrlhlhpdf804`, rows GIV036 to GIV038, GIV049 to GIV051, execution.md in three languages.
  - The rows 089, 170, 171, 176 of calls.tsv are only in the branch of T0885: their `defect` becomes `ok` once that branch is merged.
- Defect 6: the Micro Focus pages in English tell when a subscript is evaluated for MOVE, READ INTO, RETURN INTO, SET, STRING, UNSTRING, INSPECT and PERFORM, none for GIVING of CALL. The Japanese pages (2.1 to 11.0, Server Express 2.2) say the same and nothing for CALL. ISO has a general rule: "Unless otherwise specified, item identification is done for an identifier as the first step in the evaluation of that identifier and the identifiers within a statement are evaluated in left to right order as the first operation of the execution of that statement" (FCD 2001, 14.7.3; CD 2009 and FCD 2010, 14.6.4), which gives `1 7 3`, as Java. Micro Focus does not repeat it. ANSI X3.23-1985 has it too (4.3.8, Uniqueness of Reference): "Unless otherwise specified by the rules for a statement, any subscripting and reference modification are evaluated only once as the first operation of the execution of that statement." So a standard does settle it, `1 7 3`, and run and compiled programs are wrong; the brief says `unsettled` because no page was known. Asked the PM: correct run and compiled programs instead of a registered point? It comes after T0868, as both add a point to the same registry files.

## Result

## Changed by the review of T0869

Defect 6 (calls-161) has no page: `unsettled`, run is not changed to match Java; search and register the point for the three ways. 090, 172, 177 are in doubt (review B).

## From the review of T0866

Also a part of an item, a pointer and ADDRESS OF given back to a CALL without GIVING: compiled programs refuse them until this task, see point 1 of "Review 1" in the T0866 file.

## Also here

From T0882 (case table of calls): calls-355 to calls-357, compiled programs give a wrong RETURN-CODE from numbers with decimals or with two descriptions.
