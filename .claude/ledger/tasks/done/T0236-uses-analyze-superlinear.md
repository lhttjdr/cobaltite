---
id: T0236
title: "uses::analyze grows faster than the file (16/78/378 ms at 3k/10k/30k): walk the flow once, not per step"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 1.6
actual_min: 30
progress: 100
state: merged
worktree: ../koopa-rs-t0236-uses-analyze
branch: t0236-uses-analyze
depends: [T0159]
claims: [crates/cobaltite-semantics/src/uses.rs, docs/{,zh/,ja/}performance.md]
evidence: [tasks/T0159-lsp-incremental-model.md Log and Result (profile at 10k/30k)]
commits: [4f65e6eb8]
updated: 2026-12-23 02:02
finished: 2026-12-23 02:02
---

## Brief

From T0159: after the resolve.rs fix, `uses::analyze` is the remaining superlinear phase of the LSP model build, because it walks the flow from each step that passes an item. Replace it with an algorithm linear in the flow (e.g. one dataflow pass), results identical (model hash in lsp_phases, as T0159 did), tests; before/after in docs/performance.md en/zh/ja. Profile first on the box.

## Time
- 2026-12-23 01:28 → 01:41 runtime-engineer (13 min)
- 2026-12-23 01:48 → 02:02 runtime-engineer (14 min)
- 2026-12-23 01:41 → 01:44 reviewer (3 min)

## Log
- 2026-12-23 pm: created from T0159 Open.
- 2026-12-23 01:28 runtime-engineer: started (box down: design and write now, measure in the next box round); read uses.rs and the T0159 Log/Result.
- 2026-12-23 01:34 runtime-engineer: design: Judge::after (a BFS per item, per passed step, per parameter use) replaced by Later: the same graph (kept and not) reduced to SCCs (iterative Tarjan), 64 questions per pass in topological order (one bit each); remarks precomputes per-item facts (only static conditions) and asks all questions in one batch; own() via a by-item index (was a scan of all uses per item), bytes_used via a by-step index, pending items in a HashSet. Identical by construction (strict reach = DAG ancestor, or own SCC if cyclic); exhaustive unit test against the old BFS (kept under cfg(test)). progress 15% (design).
- 2026-12-23 01:40 runtime-engineer: written, uncommitted, not compiled (box down): crates/cobaltite-semantics/src/uses.rs (+661/-52, of which ~300 are the test module with the old remarks/effect as references). Measurement script tasks/T0236-measure.sh. Set blocked on the box. progress 55% (code + tests written; compile, tests, equality, numbers and docs left). Remaining estimate 1.0-1.5 h incl. one box round (fix-ups if it does not compile first time, docs en/zh/ja).
- 2026-12-23 01:44 reviewer: pre-review (read-only, not compiled) PASS. Later == old after(): Tarjan ids reversed to topological order, strict reach (DAG ancestor bit, or own SCC cyclic: size>1 or self-loop) matches the walk with empty seen; following() is the walk edge for edge (kept entries after leaves, PERFORM->first, End->next+returns); chunks(64) with bit<64, partial chunk fine; iterative Tarjan correct (parent low updated on pop, SCC popped when low==index). remarks: is_ordered = exactly the old early-continue conditions; pending_items equals the old scan (say only pushes the current item); behind/after index-aligned with gets. effect: reached/answers[1]/after_others match the old before-sets incl. argument excluding own step. own/by_item and bytes_used/by_step same results (order kept). cfg(test) remarks_by_walks/effect_by_walks/after are byte-identical to HEAD apart from name/indent (diffed). used_before_set expectations checked by hand against flow semantics and tests/uses.rs style: all 8 plausible (no unreachable paragraphs, V has VALUE). Minor: doc links [`Judge::after`] in non-test docs (Later, following, after_all) point to a cfg(test) item (rustdoc only); pre-existing O(n^2) left: unused.iter().any(contains) and has_value per item within big records. Docs performance.md still to do.

- 2026-12-23 01:50 runtime-engineer: EC2: uses::tests 3/3 passed (compiled first time); -p cobaltite-semantics -p cobaltite-backend -p cobaltite-lsp: 26 result lines, 0 failed; check --workspace --tests 0 warnings; doc links to cfg(test) Judge::after fixed (reviewer minor). progress 70%.

