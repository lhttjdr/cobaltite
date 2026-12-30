---
id: T1188
title: "Java: STRING and UNSTRING use an operand when the statement comes to it"
short: "Java：STRING/UNSTRING 过早取用操作数而误停"
state: review
priority: high
size: M
estimate_h: 4.5
depends: [T1127]
claims: []
batch: 304
progress: 0
updated: 2026-12-30 18:39
---

## Brief

studies/found-2026-12-30.md section 2, No. 2, with the assumption of G4 (section 4).

## Time

- 2026-12-30 18:12 → 18:39 task-investigator (T1257, T1258, T1227, T1188 in one session)

## Log

- 2026-12-30 18:39: study: 174 of 501 cells stop in Java, MF, IBM, GC; one question too narrow (missing.rs:309, 316), five users in strings.rs; T1125 does not cure it. 3 slices, 4.5 h. Decisions D1, D2. studies/T1188.md, selfcheck/T1188-points.md, T1188-matrix.tsv.
