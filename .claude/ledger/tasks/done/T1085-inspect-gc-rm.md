---
id: T1085
title: INSPECT: GnuCOBOL LEADING ... AFTER with another phrase counts one less; RM/COBOL 12 TRAILING missing
short: INSPECT：GC 计数差一、RM TRAILING
state: dropped
priority: medium
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
sprint: 306
depends: [T1054]
claims: [crates/cobaltite-interp]
progress: 0
kind: code
phases: [study, design, code, unit]
---

## Brief

Two points of T1054's report: measure the first with cobc 3.2; the second from the RM/COBOL 12 manual.

## Log
- 2026-12-30 13:10 task-investigator: study: part 1 true, the rule of cobc is found (5470 cases without a miss, but where LEADING counts exactly one character); belongs into rule 2c of T1156. D1 for the PM. Part 2 (RM TRAILING) is a feature with its rule, 1.5 h, low, a task of its own. studies/T1085.md.
- 2026-12-30 PM: also GC, INSPECT TALLYING with LEADING beside CHARACTERS BEFORE, no shared storage: cobc counts EE 5, run 4 (~/.cobaltite/scratch-moved/t1127/t1127r2/lead2.cbl); the limit in design/inspect.md names only LEADING with AFTER.

## Time

## Result

## Notes for others
- 2026-12-30 04:28 pm: takes over a line of found.md: C | 2026-12-30 | GC, INSPECT TALLYING, a phrase behind LEADING | counts otherwise than cobc without shared storage: 4 against 5, 140 against 144; LEADING of cobc can alter later INSPECTs of a run, measure one process a case | measured, cobc 3.2 (lead2.cbl, lea3.cbl) | T1127 | 1 | other dialect; T1127 slice 2 refuses part of it
- 2026-12-30 pm: GnuCOBOL half goes to T1156 (rule 2c, studies/T1085.md; D4: as cobc measures it, with the warning; where cobc has a memory fault, refused). RM TRAILING is T1204.
- 2027-01-01 pm: closed: the GnuCOBOL half came with T1156 (delivery 309), the RM half is T1204.
