---
id: T0936
title: CALL - a part of an item after RETURNING or GIVING is refused though no page forbids it
short: RETURNING 部分引用被拒绝
state: running
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
depends: [T0884]
claims: []
progress: 0
---

## Brief

`CALL "S" RETURNING T(2:3)` is refused ("a part of T cannot be after RETURNING"). T0884 found no page that forbids it. Research first (Micro Focus CALL, identifier rules; IBM Language Reference; the ISO drafts), then execute it in run, compiled and Java for the dialects whose pages allow it, or keep the refusal with the page that says so.

## Time

## Log

## Result

## Notes for others
