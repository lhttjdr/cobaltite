---
id: T0145
title: "Graph: REACHES grows with the cube of program size (30k lines: 509 s, 12.3 GB for two programs)"
owner: runtime-engineer
priority: 1
size: M
estimate_h: 0.8
actual_min: 36
progress: 100
started: 2026-12-22 03:00
finished: 2026-12-22 03:39
state: merged
worktree: ../koopa-rs-t0145-graph-reaches
branch: t0145-graph-reaches
depends: [T0113]
claims: [crates/cobaltite-graph/src/data.rs reaches and its tests, docs/{,zh/,ja/}performance.md graph paragraph]
evidence: [T0113 984559b57: docs/ai-loop.md "Is reparsing the bottleneck?", tools/ai-loop/report/measure.md; 57% CPU in cobaltite_graph::data::reaches at 10k lines]
commits: [83f1deacd, 2369e00fb]
updated: 2026-12-22
---
## Brief

T0113 measured the graph unit at 0.32 s / 8.8 s / 509 s for 3k / 10k / 30k-line programs; `analyze` of two 30k programs takes 533 s and 12.3 GB. Make REACHES (reaching definitions) scale: a standard worklist data-flow over the CFG with bit sets per block, or similar; the output (golden graph JSON) must stay byte for byte the same. Measure with tools/ai-loop/measure.py and crates/cobaltite-backend/examples/loop_phases.rs (from branch t0113-reparse-measure, 984559b57; branch from it). Done: same golden output, cli graph tests and graph crate tests green, before/after numbers in performance.md en/zh/ja, 0 new warnings, committed.

## Time
- 2026-12-22 03:00 → 03:33 runtime-engineer (33 min)
- 2026-12-22 03:36 → 03:39 runtime-engineer (3 min)

## Log
- 2026-12-22 03:00 runtime-engineer: started; worktree ../koopa-rs-t0145-graph-reaches from 984559b57
- 2026-12-22 03:20 runtime-engineer: reaches rewritten (uncommitted): writes ordered by storage (program, record root after REDEFINES) and preorder span, so a storage is a bit range and a whole-item kill is a sub-range; sparse gen/kill; RPO priority worklist; reads scan only their storage's range; share_storage cached. analyze (release, EC2) 3k×8 2.14→2.03 s, 10k×8 16.96→10.24 s, 30k×2 →43.3 s, 10.1 GB; graph output of 3k and 10k byte-identical to the old binary (only manifest binary hash/keys differ). perf 30k: reaches 4%, deflate 16%, rest JSON/output writing. loop_phases graph unit 3k ~190 ms (was 323), 10k ~2.0 s (was 8.8). progress 60 (code + equivalence done; tests, docs, commit left)
- 2026-12-22 03:23 runtime-engineer: loop_phases 30k graph unit ~21 s (was 509 s), 4.81M graph lines; graph lines 60k/571k/4.81M at 3k/10k/30k (REACHES edges grow with the square), ~3-4 µs per graph line at every size. cargo test -p cobaltite-graph 0/0 (no tests in crate); -p cobaltite-cli --test graph 26 passed, 2 ignored, 0 failed; check --workspace --tests 0 warnings. progress 75
- 2026-12-22 03:30 runtime-engineer: old binary analyze 30k×2 539.22 s, 10.9 GB; graph output identical to new (only manifest). Docs section "Time of the graph's reaching definitions" in docs/{,zh/,ja/}performance.md. progress 90
- 2026-12-22 03:33 runtime-engineer: committed 83f1deacd; EC2 target/release, tmp, corpus removed; ec2.md line removed. progress 100
- 2026-12-22 03:35 reviewer: PASS 83f1deacd. Equivalent by construction: kill range [first,end) in a storage = old covers (descendant-or-self, same owner); storage_root = first_there(record_of) so read filter = share_storage root test; same-node kill re-added by gen as before; in recomputed from final outs; RPO only orders the worklist. Non-blocking: no committed fixture shows a group write killing a child write, a partial (ref-mod/subscript) write not killing, or a REDEFINES pair in one storage with a kill; suggest adding to tests/graph/data. Docs en/zh/ja ok.
- 2026-12-22 03:39 runtime-engineer: review fix 2369e00fb: apps/cobaltite-cli/tests/graph/data/src/kills.cbl (program KILLS + nested INNER), expected.jsonl regenerated (+102 lines, no existing line changed). REACHES checked by hand, all as intended: (1) MOVE SPACES TO REC (#2) kills MOVE TO REC-A (#1): only #2→#3 DISPLAY REC; (2) OTHER-BUF #4 and ref-mod #5 both →#6; TBL #7 and CELL(2) #8 both →#9; (3) MOVE TO BUF-PARTS (#11) kills BUF-L (#10); MOVE TO BUF (#12) does not kill #11: #11,#12→#13 DISPLAY BUF-L, no #10→#13; (4) GLOBAL FLAG: outer #14→#16 across CALL "INNER" (a CALL carries no data flow), nested INNER WORK#1→WORK#2 on data:KILLS/FLAG, no edge between programs. cli --test graph 26 passed/2 ignored/0 failed; check --workspace --tests 0 warnings. state review
- (review round time: 03:36 → 03:39, 3 min)

## Result

- Review round: commit 2369e00fb adds the four cases the reviewer asked for (kills.cbl in the data fixture); graph tests 26/0 failed, 0 warnings.

- Commit 83f1deacd on t0145-graph-reaches: `cobaltite_graph::data::reaches` rewritten (removed `covers`, added `spans`, `storage_root`, `clear_bits`, `Def`); docs/{,zh/,ja/}performance.md new section.
- Equivalence: `analyze` graph output byte-identical old (T0113 binary) vs new on parse_speed corpora 3k×8, 10k×8, 30k×2 (only manifest.json binary hash/keys differ). Golden graph tests unchanged.
- Tests: cobaltite-cli --test graph 26 passed / 2 ignored / 0 failed; cobaltite-graph has no tests (0/0); cargo check --locked --workspace --tests 0 warnings.
- Numbers: graph unit 323→190 ms, 8.8→2.0 s, 509→21 s; analyze 2.14→2.03 s, 16.96→10.24 s, 539→43.3 s; peak RSS 894→862 MB, 5.46→5.29 GB, 10.9→10.1 GB.
- Open: what remains grows with the output: REACHES edges grow with the square of the program (4.8M graph lines at 30k), and analyze memory (10 GB for two 30k programs) is the graph written, not the data flow. Reducing it changes the graph format (e.g. fewer REACHES edges); a PM/user decision, not done here. docs/ai-loop.md still says "fix first the REACHES" (not in claims; whoever owns it may update it).

## Notes for others
- PM: docs/ai-loop.md "Is reparsing the bottleneck?" still names REACHES as the first fix; after merge it could point to docs/performance.md "Time of the graph's reaching definitions".
- 2026-12-22 PM: review passed; sent back to add the 4 fixture cases (group kill, partial no-kill, REDEFINES, nested GLOBAL) before ready-to-merge.
- 2026-12-22 PM: fixture commit 2369e00fb checked (only additions to expected.jsonl); ready-to-merge.
- 2026-12-22 PM: merged in batch 192 (origin/main bd91316e7), moved to done.
