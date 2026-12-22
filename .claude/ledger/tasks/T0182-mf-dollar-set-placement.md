---
id: T0182
title: "MF $SET placement: reader accepts `$` after column 7 in fixed format; an indented `$SET` in free format is silently dropped by the parser"
owner: grammar-engineer
priority: high
size: M
estimate_h: 0.8
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0182-dollar-set
branch: t0182-dollar-set
depends: [T0177, T0163]
claims: [crates/cobaltite-cobol/src/sources/program_area.rs ($ indicator), crates/cobaltite-grammars/kg directive lines, docs/{,zh/,ja/}input.md]
evidence: [tasks/T0163-cobsql-refusals-lint.md Result/Notes: HHBUCHCOMP08 "$ must be in column 7" (fixed); free format indented $SET produces no node and is dropped for every $SET; T0163 review 10:13: reader accepts `$` after col 7 (program_area.rs:477-479)]
commits: []
updated: 2026-12-22
---

## Brief

Two defects in how Micro Focus `$SET` lines are read, found in T0163: (1) fixed format: the reader takes `$` after column 7 as a directive line (program_area.rs:477-479) while HHBUCHCOMP08 says `$` must be in column 7 — find what each MF version says (VC, SE, NE; also free/variable rules) and either refuse or follow the manual; (2) free format: an indented `$SET` yields no parse node and is silently dropped — every directive in it is lost (silent wrong result). Fix at the source, both directions tested (col 7/8, free col 1/indented, variable), for all dialects that use `$`. Grammar/reader change: golden full + semantics/interp.

## Time

## Log

## Result

## Notes for others
