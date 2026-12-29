---
id: T0018
title: "Syntax diagrams as specs: IBM, Fujitsu, Hitachi, RM"
owner: grammar-engineer
state: merged
priority: medium
size:
estimate_h:
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: []
claims:
  - crates/cobaltite-parser/tests/diagrams/**
evidence: []
commits: []
updated: 2026-12-30 04:24
---

## Brief

todo.md "Versions of dialects" 7: after Pro*COBOL and Micro Focus, transcribe the diagrams of IBM (begun), Fujitsu (COBOL文法書), Hitachi and RM/COBOL as specifications; their coverage gives the ✔ of Syntax and Strict mode cells. Split into one task per dialect when dispatched.

## Time

## Log

- 2026-12-21 pm: entered from docs/todo.md

## Result

## Notes for others
- 2026-12-30 04:24 pm: done already, found by the backlog check (studies/backlog-1.tsv): crates/cobaltite-parser/tests/diagrams.rs:1847-1867 diagrams_of_ibm, _fujitsu, _rm, _hitachi (315, 598, 328, 348 files). All four dialects are transcribed and tested; 63, 41, 21 and 26 known lines are left.
