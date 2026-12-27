---
id: T0745
title: Java - an object reference in a LINKAGE group filled by the description gives Java that javac refuses
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.3
actual_min: 5
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0713-mf-calls-small
commits: [bcabd7d6d]
started: 2026-12-26 19:16
updated: 2026-12-26 20:03
depends: [T0684]
---

## Brief

Defect found by T0684: a program that uses such an item gives `g.ob()`, for which no accessor is generated. Generate it or refuse the item with a true message.

## Time

- 2026-12-26 19:16 → 19:39 runtime-engineer (2 min of about 25 shared by six tasks)
- 2026-12-26 19:39 → 20:03 runtime-engineer (3 min of 24 shared by six tasks, EC2)

## Log

- 2026-12-26 19:16 pm: created from the report of T0684.
- 2026-12-26 19:39 runtime-engineer: was still missing in the code; code, tests and docs written, not compiled. blocked: needs EC2.
- 2026-12-26 20:03 runtime-engineer: review findings fixed, tests green, committed bcabd7d6d.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

Committed as bcabd7d6d in t0713-mf-calls-small. Tests on EC2: check of the workspace 0 warnings; the binaries of the changed crates pass (list in T0713). Golden and NIST not run.

- Accessors of an object reference in an area are generated (the number of the object, high byte first, as the interpreter stores it), also in a table.
- A group with one which is not in an area and is used as a whole is refused as before.
- Test: description_parameters_references_are_null_… (java/tests/sql.rs) reads and sets them by name again.
- After the first EC2 run: the check for unknown bytes of an object reference uses a second accessor `<name>Text()` (`known_text` in unknown.rs), as javac refused `Cobol.pad` of a number.
