---
id: T1211
title: "Coverage and graph give different ids to the statements of a SEARCH with AT END"
short: "覆盖率与流程图：SEARCH AT END 的语句编号不一致"
state: running
priority: high
size: S
estimate_h: 1.5
depends: [T1189]
claims: []
progress: 0
batch: 302
updated: 2026-12-30 13:29
---

## Brief

COV-010 (defect): coverage numbers WHEN before AT END, the graph follows the text, so statement:S//MAIN#3 is another statement in each; who joins both (AI loop, indexer) is misled. One numbering for all readers (coverage, graph, lint, LSP, unit test); look at every statement whose phrases are lowered in another order than the text.
