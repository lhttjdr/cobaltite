---
id: T0681
title: Micro Focus - call convention 1024 through a prototype (piece E)
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 29
progress: 100
commits: [b517bde34, 53b2341ab]
updated: 2026-12-27 01:33
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0681-prototype-rest
depends: [T0679]
---

## Brief

Piece E: lifts the refusal of T0595 where a prototype gives the nonnumeric RETURNING item (sjz1742952238557). First settle which kind of prototype the page means.

Evidence, files and page IDs: tasks/T0657-mf-program-prototypes-callconv.md, Result. Points P1 to P8 are registered with a code and tested where they occur. Docs in three languages.

## Time

- 2026-12-26 20:04 → 20:41 runtime-engineer (one session for T0756, T0681 and T0682; 10 min of it here)
- 2026-12-26 20:51 → 21:01 runtime-engineer (one session for T0681 and T0682; 3 min of it here)
- 2026-12-26 21:05 → 21:12 runtime-engineer (one session for T0681 and T0682; 4 min of it here)

- 2026-12-26 21:15 → 21:17 runtime-engineer (review 3, both tasks; 3 min of it here)
- 2026-12-27 00:46 → 01:33 runtime-engineer (EC2, one session for T0756, T0681, T0682, T0770; 9 min of it here)

## Log

- 2026-12-27 01:33 runtime-engineer: tested on EC2, committed b517bde34.
- 2026-12-26 21:17 runtime-engineer: review 3 done (wording of docs/using/calls.md; its settings and commands run in cobaltite-cli tests/unspecified.rs); T0681.patch renewed, nothing compiled; blocked: needs EC2.
- 2026-12-26 21:12 runtime-engineer: review 2 done: docs, guide, tests; patch renewed, nothing compiled; blocked: needs EC2.
- 2026-12-26 21:01 runtime-engineer: review point done: the class counts only after RETURNING; patch renewed, nothing compiled; blocked: needs EC2.
- 2026-12-26 20:41 runtime-engineer: code, tests and docs written, nothing compiled; blocked: needs EC2.
- 2026-12-26 19:18 pm: test wanted here too: a prototype with an object reference after RETURNING, under both conventions (gap named by the final review of T0663).

- 2026-12-26 12:42 pm: created from the split of T0657.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

