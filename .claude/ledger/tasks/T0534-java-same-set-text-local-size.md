---
id: T0534
title: "Java: in the same character set, PL/SQL text locals stay 8191 CHAR while OCI gives 32764 bytes"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0506
claims: Java CobolDatabase.java wrapped block sizing
---

## Brief

From T0506 (tasks/T0506-db-path-text-bind-cut.md, Notes for others): When NLS_LANG and the database use the same set, Java's wrapped-block text locals are 8191 CHAR, while the Rust/OCI path gives PL/SQL 32764 bytes, so results differ. Make Java size them as OCI does (cross-check test), or refuse before running. Tests name the page IDs; Java equal or refused before running; docs en/zh/ja. Points: ask the PM for a USQ code. Start after T0506 is merged.

## Time

## Log

- 2026-12-25 pm: created from T0506 report.

## Result

## Notes for others
