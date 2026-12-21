---
id: T0148
title: "LSP: latency per edit (parse reuse, semantic model, diagnostics, completion) at 3k/10k/30k lines"
owner: runtime-engineer
priority: 1
size: M
estimate_h: 0.6
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0148-lsp-latency
branch: t0148-lsp-latency
depends: [T0113]
claims: [apps/cobaltite-lsp benches/examples (new, measuring only), tools/ai-loop/ LSP measurement script, docs/{,zh/,ja/}performance.md LSP paragraph]
evidence: [T0113 984559b57: in-process reuse 98/239/731 ms vs cold 305/960/2930 ms; model 83/367/1857 ms; docs/ai-loop.md "Is reparsing the bottleneck?"]
commits: []
updated: 2026-12-22
---
## Brief

User asked 2026-12-22: does the LSP need a red-green tree? Measure, do not change behaviour. (1) Does cobaltite-lsp reuse the parse across edits (the `kept` path T0113 measured) or reparse cold, and does it rebuild the semantic model whole? Name the code paths. (2) Drive the server over stdio with a scripted didOpen + N didChange (small edits at start/middle/end) on T0113's generated 3k/10k/30k MF Pro*COBOL programs; time to publishDiagnostics after each edit, and to completion/hover/definition responses; peak memory. (3) Break the time into parse / semantic model / diagnostics / other. Recommendation: what would cut latency most (wire up parse reuse, incremental model, red-green tree, debounce), with numbers. Branch from 984559b57 (has the generator and loop_phases). Results to docs/performance.md (en/zh/ja) and tools/ai-loop/report. No product behaviour change in this task; propose follow-ups.

## Time
- 2026-12-22 03:07 → (open) runtime-engineer

## Log
- 2026-12-22 03:07 runtime-engineer: started; worktree ../koopa-rs-t0148-lsp-latency created from 984559b57
- 2026-12-22 03:12 runtime-engineer: code paths: didChange (apps/cobaltite-lsp/src/lib.rs Server::take) sets analysis=None; after PAUSE 250 ms catch_up → Server::analysis → Analysis::new (analysis.rs) → CobaltiteBackend::parse_again (kept reuse IS wired, KeptParse per path in Worker.kept) → index_parsed (model built whole per new ParseId, Worker::model, + find incl. calls::summarize) → Projects::add (link) → Analysis::check → names (cached model) + diagnose → publish. hover/completion are not implemented (MethodNotFound). Full-text sync (TextDocumentSyncKind::FULL)
- 2026-12-22 03:16 runtime-engineer: wrote apps/cobaltite-lsp/examples/lsp_phases.rs + tools/ai-loop/lsp_latency.py; trial 3k OK (latency ~700 ms = 250 wait + 93 parse + 85 model + ~270 names/index/calls); full run (rounds 5, 3k/10k/30k) started on EC2. progress 45 (steps 1-2 of 4 brief steps underway)

## Result

## Notes for others
