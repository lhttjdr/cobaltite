---
id: T1190
title: "Pro*COBOL: what the precompiler reads of a host variable's entry"
short: "Pro*COBOL：宿主变量条目里 REPLACE、JUSTIFIED 误收"
state: running
priority: medium
size: S
estimate_h: 1.5
depends: [T1176]
claims: []
branch: t1193-forms
worktree: ../koopa-rs-t1193-forms
batch: 304
progress: 30
updated: 2026-12-30 19:26
---

## Brief

studies/found-2026-12-30.md section 2, No. 4. Pages on REPLACE first (G5, section 4).

## Log
- 2026-12-30 18:41 task-investigator: Study written: REPLACE is done (USR013, T1175); JUSTIFIED is forbidden up to 11.2 and valid from 12.1 on (bug 9266470); 1 slice, 1.5 h. studies/T1190.md, selfcheck/T1190-matrix.tsv, -points.md.
- 2026-12-30 19:12 feasibility-checker: study passed with corrections ("Checked"); design written in t1193-forms: page, rows, matrix, self-check, guide text.
- 2026-12-30 19:26 feasibility-checker: design handed in, t1193-forms 8ad963b91; self-check whole, local docs tests green. Not run: golden full, any build of the rule.

## Affected

With `--sql oracle:8.0.5` to `oracle:11.2` a program whose SQL uses an item with JUSTIFIED ran and stops before the run (PCB-00214). What to do: an item with VARYING in the SQL and a MOVE of its length, or the version 12.1 where that is the precompiler. Without a version and from 12.1 on nothing changes. Guide in en, zh, ja: `selfcheck/T1190-guide.md`.

## Time
- 2026-12-30 18:13 → 2026-12-30 18:41 task-investigator (T1190, T1193 and T1195 together)
- 2026-12-30 18:44 → 2026-12-30 19:26 feasibility-checker (T1190, T1193 and T1195 together, study and design)
