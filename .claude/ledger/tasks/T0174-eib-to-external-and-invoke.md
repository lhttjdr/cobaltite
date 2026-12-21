---
id: T0174
title: "CICS: EIB (or a part) passed to a routine outside the run or to an INVOKEd method is not checked"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.6
actual_min: 0
progress: 0
state: running
worktree:
branch:
depends: [T0171]
claims: [crates/cobaltite-interp/src/cics.rs eib_arguments, crates/cobaltite-native cbl_eib_arguments, crates/cobaltite-ir/src/cics.rs]
evidence: [APR SC34-7402-00 pp. 38-39]
commits: []
updated: 2026-12-22
---

## Brief

From the T0171 re-review (tasks/T0171-eib-single-field-call-arg.md Log 06:18): CALL of a routine outside the run (library/system routine, a program not loaded by Cobaltite) and INVOKE of a method pass EIB bytes without any check of what is read. Reads there cannot be told: require every EIB field (like `None` in eib_parameters) or refuse, in interp and native, with tests citing APR pp. 38-39 and a compile test; cics.md en/zh/ja. Start after T0171 is merged.

## Time

## Log

## Result

## Notes for others
