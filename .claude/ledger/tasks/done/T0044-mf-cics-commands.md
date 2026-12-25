---
id: T0044
title: "CICS: what Enterprise Developer 11.0 supports and we refuse"
owner: runtime-engineer
state: dropped
priority: high
size: L
estimate_h: 8
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: [T0054]
claims:
  - crates/cobaltite-interp/src/cics/**
  - docs/cics.md
evidence: []
commits: []
updated: 2026-12-21 23:08
---

## Brief

todo.md "Execute more of COBOL" (Micro Focus first): ~220 commands and many options of ED 11.0 (cics.md#enterprise-developer-of-micro-focus): SYSID of another system, WRITE with RBA/XRBA, TOKEN of READNEXT/READPREV, SET of SEND MAP, container data conversion. Each needs CICS behaviour from the API reference and what it needs from the description. Labels in reference/micro-focus/other-books/cics-support.tsv. Split into batches when dispatched.

### PM additions (2026-12-21 22:50)

Split: T0054 (manual-researcher) first establishes the behaviour pages of the five named gaps; the PM then splits this into implementation tasks of size M.

## Time

## Log

- 2026-12-21 pm: entered from docs/todo.md

- 2026-12-21 23:08 pm: dropped as an umbrella: split into T0054 (research, done) and T0055–T0058 (implementation)

## Result

## Notes for others
