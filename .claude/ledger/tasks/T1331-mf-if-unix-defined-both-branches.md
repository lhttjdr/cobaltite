---
id: T1331
title: Micro Focus: >>IF __unix DEFINED leaves both branches in when no platform is given
short: MF：>>IF __unix DEFINED 两个分支都执行，且不提示
state: ready-to-merge
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1331
branch: t1331
depends: [T1178]
claims: []
progress: 100
batch: 310
sprint: 2027-01-01
---

## Brief

Found by T1178, on main: with MF and no platform given, run executes both branches and check says nothing. platform_condition in crates/cobaltite-semantics/src/build.rs looks only at $ directives. Look at every form (>>IF, >>EVALUATE, ELSE) and every name of the platform; run, compiled, Java, check, graph.

## Log

- 2026-12-31 22:15 task-investigator: study in studies/T1331.md. Both branches run with every form of >>IF and >>EVALUATE that has __unix or __windows; nobody tells it (run, compiled, Java, check, graph). Root: the mark notKnown is read by one function that looks at $ directives only, while every other unclear condition goes through problems(). No page says that >>IF knows these constants; the search with a real browser is still owed (Playwright did not start). Size S, 2 h.
- 2026-12-31 23:18 internal-designer: 6ef24d8eeb: design in design/copy-replace.md (Conditions on the platform), rows MIF-049 to 075, STR-358, program-structure.md; one rule: worked out for both platforms, refused where they differ; the refusal stays in the semantics, the graph gets it. Browser search done with Chrome (headless), recorded in docs/evidence/micro-focus.md. docs tests green.
- 2026-12-31 23:38 internal-designer: 9ecf2d1fe3: round 2, P15: two whole readings of the source in place of one of each condition; rows MIF-076 to 083 new, MIF-068, 075, STR-358 changed; matrix dimension "what is in the branches".
- 2026-12-31 23:40 internal-designer: 5c07a12132: the message says which platform was read (MIF-084); the second reading only where a source asks for the names (MIF-085). To review: this commit.
- 2026-12-31 23:41 internal-designer: 85e90cb71a: round 3, the note in the graph too (MIF-082, 084). Cause of the second return: submitted before the condition of the PM was written in.
- 2026-12-31 23:54 grammar-engineer: batch308 merged (2 conflicts, both unions; not committed until it compiles). Code, 77 programs of MIF-049 to 084, the other tests and the docs written; docs tests green; nothing compiled but cobaltite-cobol. Design step 4 names Session::parse_file_as_check among those which read one platform; it is called by the graph alone, whose rows want both branches. It is Session::checking; corrected in the design.
- 2027-01-01 00:24 grammar-engineer: first run in the pool: all 77 programs right with run, compiled and in Java. Red: 5 faults of my tests (paths, two graph rows with a second unit, a block without its end tells two things, an example of the guide which another test matched by its first line), and STR-364 of T1178, which batch308 changed: check reads debugging lines by the clause now, so the entry is whole and nothing is told. STR-364 is corrected in the join.
- 2027-01-01 00:46 grammar-engineer: second run: 140 binaries green (cobol, grammars, parser, backend, semantics, interp, lsp, cli), STR-364 alone red.
- 2027-01-01 01:23 grammar-engineer: golden full green; results_of_run: 59567 programs of the list, 0 changed. STR-364 taken from delivery 309 (4e794a3a96).
- 2027-01-01 01:39 grammar-engineer: 3598c1be06 committed on the join 0ec1cfb81c; precheck of the commit ok (commit, text, check, clippy, rules, results, tests).
- 2027-01-01 01:50 grammar-engineer: P18: cause removed. A reader gets the text of one platform only if it asks (Platforms::One, AllOrOne), the default is all branches without a fallback, and first_which_parses returns Read, #[must_use]. By this list more places were found than P18 names, which read UNIX alone without a word: layout, flow, uses, rules, the index, the overview, sources of classes, a copybook by itself; and the error of a source which parses on neither platform. All corrected, rows MIF-087 to 089.
- 2027-01-01 02:28 grammar-engineer: d768c77d34 (P18 to P20) and 6b924be391 (P21). On 6b924be391: precheck ok, 141 binaries green, golden full green, results_of_run 0 changed.
- 2027-01-01 02:43 grammar-engineer: P22: a source read for another one is read as that one. Found beside it: the index of the editor and the desktop application read called programs with both branches and showed the same false error. Rows MIF-091 to 093.
- 2027-01-01 03:01 grammar-engineer: d7a2657c00: precheck ok, 151 binaries green, golden full green, results_of_run 0 changed; all on this commit.
- 2027-01-01 03:08 grammar-engineer: 54632e5a7e: P23. The unit which gets the data has the note in the graph too (Retained::lacks); shown by the program asked for, now in MIF-092. precheck ok.

