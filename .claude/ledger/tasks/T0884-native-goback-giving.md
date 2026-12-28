---
id: T0884
title: Compiled programs - GOBACK GIVING of an item which is not COMP-5; GIVING T(I) with an I the callee changes
short: 编译版 GOBACK GIVING
state: running
priority: high
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0884-given-back
branch: t0884-given-back
depends: [T0866]
commits: [e1bbde574, 1c040884c, 7fcaddab1]
claims: []
size: M
estimate_h: 2
actual_min: 13
progress: 70
updated: 2026-12-29
---

## Brief

Defects 2 and 6 of T0869 (`tasks/T0869-audit-calls.md`, "## Defects": program, output, expected result and page of each).

- Defect 6 is in run and compiled programs; Java is right. T0868 has only the exit status.
- Done for a defect: its rows of design/cases/calls.tsv are `ok` and its programs in apps/cobaltite-cli/tests/call_cases.txt run (`wrong` becomes `yes`), with the neighbour cases added; docs in three languages where they say something of it.
- One commit for each defect.

## Cases

design/cases/calls.tsv; new rows there.

## Time

- 2026-12-29 02:49 → 03:02 grammar-engineer
- 2026-12-29 03:10 → (open) grammar-engineer

## Log

- 2026-12-29 02:52: worktree on the tip of batch291 (7d853ed41). Written, not built, not committed:
  - A of "Review 2" of T0866: `%only(MF GC) hexadecimal` at the three places, H"07" in the GC lists of the three tests.
  - Defect 2 and B: a compiled program moves what came back by the description of what was given (`moves_area_from` in emit.rs), so characters, edited items, parts and pointers do what run does; `refuse_characters_given` is gone. Program `compile/giving-moved-mf.cbl`, test `characters_given_back_to_return_code_need_a_number_hrlhlhpdf804`, rows GIV036 to GIV038, GIV049 to GIV051, execution.md in three languages.
  - The rows 089, 170, 171, 176 of calls.tsv are only in the branch of T0885: their `defect` becomes `ok` once that branch is merged.
- Defect 6: the Micro Focus pages in English tell when a subscript is evaluated for MOVE, READ INTO, RETURN INTO, SET, STRING, UNSTRING, INSPECT and PERFORM, none for GIVING of CALL. The Japanese pages (2.1 to 11.0, Server Express 2.2) say the same and nothing for CALL. ISO has a general rule: "Unless otherwise specified, item identification is done for an identifier as the first step in the evaluation of that identifier and the identifiers within a statement are evaluated in left to right order as the first operation of the execution of that statement" (FCD 2001, 14.7.3; CD 2009 and FCD 2010, 14.6.4), which gives `1 7 3`, as Java. Micro Focus does not repeat it. ANSI X3.23-1985 has it too (4.3.8, Uniqueness of Reference): "Unless otherwise specified by the rules for a statement, any subscripting and reference modification are evaluated only once as the first operation of the execution of that statement." So a standard does settle it, `1 7 3`, and run and compiled programs are wrong; the brief says `unsettled` because no page was known. Asked the PM: correct run and compiled programs instead of a registered point? It comes after T0868, as both add a point to the same registry files.
- 2026-12-29 03:02: decision of the PM: run and compiled programs are corrected to `1 7 3`, no registered point. Written, not built, not committed (waits for a machine):
  - `cobaltite_ir::finds_returning_first`: before the program runs for Micro Focus and IBM (Enterprise COBOL 6.4 LR p. 67 has the rule in its own words), when it has come back for GnuCOBOL (cobc 3.2.0 measured: `1 2 7`), so GC stays as it is. The length of a group with OCCURS DEPENDING ON is found as before.
  - run, compiled programs, and Java too, which was right for an argument but by reading would take the new I of a GLOBAL or EXTERNAL item. A program which only the description of the input has: run follows the rule now, compiled programs did by reading.
  - Tests: giving-subscript-mf, returning-subscript-ibm, returning-subscript-gc, described-returning-subscript-mf (compile), `subscript_of_the_item_after_returning_ansi_1985_iv_18` (Java); rows GIV052 to GIV058; execution.md in en, zh, ja; evidence `subscript-of-returning`.
  - Reference modification after RETURNING is refused on main ("a part of T cannot be after RETURNING"), though no page read forbids it: row GIV058, not changed.
  - By reading: with GC a described program in a compiled program takes the element before, run afterwards. Not changed.
  - Trees for the three commits in order A, B with defect 2, defect 6: ['A=3f1a4c7b91a940c65d7120d429131d11923e0b7a', 'B=cfafb8ddc6a9ef3ab3eadd92d6ad9b0d5fb72af0', 'C=c162133d982e6e869404d6daa3b4cafbdebbfce6'].
- 2026-12-29 03:11: machine i-0cd464944c086fd77; base is 0f9732ca3 (batch 291). A alone in the worktree, tests and golden full run. B and defect 6 are kept in refs/wip/t0884.
- 2026-12-29 03:33: A committed as e1bbde574 (parser, grammars, kg, semantics, interp without failures; golden full 510/510 and 459/459, 0 differ). B with defect 2 committed as 1c040884c (cli compile 35/35, llvm lib, manual_pages, docs_contents, dialect_questions). Defect 6 in the worktree, tests follow after the precheck of T0868. Then the merge of T0868, which has T0889 and the new form of the table.
- 2026-12-29 05:12: defect 6 committed as 7fcaddab1. The merge of batch292 (bb4408590) is resolved and staged in the worktree, **not committed, not built, not tested**. New in it: docs/using/returning.md (en, zh, ja) with the two changed results, and tests which run its examples (compile.rs, java micro_focus.rs). Waits for a machine until about 06:15, on the word of the coordinator. Then: workspace check, ir, interp, llvm, rules, semantics, java, cli compile, call_cases, json, unit_test, check_for, parser dialects; commit; precheck.
- 2026-12-29 06:14: merge lifted from bb4408590 to main (which has batch 292); GIV-071 new (subscript out of range before the CALL). Tests of the merged tree run on i-02ce7c4a7bf3fb690.

## Result

## Changed by the review of T0869

Defect 6 (calls-161) has no page: `unsettled`, run is not changed to match Java; search and register the point for the three ways. 090, 172, 177 are in doubt (review B).

## From the review of T0866

Also a part of an item, a pointer and ADDRESS OF given back to a CALL without GIVING: compiled programs refuse them until this task, see point 1 of "Review 1" in the T0866 file.

## Also here

From T0882 (case table of calls): calls-355 to calls-357, compiled programs give a wrong RETURN-CODE from numbers with decimals or with two descriptions.

## Notes for others

- pm 2026-12-29: from T0882: CALLS-371 and 374 to 376 are wrong compiled: set them to yes / ok when they pass, fill in CALLS-377 compiled. If not, docs/dialects/compatibility/execution.md:88 (three languages) must say so.
