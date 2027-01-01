---
id: T1393
title: "Micro Focus CASE: find, export, SCP003, SCP004 and the search of the language server still take names of programs in any letters"
short: "Micro Focus：查找、导出、检查和编辑器查程序名时还不分大小写"
state: running
priority: high
size: L
estimate_h: 8
depends: [T1150, T1286]
claims:
  - crates/cobaltite-api/src
  - crates/cobaltite-backend/src
  - crates/cobaltite-cli/src
  - crates/cobaltite-semantics/src/letters.rs
  - design/
  - docs/
actual_min: 14
progress: 15
updated: 2027-01-01 13:41
---

## Brief

- With CASE (the default of Micro Focus on UNIX from level 16) a CALL finds a program only by the letters as written. These five still ignore upper and lower case ("not yet" in docs/using/program-names.md and the compatibility table), so an index names a call which does not exist at run time, and SCP003/SCP004 say nothing where the run ends.
- Done: they ask the same function as run does; the "not yet" goes; tests at both settings.

## Log
- 2027-01-01 13:26 task-investigator: study started; read brief, studies/T1150.md, T1150/T1286 tasks and designs (mf-case-default, mf-names-of-programs, index, names-in-items, mf-file-names-of-programs), rows IDX-040, GRF-145, FML-061, tests contained_calls/lsp server/lint scope.
- 2027-01-01 13:30 task-investigator: tried with target/debug/cobaltite of 2026-12-31 21:52 (main 288f72a7ee, before T1150/T1286; index/lint/LSP/graph code unchanged by them): run and check follow CASE; export/find merge CALL "sub" and CALL "SUB" (calls.csv both callee SUB found prog.cbl; call-graph MAIN,SUB,2; find callers sub/SUB/sUb alike); lint SCP003/SCP004 silent on wrong-letter calls; analyze ids program:SUB and program:SUB~2, --program uppercases (two files: "in more than one unit"). LSP and GUI read only (no binary built).
- 2027-01-01 13:33 task-investigator: studies/T1393.md written (92 lines, 8 sections): the one rule is letters::found (semantics letters.rs:63), used by check, data flow and graph; index keeps uppercase names only (api types.rs:855,877; backend index.rs:52,132), readers project.rs, LSP analysis/projects, GUI project.ts and workspace.rs called_from compare any case; lint scope.rs:155-158 asks Call::to. 12 assumptions, 6 decisions (D-A..D-F), 4 slices 10.5-15 h (estimate 3 h too small); free row ranges IDX 058-, GRF 175-, FML 151-. Gate submitted for feasibility-checker; progress 10: study done (1 of 4 loops).

- 2027-01-01 13:41 feasibility-checker: study PASS for slice 1 (T1393), points 1 to 11 binding in studies/T1393.md "Feasibility"; P1 to P12 written in selfcheck/T1393-points.md. Pool down: no compile/suite; trials with devbox binary on /tmp/T1393-feas/trials (case1 export/find/path/index reuse, nocase, foldupper, foldlower, nonmf-gc, nonmf-ibm, analyze). A1-A8, A10 proved (A1: run/Java have their own copies of the rule); A9 refuted in part (project.ts tested via gui_texts.rs + scripts/programs.mjs; called_from also FindSql); A11 refuted on the task file (front-matter claims still old though PM log says widened); A12 open (VC-9.0 no checked entry, T1402 merge-queue). Cache risk none extra: key has executable hash (index_cache.rs:136), so any new binary re-indexes all once; serde(default) keeps old JSON silent. Study §5 corrected: call-graph keeps external edge; find path needs letter-aware edges (unreached project program; which call line); D-B must keep keywords/table/copies letters. Slice 1 6.5-8 h, not 6.
- 2027-01-01 13:55 pm: decisions on studies/T1393.md: D-A (a) the five places + index fields belong to this family, sliced: T1393 slice 1 (index carries the letters, export/find use the rule), T1410 slice 2 (SCP003/SCP004), T1411 slice 3 (LSP goto, after T1393), T1412 slice 4 (desktop definers/callers and called_from, after T1393); D-B (a) find argument: letters count as for a CALL; D-C (a) CSV names keep capitals as today (graph ids stay capitals, T1286); D-D (a) analyze --program and graph ids with two programs differing in letters: T1413 of its own; D-E IDX-057 separate (T1414); D-F file names in the index stay a known limit (CALLS-1591), the guide says so. Claims widened to design/, docs/, cobaltite-api, cobaltite-backend, cobaltite-project, cobaltite-lsp, apps/cobaltite-gui. Rows: IDX 058-, GRF 175-, FML 151-.

- 2027-01-01 13:50 pm: feasibility PASS for slice 1 (binding points 1-11, selfcheck/T1393-points.md P1-P12). Claims set (api, backend, cli, semantics letters.rs if exposed, design, docs). Study corrections taken: call-graph keeps the external edge while calls.csv found empty and external.csv gains a row; find path needs letter-aware edges; D-B keeps keywords/table/operation/copies letters. Estimate 8 h (6.5-8).

## Time
- 2027-01-01 13:47 → (open) internal-designer
- 2027-01-01 13:26 → 2027-01-01 13:33 task-investigator (7 min)
- 2027-01-01 13:34 → 2027-01-01 13:41 feasibility-checker (7 min)

- 2027-01-01 13:47 internal-designer: design of slice 1 started in worktree /home/demo/Workspaces/koopa-rs-t1393 (branch t1393 from main db64183d4e); read study, points P1-P12, code, design and docs.

## Result

## Notes for others
- 2027-01-01 13:41 feasibility-checker for the PM: task front-matter claims are still the old four paths (the 13:55 log says widened); slice 1 needs crates/cobaltite-api, crates/cobaltite-backend, apps/cobaltite-cli, design/, docs/ (and crates/cobaltite-semantics if a helper is exposed); T1410-T1414 claims/depends are still empty; row ranges are in row-ids.md:370-372; selfcheck/T1393-points.md is written (P1-P12); studies/T1393.md Feasibility points 1-11 bind the design; T1402 must merge before MF:VC-9.0 rows.
- For the PM: if D-A(a) (desktop and called_from in T1393) the claims need design/, docs/, crates/cobaltite-api/, crates/cobaltite-backend/, crates/cobaltite-project/, apps/cobaltite-gui/; register rows IDX 058-, GRF 175-, FML 151-; selfcheck/T1393-points.md is absent; D-A..D-F in studies/T1393.md section 8; T1402 (MF:VC-9.0) before tests at 9.0.
