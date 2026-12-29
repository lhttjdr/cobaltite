---
id: T1132
title: Graph - data flow causes which tests/flow/known.tsv still lists
short: 数据流图：清单里剩下的缺失
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree:
branch:
depends: [T0880]
claims: []
progress: 0
batch: 297
---

## Brief

apps/cobaltite-cli/tests/flow/known.tsv lists defects of the graph as known: sqlda, lob-locators, cics-below, address-of, returning at GOBACK, initialize (FASTINIT), depending-on, reports, debugging. Correct each in the graph (uses/reach as run does), remove its line, add a row DFL-... to design/cases; what the graph cannot know is told as unknown (page and test). Also: docs/using does not tell graph users of the new edges of batch 296 (GEN-SQLCA fields, SORT-RETURN, DECLARE, LENGTH IN, EXEC DLI LENGTH/KEYS, CD). Start: tasks/T0880-*.md, last section.

## Log
- 2026-12-29 PM: decisions on studies/T1132.md: this task is slice 1 (lines 18, 19, 23, 28, 29) and the comparison (the 15 entries that are no graph defects); the slices "count behind a table", "debugging, RETURNING, CICS", "SORT status, screens, ACCEPT, FASTINIT, signs" and the guide are T1123. USE FOR DEBUGGING is told in unknown, without edges; RETURNING of IBM is PASSES with back; ACCEPT without UPDATE after a search.

- 2026-12-29 23:59 task-investigator: study written, studies/T1132.md; no code, no design, no commit. All 38 entries still so; 15 are limits of the comparison.

## Time

- 2026-12-29 23:43 → 2026-12-29 23:59 task-investigator (study)

## Result

## Notes for others
