---
id: T1226
title: "READ INTO: a group into a JUSTIFIED item is aligned left, MOVE of the same group right"
short: "READ INTO：组项目送入 JUSTIFIED 字段对齐方向错"
state: running
priority: high
size: S
estimate_h: 1.25
depends: [T0948]
claims: []
worktree: /home/demo/Workspaces/koopa-rs-t1226-justified
branch: t1226-justified
batch: 304
progress: 35
updated: 2026-12-30 19:42
---

## Brief

FILES-326, 329, 332 pin it. A group move is an alphanumeric move (LR 6.5 p. 418; HRLHLHPDFA02), JUSTIFIED aligns right (p. 203). IBM, MF, HOSTFD, ISO; NOIOCONV not tried. Cause as_group(to) in got_record. docs/using/read-into.md:14 in en, zh, ja.

## Log

- 2026-12-30 18:49 task-investigator: study written: studies/T1226.md, points, matrix. Any record, not only a group; also NOIOCONV with READ INTO and WRITE FROM. One slice, 1.25 h. Handed in at the gate, 18:52.
- 2026-12-30 19:26 feasibility-checker: Study checked: compiled and Java tried here; Java of main puts a short record wrong (····12··), the code of T0948 right by reading. A fourth row pins the old side: FILES-262. Design: design/files.md, "JUSTIFIED counts for these group moves too"; rows 262, 326, 329, 332, 1270 to 1279. 9d0e0e75b in t1254-from; local-run docs 11 of 11; no program of the new code has run. For the engineer: First commit of the branch. as_group keeps RightText.

## Time

- 2026-12-30 18:12 → 2026-12-30 18:53 (41 min for all three) task-investigator, study of T1226, T1230 and T1254 together
- 2026-12-30 18:52 → 2026-12-30 19:26 (34 min for all three) feasibility-checker, check of the study and design of T1226, T1254 and T1230 together
- 2026-12-30 19:42 → (open) runtime-engineer, code of T1226 and T1230 together

## Binding for the code (design review, round 1, 2026-12-30: pass)

- RETURN INTO with IBM and with ISO:1985 is run once in the three ways (row 1272 is Micro Focus alone; the matrix gives the others by the same call).
- FILES-1279 and 1276 in Java with the joined code of T0948: the study found Java of main wrong there (j1), and the new code is only read.
- The guide shows the item before and after for both statements, INTO and WRITE FROM with NOIOCONV.
