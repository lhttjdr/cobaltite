---
id: T0534
title: "Java: in the same character set, PL/SQL text locals stay 8191 CHAR while OCI gives 32764 bytes"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: waiting-for-box
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0533-bind-sizing
branch: t0533-bind-sizing
depends: T0506
claims: Java CobolDatabase.java wrapped block sizing
---

## Brief

From T0506 (tasks/T0506-db-path-text-bind-cut.md, Notes for others): When NLS_LANG and the database use the same set, Java's wrapped-block text locals are 8191 CHAR, while the Rust/OCI path gives PL/SQL 32764 bytes, so results differ. Make Java size them as OCI does (cross-check test), or refuse before running. Tests name the page IDs; Java equal or refused before running; docs en/zh/ja. Points: ask the PM for a USQ code. Start after T0506 is merged.

## Time

## Log

- 2026-12-25 pm: created from T0506 report.

- 2026-12-25 17:43 procobol-engineer: not started (order T0533, T0535, T0534; box down at 17:41). Plan: Jdbc.textType gives VARCHAR2(clientBind BYTE) also where NLS_LANG is the database set and the set is measured (AL32UTF8 32764, JA16SJIS 16382), as OCI gives PL/SQL; cli oracle cross-check: same set, block :TXT := RPAD(a, 20000) runs in both, 32765 is ORA-06502 in both. state waiting-for-box.

## Result

## Notes for others
- 2026-12-25 17:17 pm: dispatched (one agent, one branch t0533-bind-sizing, order T0533, T0535, T0534; same files), main e14d504f4. Code first; box round ends 17:47.
