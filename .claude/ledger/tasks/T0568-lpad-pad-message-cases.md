---
id: T0568
title: "PL/SQL LPAD/RPAD follow-ups: message when only the pad is non-ASCII; JA16SJIS unused non-ASCII pad case; CHR(0) case"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 0.75
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0497
claims: crates/cobaltite-plsql/src/functions.rs (LPAD/RPAD refusal text), crates/cobaltite-plsql/tests/cases*/
---

## Brief

From the T0497 review (tasks/T0497-plsql-lpad-display-length.md, reviewer line): (1) for RPAD('a', 3, 'ア') the refusal says "of a text with characters other than ASCII" although only the pad is non-ASCII: name the pad in the message; (2) add a cases-ja16sjis case for an unused non-ASCII pad such as LPAD('abc', 2, 'ア'), now accepted (was refused by charset_bound); (3) add a case for CHR(0), which the evidence table in docs/evidence/plsql.md lists. Run the Oracle plsql_cases with COBALTITE_ORACLE_KEEP=1 in the task slot. Docs en/zh/ja if the message text is quoted there.

## Time

## Log

- 2026-12-25 pm: created from the T0497 review.

## Result

## Notes for others
