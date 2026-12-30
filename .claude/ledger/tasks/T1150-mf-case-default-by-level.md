---
id: T1150
title: Micro Focus CASE: the default by level and platform, with the guide
short: MF CASE：按级别与平台的默认值
state: review
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1150
branch: t1150
depends: [T0997, T1149, T1223]
claims: []
commits: []
progress: 10
actual_min: 2
updated: 2026-12-31 06:08
---

## Brief

Slice 3 of studies/T0997.md: affected programs, tests and guide pages are listed there.

## Log
- 2026-12-31 06:08 task-investigator: loop 0 study written, studies/T1150.md (99 lines): pages by level and platform (16/17 CASE no platform; 18-24 NOCASE Windows / CASE UNIX; 0-12 and 14 NOCASE; 13 and 15 no page), grid of 30 runs + Java + compiled with the main binary (all NOCASE today), places, neighbours (T1149/T1223/T1236 needed; T0771 for no-platform), affected table corrected per PM note, assumptions A1-A9, cut (slice 1 unix 2.5-3 h now; slices 2-3 after T0771), decisions D-A to D-E. Gate submitted for feasibility-checker; waiting for review. Progress 10: study done (step 1 of 10: study, design, code, unit).
- 2026-12-31 06:20 feasibility-checker: study RETURN (gates.tsv); "Checked" added to studies/T1150.md (A1-A7 proved, A8 open, A9 partly; R1-R5). R1: T1223 slice 3 is not designed, not in work, no task (T1223 code is slices 2a/2b); on main with CASE, unquoted `PROGRAM-ID. sub.` stops UCA082 for CALL "sub" and CALL "SUB", so the affected rows and P6/P7 (remedy "same letters in the CALL") are wrong on the tree the cut names. R2: index/find/export and lint SCP003/SCP004 stay any-case after T1149 slices 1-2 and T1236 slice 1 (T1149 slice 4, T1236 slices 2-4, none designed). R3: T1149/T1223/T1236/T1195 not in main; T1195 in batch 304 despite depends T1150. R4: docs/using/directives.md:57, 719 missed (`$SET CASE` inside a program becomes accepted by does_same under the default), input description names affected; evidence silent on levels 13/15. R5: no row-id range in row-ids.md; 2.5-3 h likely 4-5 h beside T0987 (6 h). D-A(a), D-B(a), D-C(a) recommended; D-D wording needs R1/R2; D-E for follow-up slices only. PM to decide T1223 slice 3 or accept UCA082 stops before design.

## Time
- 2026-12-31 06:06 → 06:08 task-investigator (2 min)

## Result
Loop 0 study handed in: studies/T1150.md (99 lines, 8 sections), no product code, no commits. Gate: study submit for feasibility-checker. Awaiting pass and the decisions D-A to D-E.

## Notes for others
- For the PM: slice 1 needs T1236 slice 1 too (names in items), not only T1149, T1223 slice 3; T1150 has no row-id range in row-ids.md; decisions D-A to D-E of studies/T1150.md wait (rules command with defaults, levels 13/15, cut, user notice wording).

## Decisions of the PM, 2026-12-30 12:45
D1: levels 16 and 17 with CASE and no platform named: a point of the policy, not a default for Windows (replaces the decision of 12-29). D2: no platform: only after T0771. D3: the user is told of the stops with UCA082 before slice 1 is merged.
- PM 2026-12-30, tell the user before the merge of slice 1: with T1223 slice 3 the UNIX default CASE gives no UCA082 stop any more; `PROGRAM-ID. sub.` with `CALL "SUB"` then finds nothing (ON EXCEPTION, or the run ends). Table of this task to correct. Needs T1223 slice 3, T1236 slice 1.
