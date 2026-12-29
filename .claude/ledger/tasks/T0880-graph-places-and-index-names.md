---
id: T0880
title: Data flow - overlap by place, group writes, INITIALIZE, index-names, screens, DEPENDING ON
short: 数据流：重叠、INITIALIZE
after: [T0879]
state: review
priority: high
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0880-tree
branch: none (detached on b810e5993)
depends: [T0878]
claims: [crates/cobaltite-graph/src/data.rs, crates/cobaltite-semantics/src/uses.rs]
size: L
estimate_h: 4
actual_min: 49
progress: 75
updated: 2026-12-29
---

## Brief

Defects 5, 8, 11, 12, 13, 17, 22, 23, 24, 25 of T0871 (`tasks/T0871-audit-dataflow.md`, "## Defects": program, expected edges and page of each). The indexer of the user reads these edges.

- Correct the cause in the uses and the flow, not in the export; `check` and `lint` read the same uses: look at what changes there and test it.
- Done for a defect: its `defect` lines in apps/cobaltite-cli/tests/graph/cases/expected.tsv and design/cases/dataflow.tsv are `ok`, with the neighbour cases added; docs/ai/graph-export in three languages say what holds. An expectation which turns out wrong by its page is corrected with the page named.
- What stays unknown is told in `unknown` of the output, never silent.
- A change of the output raises the version of the format if docs/ai/graph-export asks for it, so that the incremental index is built again.
- High ones first, one commit for each defect.

## Cases

design/cases/dataflow.tsv.

## Log
- 2026-12-29 11:35 runtime-engineer: defects 5, 12, 13, 17 and the subscripts and parts of 22 written, with rows, tests and docs; NOTHING compiled or tested (no machine); patch, not committed
- 2026-12-29 12:10 runtime-engineer: the one tree with T1074, T0987, T1029, T0880, T1059, T1031 is quiet. Nothing in it compiled or tested. The `unquoted` places are left to T1087.

## Time

- 2026-12-29 11:22 → 11:35 runtime-engineer (13 min)
- 2026-12-29 11:34 → 12:10 runtime-engineer (36 min)
- 2026-12-29 12:12 → (open) runtime-engineer

## Result

**The tree: `/home/demo/Workspaces/koopa-rs-t0880-tree`**, detached at b810e5993 = batch294 (569d9b11d) + T1074 (38f3b7635) + the research commits which T0987 and T1029 need (5559e3ed1). All the rest is uncommitted and was NEVER COMPILED. koopa-rs-t0880-overlap, -t0987-p64, -t1029-odo and -t1059-t1031 are superseded.

The same as patches, in this order on b810e5993, in `/home/demo/.cobaltite/patches/batch295/t0880-tree/`: `1-t0987.patch`, `2-t1029.patch`, `3-t0880-t1059-t1031.patch` (git trees 9bc381fd0, 48ee31bc9, 9567fc9a6; applied one after the other they give the tree). T0880, T1059 and T1031 are one patch: they share counts.rs, the notation of graph_cases and lib.rs. To be split only if each part is compiled on its own.

What T0924 needs: `crates/cobaltite-semantics/src/return_code.rs`; properties `sets_return_code` on the CALL and `hands_on_return_code` on the outermost program; `unknown: ["register"]` on the MF register shared with a contained program; line kind `code` in expected.tsv; FORMAT 24.

### Expected, not run

All rows marked `ok` here are by hand from the pages; no machine has shown them: DFL-002 to 006, 008 to 010, 012, 013, 035, 063 to 067, 069, 071, 072, 074, 077, 128, 169, 183, 204, 211, 213, 586 to 606, 610 to 639, 761 to 767, JOD-035, MLT-067, and those of T0987 and T1029 (their files). With the old binary only the run was seen as witness: DFL-628, 634, 635.

DFL-585 of T1059 is now DFL-602 (batch294 has another 585).

### Left

- Still `defect`: DFL-068, 075; 048, 050 to 062, 101 (options of CICS); 289 (USE GLOBAL: the reach is missing, but told as `use-global`).
- Report Writer and the other special registers (T0924).

### Not in the tree: the two places with `unquoted`

T1087 (koopa-rs-t0758-t1087, reviewed) has the same change of prototypes.rs and called_as.rs, with CALLS-686 and 689. A second one was written and taken out again.

### Ids to settle before the merge

- MDR-556 to 560 are taken twice: T0987 (this tree) and T1006 (koopa-rs-t1006-directives, koopa-rs-numbers-directives-295).
- T0758/T1087 change graph_cases.rs, semantics build.rs and lib.rs, ir calls.rs, micro_focus_prototypes.rs, java tests/sql.rs, docs/ai/graph-export and the compatibility README too: compare both sides there.

### The common run

W=/home/demo/Workspaces/koopa-rs-t0880-tree; R=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh; M=<machine>

1. `$R $M $W 'cargo check --locked --workspace --tests'` (errors and warnings)
2. `$R $M $W 'cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-semantics -p cobaltite-ir -p cobaltite-interp -p cobaltite-java -p cobaltite-graph -p cobaltite-backend -p cobaltite-lint -p cobaltite-llvm -p cobaltite-native'` (has `--test objects` and `return_code_of_a_size_not_told_hrcdrhcdir5s` of Java, `design_cases`, `manual_pages`, `docs_contents`)
3. `$R $M $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test graph_cases --test graph --test calls --test call_cases --test check_for --test guide_directives --test lint --test lint_file --test json --test rules --test analyze_sources --test flow_trace --test with_data --test library_routines --test compile --test file_cases --test unit_test'`
4. `$R $M $W 'export KOOPA_JAVA=$HOME/koopa; COBALTITE_GOLDEN=full cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways -- --include-ignored --skip three_ways_worker --nocapture'` (with the programs return-code-untold-mf, -function-mf, -set-mf; look for `Skipped` and for a `0:0` which T1074 made a real place)
5. apps/cobaltite-cli/tests/graph/*/expected.jsonl change: regenerate and read each difference by hand against the rows, never take them over unread.
6. Time and memory of `cobaltite graph` of the largest program, before and after (more bits for each item).
7. After it is green: MDR-556 names the three compile programs and the Java test, with `yes` for compiled and java; commits in the order of the patches; `$R $M $W 'tools/dev/precheck.sh 569d9b11d'`.

## Added by the PM

Defect 15 of T0873: XML PARSE performs its processing procedure once in the flow, so what one event leaves does not reach the next.
