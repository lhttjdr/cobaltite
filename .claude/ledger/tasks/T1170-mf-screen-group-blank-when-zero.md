---
id: T1170
title: "MF: clauses on a group of a screen: BLANK WHEN ZERO is refused, JUSTIFIED ignored without a word"
short: MF 画面：组项目的 BLANK WHEN ZERO 被忽略
state: running
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-t1170-screen-group
branch: t1170-screen-group
depends: []
claims: []
progress: 80
batch: 298
---

## Brief

HRLHLHPDF501: the clause on a group of the Screen Section holds for the items of the group. Tried: 00 is shown instead of blanks, nothing is told (studies/backlog-2.tsv, line 88 of found.md; screens.rs). Run, compiled, Java. Look at the other clauses which a screen group hands down (SIGN, USAGE, AUTO, FULL, JUSTIFIED, colours) with the same page.

Corrected by the points of the review (2026-12-30 05:36, selfcheck/T1170-points.md): since T1157 main refuses the numeric case as "not yet" (number_clauses.rs:170, DAT-457), so this lifts a refusal. JUSTIFIED on a group is still dropped without a word (P4): that is the wrong result. Java refuses every screen: ways are run and compiled. Decision of the PM on P5 and P6 (SIGN, BELL, BLANK LINE, ERASE, SIZE on a group: the page of the clause says elementary items only, HRLHLHPDF501 says in general that a group hands its clauses down): the page of the clause is the special one; what it forbids is a registered point, refused by default, with today's result at `unguaranteed`, unless an example of the vendor has it on a group.

## Log
- 2026-12-30 05:31 runtime-engineer: started; read the points, the pages of the Screen Section (ED 2.1 en, HRLHLHPDF501 to 50Y) and the code
- 2026-12-30 06:11 runtime-engineer: rows DAT-690 to 709, design, code, guide and evidence written; decision on BLANK SCREEN by the page (501, 505); found on the way: HRLHLHPDF506 has the zero shown in the current field, main showed blanks (corrected). Tests of tests-for.py green but for three corrections; results_of_run: 3 programs changed, all meant. Mutants for `control` run now. progress 80 (left: control, last tests, precheck, commit)

## Time
- 2026-12-30 05:31 → (open) runtime-engineer

## Result

## Notes for others
