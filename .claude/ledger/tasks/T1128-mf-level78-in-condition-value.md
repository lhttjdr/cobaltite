---
id: T1128
title: Micro Focus: a level-78 constant in the VALUE of a condition-name is refused
short: 条件名 VALUE 用 78 级常量被拒
state: running
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t1128
branch: t1128-level78-in-88
depends: []
claims: [Cobol.kg level 88, conditions.rs condition_values, operands.rs literal, types.rs values, texts.rs quoted]
progress: 60
batch: 295
---

## Brief

`78 tru value 1. ... 88 eof value tru.` stops with `not supported: value tru` (tried on main, --dialect MF); the vendor's example HRCLRHCALL7C uses it, and such constants are ordinary in Micro Focus programs. Find the page (VALUE of level 88, constant-name, level 78), then accept it for every form (single, list, THRU, numeric, alphanumeric, figurative, a constant of an expression, CONSTANT directive), in run, compiled, Java, check, graph (value known) and lint. Other dialects with constants (GnuCOBOL measured with cobc) as their pages say. Second point, same worktree: Java: MOVE ALL to an item of 100000 bytes gives a string constant which javac refuses (constant too long).

## Cases

Rows CTL-187 to CTL-199 of design/cases/control-flow.tsv (worktree): numeric, text, FALSE, $SET CONSTANT, other usages, item as value, undefined name, ALL constant, ALL number, 100000 bytes, GnuCOBOL, check, graph and lint.

## Log

- 2026-12-29 13:25 runtime-engineer: koopa-rs-t1003-295 does not have it (only floating literals in 88). THRU, FALSE and a constant first in a list did not even parse. Page: HRLHLHCLANU014F005, a constant-name wherever a literal appears; cobc 3.2 takes every form too.

## Time

- 2026-12-29 13:19 → (open) runtime-engineer

## Result

## Notes for others
