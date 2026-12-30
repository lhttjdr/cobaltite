---
id: T1141
title: MQI, DL/I and OpenTP1: only the bytes a CALL names have to be known (BufferLength, segment length)
short: DL/I：只检查实际用到的字节
state: running
priority: high
size: S
estimate_h: 2.5
owner: runtime-engineer
worktree:
branch:
depends: [T1009]
claims: []
progress: 0
batch: 302
---

## Brief

By reading (T1009): MQPUT, MQGET, DL/I and OpenTP1 need their arguments known whole and ignore BufferLength, so a large buffer filled in part is refused, a valid program. Extend the table of routines of T1009 (Executed::parameters: reads, writes, count argument, address) to them, run, compiled and Java; lint and graph get the answers by the same table (T1017, T1139). Input: ~/.cobaltite/patches/batch297/t1017/routines-for-t1009.tsv; the 40 programs of OpenTP1 are not classified there yet. Loops of README, Stages.

Change with it the rows LKP-153 and DFL-834 of T1017: MQGET with a length within the item no longer gives the buffer away.

## Log

- 2026-12-30 13:18 feasibility-checker: study PASSED for slice A (DL/I) with four corrections for the design; points P1 to P14 in selfcheck/T1141-points.md.

- 2026-12-30 13:15 task-investigator: study corrected, second version: DL/I first with its whole table (22 programs tried, 5 compiled), MQINQ by its selectors, output-only fields, stub libmqic_r.so loaded by the unchanged loader (whole program with the feature mq not tried). Estimate 6 h (2.5 DL/I, 3.5 MQI), not 3.5. Three decisions in section 8.
- 2026-12-30 13:07 feasibility-checker: study RETURNED, 3 refuted, 3 missing: studies/T1141.md, Feasibility.

- 2026-12-30 13:01 task-investigator: study written: studies/T1141.md, selfcheck/T1141-points.md. The refusal is reproduced for MQPUT and CBLTDLI; 4 slices, about 9 h, not 3. Two decisions for the PM.

## Time

- 2026-12-30 12:48 → 13:01 task-investigator (study of T0614 and T1141 together, 13 min)
- 2026-12-30 13:08 → 13:15 task-investigator (correction of the study, 7 min)

## Result

## Notes for others

## Cut and decisions (PM, 2026-12-30)

This task: slices 1 (MQI) and 2 (DL/I) of studies/T1141.md. OpenTP1 is T1179, lint and graph T1180. Bytes behind the message of MQGET stay unknown (8.2 a).
- 2026-12-30 13:15 pm: study returned (section Feasibility, 6 points). Slice 2 (DL/I) first.
- 2026-12-30 pm: this task is slice A (DL/I) only, before slice 2 of T1182. MQI: T1207. Decisions: 1 and 2 as recommended; 3 is T1206.
