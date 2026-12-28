---
id: T1056
title: Strings and functions - invalid forms accepted
short: 字符串与函数：非法写法未报
state: planned
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree:
branch:
depends: [T0892]
claims: [crates/cobaltite-semantics (STRING, UNSTRING, functions)]
progress: 0
batch: 294
---

## Brief

From the audit T0892 (tasks/T0892-*.md, section Defects, with causes and lines; rows in design/cases/strings-functions.tsv of koopa-rs-t0892-audit-strings-functions). Accepted though the pages forbid them: STRING into a group, COUNT IN without DELIMITED BY, REVERSE of a number, a POINTER too small for the receiver. An error of check and run for the MF dialects at the levels whose page says so; docs tell who is affected.

## Log

## Time

## Result

## Notes for others
