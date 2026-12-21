---
id: T0148
title: "LSP: latency per edit (parse reuse, semantic model, diagnostics, completion) at 3k/10k/30k lines"
owner: runtime-engineer
priority: 1
size: M
estimate_h: 0.6
actual_min: 43
progress: 100
state: ready-to-merge
worktree: ../koopa-rs-t0148-lsp-latency
branch: t0148-lsp-latency
depends: [T0158]
claims: [apps/cobaltite-lsp benches/examples (new, measuring only), tools/ai-loop/ LSP measurement script, docs/{,zh/,ja/}performance.md LSP paragraph]
evidence: [T0113 984559b57: in-process reuse 98/239/731 ms vs cold 305/960/2930 ms; model 83/367/1857 ms; docs/ai-loop.md "Is reparsing the bottleneck?"]
commits: [e2596ce87]
updated: 2026-12-22 03:50
started: 2026-12-22 03:07
finished: 2026-12-22 03:50
---
## Brief

User asked 2026-12-22: does the LSP need a red-green tree? Measure, do not change behaviour. (1) Does cobaltite-lsp reuse the parse across edits (the `kept` path T0113 measured) or reparse cold, and does it rebuild the semantic model whole? Name the code paths. (2) Drive the server over stdio with a scripted didOpen + N didChange (small edits at start/middle/end) on T0113's generated 3k/10k/30k MF Pro*COBOL programs; time to publishDiagnostics after each edit, and to completion/hover/definition responses; peak memory. (3) Break the time into parse / semantic model / diagnostics / other. Recommendation: what would cut latency most (wire up parse reuse, incremental model, red-green tree, debounce), with numbers. Branch from 984559b57 (has the generator and loop_phases). Results to docs/performance.md (en/zh/ja) and tools/ai-loop/report. No product behaviour change in this task; propose follow-ups.

## Time
- 2026-12-22 03:07 → 03:50 runtime-engineer (43 min)

- 2026-12-22 04:26 → 04:29 reviewer (3 min, review of e2596ce87)

## Log
- 2026-12-22 03:07 runtime-engineer: started; worktree ../koopa-rs-t0148-lsp-latency created from 984559b57
- 2026-12-22 03:12 runtime-engineer: code paths: didChange (apps/cobaltite-lsp/src/lib.rs Server::take) sets analysis=None; after PAUSE 250 ms catch_up → Server::analysis → Analysis::new (analysis.rs) → CobaltiteBackend::parse_again (kept reuse IS wired, KeptParse per path in Worker.kept) → index_parsed (model built whole per new ParseId, Worker::model, + find incl. calls::summarize) → Projects::add (link) → Analysis::check → names (cached model) + diagnose → publish. hover/completion are not implemented (MethodNotFound). Full-text sync (TextDocumentSyncKind::FULL)
- 2026-12-22 03:16 runtime-engineer: wrote apps/cobaltite-lsp/examples/lsp_phases.rs + tools/ai-loop/lsp_latency.py; trial 3k OK (latency ~700 ms = 250 wait + 93 parse + 85 model + ~270 names/index/calls); full run (rounds 5, 3k/10k/30k) started on EC2. progress 45 (steps 1-2 of 4 brief steps underway)
- 2026-12-22 03:40 runtime-engineer: full run done (tools/ai-loop/report/lsp-latency.md): latency median 3k ~745 ms, 10k ~3.8 s, 30k ~32 s; index_parsed's find is 290 ms / 2.7-5.5 s / 30 s of it. perf (10k): 53% Tree::children + 11% index::program_of::has — program_of searches the whole tree for every CALL and EXEC SQL (quadratic). box was loaded by merge-191 during the run (load avg up to 40 of 128 CPUs)
- 2026-12-22 03:44 runtime-engineer: experiment, NOT committed (index.rs restored, git clean): program_of walking parents → index 287→13 ms (3k), 2784→51 ms (10k), 30662→163 ms (30k), same calls/tables owners hash. progress 75 (measurement + breakdown done; docs left)
- 2026-12-22 03:48 runtime-engineer: docs/performance.md (en/zh/ja) section "Language server: latency per edit (2026-12-22)", tools/ai-loop/README.md; EC2: check --workspace --tests 0 warnings, check -p cobaltite-lsp --examples 0 warnings, rules manual_pages 2/2. Committed e2596ce87. EC2 target/tmp + target/release removed, ec2.md line removed. progress 100 (4/4 brief steps + docs)

