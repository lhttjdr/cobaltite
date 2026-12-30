---
id: T1211
title: "Coverage and graph give different ids to the statements of a SEARCH with AT END"
short: "覆盖率与流程图：SEARCH AT END 的语句编号不一致"
state: ready-to-merge
priority: high
size: S
estimate_h: 1.5
depends: [T1189]
claims: [crates/cobaltite-semantics/src/flow.rs, crates/cobaltite-graph/src/lib.rs, crates/cobaltite-ir/src/statements.rs, crates/cobaltite-ir/src/lower.rs, apps/cobaltite-cli/src/ids.rs, apps/cobaltite-cli/src/coverage.rs, crates/cobaltite-native/src/coverage.rs, apps/cobaltite-cli/tests/three_ways.rs, docs/execution/coverage.md, design/coverage.md]
branch: t1211-ids
commits: [c486444a7, 99e678d3c, d45418477, 84a30568e]
actual_min: 42
worktree: /home/demo/Workspaces/koopa-rs-t1211-ids
progress: 100
batch: 302
updated: 2026-12-30 14:21
---

## Brief

COV-010 (defect): coverage numbers WHEN before AT END, the graph follows the text, so statement:S//MAIN#3 is another statement in each; who joins both (AI loop, indexer) is misled. One numbering for all readers (coverage, graph, lint, LSP, unit test); look at every statement whose phrases are lowered in another order than the text.

## Time

- 2026-12-30 13:39 → 14:21 T1189/T1211 author (42 min, with the cut of T1189)

## Cases (P2: which statements coverage numbered otherwise than the graph)

| Case | Coverage on t1189-coverage | Graph |
| --- | --- | --- |
| SEARCH, SEARCH ALL with AT END | WHEN before AT END | text order |
| a statement in a section before its first paragraph | `PROG/SEC#1` | `PROG/SEC/#1` |
| a copybook copied twice in one paragraph: what follows | the second copy has no number | each copy has its own |
| a debugging section without WITH DEBUGGING MODE | not numbered, other paragraphs unaffected | numbered |
| CALL, INVOKE with ON EXCEPTION and NOT ON EXCEPTION | NOT ON EXCEPTION first | text order |
| every other statement with a pair of phrases, the NOT phrase written first | the NOT phrase last | text order |
| a declarative section, statements before its first paragraph | USE not counted | USE is #1 |
| IF, EVALUATE, READ, inline PERFORM, WHENEVER | text order | text order |

## Log

- 13:55 one place numbers: `Flow::statements_in_text` (semantics), read by the graph and, through `Statement::number`, by coverage. Ids of the graph stay as they are.
- 13:55 beside it: `added` (cli and native) joined two files by the order of their lists. A file of `coverage jacoco` lacks what is not known, so counts went to other statements (reproduced: merge of java.json and run.json in ~/.cobaltite/scratch-moved/T1189/one). Now joined by id, case and place; a file with other ids for the same places is kept beside.
- 2026-12-30 14:21 found by the comparison of run and compiled: a debugging section which is a comment had in a compiled program the count of probe 0; corrected (COV-025).

## Notes for others

- COV-023 (defect, older): a copybook copied twice in one program is one statement in coverage, with the id of its first copy: that id has a count although only the second copy ran. To give each copy its own changes what T1221 rests on, so it was left for a decision.
- Red on main 2db7fdb57 without this task: three_ways::no_other_program_of_the_tests_has_text_before_it, by tests/program_address.rs::addresses_of_what_is_hardly_a_program_….

## Result

- 2026-12-30 14:21 c486444a7, 99e678d3c, d45418477: one numbering for graph and coverage; no id of the graph changed.
- 2026-12-30 14:33 review 1 corrected in 84a30568e, submitted.
