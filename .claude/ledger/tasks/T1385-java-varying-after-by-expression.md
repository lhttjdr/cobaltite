---
id: T1385
title: Java: PERFORM VARYING ... AFTER I FROM J + 1 BY O + 1 gets the step i = (j + 1) instead of i + (o + 1): Java loops for ever where run ends
short: Java：PERFORM VARYING 的 AFTER 步长算错，死循环
state: todo
priority: high
size: S
estimate_h: 1.5
owner: -
worktree:
branch:
depends: []
claims: []
progress: 0
batch: -
---

## Brief

Found by the unit review of T1268 (forms.tsv:397, IBM and MF; 2026-12-31 defect on main). Look at every place which writes FROM and BY of VARYING and AFTER with expressions, and at BY with a subscript or a function.

## Log

## Time

## Result

## Notes for others
