---
id: T1243
title: "Java: a parameter never named: OCCURS UNBOUNDED (javac refuses), USING beyond the storage at its address (runs where run stops)"
short: "Java：未使用的参数（无界表、越界地址）"
state: todo
priority: medium
size: S
estimate_h: 2
depends: [T1215,T1232]
claims: []
progress: 0
updated: 2026-12-30 15:58
kind: code
phases: [study, design, code, unit]
---

## Brief

Rows CALLS-1478, 1479 marked defect in T1215; areas.rs:398 is the second place (USING) of the kind which sharing.rs find_shared had.
- PM: IBM and GnuCOBOL too: javac refuses USING a group with OCCURS UNBOUNDED for a parameter never named; T1215 cures it by reading; name the dialects in other-results.md and add a row for each (~/.cobaltite/scratch-moved/T1215-review/r2/unb.cbl). RENAMES in a GLOBAL record from a contained program: not tried.
