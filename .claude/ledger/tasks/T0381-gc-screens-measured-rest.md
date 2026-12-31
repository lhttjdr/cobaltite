---
id: T0381
title: "GC screens: run the remaining measured cases (ACCEPT OMITTED, numeric-edited typing, BLANK WHEN ZERO+UPDATE, Backspace/Delete without UPDATE)"
owner: runtime-engineer
priority: low
size: S
estimate_h: 2.0
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: T0365
claims: crates/cobaltite-runtime/src/screens*, tools/screens/
kind: code
phases: [study, design, code, unit]
---

## Brief

T0365 measured GC screen behaviour with cobc 3.2 + tmux (tools/screens/cases.txt, gnucobol.out) but left these refused: ACCEPT OMITTED (u06), typing into numeric-edited items (u08), BLANK WHEN ZERO with UPDATE (u13), Backspace/Delete in numbers holding spaces / without UPDATE (u27e/f). Implement them as measured, GC dialects only, pin with the existing measured-case test; docs en/zh/ja and compatibility GC screen table.

## Time

## Log

- 2026-12-24 pm: created from T0365's Open item.

## Result

## Notes for others
- 2026-12-24 10:53 pm: brief addition (lesson of 2026-12-24 round): every registered point needs a test that drives a program to its refusing place and pins the code (point()/unspecified_text), at the default and a non-default level, test name/comment citing the manual page; an unreachable place is not a point (retire the code). Self-check this before reporting; reviewers reject otherwise.