## Time

- 2026-12-31 21:17 → 2026-12-31 22:15 task-investigator (58 min for both tasks together, about 40 of them waiting for the build and a loaded machine)
- 2026-12-31 22:24 → 2026-12-31 23:18 internal-designer (T1323 and T1331 together)
- 2026-12-31 23:24 → 2026-12-31 23:38 internal-designer (T1323 and T1331 together)
- 2026-12-31 23:42 → 2027-01-01 00:45 grammar-engineer (63 min; ended by the usage limit)
- 2027-01-01 01:07 → 2027-01-01 01:42 grammar-engineer (35 min)
- 2027-01-01 01:43 → 2027-01-01 02:29 grammar-engineer (46 min, 25 of them waiting for tests)
- 2027-01-01 02:32 → 2027-01-01 03:02 grammar-engineer (30 min, about 20 of them waiting for tests)
- 2027-01-01 03:03 → 2027-01-01 03:10 grammar-engineer (7 min)

## Result

Commits: 3598c1be06, d768c77d34, 6b924be391, d7a2657c00, 54632e5a7e on 0ec1cfb81c (join of batch308 at e7adb9f6de; T1178 is below) in t1331.

- Two readings of the source from the first directive on which asks for `__unix` or `__windows`, where no platform is given (`conditional_compilation.rs`). What both give is taken; what differs is refused, once and alone, with how to give the platform and which text was read.
- Rows MIF-049 to 072, 074 to 086 and STR-358 have tests: 77 programs, each but MIF-073 with run, compiled, Java, check and lint, those without options in the graph too. MIF-073 stays a defect.
- Changed in the design while coding, to be read again: step 4 (who reads one platform: `Session::checking`, not `parse_file_as_check`; `unknown` has both branches), `end()` (words of the reading whose text goes on), the rows MIF-081 (the graph tells of a second unit made by the two branches) and MIF-083 (a block without its end: check, lint and graph tell the platform beside it), MIF-086 new.
- P18 to P21: a reader gets the text of one platform only if it asks (`Platforms`), and tells it; the table of all readers is in step 4 of the design. MIF-086 to 090.
- P22: a source read for another one (class, called program) is read as that one; MIF-091 to 093.
- STR-364 of T1178 did not hold with batch308 (T1213: check reads debugging lines by the clause). Test and row are those of delivery 309.

Affected: Micro Focus from 9.0 on or without a release, without a platform, with `__unix` or `__windows` in `>>IF`, `>>EVALUATE` or `>>DEFINE`: ran both branches, stop now, or take the branch both platforms take. docs/using/directives.md#conditions-of-if-and-if and other-results.md, with a tested example.

## Notes for others
- 2026-12-31 22:15 pm: D1: without a platform >>IF stops with the remedy of $IF; with a platform set as today (search for >>IF by the browser when it works). The untrue lines strict-mode.md:180 and dialects.rs:786 are corrected here. Code on top of T1178.
