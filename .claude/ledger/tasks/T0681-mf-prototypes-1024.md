---
id: T0681
title: Micro Focus - call convention 1024 through a prototype (piece E)
state: blocked
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 10
progress: 85
updated: 2026-12-26 20:41
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0681-prototype-rest
depends: [T0679]
---

## Brief

Piece E: lifts the refusal of T0595 where a prototype gives the nonnumeric RETURNING item (sjz1742952238557). First settle which kind of prototype the page means.

Evidence, files and page IDs: tasks/T0657-mf-program-prototypes-callconv.md, Result. Points P1 to P8 are registered with a code and tested where they occur. Docs in three languages.

## Time

- 2026-12-26 20:04 → 20:41 runtime-engineer (one session for T0756, T0681 and T0682; 10 min of it here)

## Log

- 2026-12-26 20:41 runtime-engineer: code, tests and docs written, nothing compiled; blocked: needs EC2.
- 2026-12-26 19:18 pm: test wanted here too: a prototype with an object reference after RETURNING, under both conventions (gap named by the final review of T0663).

- 2026-12-26 12:42 pm: created from the split of T0657.

## Result

A nonnumeric item of RETURNING in a header with 1024 is taken if the source has a prototype of the program with 1024. sjz1742952238557 does not tell the kind, so EXTERNAL and PROTOTYPE both count (our reading, in docs/evidence#mf-prototypes). Without one the header stays refused. `Program::has_first_prototype`. Object references after RETURNING of a prototype are compared by class too, for every convention.

Tests: `nonnumeric_returning_in_a_header_with_a_prototype_of_1024_...`, the refusal test extended, the combined test `object_reference_after_returning_of_a_prototype_...` under both conventions, semantics `programs_with_a_prototype_of_1024_...`, `call-prototypes-as-mf` (compiled). Java refuses 1024 as before.

All three tasks are one patch, `C:/Users/lhttjdr/.cobaltite/patches/T0681.patch`, against 2189b8564 (branch `t0681-prototype-rest`), uncommitted and never compiled. On EC2, from the worktree:

```
cd C:/Users/lhttjdr/.cobaltite/ec2
./ec2.sh t0663-routines-returning 'cargo check --locked --workspace --tests'          # 0 warnings
./r.sh 'cargo test --locked --no-fail-fast -p cobaltite-rules'                       # lib, mf_directives, unspecified*, manual_pages
./r.sh 'cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-ir -p cobaltite-native'
./r.sh 'cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_prototypes --test micro_focus_conventions --test micro_focus_dbcs --test micro_focus --test objects'
./r.sh 'cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus --test objects --test sql --test programs --test unspecified'
./r.sh 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test json --test unit_test --test unspecified'
```

`Unspecified.java` was changed by text replacement with calls.toml; if its test disagrees: `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified`. No golden: no grammar change.
