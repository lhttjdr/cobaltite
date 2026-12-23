---
id: T0309
title: "Research: what Backspace restores in overtype mode of an ACCEPT field (original value or the content before typing)"
owner: manual-researcher
priority: low
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: planned
worktree: none (research)
branch: none
depends: T0302
claims: docs/evidence.md
evidence: T0302 re-review (tasks/T0302-dli-screen-texts-encoding.md Log): runtime screen.rs restores by position from the original value, so after a Delete shifted the text, Backspace shows EF twice; no manual page found yet for overtype Backspace
updated: 2026-12-23
---

## Brief

Find what MF (screen section ACCEPT, ADIS) documents for Backspace in overtype mode: does it restore the original value at that position, the content just before the typing, or a space? Search MF manuals (ADIS keys, ACCEPT UPDATE), SE 4.0 SP2, Visual COBOL ja. Record searches in evidence.md. If a page decides it, open an implementation task; if none, the current rule stays and the search is recorded.

## Time

## Log

- 2026-12-23 pm: created from the T0302 re-review.

## Result

## Notes for others
