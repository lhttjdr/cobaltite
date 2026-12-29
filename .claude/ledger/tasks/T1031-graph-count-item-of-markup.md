---
id: T1031
title: Graph: JSON and XML statements read the count item of a variable table
short: 图：JSON/XML 未记录计数项读取
state: running
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t1059-t1031
branch: t1059-t1031
depends: [T0989]
claims: [crates/cobaltite-graph, crates/cobaltite-semantics]
progress: 75
batch: 295
---

## Brief

JOD-035: the graph does not show the item of DEPENDING ON as read by JSON GENERATE, JSON PARSE and XML GENERATE. Rows first; look at the other statements with a group that holds such a table (MOVE, DISPLAY, WRITE, CALL USING, SORT) in the same go.

## Log

- 2026-12-29 11:47 pm: written, joined into the data flow tree of T0880 (agent aee1f359a2476d442).

- 2026-12-29 11:44 runtime-engineer: code, cases and docs written in koopa-rs-t1059-t1031 beside T1059, uncommitted; nothing compiled or tested; waits for a machine

## Time

- 2026-12-29 11:43 → 11:44 runtime-engineer

## Result

In the graph every statement which uses a group with a table with OCCURS DEPENDING ON reads the item of DEPENDING ON, implicitly (HRLHLHPDF40F): MOVE, DISPLAY, WRITE, STRING, JSON, XML, CALL BY CONTENT, SEARCH and SORT of the table; not where the item is in a group that only receives, nor BY REFERENCE. `check` and `lint` are untouched. Open: an item behind such a table, whose place the count tells with ODOSLIDE.

## Cases

JOD-035, DFL-064 and 204 are ok now; new DFL-603 to 606.

## Notes for others
