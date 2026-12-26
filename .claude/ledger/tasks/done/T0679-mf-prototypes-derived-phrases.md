---
id: T0679
title: Micro Focus - phrases a CALL takes from its prototype (piece C)
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.8
depends: [T0678]
started: 2026-12-26 17:59
actual_min: 23
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0677-prototypes
branch: t0677-prototypes
commits: [27fbc5d67]
updated: 2026-12-26 19:00
---

## Brief

Piece C: convention, BY phrase and the rest that the prototype completes. With A and B this makes typical code with prototypes run.

Evidence, files and page IDs: tasks/T0657-mf-program-prototypes-callconv.md, Result. Points P1 to P8 are registered with a code and tested where they occur. Docs in three languages.

## Time

- 2026-12-26 17:59 → 2026-12-26 18:12 runtime-engineer (13 min)
- 2026-12-26 18:18 → 2026-12-26 18:29 runtime-engineer (3 min)
- 2026-12-26 18:37 → 2026-12-26 19:00 runtime-engineer (7 min)

## Log

- 2026-12-26 12:42 pm: created from the split of T0657.
- 2026-12-26 17:27 pm: dispatched, batch 282, code first without the box.
- 2026-12-26 18:12 runtime-engineer: what a CALL takes is written: phrase, size of literals, convention, DELIMITED copy, binary items cut to the parameter; UCA036; data flow follows the prototype.
- 2026-12-26 18:12 runtime-engineer: tests: interp, semantics, java, compile/call-prototypes-mf.cbl. Docs in en, zh, ja: compatibility README, execution.md, option-effects, java.md, unspecified-behaviour, inventory. Worktree `C:/Users/lhttjdr/Workspace/koopa-rs-t0677-prototypes`, uncommitted; diff with new files (T0677 to T0679 together): `C:/Users/lhttjdr/.cobaltite/patches/T0677.patch`. Nothing was compiled or run.
- 2026-12-26 18:12 runtime-engineer: state blocked: needs EC2 (box off, start not approved). progress 80% = code, tests and docs written; compile, test runs and fixes left.
- 2026-12-26 18:12 runtime-engineer: the three tasks were worked on together from 17:31 to 18:12 (41 min in all); the split between them is an estimate, not measured.
- 2026-12-26 18:29 runtime-engineer: review findings 4 and 7: tests of DELIMITED with CHARSET"EBCDIC" and of binary items larger than an address; an omitted formal parameter is passed on to a DELIMITED parameter as omitted (HRLHLHPDF60L 1c), in the interpreter and in compiled programs, tested in both. Nothing was compiled or run.
- 2026-12-26 18:29 runtime-engineer: state blocked: needs EC2. The three tasks took 11 min together from 18:18; the split is an estimate.
- 2026-12-26 19:00 runtime-engineer: EC2: check of the workspace 0 warnings; rules, semantics, interp, and cli compile and unspecified: 91 results, 1940 passed, 0 failed; parser dialects, diagrams, issues, java micro_focus, cli coverage passed; golden full 971 files, 0 differ; diagram overview unchanged. Changed beyond the reviewed patch: enum Point in semantics/prototypes.rs (decide with the code written out, as the registry test asks), PROTOSIZE a program of its own in call-prototypes-mf.cbl, platform for the P64 test, new test arguments_of_a_copybook. Committed 27fbc5d67. 23 min for the three, split evenly. Left: merge of T0663.

## Result

A CALL takes the call convention, BY REFERENCE or BY VALUE, the size of a literal, the DELIMITED copy and the binary description from its prototype. Java refuses the DELIMITED and binary copies before translating (T0680). UCA036: DELIMITED of spaces only.

Worktree `C:/Users/lhttjdr/Workspace/koopa-rs-t0677-prototypes`, uncommitted; diff with new files (T0677 to T0679 together): `C:/Users/lhttjdr/.cobaltite/patches/T0677.patch`. Committed as 27fbc5d67; tests in the log of 2026-12-26 19:00.

To run on EC2, after the lists of T0677 and T0678:

- `cargo test --locked -p cobaltite-interp --test micro_focus_prototypes`
- `cargo test --locked -p cobaltite-java --test micro_focus call_prototypes`
- `cargo test --locked -p cobaltite-cli --test compile` (needs the native options; look for `Skipped`)

## Notes for others

- The three pieces share semantics/prototypes.rs and one diff. B or C cannot be left out without edits.
- A literal above 32767 for an unsigned 2-byte parameter BY VALUE is refused (`does not fit`), as SIZE 2 does today. That is T0716.
- `CALL "X" AS NESTED` seems to ignore NESTED silently, from reading only (T0682).
- 2026-12-26 20:39 pm: merged with batch 282, main bb79e92c7.
