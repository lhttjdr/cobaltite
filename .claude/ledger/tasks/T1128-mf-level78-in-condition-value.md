---
id: T1128
title: Micro Focus: a level-78 constant in the VALUE of a condition-name is refused
short: 条件名 VALUE 用 78 级常量被拒
state: planned
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree:
branch:
depends: []
claims: []
progress: 0
batch: 295
---

## Brief

`78 tru value 1. ... 88 eof value tru.` stops with `not supported: value tru` (tried on main, --dialect MF); the vendor's example HRCLRHCALL7C uses it, and such constants are ordinary in Micro Focus programs. Find the page (VALUE of level 88, constant-name, level 78), then accept it for every form (single, list, THRU, numeric, alphanumeric, figurative, a constant of an expression, CONSTANT directive), in run, compiled, Java, check, graph (value known) and lint. Other dialects with constants (GnuCOBOL measured with cobc) as their pages say. Second point, same worktree: Java: MOVE ALL to an item of 100000 bytes gives a string constant which javac refuses (constant too long).

## Log

## Time

## Result

## Notes for others