- 2026-12-23 01:58 runtime-engineer: release builds before (target-before, main's uses.rs) and after; lsp_latency corpora (.pco, not .cbl: script fixed); measure.sh: same 14/14 (counts, owners, model hash), model_ms 3 rounds: 3k 73-84 -> 70-81, 10k 289-332 -> 267-308, 30k 1,016-1,249 -> 828-1,083 (T0234 light tests ran meanwhile; before/after interleaved). perf (frame pointers) 30k: uses::analyze 3.9% of 18.1% model (~180 ms; was 378), remarks 0.7% (~30 ms), Finder 1.6%, Judge::new 1.0%, calls::headers/commarea_parameter 0.9%. Model now ~linear (x3.6 for x3.3 lines, x3.1 for x3). Reviewer's remaining suspects (unused.iter().any, has_value/sharing) not visible in the profile: left, recorded in docs.
- 2026-12-23 02:01 runtime-engineer: docs/{,zh/,ja/}performance.md section "Language server: the use analysis (2026-12-23)" + pointer from the T0159 bullet; commit 4f65e6eb8; EC2 cleaned (before, target-before, target-fp, lat, target/tmp, target/release); ec2.md line removed, box left up (PM). progress 100%.

## Result
Final (2026-12-23 02:01): commit 4f65e6eb8 on t0236-uses-analyze (uses.rs + docs/{,zh/,ja/}performance.md).
- Tests (EC2): uses::tests 3/3; -p cobaltite-semantics -p cobaltite-backend -p cobaltite-lsp --no-fail-fast --locked: 26 result lines, 0 failed; cargo check --locked --workspace --tests: 0 warnings.
- Equality: lsp_phases before/after on all 14 corpus programs, opened + edited: same 14/14 (output without times).
- Model ms (3 rounds, all programs): 3k 73-84 -> 70-81, 10k 289-332 -> 267-308, 30k 1,016-1,249 -> 828-1,083. uses::analyze ~378 -> ~180 ms at 30k (remarks ~30 ms); model now about linear.
- Follow-up candidates (not hot): calls::headers/commarea_parameter ~40 ms at 30k (calls.rs); Judge::new ~46 ms; sharing/unused per item within big records.


State: written, uncommitted in the worktree; needs the box (compile, tests, equality, numbers), then docs and commit.

What changed (crates/cobaltite-semantics/src/uses.rs only):
- `Later` (new): the graph that `Judge::after` walked (`following`: PERFORM -> first step; End -> next + next of each PERFORM ending there; if kept, leaves -> entries), reduced to SCCs by an iterative Tarjan (`components`, no recursion), components in topological order. `answer` takes up to 64 questions (source set, target steps) per pass: one bit per question, OR-propagated along the DAG; target t follows the set iff bit in reached[comp t], or comp t is cyclic and holds a source (= the old strict walk: `seen` starts empty, sources only count when reached again). One pass costs O(steps + edges); questions/64 passes in all. Built lazily per program and per kept/not (OnceCell).
- `Judge::remarks`: per item first `Facts` (passed, all_written, has_value, gets, sources, order = (is_kept, from) only when the old code would reach its `after` call: the same static conditions), then `orders` asks all questions of all items in one batch (from-set and each passing step, targets = the gets), then the old loop unchanged in order and messages; `after[step]` -> `order.after[g]`, `behind` memo -> `order.behind[at][g]`.
- `Judge::effect`: the walk from the entry and one per use replaced by one batch (entry; all sources; sources minus own step for each argument step).
- Also linear now: `own` (was a scan of all uses per item) via a by-item index in source order; `bytes_used` (scan of all uses per MOVE) via a by-step index; "pending for this item" via a HashSet.
- `Judge::after` (the walk) kept only under `#[cfg(test)]` as the reference.
- Not changed, possibly still superlinear (to see in the profile): `sharing`/`overlap` per item over the uses of the same record (O(items x uses) within one big 01, `overlap` allocates the parent paths); calls::names_in_items/parcels (calls.rs, outside claims).

Tests (src/uses.rs `mod tests`, not run yet):
- `later_answers_as_the_walks_of_after`: 15 programs (6 procedures x normal/INITIAL, a generated 40-paragraph tangle of GO TO/PERFORM with >64 steps, a nested program): for every step alone, empty, every 3rd, every 5th, the entries, kept and not: `after_all` == old `after`. Asserts cycles, >64 questions (2+ passes) and all 6 step kinds occur.
- `remarks_and_effects_as_with_walks`: same programs: new remarks == old remarks (node, rule, text; pending by Debug), new effect == old effect for every parameter of every header.
- `used_before_set_through_the_flow`: messages for PERFORM THRU, GO TO back, falling through, sections (INITIAL program, so the next call does not count). Expected values written without running: a mismatch here is in my expectation, not in identity (the two tests above decide identity).

EC2 commands (worktree name t0236-uses-analyze; register in ec2.md first):
1. Upload the old uses.rs and the script: `cd C:/Users/lhttjdr/Workspace/koopa-rs-t0236-uses-analyze && git show HEAD:crates/cobaltite-semantics/src/uses.rs | C:/Users/lhttjdr/.cobaltite/ec2/r.sh 'mkdir -p ~/standard-85/w/t0236-uses-analyze && cat > ~/standard-85/w/t0236-uses-analyze/uses.before.rs'` and `cat C:/Users/lhttjdr/Workspace/koopa-rs/.claude/ledger/tasks/T0236-measure.sh | C:/Users/lhttjdr/.cobaltite/ec2/r.sh 'cat > ~/standard-85/w/t0236-uses-analyze/measure.sh'`
2. Tests + warnings: `ec2.sh t0236-uses-analyze 'cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-backend -p cobaltite-lsp 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"; cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'` (the 3 new tests: `-p cobaltite-semantics --lib uses::tests`).
3. Release builds, after and before (separate target dir): `ec2.sh t0236-uses-analyze 'W=$HOME/standard-85/w/t0236-uses-analyze; cargo build --locked --release -p cobaltite-lsp --bin cobaltite-lsp --example lsp_phases && cargo build --locked --release -p cobaltite-parser --example parse_speed && rm -rf $W/before && cp -r . $W/before && cp $W/uses.before.rs $W/before/crates/cobaltite-semantics/src/uses.rs && cd $W/before && CARGO_TARGET_DIR=$W/target-before cargo build --locked --release -p cobaltite-lsp --example lsp_phases'`
4. Corpora (8x3k, 4x10k, 2x30k; also gives latency after): `ec2.sh t0236-uses-analyze 'W=$HOME/standard-85/w/t0236-uses-analyze; T=$CARGO_TARGET_DIR/release; python3 tools/ai-loop/lsp_latency.py --lsp $T/cobaltite-lsp --phases $T/examples/lsp_phases --parse-speed $T/examples/parse_speed --work $W/lat --report $W/report --rounds 1'`
5. Equality + model_ms before/after, 3 rounds: `ec2.sh t0236-uses-analyze 'bash $HOME/standard-85/w/t0236-uses-analyze/measure.sh'` -> expect `same 14/14`, no DIFF lines.
6. Optional, the share of uses::analyze: as T0159 Log 01:00-01:03 (frame-pointer build + perf at 30k), if the model gain is smaller than ~350 ms at 30k (then sharing/overlap is the next suspect).
7. Clean: `ec2.sh t0236-uses-analyze 'W=$HOME/standard-85/w/t0236-uses-analyze; rm -rf $W/before $W/target-before $W/edited $W/lat $W/report $CARGO_TARGET_DIR/tmp $CARGO_TARGET_DIR/release'`

Docs: not written (no numbers yet; docs/{,zh/,ja/}performance.md are not in claims). After step 5: a section "Language server: uses (T0236)" with model ms before -> after at 3k/10k/30k and the equality line, en/zh/ja.

## Notes for others
- 2026-12-23 pm: dispatched; box down: design and write locally, profile/measure in the next box round.
- 2026-12-23 01:41 runtime-engineer -> PM: blocked only on the box; please add docs/{,zh/,ja/}performance.md to claims for the numbers after step 5 of Result. Helper script tasks/T0236-measure.sh (not for the repo).
- 2026-12-23 pm: performance.md added to claims; pre-review dispatched.
- 2026-12-23 pm: 4f65e6eb8 verified; post-review changes were the doc-link fix and docs. ready-to-merge, batch 207.
- 2026-12-23 02:05 merge: batch 207 green (check 0 warnings; 212 binaries 2688/2688; golden full ok; NIST Java 380/383/382, compiled 392/403/403); main b99fbe563 pushed.
