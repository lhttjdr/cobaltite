---
id: T1019
title: analyze: a class name with digits is cut in INHERITS FROM, uses of inherited data are lost
short: analyze：带数字的类名被截断
state: running
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T0981]
claims: [crates/cobaltite-graph (inherited.rs)]
progress: 0
batch: 294
---

## Brief

words_of in inherited.rs splits a class name with digits: DFL504 INHERITS FROM DFL512 WITH DATA is read as DFL from DFL, with a wrong warning and lost uses in analyze. Names with digits, hyphens, underscores, lower case, AS literal, names from the REPOSITORY (CLASS X AS "y"). Also: where WITH DATA is not resolved, its uses are told in unknown and not only in a warning; OB::Prop without brackets is taken as an invocation of the property method if the page says so. Look for other places that cut names out of text by hand.

## Log

## Time

## Result

## Notes for others
