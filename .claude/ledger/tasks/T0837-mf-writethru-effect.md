---
id: T0837
title: Micro Focus - WRITETHRU=ON (file handler) and the directive WRITETHROUGH are accepted without effect
state: running
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-locks
branch: r284-locks
depends: [T0834]
claims: []
commits: []
---

## Brief

With them a WRITE goes to the disk at once, so a full disk is told by the WRITE and not by CLOSE (HRFLRHEXFH26). Find the pages (extfh.cfg, directive, versions), carry it out in run, compile and Java, or refuse/warn where it cannot be done; tests with /dev/full.

## Time

- 2026-12-27 14:20 → runtime-engineer

## Log

- 2026-12-27 14:01 pm: created from the report of T0834.
- 2026-12-27 14:20 runtime-engineer: started, on top of T0834 and T0836. Plan: a flag per file (directive, by the $SET in force at its SELECT) and one per run (extfh.cfg); sequential files flush and sync after each statement, relative and indexed files are saved whole; a change which cannot be written is taken back; SORT/MERGE GIVING stays at CLOSE. Java reads only WRITETHRU of extfh.cfg.
- 2026-12-27 14:27 runtime-engineer: written in the three ways, with docs and guide in three languages; cargo check --workspace --tests without warnings; two_runs and the options dump running.

## Result

## Notes for others
