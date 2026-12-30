---
id: T1213
title: "check, lint and analyze read debugging lines as comments even WITH DEBUGGING MODE (MF, IBM, GC)"
short: "check/lint/流程图：WITH DEBUGGING MODE 时调试行被当注释"
state: running
priority: high
size: S
estimate_h: 2
depends: []
claims: []
progress: 15          # study handed in
batch: 303
updated: 2026-12-30 14:48
---

## Brief

OLC-082. A valid program gets 'problem: X is not defined', and the graph lacks those lines. The parser takes them as text only with its option executing. Found by T1196. Decide: how COPY, D lines in copybooks, $SET and the compile option change it.

## Time

- 2026-12-30 14:20 → 14:48 task-investigator (both tasks in one session)

## Log

- 2026-12-30 14:48: study in studies/T1213.md, 96 lines of table, 20 points; check, lint and graph read D lines as comments because only `executing` sets the source stage; valid files of two programs are refused by run too (MF, IBM); web not searched (EXEC SQL, slice 3). Hand-over: decisions D1 to D5 of the study.
