---
id: T0902
title: Audit of finished work - CICS and DL/I
state: todo
priority: medium
owner: runtime-engineer
worktree: 
branch: 
depends: []
claims: [design/cases/cics-dli.tsv]
size: M
estimate_h: 2
actual_min: 14
progress: 60
updated: 2026-12-30 13:02
kind: audit
phases: [study, report]
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: commands with their RESP and conditions, HANDLE, files and queues, channels; DL/I calls with their status.

## Time
- 2026-12-30 12:48 → 13:02 task-investigator

## Cases

## Log

- 2026-12-29 pm: waits for T1122 and T1125, else it finds the same causes again.

- 2026-12-30 13:02 task-investigator: read-only audit; the findings, proposed lines for found.md and missing design are in studies/T0902.md. Progress 60: the table design/cases/cics-dli.tsv is not written; WEB, DOCUMENT, SPOOL, BMS, messages, check and lint not looked at.

## Result
25 silent wrong results, 12 valid forms refused, 5 done though not settled, 44 options without a test: studies/T0902.md.

## Left (PM, 2026-12-30)

The findings are tasks T1182 and T1183. Still to do here: `design/cases/cics-dli.tsv` and the three design pages (section 10 of the study; written with T1182 for its part); WEB, DOCUMENT, SPOOL, BMS, messages of the I/O PCB, check, lint and graph; the command pages of Micro Focus.
