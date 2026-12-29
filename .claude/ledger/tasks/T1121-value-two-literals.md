---
id: T1121
title: VALUE with two literals is read as the BS2000 form in other dialects and the item gets no value
short: VALUE 1 1 被静默丢掉初值
state: running
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1046-joined
branch: t1046-joined
depends: [T1090]
claims: []
progress: 70
batch: 295
---

## Brief

01 N PIC S9 VALUE 1 1. is read as the BS2000 VALUE in MF, GC, IBM and ISO 1985; N gets no value without a word (only --strict names it). Other dialects refuse it with a message naming the page; BS2000 keeps it. Found by T1090 (its Notes).

## Log

- 2026-12-29 12:55 Refused in every dialect with the page of its format (CTL-212 to 217); guide docs/using/value.md. BS2000: the directive is refused already, so nothing is lost there either. Note: `VALUE 1 VALUE 2`, two clauses, still runs with the first; cobc refuses it.

## Time
- 2026-12-29 12:35 → running runtime-engineer

## Result

## Notes for others
