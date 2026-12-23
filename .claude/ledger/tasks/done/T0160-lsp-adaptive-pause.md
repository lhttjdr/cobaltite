---
id: T0160
title: LSP: shorter or adaptive wait before analysis (PAUSE 250 ms)
owner: runtime-engineer
priority: low
size: S
estimate_h: 0.3
actual_min: 27
progress: 100
state: merged
worktree: ../koopa-rs-t0160-lsp-pause
branch: t0160-lsp-pause
depends: [T0148]
claims: [cobaltite-lsp PAUSE]
evidence: [tasks/T0148-lsp-edit-latency.md Result; docs/performance.md "Language server: latency per edit"]
commits: [42ec95323]
updated: 2026-12-23
---

## Brief

After T0158 the 250 ms wait is 54% of latency at 3k. Shorten or make it adaptive; measure.

## Time
- 2026-12-23 13:48 → 14:15 runtime-engineer (27 min)

## Log

- 2026-12-22 pm: created from T0148 recommendations
- 2026-12-23 13:49 runtime-engineer: started in ../koopa-rs-t0160-lsp-pause (589a9d66b). Estimate 1 h remaining (measurement before/after on 4 sizes + docs en/zh/ja; 0.3 h too low)
- 2026-12-23 14:05 runtime-engineer: lib.rs: pause_for(cost) = time of the document's last analysis clamped to 50..250 ms (ski-rental break-even: an analysis cannot be stopped, so a premature one costs at most its own time), None → 250; Server::pause = max over documents to analyze, else 250. Unit test wait_after_a_change_follows_the_last_analysis. lsp_latency.py: 1k corpus, typing burst (8 edits, --gap 150 ms: latency of the last, wasted analyses), wait no longer assumed 250. EC2: -p cobaltite-lsp 27/27 (4+1+22), check --workspace --tests 0 warnings. Before/after release measurement running. progress 50 (code+test done; measurement, docs left)
- 2026-12-23 14:10 runtime-engineer: measured before (pause fixed 250 via sed on EC2) vs after, release, 1k/3k/10k/30k, 3 rounds; box load avg up to 53 (other tasks) during after-run, 30k rerun both at 14-29. Latency medians: 1k 345-348 → 189-203; 3k 454-460 → 424-440; 10k 941-995 → 987-1052 (wait 250 both, after ran at peak load); 30k 2622-2990 → 2669-2907. Typing 8 edits @150 ms: 1k last-edit latency 348-350 → 240-294, 5/7 earlier edits analyzed (wasted); 3k+ 0 wasted both. Fixed a header/separator column mismatch in the script's table. progress 85
- 2026-12-23 14:15 runtime-engineer: docs/performance.md en/zh/ja new section "Language server: the wait before an analysis" + 2 stale lines in the 2026-12-22 section annotated; tools/ai-loop/README.md; reports tools/ai-loop/report/lsp-pause-{before,after}.md. EC2: cobaltite-lsp --lib 4/4, rules manual_pages 3/3, check --workspace --tests 0 warnings, py_compile ok; target/tmp+release removed. Commit 42ec95323. ec2.md line removed (box left up: others in use). progress 100

## Result

- Commit 42ec95323 on t0160-lsp-pause: apps/cobaltite-lsp/src/lib.rs (`pause_for`, `LEAST_PAUSE`, `Server::pause`, `Document::cost`, unit test `wait_after_a_change_follows_the_last_analysis`), tools/ai-loop/lsp_latency.py (1k corpus, typing burst `--gap`, wait no longer assumed 250), tools/ai-loop/README.md, tools/ai-loop/report/lsp-pause-{before,after}.md, docs/{,zh/,ja/}performance.md.
- Rule: wait after a change = time of the document's last analysis clamped to 50..250 ms; not analyzed yet, or only project/call work pending → 250 ms. Justification: an analysis cannot be stopped, so a premature one delays the next change by at most its own time (ski-rental break-even).
- Effect: 1k −44% (0.35 → 0.19-0.20 s), 3k −6% (0.45-0.46 → 0.42-0.44 s), 10k/30k unchanged by construction (analysis ≥ 250 ms).
- Not done: no server-level timing test (flaky); the rule is pinned by the unit test. Not tested on real editors (VS Code sends one didChange per keystroke; typing burst simulates that). Cancellable analysis (would allow a shorter wait for big files) not attempted.

## Notes for others
- 2026-12-23 13:48 pm: dispatched from main 589a9d66b (parallelism raised; box has 128 vCPU, load ~10).
- 2026-12-23 14:16 pm: 42ec95323 verified (trailer, clean); small, unit-tested change accepted without second review; ready-to-merge.
- 2026-12-23 15:00 pm: merged in batch 228 (main 1f379949a, 3015/0, oracle 44+10+4).
