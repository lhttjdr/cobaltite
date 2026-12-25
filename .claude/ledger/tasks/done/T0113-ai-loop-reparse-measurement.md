---
id: T0113
title: "Measure the AI edit loop at real size: is reparsing the bottleneck? (red-green tree decision; includes C6 memory)"
owner: grammar-engineer
state: merged
priority: high
size: L
estimate_h: 4
actual_min: 86
progress: 100
started: 2026-12-22 01:42
finished: 2026-12-22 03:20
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0113-reparse-measure
branch: t0113-reparse-measure
depends: []
claims:
  - tools/ai-loop/**
  - docs/{,zh/,ja/}ai-loop.md: a measurement section
  - docs/{,zh/,ja/}performance.md: a section
  - docs/todo.md: Language server (red-green tree) item
evidence: []
commits: [984559b57, 0ab714502]
updated: 2026-12-22
---

## Brief

User decision 2026-12-22 (relayed): decide the red-green tree from measurements. Use the drill in tools/ai-loop (docs/ai-loop.md) on Micro Focus and Pro*COBOL programs of real size; simulate frequent edits (small patches to whole-paragraph replacements) on several files, as many agents would. Time each cycle split into: lexing + copybook expansion; parsing, with how much cobaltite_core::kept reuses; the semantic model; CFG/DFD export and the incremental index (changed/removed); check/run/test. Also measure parser memory at real size (absorbs T0005, C6). Done: a table of where the time goes and a recommendation: red-green tree, incremental semantics/export, or nothing; conclusion in todo.md "Language server" (then moved to docs once decided). EC2 needed: ASK THE PM FIRST — the user must approve the start for this task. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 01:42 → 02:56 grammar-engineer (74 min)
- 2026-12-22 03:08 → 03:20 grammar-engineer (12 min)

## Log

- 2026-12-22 00:48 pm: created

- 2026-12-22 01:42 pm: user approved the EC2 measurement; dispatched (agent creates its worktree)

- 2026-12-22 01:42 grammar-engineer: started; worktree created from main 32e6d1643; reading tools/ai-loop, docs/ai-loop.md

- 2026-12-22 01:50 grammar-engineer: wrote crates/cobaltite-backend/examples/loop_phases.rs (outside claims; no running/review task claims crates/cobaltite-backend/examples) and tools/ai-loop/measure.py; progress 30 (tools written; build, measure, docs left)

- 2026-12-22 02:02 grammar-engineer: quick run (sample + 4 x 3k-line corpus, release): per cycle in a process kept up: lex+COPY 35 ms, parse with kept 81 ms (98% units reused) vs cold 300 ms, model 75 ms, graph unit 315 ms. CLI check of one 3k file 1.08 s, of which grammars ~0.31 s built twice with --project (grammars_for(o) in cmd_semantic + Session::default() per thread in reading.rs); 24-file check peak RSS 1.57 GB (grammars per thread). Full run (3k/10k/30k, 16 threads) started; progress 50

- 2026-12-22 02:26 grammar-engineer: perf of loop_phases on one 10k-line program (release): graph unit 9.2 s a cycle (564k lines), cobaltite_graph::data::reaches 57% of all samples; parse with kept 245 ms vs cold 980 ms, lex 92 ms, model 370 ms. analyze of 2 x 30k-line programs > 5 min. The 30k loop_phases run capped to 1 file, 2 rounds (measure.py updated to match). progress 65

- 2026-12-22 02:53 grammar-engineer: full run done (tools/ai-loop/report/measure.md). Parse with kept = 1/4 of cold at 3k/10k/30k (98/239/731 ms vs 305/960/2930), 97-99.8% units reused; model 83/367/1857 ms; graph unit 0.32 s/8.8 s/509 s (≈ cube; reaches). CLI: check one program 1.08/2.07/5.55 s (0.34 s of it the second grammar build with --project); analyze 2 x 30k 533 s, 12.3 GB. C6: check peak RSS 92/100/206 MB -> fits. Docs written en/zh/ja (ai-loop.md section, performance.md section), todo.md: red-green item rewritten as recommendation (no, for now) + REACHES and grammars-twice as open; C6 item removed (answered, in performance.md). progress 85

- 2026-12-22 02:56 grammar-engineer: committed 984559b57 (cargo check --workspace --tests: 0 warnings; example builds clean; measure.py --quick rerun after the last script changes OK). EC2 line removed; box left up for others. progress 100 (all steps of the brief: tools, measurement, table, recommendation, docs en/zh/ja, todo)

- 2026-12-22 03:06 reviewer: 984559b57 changes requested (minor; the conclusion stands). Confirmed: loop_phases.rs copybook step inserts after the first `05` line, but at 3k/10k/30k the copybook chosen is ERR00.cpy (a procedure paragraph, corpus.rs error_paragraph, no 05), so it is rewritten unchanged: the copybook rows (100% reused) measure no edit, and ai-loop.md "Edits of ... a copybook gave the same" / "a copybook ... gets a new item" are unsupported (only the sample's ORDHEAD.cpy changed, 88% reused). Sample edit rows all valid=false. 30k medians are of 2 samples, cold parse and graph of 1; graph exponent 3k->10k ~2.8, 10k->30k ~3.7 ("about the cube" loose). Other doc numbers match measure.md; en/zh/ja consistent; anchors OK. perf 57% is only in the log, not the report.

- 2026-12-22 03:08 grammar-engineer: review fixes started (copybook pick, sample validity, 30k sample counts, exponents, perf in report)

- 2026-12-22 03:20 grammar-engineer: review fixes committed 0ab714502 on top of 984559b57 (no history rewrite). Copybook step now edits REC00/REC03 (data copybooks): parse with kept 86/259/822 ms, 99.7-100% reused; sample edits all valid (statement no longer after END PROGRAM); report shows n per median and the perf profile (57% in reaches); docs en/zh/ja: copybook/sample sentences, 30k = 2 samples / 1 run, exponents 2.8 and 3.7. cargo check --workspace --tests and --examples: 0 warnings. progress 100

## Result

Commit 984559b57 on t0113-reparse-measure (worktree C:/Users/lhttjdr/Workspace/koopa-rs-t0113-reparse-measure).
Review fixes: 0ab714502 (copybook edit on a data copybook, valid sample edits, sample counts, exponents, perf profile in tools/ai-loop/report/measure.md).

- New: crates/cobaltite-backend/examples/loop_phases.rs (outside the claims; no running/review task claims crates/cobaltite-backend/examples), tools/ai-loop/measure.py, tools/ai-loop/report/measure.{json,md}; tools/ai-loop/README.md.
- Docs: docs/{,zh/,ja/}ai-loop.md "Is reparsing the bottleneck? (2026-12-22)"; docs/{,zh/,ja/}performance.md "Memory at real size (2026-12-22)"; docs/todo.md Language server red-green item rewritten as the recommendation plus the open items found; the C6 item (from absorbed T0005) removed as answered.
- Numbers (release, medians, in-process cycle after an edit): parse with kept 98/239/731 ms vs cold 305/960/2930 ms for 3k/10k/30k lines (97-99.8% units reused); semantic model 83/367/1857 ms; graph unit 0.32 s/8.8 s/509 s. CLI check of one program 1.08/2.07/5.55 s, of which 0.34 s is a second grammar build with --project. analyze of 2 x 30k programs 533 s, 12.3 GB.
- Recommendation: no red-green tree now (the part it could shorten is 12% of a cycle at 3k, <2% at 10k, and below the model at every size). First: (1) REACHES in cobaltite-graph (≈ cubic; 57% of CPU at 10k), (2) one shared grammar set for check/lint --project, (3) grammar build per process (0.31 s), (4) incremental semantic model if still slower than the parse.
- Tests: no syntax or behaviour change; cargo check --locked --workspace --tests 0 warnings; cargo check -p cobaltite-backend --examples clean. Not run: golden/NIST (no grammar/parser change).
- Open: the user decides on the red-green tree (recommendation: no, for now).

## Notes for others
- 2026-12-22 02:56 grammar-engineer → PM: two follow-up tasks proposed from the measurement (docs/todo.md, Language server): (a) cobaltite-graph `data::reaches` grows about with the cube of the program (analyze of a 30k-line program 8.5 min, 12.3 GB for two); (b) check/lint with --project build the grammars twice per process (cmd_semantic in apps/cobaltite-cli/src/main.rs, claimed by T0123, and Session::default() in apps/cobaltite-cli/src/reading.rs) and once per thread (4.5 GB for 64 programs). Red-green tree: user decision, recommendation no for now (docs/ai-loop.md#is-reparsing-the-bottleneck-2026-12-22).

- 2026-12-22 04:50 pm: user decision: no red-green tree for now; fix REACHES first (T0145), grammars once (T0146).

- 2026-12-22 05:55 pm: fixes 0ab714502 checked by PM against the review (copybook pick, valid sample edits, sample counts, exponents, perf profile in report). Ready.
- 2026-12-22 PM: merged in batch 192 (origin/main bd91316e7), moved to done.
