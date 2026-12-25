---
id: T0497
title: "PL/SQL interpreter: LPAD/RPAD count characters, SQL LR says n is the display length (CJK)"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0455
claims: crates/cobaltite-plsql (LPAD/RPAD), tests, docs interpreters.md en/zh/ja
---

## Brief

From T0455 (tasks/T0455-plsql-char-bytes-charsets.md, Open): LPAD/RPAD count characters, but the SQL Language Reference says n is the display length on the terminal, which differs for CJK characters (also in AL32UTF8). Read the SQL LR pages (LPAD, RPAD; 19c/23ai), measure on Oracle Free (AL32UTF8 and JA16SJIS containers, task slot), then make the interpreter match or refuse; tests naming the page; docs en/zh/ja.

## Time

## Log

- 2026-12-25 pm: created from the T0455 report.

## Result

## Notes for others
