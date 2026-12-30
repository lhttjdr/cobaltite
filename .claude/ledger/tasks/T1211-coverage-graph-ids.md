---
id: T1211
title: "Coverage and graph give different ids to the statements of a SEARCH with AT END"
short: "覆盖率与流程图：SEARCH AT END 的语句编号不一致"
state: running
priority: high
size: S
estimate_h: 1.5
depends: [T1189]
claims: [crates/cobaltite-semantics/src/flow.rs, crates/cobaltite-graph/src/lib.rs, crates/cobaltite-ir/src/statements.rs, crates/cobaltite-ir/src/lower.rs, apps/cobaltite-cli/src/ids.rs, apps/cobaltite-cli/src/coverage.rs, crates/cobaltite-native/src/coverage.rs, apps/cobaltite-cli/tests/three_ways.rs, docs/execution/coverage.md, design/coverage.md]
branch: t1211-ids
worktree: /home/demo/Workspaces/koopa-rs-t1211-ids
progress: 60
batch: 302
updated: 2026-12-30 13:29
---

## Brief

COV-010 (defect): coverage numbers WHEN before AT END, the graph follows the text, so statement:S//MAIN#3 is another statement in each; who joins both (AI loop, indexer) is misled. One numbering for all readers (coverage, graph, lint, LSP, unit test); look at every statement whose phrases are lowered in another order than the text.

## Time

- 2026-12-30 13:39 → (open) T1189/T1211 author

## Cases (P2: which statements coverage numbered otherwise than the graph)

| Case | Coverage on t1189-coverage | Graph |
| --- | --- | --- |
| SEARCH, SEARCH ALL with AT END | WHEN before AT END | text order |
| a statement in a section before its first paragraph | `PROG/SEC#1` | `PROG/SEC/#1` |
| a copybook copied twice in one paragraph: what follows | the second copy has no number | each copy has its own |
| a debugging section without WITH DEBUGGING MODE | not numbered, other paragraphs unaffected | numbered |
| IF, EVALUATE, READ, CALL, SIZE ERROR, inline PERFORM, declaratives, WHENEVER | same order | text order |

## Log

- 13:55 one place numbers: `Flow::statements_in_text` (semantics), read by the graph and, through `Statement::number`, by coverage. Ids of the graph stay as they are.
- 13:55 beside it: `added` (cli and native) joined two files by the order of their lists. A file of `coverage jacoco` lacks what is not known, so counts went to other statements (reproduced: merge of java.json and run.json in ~/.cobaltite/scratch-moved/T1189/one). Now joined by id, case and place; a file with other ids for the same places is kept beside.
