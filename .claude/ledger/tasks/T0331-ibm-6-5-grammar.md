---
id: T0331
title: "IBM Enterprise COBOL 6.5: dialect IBM:6.5 and grammar marks (TYPEDEF, ::, OPTIONAL/OMITTED, JSON COUNT BYTES, ULENGTH args)"
owner: grammar-engineer
priority: low
size: L
estimate_h: 3.0
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: [T0013]
claims: []
evidence: T0013 Result (change list with page numbers of the 6.5 Japanese Language Reference); docs/evidence.md#ibm-6-5-manuals
updated: 2026-12-23
kind: code
phases: [study, design, code, unit]
---

## Brief

Add IBM:6.5 (not in dialects.rs:652) and mark the 6.5 additions in the grammar/diagrams, with the tests listed in tasks/T0013-ibm-6-5.md Result, each naming its page. Regenerate the diagram overview if specs change. Split if over 3.5 h.

## Time

## Log

- 2026-12-23 pm: created from T0013 Open.

## Result

## Notes for others
- 2026-12-30 pm: takes the JSON rules of Enterprise COBOL 6.5 from studies/T0772.md.