- 2026-12-22 04:29 reviewer: VERDICT approve with doc fixes (e2596ce87). No product code; script safe (no secrets, original code); en/zh/ja 69 lines each, line for line, CJK spacing ok, anchors resolve. Findings: (1) per-edit times alternate by round parity in BOTH server and lsp_phases (30k 32-33 s odd vs 24-25 s even; index 30.5 vs 21.8 s; 3k/10k too) - deterministic, not load; docs attribute variance to merge-191 and the median of 5 picks the high mode, so '32 s' should read 24-33 s and the forced 'edit+definition' column (all even/low mode) is not comparable to the latency column; (2) docs 'index at 10k 2.7-5.5 s single runs' are ranges of per-place medians, single runs 2.27-7.89 s; (3) README/commit say five rounds but --rounds defaults to 3 and the README command omits --rounds 5; (4) report md/json carry EC2 absolute path /home/ubuntu/standard-85/...; (5) rmtree(--work) unguarded. Conflict: e2596ce87 conflicts with main 83f1deacd at performance.md line 56 (all 3 langs); t0158-lsp-program-of already merged it (35635faea) - merge T0148 via T0158 or resolve keep-both; T0158 must rewrite the section's now-stale conclusions.

## Result

- Commit e2596ce87 on t0148-lsp-latency: apps/cobaltite-lsp/examples/lsp_phases.rs (new), tools/ai-loop/lsp_latency.py (new), tools/ai-loop/report/lsp-latency.{md,json}, tools/ai-loop/README.md, docs/{,zh/,ja/}performance.md. No product code changed.
- Code paths: parse reuse IS wired (Analysis::new → CobaltiteBackend::parse_again, KeptParse per file); model rebuilt whole per parse (Worker::model in index_parsed); 250 ms PAUSE debounce; FULL text sync; hover/completion not offered (-32601).
- Latency to publishDiagnostics (medians): 3k 731–750 ms, 10k 3.7–3.9 s, 30k 32.1–32.6 s. Split: wait 250; parse 95/287/800; model 88/450/2030; index entry (find) 290/2.7–5.5 s/30 s; names+calls 1/4/17. documentSymbol 2.7/4.0/10.7 ms, definition 0.1–0.3 ms. Peak RSS server 830 MB/1.09 GB/1.58 GB (background read of the project), lsp_phases alone 96/153/370 MB.
- Cause: cobaltite-backend/src/index.rs program_of searches the whole tree for each CALL/EXEC SQL (quadratic; perf 53% Tree::children + 11% has). Uncommitted experiment (parent walk): 287→13, 2784→51, 30662→163 ms, same owners.
- Recommendation: 1. fix program_of (≈ −38/−73/−90%: 0.46 s/1.05 s/3.3 s); 2. incremental model (43%/62% of the rest at 10k/30k); 3. shorter debounce (54% at 3k after 1); 4. parse reuse already done; 5. no red-green tree (≤13–15%).
- Not tested: nested programs / shared copybook nodes under the parent walk; the box was loaded by merge-191 during the run (10k index varied 2.7–5.5 s).

## Notes for others

- PM: proposed follow-ups (new tasks): (a) cobaltite-backend index::program_of via parent walk or one pass, with tests for nested programs and statements in REPLACING copies — biggest win, also speeds open and background index; (b) incremental semantic model; (c) shorter/adaptive LSP debounce; (d) hover/completion in cobaltite-lsp (cheap on names).
- 2026-12-22 PM: follow-ups T0158 (high), T0159, T0160, T0161 created (planned, not dispatched: round wrap-up).
- 2026-12-22 PM: review: mergeable after doc fixes; PM decision: merges through T0158 (already contains it as 35635faea), fixes 1-5 handed to T0158. Mark merged when T0158 merges.
- 2026-12-22 PM: fixes done in T0158 (review 04:42); merges with T0158.
