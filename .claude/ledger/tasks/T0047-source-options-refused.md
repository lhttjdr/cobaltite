---
id: T0047
title: "Options in the source still refused (NUMCHECK, ARITH(EXTEND), SSRANGE(ZLEN) in Java, CALLFH, REMOVE)"
owner: runtime-engineer
state: running
priority: low
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
started:
finished:
worktree: ../koopa-rs-t0047-source-options
branch: t0047-source-options
depends: []
claims: [crates/cobaltite-interp (numeric checks), crates/cobaltite-java (SSRANGE refmod), crates/cobaltite-rules options for NUMCHECK/ARITH/SSRANGE, docs]
  - crates/cobaltite-rules/**
evidence: []
commits: []
updated: 2026-12-21
---

## Brief

todo.md "Execute more of COBOL": IBM NUMCHECK with ABD (binary; zoned/packed), floating point with ARITH(EXTEND), SSRANGE(ZLEN) reference modification in Java; GnuCOBOL CALLFH and REMOVE. Each needs what the manual tells; refuse with pages if it stays silent.

## Time

## Log

- 2026-12-21 pm: entered from docs/todo.md

## Result

## Notes for others
- 2026-12-23 14:19 pm: dispatched from main 10d348720 (free slot after T0013).
