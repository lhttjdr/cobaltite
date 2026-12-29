---
id: T1172
title: MF: GENERATE D1 OF R1 does not parse
short: MF：GENERATE 用报表名限定被拒
state: planned
priority: high
size: S
estimate_h: 1
owner: grammar-engineer
worktree:
branch:
depends: []
claims: []
progress: 0
batch: 299
---

## Brief

One rule: a detail group named in GENERATE can be qualified by its report-name (HRLHLHRWRI17). `GENERATE D1 OF R1` is a parse error today (found by T1132). Look whether the same holds for the other names of the Report Writer (USE BEFORE REPORTING, SUM ... UPON, SUPPRESS) by their pages: each that does is a row, not a new rule.

## Log

## Time

## Result

## Notes for others
