# T1297: API on 8790 against web/dev/ledger.py on 8771, 2027-01-01 02:12

To correct in the API (old = 8771, right; new = 8790):

1. At work and missing: T1135-4, T1207-3, T1228-3, T1278-3, T1305-4: 进行中 with an agent that writes now; new says 待办, no holder. T1272-3: begun by an agent, now nobody: 进行中 with 无人.
2. Deliveries: B309 missing, so `delivery` is null at T1150, T1156, T1178, T1268, T1276, T1277, T1286, T1316, T1318, and no link 包含于. B308-2 合并 and B308-4 文档检查 are 完成, B308-3 集成测试 进行中 since 00:01 (`## Tasks`). Priority of a delivery: high.
3. `flag.reason`: `wait_reason` of the frontmatter is not read (22 issues).
4. `sprints`: 2026-12-31 stands as `running` though no sprint was begun. By 4.4 the first is that of the first goal: 2027-01-01 next, 2027-01-02 planned.
5. `events[].round` null; `tasks[].worked_h` null everywhere: from the lines of "## Time" that name the kind (11.1); T1318-1 19 min, T1318-2 53, T1318-3 47.
6. The notice "工时只记在事项上" goes with 5.

Right as the API has it: old "(open)" lines do not make a task 进行中; T1297 进行中; `returned` at the task at fault; dropped studies of T1168 and T1286; issues pushed within 24 h on the board (folded, last).
