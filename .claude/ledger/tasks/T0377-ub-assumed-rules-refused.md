---
id: T0377
title: "UB: the 14 open/assumed run rules refused by default, tests and harnesses get explicit overrides"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2
actual_min: 0
progress: 0
batch: 302
state: running
worktree: /home/demo/Workspaces/koopa-rs-t0377-evidence
branch: t0377-evidence
depends: T0360, T0375
claims: rules files, ~40 test files, NIST/golden harnesses
---

## Brief

Split from T0360 (tasks/T0360-ub-run-rules.md, Result part D). Waits for the user's decision on the default (blast radius: every MF program with files, CALL or COMP-5).

## Time
- 2026-12-30 13:15 → (open) runtime-engineer (evidence cut)

## Log
- 2026-12-30 13:14 manual-researcher: study of the points in studies/points-2026-12-30.md (results, pages, decisions D1 to D5). No code.
- 2026-12-24 pm: split from T0360.

## Result

## Notes for others

User decision 2026-12-24 07:50: default refuse, plus a ready preset (e.g. `[unspecified] preset = "mf-assumed"`) that sets these points (the 14 run rules and the 4 assumed screen values from T0365) to unguaranteed with the assumed value named; byte order selectable big/little (production may be big-endian). Tests and examples use the preset. URR039 (ISO1985 implementor-defined, values from cobc 3.2) is recorded as measured on cobc and accepted at level measured; NIST opts in explicitly when the default is refuse.
- 2026-12-24 pm: user decided (see Brief addendum).
- 2026-12-24 10:53 pm: brief addition (lesson of 2026-12-24 round): every registered point needs a test that drives a program to its refusing place and pins the code (point()/unspecified_text), at the default and a non-default level, test name/comment citing the manual page; an unreachable place is not a point (retire the code). Self-check this before reporting; reviewers reject otherwise.
- 2026-12-24 23:56 pm: note from T0389: add UDI007 (unspecified.directives.dbcs-default-2x, DBCS"3" unguaranteed) to the mf-assumed preset.
- 2026-12-30 pm: cut to: evidence of the rules (row 1 of studies/points-2026-12-30.md), URR029, URR031, IBM remainder (D5). No preset, no 40 test files. High: every Micro Focus run prints "only assumed" today, which the pages refute.
