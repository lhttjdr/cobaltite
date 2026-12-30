---
id: T0377
title: "UB: the 14 open/assumed run rules refused by default, tests and harnesses get explicit overrides"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2
actual_min: 104
progress: 90
batch: 302
state: review
worktree: /home/demo/Workspaces/koopa-rs-t0377-evidence
branch: t0377-evidence-2
depends: T0360, T0375
claims: rules files, ~40 test files, NIST/golden harnesses
commits: [e4323024b, 3371a7131, 71d5407d2, 0579330e7]
updated: 2026-12-30 22:53
---

## Brief

Split from T0360 (tasks/T0360-ub-run-rules.md, Result part D). Waits for the user's decision on the default (blast radius: every MF program with files, CALL or COMP-5).

## Time
- 2026-12-30 22:47 → 2026-12-30 22:53 runtime-engineer (302 red: moved_floats test with Java)
- 2026-12-30 14:16 → 2026-12-30 15:01 runtime-engineer (after review 1)
- 2026-12-30 13:15 → 2026-12-30 14:08 runtime-engineer (evidence cut)

## Log
- 2026-12-30 22:53 runtime-engineer: 302 red fixed, 0579330e7 in t0377-evidence-2: `moved_floats_are_told_where_a_program_has_them` compares only the lines with "only assumed" (Java adds notes of its own on the error output, as the other test says). Pool on the merged tree of batch 302 (6fa19ec44 + 0579330e7, clean auto-merge): rules -- moved_floats_are_told_where_a_program_has_them assumed_rules_are_told_where_a_program_uses_them: 2 passed, 0 failed, 6 filtered out; log ~/.cobaltite/scratch-moved/T0377/merged-rules.log.
- 2026-12-30 16:22 runtime-engineer: round 3 answered, 71d5407d2 in t0377-evidence-2 (replaces cca3b684d); not run: selfcheck/T0377-tomorrow.sh has it all in one command.
- 2026-12-30 16:07 runtime-engineer: review 2 answered, cca3b684d on branch t0377-evidence-2: its interp tests have NOT all run (no pool). After them: fast-forward t0377-evidence to it, then the code gate. selfcheck/T0377-reply-2.md.
- 2026-12-30 15:01 runtime-engineer: review 1 answered, 3371a7131; replies in selfcheck/T0377-reply-1.md.
- 2026-12-30 14:08 runtime-engineer: handed over e4323024b. Evidence, the note by use, docs, inventory, RAD-070 to 073. Tests: logs in selfcheck/T0377-logs.
- 2026-12-30 13:14 manual-researcher: study of the points in studies/points-2026-12-30.md (results, pages, decisions D1 to D5). No code.
- 2026-12-24 pm: split from T0360.

## Result

e4323024b and 3371a7131 (t0377-evidence). Manual: run.files.assigned-name, run.files.status, run.pointers, run.sort.return-after-end. IBM run.remainder stays open (T1239). Assumed and told by use: run.byte-order, run.program-names, run.display-comp-5, run.display-numbers. Open, text only: run.files.rest-of-area.
Corrections of the study: the place of a sign in a digit is told from 11.0 on (release notes p. 9; file gwe1742953112886_2 of 12.0), so it stays assumed before 11.0; Visual COBOL ends a RETURN after AT END with error 230, Net Express gave none; "+00007" of prh2cp is S9(4) only by the 16-bit table of Object COBOL 4.1.
URR031, if CASE became the default with platform "unix" (2.2 Update 2 on): CALL "sub" no longer finds SUB, and names in small letters without quotes meet UCA082. URR029, if "undefined": a run stops where it reads bytes behind a short record of a file which is not line sequential; it gets spaces today.

## Notes for others

User decision 2026-12-24 07:50: default refuse, plus a ready preset (e.g. `[unspecified] preset = "mf-assumed"`) that sets these points (the 14 run rules and the 4 assumed screen values from T0365) to unguaranteed with the assumed value named; byte order selectable big/little (production may be big-endian). Tests and examples use the preset. URR039 (ISO1985 implementor-defined, values from cobc 3.2) is recorded as measured on cobc and accepted at level measured; NIST opts in explicitly when the default is refuse.
- 2026-12-24 pm: user decided (see Brief addendum).
- 2026-12-24 10:53 pm: brief addition (lesson of 2026-12-24 round): every registered point needs a test that drives a program to its refusing place and pins the code (point()/unspecified_text), at the default and a non-default level, test name/comment citing the manual page; an unreachable place is not a point (retire the code). Self-check this before reporting; reviewers reject otherwise.
- 2026-12-24 23:56 pm: note from T0389: add UDI007 (unspecified.directives.dbcs-default-2x, DBCS"3" unguaranteed) to the mf-assumed preset.
- 2026-12-30 pm: cut to: evidence of the rules (row 1 of studies/points-2026-12-30.md), URR029, URR031, IBM remainder (D5). No preset, no 40 test files. High: every Micro Focus run prints "only assumed" today, which the pages refute.
