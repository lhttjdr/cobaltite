---
id: T0695
title: Micro Focus - indexed files of IDXFORMAT"21" in our own format, with a warning (split d)
short: IDXFORMAT"21"
state: running
worktree: ../koopa-rs-t0695-idxformat-21
branch: t0695-idxformat-21
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.9
actual_min: 0
progress: 0
depends: [T0693]
---

## Brief

As IDXFORMAT 0 and 8 do now. The warning says that files of a real RM/COBOL or Visual COBOL cannot be read or written; such a file is told by its content and refused, never overwritten.

Evidence: tasks/T0687-rm-file-formats-research.md, Result. Tests name the page IDs; docs in three languages.

## Time

- 2026-12-29 06:49 → (open) runtime-engineer

## Log

- 2026-12-26 17:26 pm: created from the split of T0598.

## Added (pm, 2026-12-29 06:51)
KEYCHECK and NOKEYCHECK (MDR-353, 354; tasks/T0967 defects 4 and 25): READ or START by a key the file does not have gives 39, not 00. For this the file must know its keys. Decide it with the format: a header of its own, or a file beside it; existing files without it are read as now, and the guide says so.
