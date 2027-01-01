---
id: T1410
title: "Micro Focus CASE: SCP003 and SCP004 compare a CALL target by upper case"
short: "Micro Focus CASE：SCP003、SCP004 比较被调程序名时不分大小写"
state: planned
updated: 2027-01-01 13:55
priority: high
size: S
estimate_h: 2
owner: -
depends: [T1393]
after: []
claims:
  - crates/cobaltite-lint/src
  - design/
  - docs/
kind: code
batch: -
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

- Studies/T1393.md slice 2: SCP003/SCP004 ask `within`/`found` (lint scope.rs:155-158 compares p.name with Call::to any case); independent of slice 1; rows FML-151-, GRF-175-.

## Log

## Time

## Result

## Notes for others
