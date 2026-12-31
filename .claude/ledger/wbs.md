# WBS: what work exists (scope, slices, size, dependencies)

This file is the **work breakdown structure**, separate from the board (`board.md`, the web board, `wake.py`).
The WBS says **what work exists and how it is cut**: a tree of any depth (user, 2026-12-31: no fixed number of levels). Every node has a `parent:` (empty at the root); a node is either a grouping node (epic, feature, sub-feature, ...) or a task (T####, leaf that is dispatched and runs the loops). A task's sub-tasks are its loops — 调查 study, 设计 design, 实装 code, 测试 unit — and each may be broken down further the same way (`wbs.py` renders them from `gates.tsv` into `wbs-tasks.md`). It holds estimates, dependencies and claims. The board says **where each card stands now** in flow only: todo / doing / blocked / merge-queue（确认中）/ done, with sub-tasks shown as a checklist on the card, never as a state. The shared key is the task id (T####).

Rules:
- Every top node has rows here: its children (T#### or "to be cut"), estimate, depends, and whether the child is cut yet. Any node can have children (unlimited depth); a task file carries `parent: T####`.
- A slice is cut from an epic here (with new-task.py) before any agent is dispatched on it; the task file then carries
  `epic: T####`.
- The board, `wake.py`, the burn chart and `progress.py` read task states; they never hold decomposition.
- A `WBS-GAP`: an epic whose slices are all done but whose remaining scope has no task — cut it at the next planning round.

## Epics and slices (2026-12-31)

| Epic | Scope | Slices cut (state) | Next slices to cut | Estimate left |
| --- | --- | --- | --- | --- |
| T0918 | audit: XML/JSON, threads, JVM | T1290 threads slice 1 (parent T0918, merged 305) | slices 2-6: XML/JSON, JVM, ... | 20-30 h (to size at cut) |
| T0955 | Pro*COBOL SQL points settled by examples | T1289 SELECT INTO host tables slice 1 (parent T0955, in next) | slices 2-4, USQ053 point | ~12 h |
| T1156 | shared storage: overlap rule, one root | T1287 slice 2a (parent T1156, in next) | slices 2b, 3 | ~8 h |
| T1181 | Hitachi execution rules after T1251 | T1251 lines 7+8 slice 1 (parent T1181, in next) | slices S2, S3 and the rest (9 slices) | ~20 h |
| T1144 | MF FUNCTION-ID: conditions, EVALUATE, receivers | T1144 slices 1+2 (design), T1292 slices 5+6, T1293 row 287 point | coverage MUF-248 (separate task) | T1144 4.5 + T1292 4 + T1293 2.5 |
| T1047 | MF FUNCTION-ID: recursion and Java | T1047 S1+S2 (study passed), T1294 S3 Java | MUF-170 RECURSECHECK (needs browser search) | 9.5 + 9 |
| T1134 | MF CHAIN / CHAINING | T1134 S1 (ready-to-merge) | S1j Java parity, S2 USING forms, S3 analysis/lint, S4 evidence | ~8 h |
| T1251 | Hitachi execution lines 7+8 | T1251 S1 (ready-to-merge) | S2/S3 later per design | to size at cut |

## Open epics in the ledger (blocked until their next slice is cut)

- T0918, T0955, T1156, T1181: blocked in the task files while the slice table above names the next cut.
- T1139: design passed; code waits for T1268 in next.
- T1125: design passed; code review 2 patch not applied.

## Parent-child edges of tasks (the tree table and the gantt tree read `parent:`)

| Parent | Children (T####) |
| --- | --- |
| T0918 | T1290 |
| T0955 | T1289 |
| T1156 | T1287 |
| T1181 | T1251 |
| T1251 | T1291 |
| T1155 | T1288 |
| T1223 | T1236 (done), T1286, T1150 |
| T1187 | T1271 (done), T1262 |
| T1144 | T1292, T1293 |
| T1047 | T1294 |

More edges are added when a slice is cut from its parent (the parent is written in the task file's `parent:` at cut time).
