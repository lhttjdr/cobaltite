---
id: T1393
title: "Micro Focus CASE: find, export, SCP003, SCP004 and the search of the language server still take names of programs in any letters"
short: "Micro Focus：查找、导出、检查和编辑器查程序名时还不分大小写"
state: running
priority: high
size: L
estimate_h: 7
depends: [T1150, T1286]
claims: [crates/cobaltite-graph/, crates/cobaltite-lint/, apps/cobaltite-cli/, apps/cobaltite-lsp/]
actual_min: 7
progress: 10
updated: 2027-01-01 13:33
---

## Brief

- With CASE (the default of Micro Focus on UNIX from level 16) a CALL finds a program only by the letters as written. These five still ignore upper and lower case ("not yet" in docs/using/program-names.md and the compatibility table), so an index names a call which does not exist at run time, and SCP003/SCP004 say nothing where the run ends.
- Done: they ask the same function as run does; the "not yet" goes; tests at both settings.

## Log
- 2027-01-01 13:26 task-investigator: study started; read brief, studies/T1150.md, T1150/T1286 tasks and designs (mf-case-default, mf-names-of-programs, index, names-in-items, mf-file-names-of-programs), rows IDX-040, GRF-145, FML-061, tests contained_calls/lsp server/lint scope.
- 2027-01-01 13:30 task-investigator: tried with target/debug/cobaltite of 2026-12-31 21:52 (main 288f72a7ee, before T1150/T1286; index/lint/LSP/graph code unchanged by them): run and check follow CASE; export/find merge CALL "sub" and CALL "SUB" (calls.csv both callee SUB found prog.cbl; call-graph MAIN,SUB,2; find callers sub/SUB/sUb alike); lint SCP003/SCP004 silent on wrong-letter calls; analyze ids program:SUB and program:SUB~2, --program uppercases (two files: "in more than one unit"). LSP and GUI read only (no binary built).
- 2027-01-01 13:33 task-investigator: studies/T1393.md written (92 lines, 8 sections): the one rule is letters::found (semantics letters.rs:63), used by check, data flow and graph; index keeps uppercase names only (api types.rs:855,877; backend index.rs:52,132), readers project.rs, LSP analysis/projects, GUI project.ts and workspace.rs called_from compare any case; lint scope.rs:155-158 asks Call::to. 12 assumptions, 6 decisions (D-A..D-F), 4 slices 10.5-15 h (estimate 3 h too small); free row ranges IDX 058-, GRF 175-, FML 151-. Gate submitted for feasibility-checker; progress 10: study done (1 of 4 loops).

- 2027-01-01 13:55 pm: decisions on studies/T1393.md: D-A (a) the five places + index fields belong to this family, sliced: T1393 slice 1 (index carries the letters, export/find use the rule), T1410 slice 2 (SCP003/SCP004), T1411 slice 3 (LSP goto, after T1393), T1412 slice 4 (desktop definers/callers and called_from, after T1393); D-B (a) find argument: letters count as for a CALL; D-C (a) CSV names keep capitals as today (graph ids stay capitals, T1286); D-D (a) analyze --program and graph ids with two programs differing in letters: T1413 of its own; D-E IDX-057 separate (T1414); D-F file names in the index stay a known limit (CALLS-1591), the guide says so. Claims widened to design/, docs/, cobaltite-api, cobaltite-backend, cobaltite-project, cobaltite-lsp, apps/cobaltite-gui. Rows: IDX 058-, GRF 175-, FML 151-.

## Time
- 2027-01-01 13:26 → 2027-01-01 13:33 task-investigator (7 min)

## Result

## Notes for others
- For the PM: if D-A(a) (desktop and called_from in T1393) the claims need design/, docs/, crates/cobaltite-api/, crates/cobaltite-backend/, crates/cobaltite-project/, apps/cobaltite-gui/; register rows IDX 058-, GRF 175-, FML 151-; selfcheck/T1393-points.md is absent; D-A..D-F in studies/T1393.md section 8; T1402 (MF:VC-9.0) before tests at 9.0.
