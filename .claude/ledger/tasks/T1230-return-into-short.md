---
id: T1230
title: "RETURN INTO of a short record: SORT fills each record before ordering, no length is left (73961600, status 0)"
short: "IBM：SORT 后 RETURN INTO 短记录用了未定义字节"
state: running
priority: high
size: S
estimate_h: 0.5
depends: [T0948]
claims: []
batch: 304
progress: 15
updated: 2026-12-30 18:49
---

## Brief

Defect row FILES-1113. IBM LR p. 444 calls the bytes undefined. run, compiled, Java.

## Log

- 2026-12-30 18:49 task-investigator: study written: studies/T1230.md, points, matrix. The premise of FILES-1113 does not hold: SORT fills records of one length with spaces (X3.23-1985 XI-17, HRLHLHPDFC04), IBM is silent. The real defect is RETURN from an SD with records of several lengths. Decisions D1, D2. Handed in at the gate, 18:52.

## Time

- 2026-12-30 18:12 → 2026-12-30 18:53 (41 min for all three) task-investigator, study of T1226, T1230 and T1254 together
