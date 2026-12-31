---
id: T1162
title: Micro Focus: a CONSTANT passed BY REFERENCE
short: 常量按引用传给子程序
state: todo
priority: medium
size: S
estimate_h: 4
owner: runtime-engineer
worktree:
branch:
depends: [T1063]
claims: []
progress: 0
parent: T1063
kind: code
phases: [study, design, code, unit]
---

## Brief

A CALL that passes a CONSTANT BY REFERENCE is valid by the CONSTANT Clause page of VC 11.0 and 12.0 (example of COBCH1698). Matching prototype with CONSTANT: runs. Prototype without CONSTANT: refuse. No prototype: valid; only a change of the constant by the called program is not settled (registered point, there, not at the CALL). Study: studies/T1063.md section 10.

## Log

## Time

## Result

## Notes for others
