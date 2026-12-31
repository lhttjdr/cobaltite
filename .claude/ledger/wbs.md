# WBS: what work exists (scope, slices, size, dependencies)

This file is the **work breakdown structure**, separate from the board (`board.md`, the web board, `wake.py`).
The WBS says **what work exists and how it is cut**: Level 1 epic (a goal or audit) -> Level 2 feature/scope (one behaviour area) -> Level 3 slice (a task T#### that runs the four loops) -> Level 4 sub-tasks of a task: 调查 study, 设计 design, 实装 code, 测试 unit and the review of each (user, 2026-12-31: a task has sub-tasks for investigation, implementation, testing and so on). Each sub-task has its own owner and state (todo/doing/done, returns counted) read from `gates.tsv` by `wbs.py`, which writes `wbs-tasks.md`; they are never board states. It holds estimates, dependencies and claims. The board says **where each card stands now** in flow only: todo / doing / blocked / merge-queue / done, with the WBS steps shown as a checklist on the card, never as a state. The board also shows agent, age and alarms. The shared key is the task id (T####).

Rules:
- Every epic has rows here: its slices (T#### or "to be cut"), estimate, depends, and whether the slice is cut yet.
- A slice is cut from an epic here (with new-task.py) before any agent is dispatched on it; the task file then carries
  `epic: T####`.
- The board, `wake.py`, the burn chart and `progress.py` read task states; they never hold decomposition.
- A `WBS-GAP`: an epic whose slices are all done but whose remaining scope has no task — cut it at the next planning round.

## Epics and slices (2026-12-31)

| Epic | Scope | Slices cut (state) | Next slices to cut | Estimate left |
| --- | --- | --- | --- | --- |
| T0918 | audit: XML/JSON, threads, JVM | T1290 threads slice 1 (merged 305) | slices 2-6: XML/JSON, JVM, ... | 20-30 h (to size at cut) |
| T0955 | Pro*COBOL SQL points settled by examples | T1289 SELECT INTO host tables slice 1 (ready-to-merge) | slices 2-4, USQ053 point | ~12 h |
| T1156 | shared storage: overlap rule, one root | T1256 (305), T1287 slice 2a (ready-to-merge) | slices 2b, 3 | ~8 h |
| T1181 | Hitachi execution rules after T1251 | T1251 lines 7+8 slice 1 (ready-to-merge) | slices S2, S3 and the rest (9 slices) | ~20 h |
| T1144 | MF FUNCTION-ID: conditions, EVALUATE, receivers | T1144 slices 1+2 (study re-check), T1292 slices 5+6, T1293 row 287 point | coverage MUF-248 (separate task) | T1144 4.5 + T1292 4 + T1293 2.5 |
| T1047 | MF FUNCTION-ID: recursion and Java | T1047 S1+S2 (study re-check), T1294 S3 Java | MUF-170 RECURSECHECK (needs browser search) | 9.5 + 9 |
| T1134 | MF CHAIN / CHAINING | T1134 S1 (ready-to-merge) | S1j Java parity, S2 USING forms, S3 analysis/lint, S4 evidence | ~8 h |
| T1251 | Hitachi execution lines 7+8 | T1251 S1 (ready-to-merge) | S2/S3 later per design | to size at cut |

## Open epics in the ledger (blocked until their next slice is cut)

- T0918, T0955, T1156, T1181: blocked in the task files while the slice table above names the next cut.
- T1139: design passed; code waits for T1268 in next.
- T1125: design passed; code review 2 patch not applied.
