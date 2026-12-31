---
id: T1401
title: "Micro Focus 9.0: what a valid program of this release meets here - refused, misread or told as not known at this release"
short: "Micro Focus 9.0：清点这一版的合法程序在这里会被拒绝或算错的地方"
state: running
priority: high
size: M
estimate_h: 3
owner: task-investigator
depends: []
after: []
claims: []
kind: study
batch: -
phases: [study]
---

## Brief

- Release 9.0 (`MF:VC-9.0`, level 22) is the first target of Micro Focus work, before 2.3 (user 2027-01-01). What a program written for 2.3 U2 does differently at 9.0 is a second list of the result.
- From the pages of 9.0 (reference/micro-focus, release notes 2.3 to 9.0, "what's new", directives, reserved words): each language feature, directive and default which is new or changed between 2.3 U2 and 9.0; for each: run, compiled, Java, check today (tried with the binary, `--dialect MF:VC-9.0`), and the message.
- Result: a table in studies/T1401.md, sorted by consequence (wrong result, valid code refused, message untrue), with a proposal of tasks and their hours; what open tasks answer already.

## Log

- 2027-01-01 06:23 task-investigator: started; read brief, ledger rules, reference/README.md

## Time

- 2027-01-01 06:23 → (open) task-investigator

## Result

## Notes for others
