---
id: T0809
title: GnuCOBOL - ASSIGN TO the name of another file of the program is accepted as a file name; cobc 3.2 refuses it (redefinition)
state: todo
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.4
progress: 0
worktree: 
branch: 
depends: [T0779]
claims: [ASSIGN of GC dialects in semantics and graph]
commits: []
kind: code
phases: [study, design, code, unit]
---

## Brief

cobc 3.2: `ASSIGN TO G` where G is another file of the program gives "redefinition of 'G'". By reading, our GC dialects take the word as the name in `run` and in the graph. Measure cobc with the -std values we have, then do the same: an error with a test per dialect, run, Java and graph.

## Time

## Log

- 2026-12-27 08:29 pm: created from the report of T0779.

## Result

## Notes for others
