---
id: T0877
title: A point reached while running takes the policy of its own file, not of the first program
short: 设置按文件生效
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0877-policy-of-file
branch: t0877-policy-of-file
depends: [T0698]
claims: [the policy of a point at run time: cobaltite-interp, -llvm, -native, -java]
size: S
estimate_h: 2
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

docs/unspecified-behaviour.md, "Configuration": the policy of a point is that of the file of the statement. Run takes that of the first program: UCA001 `refuse` for `sub/**` and `measured` elsewhere, yet the CALL in sub/B.cbl is accepted; with the levels swapped it is refused (tried by T0873).

Places: `programs[0].unspecified` in cobaltite-interp (lib.rs, objects.rs, opentp1.rs), cobaltite-llvm and cobaltite-native; Java to be looked at. Every point which is decided while running, nested programs and copybooks included. Row "defect 4" of design/cases/unspecified-behaviour.tsv.
