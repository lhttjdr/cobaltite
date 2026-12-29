---
id: T1107
title: MF: data of a class inherited WITH DATA is not found (picx.cbl, STORAGEREQUIREMENTS)
short: INHERITS WITH DATA 找不到数据
state: running
priority: high
size: S
estimate_h: 2
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1107
branch: t1107-class-data
depends: []
claims: []
progress: 30
batch: 295
---

## Brief

The class library source of PCW 1.1: intrnsic.cbl declares STORAGEREQUIREMENTS, picx.cbl inherits from it WITH DATA, yet run says 'STORAGEREQUIREMENTS is not defined' (test class_library_refusals_pcw, line 79 of its expectations). Pages of INHERITS WITH DATA first; then resolve the inherited data (run, compiled, Java, graph) or register what is open. Then the expectations of pcw.

## Log

- 2026-12-29 11:59 Put aside for batch 294 (three_ways). Code, tests, docs and design rows are written and staged in the worktree, not committed, not compiled, not run. Left: the row of `docs/{,zh/,ja/}dialects/compatibility/README.md` on object-oriented COBOL, commit, this file, NUM-362 (grammar: a bitwise operator after `subscript` in `plainSubscript` and `qualifiedSubscript`).
- 2026-12-29 12:15 The README rows are done: all of T1107 is staged in the worktree. NUM-362 is written on top, not staged, for a commit of its own: Cobol.kg, parser test, arithmetic_cases, design, docs. Nothing compiled or run by cargo; the grammar was read with the built program (`--grammars`): the subscripts are one expression, at MF:OC-4.1 and LEVEL-9 still names. Put aside for batch 294 (f8c6d4dc7).

## Time

- 2026-12-29 11:41 → (open) grammar-engineer

## Result

## Notes for others
