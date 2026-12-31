---
id: T1272
title: "TRUNC"ACU" and HOST-NUMMOVE do not reach the implicit moves of INITIALIZE REPLACING, UNSTRING INTO, PERFORM VARYING FROM, ACCEPT FROM DATE"
short: "Micro Focus：TRUNC"ACU"、HOST-NUMMOVE 对隐式传送不生效"
state: doing
priority: high
size: M
estimate_h: 4
depends: [T1254]
claims: []
progress: 0
updated: 2026-12-31 21:20
kind: code
phases: [study, design, code, unit]
---

## Brief

found.md, 2026-12-30 T1254: 234567 for 034567. Use the one function which T1254 makes for MOVE, INTO and FROM; look for every other place which stores without it. Wrong result, rare directives. Batch 305.
