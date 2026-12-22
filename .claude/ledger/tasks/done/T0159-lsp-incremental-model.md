---
id: T0159
title: LSP: rebuild the semantic model only for what changed
owner: runtime-engineer
priority: medium
size: L
estimate_h: 3.0
actual_min: 31
progress: 100
finished: 2026-12-23 01:20
state: merged
worktree: ../koopa-rs-t0159-lsp-incremental-model
branch: t0159-lsp-incremental-model
depends: [T0148]
claims: [cobaltite-backend Worker::model / index_parsed, crates/cobaltite-semantics (model phase, not build.rs pictures/currency_literal), cobaltite-backend index.rs, docs/performance.md, apps/cobaltite-lsp/examples/lsp_phases.rs]
evidence: [tasks/T0148-lsp-edit-latency.md Result; docs/performance.md "Language server: latency per edit"]
commits: [c98c2c17d]
updated: 2026-12-23 01:20
---

## Brief

After T0158 the model rebuild is 43% of edit latency at 10k and 62% at 30k. Design and implement an incremental model (per program/unit, keyed like the indexer's hashes), with tests that results equal a full rebuild.

## Time

- 2026-12-23 00:34 → 00:37 runtime-engineer (3 min)
- 2026-12-23 00:37 → 00:40 runtime-engineer (3 min)
- 2026-12-23 00:55 → 01:20 runtime-engineer (25 min)

## Log

- 2026-12-22 pm: created from T0148 recommendations
- 2026-12-23 00:34 runtime-engineer: started; reading T0148/T0158 results and Worker::model
- 2026-12-23 00:35 runtime-engineer: read Worker::model (crates/cobaltite-backend/src/lib.rs:66), semantics::model, cobaltite_semantics::analyze/analyze_by (crates/cobaltite-semantics/src/lib.rs:742-816), KeptParse/Kept (cobaltite-parser parser.rs:241, cobaltite-core kept.rs), Retained::span_of (convert.rs:553), apps/cobaltite-lsp analysis.rs + lib.rs, tools/ai-loop/lsp_latency.py corpora.
- 2026-12-23 00:35 runtime-engineer: finding 1: the measured files are ONE program each (lsp_latency.py CORPORA 8x3k, 4x10k, 2x30k, one program a file). A per-program/unit model cache cannot shorten any measured edit, nor the common one-program-per-file case.
- 2026-12-23 00:36 runtime-engineer: finding 2: a kept model cannot be reused across parses as it is. Every parse builds fresh Rc<Tree> nodes (kept.rs: units are replayed, new tokens put in the tree); Program holds Rc<Tree> in ~400 places over 20 modules of cobaltite-semantics; Retained::span_of and place() look nodes up by pointer; token positions shift with every inserted line. Reuse needs a node remap over the whole Program (cobaltite-semantics, not in claims) or tree nodes shared across parses (cobaltite-core).
- 2026-12-23 00:36 runtime-engineer: finding 3: analyze_by is whole-file: calls::find(&model, id), uses, types::check, nested programs, and Pro*COBOL WHENEVER across program units (G 8-15, E-69) cross program boundaries, so even per-top-level-program reuse needs dependency tracking to equal a full rebuild.
- 2026-12-23 00:36 runtime-engineer: finding 4: the model grows faster than the lines, the parse does not (T0148/T0158): model 84-89 / 388-444 / 1,878-1,995 ms at 3k/10k/30k (x4.6, x4.6 for x3.3, x3 lines); parse 87-111 / 250-286 / 753-840 (x2.8, x2.9). Linear from 3k would be ~880 ms at 30k: a superlinear phase in cobaltite-semantics (as program_of in T0158) is the likely larger, exact and cheaper win. MF rules: all assumed/open keys are run.* (MF-run.toml 318-405), so analysis_uncertain() should be false and the model is built once (not twice) for the corpus; to confirm in the profile.
- 2026-12-23 00:37 runtime-engineer: size is wrong: the briefed per-program incremental model is L-XL (remap 8-16 h, cobaltite-semantics and core outside claims) and gains 0% on the measured case. No code written. Handed back for a PM decision (options in Result). progress 20% = design step of the brief done, implementation not started.
- 2026-12-23 00:37 runtime-engineer: PM decision: option 1 (profile + fix the superlinear model phase); claims widened to the cobaltite-semantics phase found, cobaltite-backend index.rs, docs/performance.md. Keep out of build.rs pictures()/currency_literal (T0231). Estimate of the rest: 2.5-4 h active (profile 0.5 h, fix 1-2 h, tests + equality run + docs 1-1.5 h), one box round.
- 2026-12-23 00:38 runtime-engineer: (a) T0158 follow-ups, uncommitted: crates/cobaltite-backend/src/index.rs test the_program_of_calls_by_cics_in_declaratives_and_in_methods (helper callers(): every node walk == search; CALL in DECLARATIVES, EXEC CICS LINK/XCTL by_cics -> MAINP; class C with methods M1/M2 -> callers M1/M2). Unsure until run: that a METHOD-ID's program is named M1 (build.rs program(): programName or name under identificationDivision). docs/{,zh/,ja/}performance.md "Same result" bullet (line 125/127) reworded: the unit tests are the evidence; the old/new lsp_phases comparison is mentioned as not repeatable (old build not kept). call() scanning all calls per CALL left as is (small, noted by T0158).
- 2026-12-23 00:39 runtime-engineer: (b) suspects read in cobaltite-semantics (list in Result); (c) EC2 commands in Result. progress 35% (design, follow-ups, suspects done; profile, fix, tests, docs left). Waiting for the box.
- 2026-12-23 00:57 runtime-engineer: box up. EC2: -p cobaltite-backend --lib index: 2/2 passed (both Owners tests, M1/M2 named as expected); check --workspace --tests: 0 warnings.
- 2026-12-23 01:00 runtime-engineer: baseline lsp_phases (corpus PGM0000, edit = DISPLAY after a paragraph header at the middle): model 82-88 / 404-466 / 1,918-2,168 ms at 3k/10k/30k. perf needed kernel.perf_event_paranoid=1 (sudo sysctl); dwarf unwinding gave no callers, so a frame-pointer build in target-fp.
- 2026-12-23 01:03 runtime-engineer: temporary phase timers in analyze_by (removed again): at 30k resolve::references 1,061-1,145 ms (3k 21-25, 10k 145-155: quadratic), uses 367-378 (x4.5 per x3), build 261-322, flow 142-176 linear. perf (frame pointers): resolve.rs:153 `procedures.iter().any(|p| p.name == name_of(&n.node))` = 15% of the whole run: for every name in every EXEC SQL (Pro*COBOL) it went through all paragraphs and made the text of the name again for each (text_of 13%).
- 2026-12-23 01:06 runtime-engineer: fix: Resolver.procedure_names (HashSet<&str> of the program's procedure names, made once a program; resolve cannot add procedures), `contains(name_of(..))`. resolve at 30k 1,145 -> 98 ms (3k 7.7, 10k 30: linear). Test cobaltite-semantics tests/model.rs whenever_labels_of_pro_cobol (both branches, G 8-15/8-17). lsp_phases.rs: "model" hash (FNV of JSON of names definitions/uses/messages + index entry without row).
- 2026-12-23 01:10 runtime-engineer: equality: before (HEAD resolve.rs) vs after binaries on all 14 corpus programs, open + edited version: messages, owners and model hash identical (14/14 "same"); before model 1,921/2,099 ms vs after 1,032/1,261 at 30k.
- 2026-12-23 01:12 runtime-engineer: EC2 -p cobaltite-semantics -p cobaltite-backend -p cobaltite-lsp --no-fail-fast --locked: 26 result lines, all ok, 0 failed; whenever_labels_of_pro_cobol ok; check 0 warnings. Remaining superlinear part: uses::analyze (Judge::remarks: after() BFS per item and per CALL step memo, O(steps x calls)), ~380 ms at 30k: left as follow-up (algorithmic change, not a lookup). progress 75%.
- 2026-12-23 01:19 runtime-engineer: latency after (lsp_latency.py 3 rounds, box idle): 460-465 / 945-1,026 / 2,639-3,012 ms; docs en/zh/ja written; manual_pages 2/2; check 0 warnings; commit c98c2c17d; box: target-fp, perf data, latwork, target/tmp removed; ec2.md line removed, box left up (PM). progress 100%.
- 2026-12-23 01:21 reviewer: c98c2c17d PASS. procedure_names gives exactly the old answers (same string compare over the same program's procedures; Resolver holds &Model so they cannot change during the walk; per-program set keeps nested programs, sections+paragraphs, duplicates, case). Tests whenever_labels_of_pro_cobol and the Owners test fine; en/zh/ja agree with Log numbers. Nits: lsp_phases.rs:22-24 comment reflow leaves a short dangling line; doc 1.06-1.14 s vs Log 1,145 ms (rounding).

- 2026-12-23 01:26 merged in batch 206 (merge f4044dd38, main pushed); full merge test green: check 0 warnings, 2677 passed/0 failed in 212 binaries, golden full 0, NIST Java 380/383/382, compiled 392/403/403

## Result

### Final (2026-12-23 01:20)

- Commit c98c2c17d on t0159-lsp-incremental-model: crates/cobaltite-semantics/src/resolve.rs (Resolver.procedure_names), crates/cobaltite-semantics/tests/model.rs (whenever_labels_of_pro_cobol), crates/cobaltite-backend/src/index.rs (Owners test for by_cics, DECLARATIVES, class methods), apps/cobaltite-lsp/examples/lsp_phases.rs ("model" hash), docs/{,zh/,ja/}performance.md (new section "Language server: the semantic model (2026-12-23)", next-steps item 1, T0158 evidence bullet).
- Cause found: resolve.rs:153 went through all procedures, with name_of per comparison, for every name in every Pro*COBOL EXEC SQL (quadratic, 15% of lsp_phases at 30k). Suspects 1, 2, 4-8 not hot enough to matter in the profile; analysis_uncertain() false (analyze_by once).
- Model (lsp_phases, same box, before -> after): 3k 82-88 -> 74-79 ms, 10k 398-456 -> 295-382, 30k 1,921-2,242 -> 1,043-1,360. Equality: 14/14 corpus programs, opened + edited: same messages, owners and model hash.
- Server latency after (lsp_latency.py, 3 rounds, medians of places): 460-465 / 945-1,026 / 2,639-3,012 ms (2026-12-22: 442-459 / 952-1,039 / 3,087-3,314; parse slower on this box run, 938-1,003 vs 753-840 at 30k). tools/ai-loop/report/lsp-latency.{md,json} not updated (outside claims).
- Tests (EC2): -p cobaltite-semantics -p cobaltite-backend -p cobaltite-lsp --no-fail-fast --locked: 26 result lines, 0 failed; -p cobaltite-rules --test manual_pages 2/2; cargo check --locked --workspace --tests: 0 warnings.
- Open (follow-up task proposed): uses::analyze stays superlinear, 16/78/378 ms: Judge::remarks walks the flow (after()) from each step that passes an item, memoised per step: O(steps x calls). Needs a reachability structure (e.g. SCC condensation + bitsets), M. The incremental model of the brief was not built (findings 1-3).

### Before the box round (history)

- crates/cobaltite-backend/src/index.rs: new test `the_program_of_calls_by_cics_in_declaratives_and_in_methods` + helper `callers`.
- docs/performance.md, docs/zh/performance.md, docs/ja/performance.md: the "Same result" bullet of "Language server: latency per edit".

### Suspects for the superlinear model phase (to confirm by profile; corpus is MF + Pro*COBOL, one program a file)

1. uses.rs:903 (`remarks`, the `own` closure): for each distinct item used, scans all `p.uses` -> O(items x uses). Fix: index uses by item once (HashMap<ItemId, Vec<usize>>).
2. uses.rs:1038 (`size certainly used`, MOVE sending): for each read use in a MOVE, scans all `p.uses` for writes of the same step -> O(moves x uses). Fix: uses by step.
3. resolve.rs:153: for every name in every EXEC SQL (Pro*COBOL), scans all procedures and allocates `name_of` each time -> O(sql names x procedures). Fix: a set of procedure names per program.
4. pro_cobol.rs:297 (`check_whenever_targets`): per EXEC SQL in WHENEVER scope, `p.procedures.iter().any(name == label)` -> O(sql x procedures). Same fix as 3.
5. resolve.rs:202: per section node, `procedures.iter().position(ptr_eq)` -> O(sections x procedures).
6. flow.rs `reach()` (Walk with a `seen` bitset per PERFORM frame, O(frames x steps/64)); it is computed again in flow.rs:271, uses.rs:847, texts.rs:673, chart.rs:63, dataflow.rs:191: at least 3 times per model build. Fix if hot: compute once and keep in Flow.
7. calls.rs:1198 and texts.rs:265: `uses::of_storage` scans all uses per argument leaf / per item -> O(calls x uses), O(items x uses).
8. Smaller: uses.rs:857 (FILLER only), types.rs:1365 (siblings before a node), types.rs has_below per node.
Also to confirm: analysis_uncertain() is false for the corpus rules (else analyze_by runs twice).

### EC2 commands (worktree name t0159-lsp-incremental-model; begin each command after 2 with `W=/home/ubuntu/standard-85/w/t0159-lsp-incremental-model; T=target/release;`, steps 4-5 run inside one ec2.sh call)

1. Tests + check for the uncommitted part:
   `ec2.sh t0159-lsp-incremental-model 'cargo test --locked --no-fail-fast -p cobaltite-backend --lib index 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"; cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'`
2. Build with line tables for perf:
   `ec2.sh t0159-lsp-incremental-model 'export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only; cargo build --locked --release -p cobaltite-lsp --bin cobaltite-lsp --example lsp_phases && cargo build --locked --release -p cobaltite-parser --example parse_speed'`
3. Corpora + baseline per phase (also writes texts/ for lsp_phases; one round is enough here):
   `ec2.sh t0159-lsp-incremental-model 'T=target/release; python3 tools/ai-loop/lsp_latency.py --lsp $T/cobaltite-lsp --phases $T/examples/lsp_phases --parse-speed $T/examples/parse_speed --work $W/lat --report $W/report --rounds 1'`
4. Model time by size (open + one edit), the scaling of model_ms:
   `for s in 3k 10k 30k; do f=$(ls $W/lat/$s/*.cbl | head -1); $T/examples/lsp_phases $f $W/lat/$s/texts/000.cbl $W/lat/$s/texts/001.cbl; done`
5. Profile at 10k and 30k, inclusive time per semantics function:
   `perf record -F 999 -g -o $W/m30.data -- $T/examples/lsp_phases $f $W/lat/30k/texts/000.cbl; perf report -i $W/m30.data --children --sort symbol --percent-limit 1 --stdio 2>/dev/null | grep -E "cobaltite_semantics" | head -40` (same for 10k; compare the share of each function: a superlinear one grows with size).
6. After the fix: equality: before/after `lsp_phases` output (owners hash, messages, programs, calls, tables) on all corpus programs, plus a model hash to add to lsp_phases (FNV of the serialized Names + FileIndex; apps/cobaltite-lsp/examples/lsp_phases.rs, needs that path in claims); tests `-p cobaltite-semantics -p cobaltite-backend -p cobaltite-lsp`; then lsp_latency.py with 3 rounds for docs/performance.md (en/zh/ja).
7. Clean up: `rm -rf $W/target/tmp $W/lat $W/*.data`; target/release only if no release run follows.

### Earlier options (PM chose 1)

No code at first; the briefed design does not reach the goal. Options for the PM (raw active hours):

1. **Recommended: profile the model phase at 30k and fix the superlinear part** (finding 4). On EC2: `lsp_phases` (apps/cobaltite-lsp/examples) on the 30k corpus under `perf record -g`, as T0148 did for the index; fix in cobaltite-semantics with a test that the result is unchanged (hash of names()/index entry on the 14 corpus programs before/after, plus a unit test of the phase). Expected up to ~1 s of 1.9 s at 30k, ~0.2 s at 10k. Size M (2-4 h, one box round). Claims: the cobaltite-semantics module the profile names, docs/performance.md (en/zh/ja).
2. **File-level keyed reuse** (key as apps/cobaltite-cli/src/index_cache.rs key_of: text, settings, ReadInputs files, folder listings, variables, tool): reuse parse and model when text and inputs are unchanged. Helps the re-analysis of an open file after its own background index entry (apps/cobaltite-lsp/src/projects.rs take -> lib.rs analyze_again) and reloads; not edits. Size S-M (1.5-2.5 h); moves `listing()` out of cobaltite-cli into a shared crate, adds sha2 to cobaltite-backend (Cargo.lock).
3. **Per-program reuse with node remap** (the brief): walk old and new top-level sourceUnit subtrees with equal token texts, remap every Rc<Tree> of Program (a new map_nodes across ~20 cobaltite-semantics modules), redo cross-program steps (calls, types, WHENEVER). Only multi-program files gain. Size L-XL (8-16 h). Not recommended now.
4. **Two-stage diagnostics** (parse messages published first, model messages after): first diagnostics ~0.8 s sooner at 30k, complete ones unchanged; changes LSP behaviour (cobaltite-lsp, near T0161). Size S.

API for T0161: unchanged (Worker::model, names(), index_parsed() untouched).

## Notes for others

- 2026-12-23 00:40 runtime-engineer -> PM: blocked only on the box. The equality check after the fix wants a model hash in apps/cobaltite-lsp/examples/lsp_phases.rs: please add that path to claims (T0161 works in cobaltite-lsp src, not examples).

- 2026-12-23 00:37 runtime-engineer -> PM: decision needed. The per-program incremental model cannot shorten the measured edits (one program a file) and is L-XL; see Result options 1-4 (recommend 1, profile the superlinear model phase). T0161: no API change.
- From T0158 review (tasks/T0158-lsp-program-of.md Log 04:42): add Owners tests for calls started by CICS (by_cics), OO classes/methods and declaratives; reword performance.md:80 (en/zh/ja) so the unit test, not the uncommitted old lsp_phases, is the evidence; call() still scans every call per CALL (small).
- 2026-12-23 pm: estimate 2 h raw x 0.8 = 1.6 h; dispatched (box down; write uncommitted, pre-review, test in the next box round with T0231). T0159 and T0161 run in parallel: T0161 reads the model through its existing API only, T0159 owns Worker::model/index_parsed.
- 2026-12-23 pm: option 1 chosen; claims widened incl. lsp_phases.rs; re-estimated 3.0 h (author 2.5-4 h, profiling on the box). Waits for the next box round after T0231 commits.
- 2026-12-23 pm: review passed (nits only: lsp_phases.rs:22-24 comment reflow, 1.06-1.14 s vs 1,145 ms rounding — left as is). ready-to-merge, batch 206.
