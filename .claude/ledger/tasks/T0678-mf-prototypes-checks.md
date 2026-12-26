---
id: T0678
title: Micro Focus - checks of CALL literal against its prototype (piece B)
state: running
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.8
depends: [T0677]
started: 2026-12-26 17:47
actual_min: 18
progress: 80
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0677-prototypes
branch: t0677-prototypes
updated: 2026-12-26 18:29
---

## Brief

Piece B: number, type, BY phrase, RETURNING, DELIMITED, ANY, REPEATED and ENTRY; error 1059-E. No page says what the code does after a mismatch: a registered point.

Evidence, files and page IDs: tasks/T0657-mf-program-prototypes-callconv.md, Result. Points P1 to P8 are registered with a code and tested where they occur. Docs in three languages.

## Time

- 2026-12-26 17:47 → 2026-12-26 17:59 runtime-engineer (12 min)
- 2026-12-26 18:18 → 2026-12-26 18:29 runtime-engineer (6 min)
- 2026-12-26 18:37 → (open) runtime-engineer

## Log

- 2026-12-26 12:42 pm: created from the split of T0657.
- 2026-12-26 17:27 pm: dispatched, batch 282, code first without the box.
- 2026-12-26 18:12 runtime-engineer: checks written in semantics/prototypes.rs: convention, phrase, number, description, DELIMITED, RETURNING; RELAXED rules (HRCDRHCDIR7K); UCA030, UCA031, UCA032, UCA034, UCA035.
- 2026-12-26 18:12 runtime-engineer: tests written, each code at default, measured and unguaranteed. Worktree `C:/Users/lhttjdr/Workspace/koopa-rs-t0677-prototypes`, uncommitted; diff with new files (T0677 to T0679 together): `C:/Users/lhttjdr/.cobaltite/patches/T0677.patch`. Nothing was compiled or run.
- 2026-12-26 18:12 runtime-engineer: state blocked: needs EC2 (box off, start not approved). progress 80% = code, tests and docs written; compile, test runs and fixes left.
- 2026-12-26 18:12 runtime-engineer: the three tasks were worked on together from 17:31 to 18:12 (41 min in all); the split between them is an estimate, not measured.
- 2026-12-26 18:29 runtime-engineer: review findings 1, 2, 4, 5: groups compared by structure (`has_same_definition`), also for RETURNING; variable lengths count with the least (`least_length`, `length_of_part`), and an argument described as the parameter always fits; UCA032 only if the prototypes differ (`is_alike`; no page and no message title forbids a second one); a COPY which was read is no longer refused among the arguments, one which was not still is. Tests for each, and for every refusal named under finding 4. Nothing was compiled or run.
- 2026-12-26 18:29 runtime-engineer: state blocked: needs EC2. The three tasks took 11 min together from 18:18; the split is an estimate.

## Result

A CALL with a literal is checked against its prototype before anything runs; a mismatch is UCA030 with the COBCH number where there is one. Points: UCA031 (definition differs), UCA032 (several prototypes), UCA034 (class without a rule), UCA035 (numeric literal). `check`, `run`, `java` and `compile` refuse alike.

Worktree `C:/Users/lhttjdr/Workspace/koopa-rs-t0677-prototypes`, uncommitted; diff with new files (T0677 to T0679 together): `C:/Users/lhttjdr/.cobaltite/patches/T0677.patch`. Nothing was compiled or run.

To run on EC2, after the list of T0677:

- `cargo test --locked -p cobaltite-semantics --test prototypes`, `--lib prototypes::`
- `cargo test --locked -p cobaltite-interp --test micro_focus_prototypes`
- `cargo test --locked -p cobaltite-cli --test unspecified call_prototypes_and_uca030`
- `cargo test --locked -p cobaltite-cli --test compile a_mismatch_with_a_prototype`

## Notes for others

- Not sure before the run: the test of more than 18 digits (`$SET P64 ARITHMETIC"VSC2"`, PIC 9(19) COMP-5) assumes that such an item has 8 bytes.
- A part of a DBCS item counts its characters as bytes in the length check, so it can be refused as too short. From reading only; follow-up.
- RETURNING of a binary item of another size than the prototype (RELAXED allows it) is refused as not supported: follow-up.
- PROTOTYPE NORMAL, STRICT and REQUIRED stay refused (T0682).
