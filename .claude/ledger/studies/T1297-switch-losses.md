# What the switch loses, and what the server does not answer yet

Tried 2027-01-01 with a copy of the server and data of 8790 through `switch-table` and `switch`, all pages compared with 8771.

## Must be right before the switch (server, table)

1. The reason of 受阻 (`wait_reason:`) is lost: 22 of 27 say "未写原因", and "等您处理" is empty (T1332, T1373).
2. The actual hours of each sub-task are lost (T1318: 0.3, 0.9, 0.8 h); the sum of the issue stays.
3. Who did 合并 and 文档检查 of a delivery is lost (B308-2, B308-4, B309-2, B309-4).
4. 11 sub-tasks go from 进行中 to 待办 (T1339-3, T1207-4, T1314-3). Decision: a sub-task whose work has begun (task `running`, its stage the open one, time recorded or a hand-in returned) stays 进行中, also when nobody is assigned.
5. The branch of a delivery is missing; B309-3 stood in 待办 although it runs.
6. 受阻 set on the board is written to the ledger as `state: blocked` (with `wait_reason:`), else gate.py, wake.py and score.py do not see it.
7. `switch` reads compare.tsv, as DESIGN 11.5 says, and `batches.tsv` becomes read-only with the rest.

On the evening itself (SWITCH.md): right after a push; `--next batch310` or later; an issue in merge-queue with an open review is settled in the files first. T1209 and T1280 have no gates of their own (part of T0702; a change of docs) and T1386 is a tool task: explained, word of the PM.

## Answers missing

- /api/resolve, /api/file, /api/commit: 1662bbba71 (in review). Knowledge and search: t1297-1g2.
- /api/people: members, slices a and c.
- /api/burn (燃尽图, 新增与完成, 累积流量图) and the other views for the PM: with the views, in Rust.

## Speed

- /api/backlog takes `most` up to 1000 in one answer; the list is worked out once, not once for each part.
- A tag made of the last change and the state of the files for every list; 304 before anything is worked out.
- /api/users gives members only (842 KB today, 2,205 of 2,212 are old names).

## Before against after, all pages (runtime-engineer, 07:30)

A copy of the ledger with t1297-all 08525a9b9e, `nobody` for every open duty. Board, backlog (all), 时间线, the charts, WBS, members, and the pages of 88 issues and deliveries in work, blocked, in merge-queue or just closed. States of all tasks, reasons of 受阻, hours, branch and who joined are the same; one file changed (T1386). What differs:

| Difference | Reason |
| --- | --- |
| No holder at 8 tasks; they count as waiting under 负荷 | The table said `nobody`; a member named there is the holder |
| Notices about the files are gone (6 of 314) | They compare with files which do not rule any more |
| Members are free since the switch, not without a state | They have one from the switch on |
| Who joined and read 309 stands as a hand-over in the events | It is a row now |
| Bars of 时间线: hours lie at the task which the line names (T1306, T1297); the open bar goes with the holder (T1207, T1232, T1338, T1395) | The kind of the line counts, no longer the role alone |
| T1386: 0.05 h left | The word of the PM without passes: its tasks are done, not merged |
| 完成 has one card less; machines, last hundredths of hours | The time between the two readings; order of adding |
