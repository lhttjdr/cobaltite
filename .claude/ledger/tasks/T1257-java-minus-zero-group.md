---
id: T1257
title: "Java, Micro Focus: a zero with a minus sign from the VALUE of its group loses the sign"
short: "Java：组的初值带负零时丢掉负号"
state: running
priority: high
size: S
estimate_h: 3
depends: [T0614]
claims: []
batch: 304
branch: t1257-code
worktree: koopa-rs-t1257-code
progress: 25
updated: 2026-12-30 20:06
---

## Brief

On main with plain --dialect MF: Java shows '    0' where run stops at UAR022 (row HIT-199, defect). Which readers of such bytes in Java do the same (MOVE, DISPLAY, compare, by group, REDEFINES, file)?

## Time

- 2026-12-30 18:12 → 18:39 task-investigator (T1257, T1258, T1227, T1188 in one session)
- 2026-12-30 18:40 → 2026-12-30 19:26 feasibility-checker (from the first trial; check and design of T1257, T1258, T1227, T1188 in one session)
- 2026-12-30 19:29 → 2026-12-30 20:00 feasibility-checker (round 2 of T1257, T1258, T1227 in one session)
- 2026-12-30 20:03 → (open) java-engineer (code of T1257, then T1258, in one session)

## Log

- 2026-12-30 18:39: study: two roots. assigned.rs:122 (field by its value loses the sign; also `000000+` for `000000-` without an edited item) and areas.rs:301 (group with an unused REDEFINES in it loses a VALUE that is no number, MF, IBM, GC). Not cured by 302/303. 1 h, one slice with T1258. Decision D1. studies/T1257.md, selfcheck/T1257-points.md, T1257-matrix.tsv.
- 2026-12-30 19:24: study passed (section 9). Design: design/shared-storage.md "Java: which numbers need the bytes of their VALUE", SHS-141 to 145, HIT-200 to 204; programs selfcheck/T1257-programs.txt, results of today selfcheck/T1257-logs. Two commits, the lost data first. For the code: the lines `told` and `control` of selfcheck/T1257-design.tsv.
- 2026-12-30 20:00: round 2: P12 to P14: third case, a redefinition longer than the first description (SHS-146 to 150), found and bounded by 747 programs x 3 dialects, no fourth; three commits for the code, 1.5 h.
