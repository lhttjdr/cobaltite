---
id: T1311
title: Java runs a source with a class before the first program, which run refuses
short: Java 能跑、run 却拒绝的程序（类写在第一个程序之前）
state: todo
priority: medium
size: S
estimate_h: 2
owner: -
worktree:
branch:
depends: [T1213]
claims: []
progress: 0
---

## Brief

Found by the unit loop of T1213 (2026-12-31; differences.tsv of t1213-debugging, 6f22fefae), on main too: run refuses, Java translates and runs. By the rule of the project Java does what run does or refuses before running: find out which of the two is right by the page, then make them equal. With it: three_ways finds no class to start when REPLACE makes the PROGRAM-ID (a fault of the harness).

## Log

## Time

## Result

## Notes for others
