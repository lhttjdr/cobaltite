---
id: T1265
title: "Micro Focus: which programs are loaded: AA.cbl holding BB beside BB.cbl holding AA calls the wrong program; a copy of a file with the same PROGRAM-ID ends the run"
short: "Micro Focus：多文件时调用到错误的程序"
state: doing
priority: high
size: M
estimate_h: 6
depends: [T1223]
claims: []
progress: 0
updated: 2026-12-31 21:20
parent: T1223
kind: code
phases: [study, design, code, unit]
---

## Brief

CALLS-1572, 1573; slice 2c of T1223; by HRLHLHPDF804/805 an unloaded program is found by its file name.

## Log
- 2026-12-31 22:16 task-investigator: study written: studies/T1265.md; 22 layouts tried with main bea9978514 by run and check, 15 by Java, 5 by graph; compiled not tried (native library of 12-30)

## Time
- 2026-12-31 21:17 → 2026-12-31 22:16 task-investigator (T1265 and T1278 together, 35 min of it waiting for the build)
- 2026-12-31 22:16 pm: D1 (c) stop with a new point naming both programs, as the pages give both answers; D2 (b), D3 (a), D4 (a). Slices 1 (3 h, first) and 2 (2 h) here, after T1286; slice 3 is T1373. The web search comes before the point is registered.
