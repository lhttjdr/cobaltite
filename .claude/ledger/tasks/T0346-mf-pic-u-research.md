---
id: T0346
title: "Micro Focus PIC U: what the MF manuals say (grammar accepts it for MF>=21, DISPLAY-PICU directive), versus T0333's IBM-only refusal"
owner: manual-researcher
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0346-mf-pic-u
branch: t0346-mf-pic-u
depends: []
claims: [docs/evidence.md]
evidence: tasks/T0336-ibm-pic-u.md (Notes for others)
updated: 2026-12-23 15:46
---

## Brief

Find in the Micro Focus manuals (Visual COBOL / COBOL Server / Enterprise Developer; amc.rocketsoftware.co.jp Japanese manuals; reference/micro-focus) whether and since which version MF has PIC U (UTF-8) data items, its rules (length in bytes or characters, MOVE, compare, VALUE), the DISPLAY-PICU directive, and the U functions. Record page IDs; search record to docs/evidence.md (en/zh/ja). Conclude: implement for MF (which version), or refuse with the pages.

## Time

## Log

- 2026-12-23 pm: created from T0336 Notes for others.

## Result

## Notes for others
- 2026-12-23 15:45 pm: dispatched from main 67d6bd88a.