A nonnumeric item of RETURNING in a header with 1024 is taken if the source has a prototype of the program with 1024. sjz1742952238557 does not tell the kind, so EXTERNAL and PROTOTYPE both count (our reading, in docs/evidence#mf-prototypes). Without one the header stays refused. `Program::has_first_prototype`. Object references after RETURNING of a prototype are compared by class too, for every convention.

Tests: `nonnumeric_returning_in_a_header_with_a_prototype_of_1024_...`, the refusal test extended, the combined test `object_reference_after_returning_of_a_prototype_...` under both conventions, semantics `programs_with_a_prototype_of_1024_...`, `call-prototypes-as-mf` (compiled). Java refuses 1024 as before.

All three tasks are one patch, `C:/Users/lhttjdr/.cobaltite/patches/T0681.patch`, against 2189b8564 (branch `t0681-prototype-rest`), uncommitted and never compiled. On EC2, from the worktree:

```
cd C:/Users/lhttjdr/.cobaltite/ec2
./ec2.sh t0663-routines-returning 'cargo check --locked --workspace --tests'          # 0 warnings
./ec2.sh t0663-routines-returning 'cargo test --locked --no-fail-fast -p cobaltite-rules'                       # lib, mf_directives, unspecified*, manual_pages
./ec2.sh t0663-routines-returning 'cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-ir -p cobaltite-native'
./ec2.sh t0663-routines-returning 'cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_prototypes --test micro_focus_conventions --test micro_focus_dbcs --test micro_focus --test objects'
./ec2.sh t0663-routines-returning 'cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus --test objects --test sql --test programs --test unspecified'
./ec2.sh t0663-routines-returning 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test json --test unit_test --test unspecified'
```

`Unspecified.java` was changed by text replacement with calls.toml; if its test disagrees: `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified`. No golden: no grammar change.
- 2026-12-26 20:43 pm: review started; tests in the next EC2 round (batch 283).

After the review: the class of an object reference counts only after RETURNING (`is_same_with_class`); arguments and definitions as on main. No page found which makes it a condition of an argument of a call prototype; HRLHLHPDF620S004 does so for CALL ... AS only. Test: `classes_of_object_references_as_arguments_hrlhlhdpf602`.

Programs which run on main and stop with this (default level):

- a CALL with a call prototype whose RETURNING is an object reference of another class than the item of the CALL, also inside a group (UCA030);
- a CALL of a name with several call prototypes which differ in the class of the object reference after RETURNING (UCA032); no page tells which prototype counts, HRLHLHPDF101 allows several;
- a program with a program prototype (IS PROTOTYPE) in its source which describes it otherwise (UCA031);
- CALL ... AS NESTED below level 12 (not supported there);
- REQUIRED, OPTIONAL or a severity in PROTOTYPE below level 21 (not supported there);
- CALL ... AS NESTED which does not conform to the header of the program: main ran it unchecked; an error at every level of the policy;
- only at `unguaranteed`: NX"..." and GX"..." with NSYMBOL"DBCS" as an argument of a CALL with a call prototype, now not supported.

### Review

2026-12-26 20:50 reviewer, T0681.patch on 2189b8564 (by reading, nothing compiled): **RETURN**, one point.

1. crates/cobaltite-semantics/src/prototypes.rs:1111 (is_same with class_named) also changes arguments and definitions, not only RETURNING. An argument OBJECT REFERENCE Dog for a prototype parameter OBJECT REFERENCE ran and is now UCA034; a program in the same source whose object parameter names another class than its call prototype is now UCA031. Both stop by default. Neither has a test at its place (default and unguaranteed), and execution.md does not say it.

sjz1742952238557: the page says only "a prototype that specifies the RM call-convention (1024)", so it allows EXTERNAL and PROTOTYPE. No point to register; the evidence records the reading.
- 2026-12-26 20:51 pm: review RETURN; decisions sent to the author.
- 2026-12-26 21:02 pm: second review started.

### Review 2

2026-12-26 21:04 reviewer, renewed T0681.patch on 2189b8564 (by reading, nothing compiled): **RETURN**, docs and one test; no defect found in the code. Point 1 of the first review is fixed (arguments and definitions as on main, tested).

1. docs/using (en, zh, ja) has nothing on call prototypes. Missing: who is affected (RETURNING an object reference of another class than in the call prototype; several prototypes of a name which differ in it; a program which differs from its IS PROTOTYPE), the three messages, what to do (describe the item as the prototype has it, or `UCA030`, `UCA031`, `UCA032` at `unguaranteed` on the command line and in cobaltite.toml, and what then runs; not UCA030 with SEVERE), and for a nonnumeric RETURNING with 1024 the prototype to add. One example each.
2. docs/dialects/compatibility/execution.md:151-159 (and zh, ja) does not say that the class of an object reference after RETURNING counts for UCA030 and UCA032, and not for arguments.
3. No test has an object reference inside a group after RETURNING (Result says it stops with UCA030). The new object cases of UCA030 and UCA032 are tested at the default only.

Pages: UCA030 rests on HRLHLHDPF602, format 2 (RETURNING has the same data definition). UCA032: HRLHLHPDF101 allows several prototypes, no page tells which counts, so the case with another class follows from HRLHLHDPF602 and the registered point; right to ask. UCA031: no Micro Focus page demands it for programs (ISO/IEC FCD 1989:2001, 10.5.2 only), so a registered point is right. NX/GX at `unguaranteed`: not supported, said so.

The list of programs that stop lacks those of T0682: see its Review 2.
- 2026-12-26 21:05 pm: second review: code right; docs, user guide and one test to add. Sent to the author.

### After review 2

execution.md (three languages): the class after RETURNING counts for UCA030 and UCA032, not for arguments; no page tells which prototype counts for UCA032. New user guide docs/using/calls.md (en, zh, ja), linked from the three docs READMEs; its examples and messages run as a test: `examples_of_the_guide_on_calls_...` (micro_focus_prototypes.rs). New `classes_of_object_references_in_a_group_after_returning_...`; the object cases of UCA030 and UCA032 also at `unguaranteed`. Commands as above.
- 2026-12-26 21:13 pm: last look at docs, guide and tests started.

### Review 3

2026-12-26 21:14 reviewer, patch of 21:12 (by reading, nothing compiled): **PASS**. The points of Review 2 are done: execution.md, the group test and the `unguaranteed` cases; the guide's sources and first five messages run as a test, and the code blocks of en, zh and ja are the same.

Small, in docs/using/calls.md (en, zh, ja), can go with the fix of T0682:
- The row of UCA031 quotes "has a program prototype in it"; for IS EXTERNAL the message says "has a call prototype in it". A user who searches for the text does not find it.
- "With UCA030 accepted" does not say that the object is still checked when it comes back: if GETPET gives an Animal for D, the run ends there (if the classes are among the sources).
- 2026-12-26 21:15 pm: PASS; waits for the EC2 round.
- 2026-12-27 00:45 pm: box up; compile, test, commit.

### EC2, 2026-12-27 01:33

Committed in b517bde34 (with T0756 and T0682). Changed on EC2: tests only for this task (the group after RETURNING has just the object reference, as a larger group is UCA022).

Tests on the final tree: check 0 warnings; rules, ir, native, parser, java, cli, interp sql and micro_focus_prototypes: 0 failed. Before the last docs and spec changes: grammars, semantics, all of interp, golden full with NIST: 0 failed (NIST Java and compiled skipped, for the merge batch).
- 2026-12-27 01:33 pm: committed, tests green; short review of the grammar point.
- 2026-12-27 01:34 pm: PASS.
