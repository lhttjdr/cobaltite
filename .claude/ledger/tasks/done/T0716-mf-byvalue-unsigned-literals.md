---
id: T0716
title: Micro Focus - literals 128 to 255 BY VALUE for an unsigned byte (32768 on for two bytes) are refused
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
actual_min: 5
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0713-mf-calls-small
commits: [77b4e4e0a]
started: 2026-12-26 19:16
updated: 2026-12-26 20:03
depends: [T0679]
---

## Brief

Read, not measured (review of T0677): refused both with a prototype whose parameter is unsigned and with SIZE. Find what the pages of BY VALUE and SIZE say about the range, then pass the value or keep the refusal with its page. Run, compiled and Java.

## Time

- 2026-12-26 19:16 → 19:39 runtime-engineer (3 min of about 25 shared by six tasks)
- 2026-12-26 19:39 → 20:03 runtime-engineer (2 min of 24 shared by six tasks, EC2)

## Log

- 2026-12-26 18:18 pm: created from the review of T0677.
- 2026-12-26 19:39 runtime-engineer: was still missing in the code; code, tests and docs written, not compiled. blocked: needs EC2.
- 2026-12-26 20:03 runtime-engineer: review findings fixed, tests green, committed 77b4e4e0a.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

Committed as 77b4e4e0a in t0713-mf-calls-small. Tests on EC2: check of the workspace 0 warnings; the binaries of the changed crates pass (list in T0713). Golden and NIST not run.

- HRLHLHPDF804: the literal is COMP-5 of its bytes, without conversion; only a program which describes a sign takes the highest bit as one. So a literal passes if its bytes hold it with or without a sign: 1 byte -128 to 255, 2 bytes to 65535, 4 bytes to 4294967295. With SIZE, without, and by a prototype.
- Beyond that it is refused as before ("does not fit in the … bytes").
- Behaviour change: 3000000000 BY VALUE was pinned as refused and now passes.
- Tests: literals_by_value_fill_their_bytes_hrlhlhpdf804, phrases_and_sizes_of_the_prototype_… (interp), call-prototypes-mf (compiled), call_prototypes_… (Java).
