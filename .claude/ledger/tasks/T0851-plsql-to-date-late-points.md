---
id: T0851
title: PL/SQL interpreter - TO_DATE with several blanks before a number is refused though valid; tests and guide for the new TO_DATE/TO_CHAR refusals
state: planned
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
depends: []
claims: [cobaltite-plsql convert.rs]
commits: []
---

## Brief

From the review of c6e28c474 (tasks/T0840-*.md, "Review of the late changes"):
1. `TO_DATE('Jan  5 2024', 'Mon  DD YYYY')` ran before and is refused now (`DItem::Literal` in convert.rs); a number out of range there gives ORA-01861 instead of ORA-01847.
2. Seven new refusals (five of TO_DATE, TO_CHAR of a text with a format, of a national text) have no test which reaches them.
3. interpreters.md (en/zh/ja) does not name the TO_DATE refusals; `'Jan5 2024'` with `Mon DD YYYY` stops now, by the manual: say so.
4. A function with a rounded CAST called in a loop: measure at Oracle.

## Log

- 2026-12-27 17:18 pm: created.
