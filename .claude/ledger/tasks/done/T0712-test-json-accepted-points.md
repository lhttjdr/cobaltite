---
id: T0712
title: cobaltite test --json tells the points accepted while running
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.3
actual_min: 5
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0713-mf-calls-small
commits: [fbd334f38]
started: 2026-12-26 19:16
updated: 2026-12-26 20:03
depends: [T0663]
---

## Brief

T0663 prints the warnings of points accepted while running in the text output of cobaltite test only. The JSON, which agents read, has to carry them too (code, message, place), with the docs of the format.

## Time

- 2026-12-26 19:16 → 19:39 runtime-engineer (4 min of about 25 shared by six tasks)
- 2026-12-26 19:39 → 20:03 runtime-engineer (1 min of 24 shared by six tasks, EC2)

## Log

- 2026-12-26 18:04 pm: created from the report of T0663/T0684.
- 2026-12-26 19:39 runtime-engineer: was still missing in the code; code, tests and docs written, not compiled. blocked: needs EC2.
- 2026-12-26 20:03 runtime-engineer: review findings fixed, tests green, committed fbd334f38.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

Committed as fbd334f38 in t0713-mf-calls-small. Tests on EC2: check of the workspace 0 warnings; the binaries of the changed crates pass (list in T0713). Golden and NIST not run.

- Each test case of `cobaltite test --json` has `unspecified`, the list of the document of run (id, name, class, level, source, count, position). With --compiled and --java it is null, and the warnings stay in `errors`, as those processes give text without a place.
- The entries have no message text, as in run --json; the code and the name are there.
- Tests: json.rs (each outcome; compiled and Java), returning_of_a_unit_test_routine_uca040_… (unit_test.rs). Docs: using/json.md, execution/mfunit.md (en, zh, ja).
