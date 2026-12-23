---
id: T0160
title: LSP: shorter or adaptive wait before analysis (PAUSE 250 ms)
owner: runtime-engineer
priority: low
size: S
estimate_h: 0.3
actual_min: 0
progress: 50
state: running
worktree: ../koopa-rs-t0160-lsp-pause
branch: t0160-lsp-pause
depends: [T0148]
claims: [cobaltite-lsp PAUSE]
evidence: [tasks/T0148-lsp-edit-latency.md Result; docs/performance.md "Language server: latency per edit"]
commits: []
updated: 2026-12-23
---

## Brief

After T0158 the 250 ms wait is 54% of latency at 3k. Shorten or make it adaptive; measure.

## Time
- 2026-12-23 13:48 → (open) runtime-engineer

## Log

- 2026-12-22 pm: created from T0148 recommendations
- 2026-12-23 13:49 runtime-engineer: started in ../koopa-rs-t0160-lsp-pause (589a9d66b). Estimate 1 h remaining (measurement before/after on 4 sizes + docs en/zh/ja; 0.3 h too low)
- 2026-12-23 14:05 runtime-engineer: lib.rs: pause_for(cost) = time of the document's last analysis clamped to 50..250 ms (ski-rental break-even: an analysis cannot be stopped, so a premature one costs at most its own time), None → 250; Server::pause = max over documents to analyze, else 250. Unit test wait_after_a_change_follows_the_last_analysis. lsp_latency.py: 1k corpus, typing burst (8 edits, --gap 150 ms: latency of the last, wasted analyses), wait no longer assumed 250. EC2: -p cobaltite-lsp 27/27 (4+1+22), check --workspace --tests 0 warnings. Before/after release measurement running. progress 50 (code+test done; measurement, docs left)

## Result

## Notes for others
- 2026-12-23 13:48 pm: dispatched from main 589a9d66b (parallelism raised; box has 128 vCPU, load ~10).
