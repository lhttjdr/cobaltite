---
id: T0778
title: Java - a parameter the first program did not get ends the run although AND/OR leaves its comparison out
state: dropped
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.6
progress: 0
depends: [T0770]
claims: [crates/cobaltite-java/src/unknown.rs]
commits: []
---

## Brief

Also on main. `reach_before` (crates/cobaltite-java/src/unknown.rs:205) checks the whole condition before the statement; run evaluates the second side of AND and OR only if it matters. Example: parameters from the description, T left out, N = 1: `IF N > 1 AND T = 'ab'` goes on in run and ends in Java with "T is used, but the program was called without it". Use the check at each comparison that T0770 brought. Cross-check tests for IF, EVALUATE, PERFORM UNTIL, SEARCH.

## Time

## Log

- 2026-12-29 pm: dropped: joined to T1118, the same cause.

- 2026-12-27 00:39 pm: created from the review of T0770.

## Result

## Notes for others
