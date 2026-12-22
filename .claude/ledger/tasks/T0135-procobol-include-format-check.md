---
id: T0135
title: Pro*COBOL — check EXEC SQL INCLUDE file lines against FORMAT/IRECLEN
owner: procobol-engineer
priority: 2
size: S
estimate_h: 1.1
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0135-procobol-include-format
branch: t0135-procobol-include-format
depends: [T0123, T0163]
claims: [Pro*COBOL line check of T0123, EXEC SQL INCLUDE handling]
evidence: [see tasks/T0123-procobol-format-ireclen.md and tasks/done/T0069-*.md]
commits: []
updated: 2026-12-22 18:59
---

## Brief

From T0123 (Open): lines of files brought in by EXEC SQL INCLUDE are not checked against FORMAT/IRECLEN, because copybook lines cannot yet be told apart from INCLUDE lines. Find what the Pro*COBOL guide says applies to INCLUDE files (FORMAT, IRECLEN; the precompiler reads them, COPY files are read by the compiler), mark INCLUDE origins where the source is assembled, and apply the same per-line check; tests naming the pages. Estimate raw 2 h × 0.26 (procobol factor not applied yet; raw kept small).

## Time
- 2026-12-22 18:59 → (open) procobol-engineer

## Log

- 2026-12-22 02:00 pm: created from T0123

## Result

## Notes for others
- 2026-12-22 PM: now also depends on T0122 (both may touch crates\/cobaltite-parser preprocessing).

- 2026-12-22 18:59 pm: dispatched (user approved). Write with the box down, uncommitted; pre-review, then test in the next box round. Overlap: T0218 (uncommitted) edits cobaltite-cobol sources/program_area.rs and source_characters.rs; merge its commit first in the test round.
