---
id: T1279
title: "Exit status of a program which the run-time system ends: 255 (Server Express, UNIX), ours 3"
short: "Micro Focus：运行错误后的退出状态应为 255"
state: doing
priority: high
size: S
estimate_h: 2
depends: []
claims: []
progress: 0
updated: 2026-12-30 20:21
---

## Brief

KB 14751, RC 9583: 'the return code is always 255' (studies/points-web/arithmetic-data-run.md:94). Scripts around a program see it. Study: compiled, run and Java apart (3 of cobaltite run tells tools that nothing was executed or that a run-time error ended it: docs and AI loop), other releases and Windows, STOP RUN and RETURN-CODE stay.
