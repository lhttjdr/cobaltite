---
id: T0429
title: "Line endings: export test; accepted-point warnings in the analyze/export graph"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0429-line-endings-followups
branch: t0429-line-endings-followups
depends: [T0411]
claims: []
---

## Brief

After T0411 merges: add an export test of the line-endings decision (refused file: only the error, no graph); decide where an accepted unspecified point's warning appears in analyze/export JSON (graph has no warnings field). Source: tasks/T0411-mixed-line-endings.md (Result/Log 2026-12-25).

## Time

## Log

- 2026-12-25 04:22 pm: created from the review of T0411.

## Result

## Notes for others

- 2026-12-25: from T0411 re-review 2 (tasks/T0411-mixed-line-endings.md Log 04:34): GUI parse request (backend lib.rs:557), cmd_parse, query, batch never decide line endings; LSP Text::new uses the thread-local of its own thread; Session::parse_file swallows directives errors with unwrap_or_default when testing for TERMINAL.
- 2026-12-25 05:03 pm: dispatched (user: medium too, code first). Box is down; each start needs user approval via the PM. When only tests are left write "waiting for box" in the Log and report.
