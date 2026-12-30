---
id: T1170
title: "MF: clauses on a group of a screen: BLANK WHEN ZERO is refused, JUSTIFIED ignored without a word"
short: MF 画面：组项目的 BLANK WHEN ZERO 被忽略
state: merged
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-t1170-screen-group
branch: t1170-screen-group
depends: []
claims: []
progress: 100
actual_min: 252
batch: 299
updated: 2026-12-30 11:07
---

## Brief

HRLHLHPDF501: the clause on a group of the Screen Section holds for the items of the group. Tried: 00 is shown instead of blanks, nothing is told (studies/backlog-2.tsv, line 88 of found.md; screens.rs). Run, compiled, Java. Look at the other clauses which a screen group hands down (SIGN, USAGE, AUTO, FULL, JUSTIFIED, colours) with the same page.

Corrected by the points of the review (2026-12-30 05:36, selfcheck/T1170-points.md): since T1157 main refuses the numeric case as "not yet" (number_clauses.rs:170, DAT-457), so this lifts a refusal. JUSTIFIED on a group is still dropped without a word (P4): that is the wrong result. Java refuses every screen: ways are run and compiled. Decision of the PM on P5 and P6 (SIGN, BELL, BLANK LINE, ERASE, SIZE on a group: the page of the clause says elementary items only, HRLHLHPDF501 says in general that a group hands its clauses down): the page of the clause is the special one; what it forbids is a registered point, refused by default, with today's result at `unguaranteed`, unless an example of the vendor has it on a group.

## Log
- 2026-12-30 05:31 runtime-engineer: started; read the points, the pages of the Screen Section (ED 2.1 en, HRLHLHPDF501 to 50Y) and the code
- 2026-12-30 06:11 runtime-engineer: rows DAT-690 to 709, design, code, guide and evidence written; decision on BLANK SCREEN by the page (501, 505); found on the way: HRLHLHPDF506 has the zero shown in the current field, main showed blanks (corrected). Tests of tests-for.py green but for three corrections; results_of_run: 3 programs changed, all meant. Mutants for `control` run now. progress 80 (left: control, last tests, precheck, commit)
- 2026-12-30 07:48 runtime-engineer: P14 to P16 and both reviews answered in one round: BLANK SCREEN first and once, one remedy each, rows DAT-690 to 729, search. Commits 71cd09054, 7ba2e5bbe. progress 100 (rows, docs, controls, self-check done)
- 2026-12-30 08:39 runtime-engineer: one rule for whose BLANK SCREEN takes effect, DAT-740 to 748; main merged; 09b541271, precheck ok
- 2026-12-30 09:13 runtime-engineer: table of the words of CONTROL, NO takes away only its own form, bells counted; 65f1d3df8, precheck ok, tests.log made on that commit
- 2026-12-30 09:39 runtime-engineer: NO of CONTROL for all four pairs, one function, DAT-800 to 804; 54f1f0a2a (77b20535a had a red test and was replaced within minutes, not to be taken); precheck ok
- 2026-12-30 10:05 runtime-engineer: page of each word of CONTROL, CONTROL at a group in DAT-800; 71b02bb6d, changed tests and docs tests green

## Time
- 2026-12-30 05:31 → 2026-12-30 07:48 runtime-engineer (137 min)
- 2026-12-30 07:54 → 2026-12-30 08:41 runtime-engineer (47 min)
- 2026-12-30 08:41 → 2026-12-30 09:14 runtime-engineer (33 min)
- 2026-12-30 09:15 → 2026-12-30 09:39 runtime-engineer (24 min, T1173 written in the same time)
- 2026-12-30 09:58 → 2026-12-30 10:09 runtime-engineer (11 min, half of it with T1173)

## Result
- Commits 71cd09054, 7ba2e5bbe, 09b541271, 65f1d3df8, 54f1f0a2a (main merged: 4db9b858c) in t1170-screen-group. Rows DAT-690 to 729 (DAT-457 changed), design/data-descriptions.md, guide other-results.md, screens.md, numbers.md, json.md, unspecified-behaviour.md, evidence.
- Points USC051 (BELL, ERASE, BLANK LINE at a group) and USC052 (SIGN).
- Self-check: selfcheck/T1170-design.tsv, T1170-code.tsv; logs in selfcheck/T1170-logs. One condition (is_number) turns no test red, told there.
- Not changed, found: GnuCOBOL drops JUSTIFIED and SIGN of a screen group (DAT-728, 729, defect); the word JUSTIFY in CONTROL does nothing, at an item too (HRLHLHPDF509); LINE and COLUMN of a group are only the place of its entry, not looked at against HRLHLHPDF501.

## Notes for others
