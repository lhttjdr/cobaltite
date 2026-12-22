---
id: T0261
title: "Names (CALL, ASSIGN, INVOKE, ENTRY, EXTERNAL) decoded in the source encoding: IR, interp, runtime, llvm, native, java (to split)"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 3.5
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0261-names-encoding
branch: t0261-names-encoding
depends: [T0258]
claims: [cobaltite-ir, cobaltite-interp, cobaltite-runtime, cobaltite-mcs, cobaltite-llvm, cobaltite-native, cobaltite-java name sites]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: []
updated: 2026-12-23
---

## Brief

Part F-J of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item F-J). Do the sites listed there; invalid bytes are reported naming the file/item and the hex bytes, never silently replaced (except the sites the audit says must stay lossy for Koopa-compatible raw output). Tests with Shift_JIS and EUC-JP input; docs en/zh/ja where behaviour changes.

## Time

## Log

- 2026-12-23 pm: created from the T0257 audit.

## Result

## Notes for others
