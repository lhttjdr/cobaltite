---
id: T0113
title: "Measure the AI edit loop at real size: is reparsing the bottleneck? (red-green tree decision; includes C6 memory)"
owner: grammar-engineer
state: running
priority: high
size: L
estimate_h: 4
actual_min: 0
progress: 50
started: 2026-12-22 01:42
finished:
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0113-reparse-measure
branch: t0113-reparse-measure
depends: []
claims:
  - tools/ai-loop/**
  - docs/{,zh/,ja/}ai-loop.md: a measurement section
  - docs/{,zh/,ja/}performance.md: a section
  - docs/todo.md: Language server (red-green tree) item
evidence: []
commits: []
updated: 2026-12-22 02:02
---

## Brief

User decision 2026-12-22 (relayed): decide the red-green tree from measurements. Use the drill in tools/ai-loop (docs/ai-loop.md) on Micro Focus and Pro*COBOL programs of real size; simulate frequent edits (small patches to whole-paragraph replacements) on several files, as many agents would. Time each cycle split into: lexing + copybook expansion; parsing, with how much cobaltite_core::kept reuses; the semantic model; CFG/DFD export and the incremental index (changed/removed); check/run/test. Also measure parser memory at real size (absorbs T0005, C6). Done: a table of where the time goes and a recommendation: red-green tree, incremental semantics/export, or nothing; conclusion in todo.md "Language server" (then moved to docs once decided). EC2 needed: ASK THE PM FIRST — the user must approve the start for this task. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 01:42 → (open) grammar-engineer

## Log

- 2026-12-22 00:48 pm: created

- 2026-12-22 01:42 pm: user approved the EC2 measurement; dispatched (agent creates its worktree)

- 2026-12-22 01:42 grammar-engineer: started; worktree created from main 32e6d1643; reading tools/ai-loop, docs/ai-loop.md

- 2026-12-22 01:50 grammar-engineer: wrote crates/cobaltite-backend/examples/loop_phases.rs (outside claims; no running/review task claims crates/cobaltite-backend/examples) and tools/ai-loop/measure.py; progress 30 (tools written; build, measure, docs left)

- 2026-12-22 02:02 grammar-engineer: quick run (sample + 4 x 3k-line corpus, release): per cycle in a process kept up: lex+COPY 35 ms, parse with kept 81 ms (98% units reused) vs cold 300 ms, model 75 ms, graph unit 315 ms. CLI check of one 3k file 1.08 s, of which grammars ~0.31 s built twice with --project (grammars_for(o) in cmd_semantic + Session::default() per thread in reading.rs); 24-file check peak RSS 1.57 GB (grammars per thread). Full run (3k/10k/30k, 16 threads) started; progress 50

## Result

## Notes for others
