---
id: T1279
title: "Exit status of a program which the run-time system ends: 255 (Server Express, UNIX), ours 3"
short: "Micro Focus：运行错误后的退出状态应为 255"
state: doing
priority: high
size: S
estimate_h: 5
sprint: 306
depends: []
claims: []
progress: 20
actual_min: 12
updated: 2026-12-31 18:18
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
- 2026-12-31 16:02 pm: decisions on the study: D1 (b): each failure of the executing program which is a run-time error gets 255; what stops before the run, and a `not supported` in the middle of it, keep 3 (they are ours, no page has them). D2: the platform of the rules where it is given, else that of the host. D3: Micro Focus only. D4: 32 on Windows by SE 2.0 and 4.0, 4.2.6. D5: `run --json` shows the exit status the process has. D6: every row and page which says 3, who is affected (scripts which ask $?), Changed-results. D7: rows EXS 001 to 060; points file with the design. Next: design. Not given out now: more than 5 tasks wait for their push (README, Convergence).
