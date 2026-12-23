---
id: T0341
title: "Literal separators under DECIMAL-POINT IS COMMA: parser reads each program's clause before parsing (case 4 of T0321)"
owner: grammar-engineer
priority: low
size: L
estimate_h: 3.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0321]
claims: [cobaltite-core, cobaltite-parser, cobaltite-grammars]
evidence: T0321 Result and Notes for others; compatibility-notes.md Note 23
updated: 2026-12-23
---

## Brief

Case 4 of T0321: separators of numeric literals when DECIMAL-POINT IS COMMA is in force. The parser must know each program's clause before parsing. Plan in tasks/T0321-separator-open-cases.md. Split if over 3.5 h; golden full and all parser tests.

## Time

## Log

- 2026-12-23 pm: created from T0321 Open.

## Result

## Notes for others
