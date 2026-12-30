---
id: T1193
title: "Micro Focus: five valid forms refused"
short: "Micro Focus：5 种合法写法被拒绝"
state: running
priority: high
size: M
estimate_h: 6.5
depends: []
claims: []
branch: t1193-code
worktree: ../koopa-rs-t1193-code
batch: 304
progress: 30
updated: 2026-12-30 19:36
---

## Brief

studies/found-2026-12-30.md section 2, No. 7; five commits. Lines 45, 61, 87, 90, 125 of found.md.

## Log
- 2026-12-30 18:41 task-investigator: Study written: 3 of 5 forms valid and refused, DISPSIGN"ROCKET" done, 01 CONSTANT reserved from level 21 on. Two roots in the grammar; 5 slices, 6.5 h. studies/T1193.md, selfcheck/T1193-matrix.tsv, -points.md.
- 2026-12-30 19:12 feasibility-checker: study passed with corrections ("Checked"); design written in t1193-forms: page, rows, matrix, self-check, guide text.
- 2026-12-30 19:26 feasibility-checker: design handed in, t1193-forms 8ad963b91; self-check whole, local docs tests green. Not run: golden full, any build of the rule.
- 2026-12-30 19:36 parser-engineer: code started in koopa-rs-t1193-code (8ad963b91), slice 1 first. No pool today.

## Affected

None that runs today stops. Programs refused today run: names with a digit or `_` behind C, PASCAL, STDCALL of ENTRY and PROGRAM, PROCEDURE, FUNCTION after ADDRESS OF; ADDRESS OF PROGRAM in EVALUATE and INITIALIZE; INITIALIZE of a group with a constant by its type; `01 T CONSTANT TYPEDEF.`; parentheses of EXECSP. The data flow of such an INITIALIZE has no write to the constant. `01 CONSTANT` from level 21 on: other words, the same refusal. Guide: `selfcheck/T1193-guide.md`.

## Time
- 2026-12-30 18:13 → 2026-12-30 18:41 task-investigator (T1190, T1193 and T1195 together)
- 2026-12-30 18:44 → 2026-12-30 19:26 feasibility-checker (T1190, T1193 and T1195 together, study and design)
- 2026-12-30 19:36 → (open) parser-engineer
