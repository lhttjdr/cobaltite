---
id: T0736
title: Micro Focus - a part of a DBCS item given to a prototype with a fixed length counts characters as bytes
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.3
actual_min: 6
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0713-mf-calls-small
commits: [77b4e4e0a]
started: 2026-12-26 19:16
updated: 2026-12-26 20:03
depends: [T0678]
---

## Brief

From the report of T0678, read and not measured: the length check of CALL against its prototype takes the length of a reference modified DBCS (or national) item in characters, so valid code can be refused as too short. Count bytes; test with DBCS and national items.

A length given by a level 78 name counts as known too: `C6(1:LEN)` with `78 LEN VALUE 5` for PIC X(5) is refused as not known before the run (`prototypes.rs` `length_of_part`). Valid code.

## Time

- 2026-12-26 19:16 → 19:39 runtime-engineer (4 min of about 25 shared by six tasks)
- 2026-12-26 19:39 → 20:03 runtime-engineer (2 min of 24 shared by six tasks, EC2)

## Log

- 2026-12-26 18:50 pm: created from the report of T0678.
- 2026-12-26 19:39 runtime-engineer: was still missing in the code; code, tests and docs written, not compiled. blocked: needs EC2.
- 2026-12-26 20:03 runtime-engineer: review findings fixed, tests green, committed 77b4e4e0a.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

Committed as 77b4e4e0a in t0713-mf-calls-small. Tests on EC2: check of the workspace 0 warnings; the binaries of the changed crates pass (list in T0713). Golden and NIST not run.

- Start and length of a part count characters of 2 bytes for DBCS and national items; a constant of level 78 counts as known where it is the whole of the start or length. `1:LEN + 1` stays not known.
- Tests: dbcs_part_and_call_prototype_… (interp micro_focus_dbcs.rs), parts_by_constants_of_level_78_… (micro_focus_prototypes.rs), unit test in semantics/prototypes.rs.
- National items: no test. A national argument is refused earlier for its class (UCA034), so no program reaches the length.
- Found: a PIC N item (DBCS by NSYMBOL"DBCS", the default, HRCDRHCDIR8A) counts as class Other in the prototype check and is refused as UCA034; PIC G is taken. Not changed.
