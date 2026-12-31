---
id: T1279
title: "Exit status of a program which the run-time system ends: 255 (Server Express, UNIX), ours 3"
short: "Micro Focus：运行错误后的退出状态应为 255"
state: doing
priority: high
size: S
estimate_h: 2
sprint: 306
depends: []
claims: []
progress: 20
actual_min: 12
updated: 2026-12-31 14:00
kind: code
phases: [study, design, code, unit]
---

## Brief

KB 14751, RC 9583: 'the return code is always 255' (studies/points-web/arithmetic-data-run.md:94). Scripts around a program see it. Study: compiled, run and Java apart (3 of cobaltite run tells tools that nothing was executed or that a run-time error ended it: docs and AI loop), other releases and Windows, STOP RUN and RETURN-CODE stay.

## Time
- 2026-12-31 13:48 → 14:00 task-investigator (12 min)

## Log
- 2026-12-31 13:48 task-investigator: started; merged origin/main into t1279 (base 7a03fae4f); read task, run.rs, interp Failure, native fail, Cobol.java.
- 2026-12-31 13:52 task-investigator: pages found: SE 2.0 `emrunt.htm` §4.2.6 (Windows 32, UNIX -1→255) and SE 4.0 SP2 ja `classic/emrunt.htm`; RC 9583 fetched from community sitemap; no other vendor page. Tried binary: 163/CALL-missing → run 3, Java 3 (+json exit 3); MOVE -1 → 255 both.
- 2026-12-31 13:59 task-investigator: study written `studies/T1279.md` (87 lines): placements, neighbours (design/calls.md:310-330, CALLS-314), assumptions, size 2.5–3 h (2 h tight), decisions D1–D7. Progress 20% (study of 4 loops; design/code/test remain). Submitted at study gate.

## Result
Study `studies/T1279.md`. Base `7a03fae4f`; no code changed. Pages: SE 2.0 `emrunt.htm` §4.2.6, SE 4.0 SP2 ja `classic/emrunt.htm`, RC 9583. Open: D1 (which failures count), D2 (host vs rules platform), D4 (Windows 32), D5 (`run --json` exit), row ids and points file for design.
