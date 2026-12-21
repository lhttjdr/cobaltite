---
id: T0158
title: LSP: index::program_of walks parents instead of searching the tree (quadratic)
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.6
actual_min: 21
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0158-lsp-program-of
branch: t0158-lsp-program-of
depends: [T0148]
claims: [crates/cobaltite-backend/src/index.rs program_of]
evidence: [tasks/T0148-lsp-edit-latency.md Result; docs/performance.md "Language server: latency per edit"]
commits: [35635faea, cbdbfafba]
started: 2026-12-22 04:16
finished: 2026-12-22 04:37
updated: 2026-12-22 04:37
---

## Brief

index::program_of searches the whole syntax tree for every CALL and EXEC SQL, quadratic. Walk up the parents (T0148 prototype: 30 s -> 0.16 s at 30k, same results). Add tests with nested programs and statements from copybooks copied with REPLACING; rerun tools/ai-loop/lsp_latency.py; update performance.md en/zh/ja.

## Time
- 2026-12-22 04:16 → 04:37 runtime-engineer (21 min)
- 2026-12-22 04:38 → 04:42 reviewer (4 min, review of 35635faea + cbdbfafba)

## Log

- 2026-12-22 pm: created from T0148 recommendations
- 2026-12-22 04:16 runtime-engineer: started; reading index.rs and T0148 Result
- 2026-12-22 04:30 runtime-engineer: merged T0148 commit e2596ce87 (review, not in main) for lsp_latency.py, lsp_phases.rs and the performance.md section; docs conflict with T0164 section resolved keeping both. index.rs: Owners (program node map, parent walk) replaces program_of; old search kept in a unit test as reference. progress 40 (code + test written, not run)
- 2026-12-22 04:30 runtime-engineer: EC2: -p cobaltite-backend --lib index 1/1; -p cobaltite-backend -p cobaltite-lsp 13 binaries, 62 passed, 0 failed; check --workspace --tests 0 warnings. Merge commit 35635faea. Old lsp_phases (program_of::has) kept as old_lsp_phases for an owners comparison; lsp_latency.py 3k/10k/30k running. progress 60 (tests green; measurement and docs left)
- 2026-12-22 04:37 runtime-engineer: (log times 04:30 above were written before taking the clock; corrected to 04:30, real steps 04:24–04:36.) Owners: old vs new lsp_phases on all 14 corpus programs (8x3k, 4x10k, 2x30k): identical calls/tables counts and owners hashes; index 266-303 ms -> 12-14 ms, 2.29-2.42 s -> 44-45 ms, 21.0 s -> 127-129 ms. lsp_latency.py rerun after the T0148 review fixes (relative report path, guarded --work: refusal tested exit 1, rerun on own work dir exit 0). Docs rewritten en/zh/ja. Commit cbdbfafba. progress 100 (all brief steps + PM review fixes 1-5 done)
- 2026-12-22 04:42 reviewer: VERDICT approve (35635faea, cbdbfafba). Owners equals the old search: Tree parent pointers are set by add_child/insert_child and cleared by remove_child (class_body moves remove first, inherited copies fresh), KeptParse replays steps so the tree is rebuilt per parse, Data::Tree subtrees are only directive/COPY/REPLACE; Program.parent follows tree nesting (build.rs units), so first program up = max depth; Owners built per calls()/tables() call (no staleness), memory one map entry per program. T0148 fixes 1-5 done; performance.md en/zh/ja: only the new section added, other sections intact, anchors resolve; script guard safe. Minor: (a) docs cite old vs new lsp_phases equality but old_lsp_phases is not committed (the unit test is the pinned evidence); (b) unit test lacks a CICS-started call (by_cics path), OO class/method, declaratives (structurally covered, untested); (c) index.rs:95 call() still scans all model calls per CALL (calls x calls, small); (d) lsp_latency.py:377 relpath depends on cwd (report shows ../target/...); (e) lsp_latency.py:371 --work naming an existing file gives a traceback, not the message.

## Result
- Commits on t0158-lsp-program-of: 35635faea (merge of T0148 e2596ce87; performance.md conflict with the T0164 section, both kept), cbdbfafba (fix + docs + T0148 review fixes). T0148 merges through this branch (PM decision).
- Code: crates/cobaltite-backend/src/index.rs: struct Owners (program nodes in a HashMap, parent walk) replaces program_of in calls() and tables(). Unit test the_program_of_a_statement_is_found_up_its_parents: nested programs (one literal-named), program after them, copybook with CALL + EXEC SQL copied with REPLACING into OUTER and INNER; asserts callers/table programs and that the walk equals the old whole-tree search (kept in the test) on every node.
- Tests (EC2): -p cobaltite-backend -p cobaltite-lsp: 13 result lines, 62 passed, 0 failed; cargo check --locked --workspace --tests: 0 warnings.
- Measured (lsp_latency.py, 3 rounds): edit to diagnostics 442-459 ms / 952-1,039 ms / 3,087-3,314 ms (before 690-780 / 3,315-5,165 / 24,084-33,190 single edits); open 1,027 / 2,074 / 5,824 ms; owners identical on all 14 corpus programs (old vs new lsp_phases).
- T0148 review fixes: (1) ranges and odd/even alternation in docs, merge-191 attribution dropped, forced column compared with even edits; (2) singles 2.27-7.89 s at 10k; (3) docs/README say 3 rounds (= default); (4) report path relative (../target/release/cobaltite-lsp), no /home or /tmp in report; (5) --work refused unless empty or carrying .lsp-latency-work.
- Docs: docs/{,zh/,ja/}performance.md section rewritten; tools/ai-loop/README.md. todo.md: no item on this.
- Open: next steps from the doc: incremental semantic model (61% at 30k), shorter debounce (55% at 3k). Cause of the odd/even alternation before the fix not found (now 3-8%).

## Notes for others
- 2026-12-22 PM: new round dispatched (EC2 restart approved by the user).
- 2026-12-22 PM: review approved (04:42); ready-to-merge (carries T0148). Follow-ups noted in T0159: tests for by_cics calls, OO classes/methods, declaratives in Owners; performance.md:80 old-vs-new lsp_phases claim not reproducible (unit test is the evidence).
