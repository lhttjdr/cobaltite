---
id: T1195
title: "Micro Focus: $SET between statements, first SWITCH-TYPE, REMAINDER, RETRYLOCK"
short: "Micro Focus：语句之间的 $SET 被拒绝"
state: running
priority: high
size: M
estimate_h: 5
depends: [T1149, T1150]
claims: []
branch: t1195-set
worktree: ../koopa-rs-t1195-set
batch: 304
progress: 35
updated: 2026-12-30 20:12
---

## Brief

studies/found-2026-12-30.md section 2, No. 9.

## Log
- 2026-12-30 18:41 task-investigator: Study written: 52 directives with any, 9 not by place. REMAINDER and RETRYLOCK by the page, SWITCH-TYPE with a decision; 4 slices, 5 h. studies/T1195.md, selfcheck/T1195-matrix.tsv, -points.md.
- 2026-12-30 19:12 feasibility-checker: study passed with corrections ("Checked"); design written in t1193-forms: page, rows, matrix, self-check, guide text.
- 2026-12-30 19:26 feasibility-checker: design handed in, t1193-forms 8ad963b91; self-check whole, local docs tests green. Not run: golden full, any build of the rule.
- 2026-12-30 20:06 feasibility-checker: review 1 answered, eb93c35d9: REMAINDER"1" stays for Server Express, every late form named in the guide, SYNC from 12.0 and seven others from 11.0 on.
- 2026-12-30 20:12 engineer: code started in t1195-set c917c3a22; no pool today, code checked by reading and local-run.sh.

## Affected

- A late directive which has to stand first and changes nothing ran without a word and stops now (list and message in `selfcheck/T1195-guide.md`). What to do: move the line before IDENTIFICATION DIVISION, or take it out.
- One of 19 directives which cannot be in `$SET`: `check` has a remark, `lint` a warning, so its status is 1. What to do: take it out, or `--directives`.
- `--dialect MF:SX-2.0` to `MF:SX-5.0`: REMAINDER behind the first line stops there. No result of a DIVIDE changes.
- REMAINDER, RETRYLOCK and SWITCH-TYPE behind a statement, refused today, run.

## Time
- 2026-12-30 18:13 → 2026-12-30 18:41 task-investigator (T1190, T1193 and T1195 together)
- 2026-12-30 18:44 → 2026-12-30 19:26 feasibility-checker (T1190, T1193 and T1195 together, study and design)
- 2026-12-30 19:33 → 2026-12-30 20:06 feasibility-checker (corrections of the designs, T1190, T1193 and T1195 together)
- 2026-12-30 20:12 → (open) engineer (code)
