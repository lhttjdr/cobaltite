---
id: T0641
title: "Micro Focus: two files of one run unit open at once on the same path overwrite each other silently"
owner: manual-researcher, then runtime-engineer
priority: high
size: M
estimate_h: 1.0
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0638, T0607
claims: crates/cobaltite-interp/src/files.rs (open), Java file runtime, docs of file sharing
---

## Brief

From the review of T0638: any two SELECTs that resolve to one path (LPT1 too) and are open together lose data with status 00. COBOL 3.2 documents no check inside a run unit by default; later versions were not searched. Find what the MF manuals say (file status 9/065, 9/068, OPENMODE, sharing, LOCK MODE, AUTOLOCK, the file handler's page on a file opened twice in a run unit), then do it or register a point (refuse by default). T0607 has a check between the processes of a run (not_open_elsewhere): reuse it.

## Time

## Notes for others
- 2026-12-26 04:19 pm: created from the review of T0638.
