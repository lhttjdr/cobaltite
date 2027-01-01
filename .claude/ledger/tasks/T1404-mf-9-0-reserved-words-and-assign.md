---
id: T1404
title: "Micro Focus 9.0: new reserved words as names, and ASSIGN TO a word declared nowhere"
short: "Micro Focus 9.0：新保留字当名字用、ASSIGN 到未声明的词时，提示要说清楚"
state: running
updated: 2027-01-01 13:26
priority: high
size: S
estimate_h: 5
owner: task-investigator
depends: [T1402]
after: []
claims: []
kind: code
batch: -
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

- studies/T1401.md rows 5 and list 2; tasks 3 and 4 of its section 7. D2: a warning in run, check and lint without --strict; the misleading "TO is not defined" names the reserved word. D1: search for what 9.0 does (release notes, published results); if a page or a result refuses, it stays refused with a message which says so and names the way out; if nothing is found, the file of that name with a warning, as at 2.3 U2. D3: `p::a` stays refused, the message names the note of 9.0.

## Log
- 2027-01-01 13:28 task-investigator: started study (loop 0); read T1401 study, word tables, strict-mode docs; reproduced reserved words with devbox binary.

## Time
- 2027-01-01 13:26 → (open) task-investigator

## Result

## Notes for others
