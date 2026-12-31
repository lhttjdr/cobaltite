---
id: T1209
title: "Two SELECTs of one run on an indexed file lose the first REWRITE without a word (IBM, ISO:1985; GC as cobc)"
short: "同一程序用两个 SELECT 打开同一索引文件丢更新"
batch: -
state: merge-queue
priority: high
size: S
estimate_h: 2
sprint: 306
from_sprint: 303
parent: T0702
depends: [T0702]
claims: []
progress: 100
updated: 2026-12-31 18:56
kind: code
phases: [study, design, code, unit]
---

## Log
- 2026-12-30 16:26 runtime-engineer: review 1 answered with T0702 (same patch): FBR-195, 196, 198, 201, 202; matrix written.
- 2026-12-30 16:07 runtime-engineer: second commit of t0702-locks, FBR-151 to 158, 181 to 188, 190 to 194, green in the precheck of 89c06be75 (two_runs 148/148). MADE gives no status, only the order of the keys: without it FBR-184 is red. Waits for the command in the task file of T0702. selfcheck/T1209-points.md is missing, gate.py needs it.
- 2026-12-30 13:53 internal-designer: designed with T0702 (branch t0702-locks): design/files-between-runs.md "Other dialects: two SELECTs of one run", rows FBR-149 to 158. IBM: one control block structure for one ddname is the default (SC23-6855-02 p. 194); ISO: IX-33. One store for both; GC stays as cobc.

## Brief

studies/T0702.md, section Feasibility; designed together with T0702 (the lock inside one run).
- 2026-12-31 15:30 runtime-engineer: code done with T0702 at 461123eb7, precheck ok. gates.tsv has no study or design pass of T1209 (designed with T0702).
- 2026-12-31 15:30 pm: designed, coded and tested together with T0702 on t0702-locks (461123eb7). It has no gates of its own: the reviews of T0702 cover it, and it is closed with T0702.
- 2026-12-31 23:14 pm: no gates of its own: designed, coded, reviewed and tested as part of T0702 (same patch, rows FBR-149 to 158, 195 to 202). Goes with delivery 308 and is closed with T0702.
