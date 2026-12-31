---
id: T1333
title: GO TO. without a name which no ALTER has set goes on without a word
short: GO TO. 没有 ALTER 设置目标时悄悄继续
state: blocked
wait_reason: "设计已通过；中优先级，等高优先级的先做"
updated: 2027-01-01 01:01
priority: medium
size: S
estimate_h: 2.5
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1333
branch: t1333
depends: []
claims: []
progress: 0
batch: -
---

## Brief

Found by the design of T1279 (selfcheck/T1279-logs/today-fatal.log): MF emrunt 214 is Fatal; run, compiled and Java go on with status 0. Search the pages of each dialect (IBM LR: undefined; GnuCOBOL: measure) first.

## Log

- 2027-01-01 03:31 pm: design passed (3f41dfb751); medium priority: its code waits while high ones can be done (user: always from the top)

- 2026-12-31 22:08 task-investigator: study written, studies/T1333.md: MF and IBM pages say CONTINUE (HRLHLHPDF909; LR 6.5 p. 382), cobc 3.2 goes on; only RM/COBOL must stop (LR 12 PDF p. 345, error 209). Compiled not tried (old runtime library beside the binary).
- 2026-12-31 22:25 feasibility-checker: feasibility: PASS; compiled proved; Java belongs to the slice (RM with a rule file of ASCII signs is translated); NIST does not run RM; estimate 2.5 h; "Checked" in studies/T1333.md
- 2027-01-01 01:12 internal-designer: design 12204cc1bc in t1333: rule run.unaltered-go-to (RM error, all others continue), design/control-flow.md, CTL-338 to 352, FML-149 and 150, proof whole. New for RM: check and lint report what only the fall through reaches (FLW001).
- 2027-01-01 01:25 internal-designer: return 1 answered, 3f41dfb751: CTL-353 to 357, error 209 to the User's Guide

## Time

- 2026-12-31 21:16 → 2026-12-31 22:08 task-investigator (both studies, T1333 and T1305, together 52 min, much of it waiting for the build)
- 2027-01-01 01:01 → 2027-01-01 01:12 internal-designer (design; with T1273, 00:31 to 00:35 before)

## Result

## Notes for others
- 2026-12-31 22:08 pm: Micro Focus and IBM keep CONTINUE (HRLHLHPDF909). Only RM/COBOL stops (LR 12 PDF p. 345, error 209). ISO 1985 and Hitachi unchanged; no point without a search. Error 214 of Micro Focus is noted in the guide only if it helps.
- 2027-01-01 00:31 pm: design given out.
- 2027-01-01 01:01 pm: the designer was stopped by the usage limit; resumed.
