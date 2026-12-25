---
id: T0561
title: "Indicator -2 for ANSI descriptor REF INDICATOR and Method 4 SQLDA indicators"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.2
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0541
claims: description sql descriptor/SQLDA indicators, Java CobolSql equivalents
---

## Brief

T0544 gives indicator -2 (Pro*COBOL 10.2 4-19, 5-3) when a cut length is over 32767 for plain host variables. ANSI descriptors (REF INDICATOR, GET DESCRIPTOR INDICATOR) and Method 4 SQLDA indicators do not get it yet: a program reading them sees a wrong value. Find what the manuals say for descriptors and SQLDA (ANSI dynamic chapter, Method 4 chapter), implement it in run and Java, or refuse where not settled.

Done: tests naming the page at the place, run and Java equal or Java refuses before running, docs en/zh/ja, compatibility table if support changes, 0 warnings, committed (git show --stat checked), never red.

## Time

## Log

- 2026-12-25 pm: created from the T0541/T0544 report (tasks/T0544-indicator-minus-2.md, Open).

## Result

## Notes for others
