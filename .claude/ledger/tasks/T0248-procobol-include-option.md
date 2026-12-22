---
id: T0248
title: "Pro*COBOL INCLUDE= option: search list for EXEC SQL INCLUDE"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0248-procobol-include-option
branch: t0248-procobol-include-option
depends: []
claims: [Pro*COBOL option parsing and INCLUDE resolution (cobaltite-rules procob options, EXEC SQL INCLUDE lookup), docs/input.md, docs/compatibility.md]
evidence: [Pro*COBOL Programmer's Guide 19c GUID-FEDE115B (14.x INCLUDE), 2.3.3.2]
commits: []
updated: 2026-12-23 03:35
started: 2026-12-23 03:35
---

## Brief

The precompiler option INCLUDE= (also given empty, as `include=`) is refused today, so any program whose options carry it fails. Per GUID-FEDE115B and 2.3.3.2 of the 19c guide it gives the directory search list for EXEC SQL INCLUDE files only (not COBOL COPY). Accept it on the command line, in the options/config file and in per-program `[[override]]`; use it for EXEC SQL INCLUDE lookup in the order the guide states; an empty value adds nothing. Tests name the page IDs (option accepted, empty value, search order, not used for COPY). Docs input.md en/zh/ja, compatibility rows. Write with the box down; pre-review; test in the next box round.

## Time

- 2026-12-23 03:35 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from T0245 Result (P1); dispatched.

## Result

## Notes for others
