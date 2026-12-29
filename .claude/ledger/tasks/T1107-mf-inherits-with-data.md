---
id: T1107
title: MF: data of a class inherited WITH DATA is not found (picx.cbl, STORAGEREQUIREMENTS)
short: INHERITS WITH DATA 找不到数据
state: review
priority: high
size: S
estimate_h: 2
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1107
branch: t1107-class-data
depends: []
claims: []
progress: 95
batch: 295
---

## Brief

The class library source of PCW 1.1: intrnsic.cbl declares STORAGEREQUIREMENTS, picx.cbl inherits from it WITH DATA, yet run says 'STORAGEREQUIREMENTS is not defined' (test class_library_refusals_pcw, line 79 of its expectations). Pages of INHERITS WITH DATA first; then resolve the inherited data (run, compiled, Java, graph) or register what is open. Then the expectations of pcw.

## Log

- 2026-12-29 11:59 Put aside for batch 294 (three_ways). Code, tests, docs and design rows are written and staged in the worktree, not committed, not compiled, not run. Left: the row of `docs/{,zh/,ja/}dialects/compatibility/README.md` on object-oriented COBOL, commit, this file, NUM-362 (grammar: a bitwise operator after `subscript` in `plainSubscript` and `qualifiedSubscript`).
- 2026-12-29 12:15 The README rows are done: all of T1107 is staged in the worktree. NUM-362 is written on top, not staged, for a commit of its own: Cobol.kg, parser test, arithmetic_cases, design, docs. Nothing compiled or run by cargo; the grammar was read with the built program (`--grammars`): the subscripts are one expression, at MF:OC-4.1 and LEVEL-9 still names. Put aside for batch 294 (f8c6d4dc7).
- 2026-12-29 13:07 Both committed on t1107-class-data, base main ee25a9b97: 763e7121b (T1107), 01121666d (NUM-362). `nest.rs` of Java added: an EXTERNAL item which a contained program or a method uses got the item number of the wrong program (CALLS-745; owner by the count of externals, as `Lowerer::owner`). Parser test of NUM-362 parses with the dialect, as the command line does; a parse without any dialect takes the operators and refuses data items named B-OR in a subscript.
- 2026-12-29 13:09 Guide line for CALLS-745 in java-calls.md (en, zh, ja): e4bf82909. Java of main's built program: 33 without a message where run shows 38 (both items PIC 9); with PIC 9(3) it ends with `(1:3) is not within 1 characters`. Docs only, no test run.

## Evidence

- Object-Oriented Programming 11.4, 11.4.1, 11.4.2 (opclap): the PROCEDURE DIVISION of a class initializes its class object. 18.3.1 (opfwin): STORAGEREQUIREMENTS. 17.4, 17.5 (lrooxt). Class library source of Personal COBOL 1.1 (picx.cbl, picx32.cbl, intrnsic.cbl).

## Tests

- check of the workspace and clippy: no warnings. java objects 101; interp markup 68, objects 114, pcw 4; cli arithmetic_cases 5, call_cases 1, compile 56, with_data 21, analyze_sources 14, graph_cases 8; parser diagrams 14, dialects 199; rules design_cases 4, docs_contents 3, manual_pages 3; libs of lint, llvm, native, runtime, semantics: all passed.
- Golden full, all of semantics and interp: passed with this grammar on base 569d9b11d, but for the tests which batch 294 corrected; not run again on main.
- precheck: commit, text, check, clippy, rules ok; tests "FAILED" only as the machine had 6 GB free for five --lib runs, which passed on another machine (13:07).
- Not run: the whole three_ways, NIST.

## Time

- 2026-12-29 11:41 → 13:07 grammar-engineer (with the waits, batch 294 and the reading for T1118 between)

## Result

picx.cbl and picx32.cbl of the class library find STORAGEREQUIREMENTS: the initialization of a class uses the data of its class object, in run, compiled programs, Java and graph. NUM-362: `E(I B-OR 1)` has one subscript.

commits: 763e7121b, 01121666d, e4bf82909

## Notes for others
