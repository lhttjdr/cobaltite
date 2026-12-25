---
id: T0628
title: "OpenTP1: files shared by the processes of a run (write-through of indexed and relative files, record locks between processes)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0607
claims: crates/cobaltite-runtime/src/keyed.rs, files; crates/cobaltite-interp/src/opentp1.rs
---

## Brief

T0607 refuses an OPEN of a file which another process of the run has open, unless both only read (tasks/T0607-opentp1-spp-mainloop.md, Open): indexed and relative files are held in memory and rewritten whole at CLOSE. A client and an SPP using the same file is valid code. Make the files write through (or share one open file between the processes), with the file status and lock rules of the dialect's manual; note that UNLOCK assumes one run unit (files.rs:231). No change of speed or result for a program alone.

## Time

## Log

- 2026-12-26 03:34 pm: created from the T0607 report.

## Result

## Notes for others
