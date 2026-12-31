---
id: T1265
title: "Micro Focus: which programs are loaded: AA.cbl holding BB beside BB.cbl holding AA calls the wrong program; a copy of a file with the same PROGRAM-ID ends the run"
short: "Micro Focus：多文件时调用到错误的程序"
state: doing
priority: high
size: M
estimate_h: 3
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
