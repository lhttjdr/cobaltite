---
id: T0715
title: Micro Focus - RETURNING of a binary item of another size than the prototype, which RELAXED allows
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
actual_min: 15
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0713-mf-calls-small
commits: [77b4e4e0a]
started: 2026-12-26 19:16
updated: 2026-12-26 20:03
depends: [T0679]
---

## Brief

T0678 refuses it as not supported. The pages of PROTOTYPE"RELAXED" allow it (page IDs in the Result of tasks/T0657-*.md and in T0678). Run, compiled and Java, with tests.

## Time

- 2026-12-26 19:16 → 19:39 runtime-engineer (6 min of about 25 shared by six tasks)
- 2026-12-26 19:39 → 20:03 runtime-engineer (9 min of 24 shared by six tasks, EC2)

## Log

- 2026-12-26 18:12 pm: created from the report of T0678.
- 2026-12-26 19:39 runtime-engineer: was still missing in the code; code, tests and docs written, not compiled. blocked: needs EC2.
- 2026-12-26 20:03 runtime-engineer: review findings fixed, tests green, committed 77b4e4e0a.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

Committed as 77b4e4e0a in t0713-mf-calls-small. Tests on EC2: check of the workspace 0 warnings; the binaries of the changed crates pass (list in T0713). Golden and NIST not run.

- The program gets a place described as the prototype, with the value of the item (same storage, HRLHLHDPF602); what comes back is cut or extended to the item before NOT ON EXCEPTION (HRCDRHCDIR7K). Interpreter and compiled.
- Refused before the run: with call convention 1024 (HHMXCHMIXL19), or if one of the two is larger than an address.
- Java refuses it before translating, as the other copies of prototypes (T0680 has them). So the Java part of the brief is not done.
- Tests: relaxed_binary_item_after_returning_… (interp), call-prototypes-mf (compiled), call_prototypes_… (Java refusal).
- After the review: subscripts and OCCURS DEPENDING ON counts of the item are settled before the CALL (`settled` in ir/prototypes.rs), tested in run and compiled. New refusal: an item described by a pointer, as the program can change the pointer.
