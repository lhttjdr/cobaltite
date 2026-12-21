---
id: T0135
title: Pro*COBOL — check EXEC SQL INCLUDE file lines against FORMAT/IRECLEN
owner: procobol-engineer
priority: 2
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0123, T0122]
claims: [Pro*COBOL line check of T0123, EXEC SQL INCLUDE handling]
evidence: [see tasks/T0123-procobol-format-ireclen.md and tasks/done/T0069-*.md]
commits: []
updated: 2026-12-22 02:00
---

## Brief

From T0123 (Open): lines of files brought in by EXEC SQL INCLUDE are not checked against FORMAT/IRECLEN, because copybook lines cannot yet be told apart from INCLUDE lines. Find what the Pro*COBOL guide says applies to INCLUDE files (FORMAT, IRECLEN; the precompiler reads them, COPY files are read by the compiler), mark INCLUDE origins where the source is assembled, and apply the same per-line check; tests naming the pages. Estimate raw 2 h × 0.26 (procobol factor not applied yet; raw kept small).

## Time

## Log

- 2026-12-22 02:00 pm: created from T0123

## Result

## Notes for others
- 2026-12-22 PM: now also depends on T0122 (both may touch crates\/cobaltite-parser preprocessing).
