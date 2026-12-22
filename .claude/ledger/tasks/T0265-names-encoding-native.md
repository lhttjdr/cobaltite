---
id: T0265
title: "Names in the source encoding (H+I): LLVM emit and native runtime"
owner: runtime-engineer
priority: high (user 2026-12-23: Japanese names)
size: S
estimate_h: 1.2
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0265-names-native
branch: t0265-names-native
depends: [T0261]
claims: [crates/cobaltite-llvm/src/emit.rs, crates/cobaltite-native]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: []
updated: 2026-12-23 05:05
started: 2026-12-23 05:05
---

## Brief

Part H-I of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item H-I): decode names in the program's source (run-unit) encoding, strictly, using T0261's helper and the encoding recorded in ir::Program; invalid bytes → refusal naming the item and the hex bytes. Japanese (Shift_JIS, EUC-JP) names in CALL/CANCEL, ASSIGN, INVOKE, ENTRY, EXTERNAL must resolve exactly; tests with Shift_JIS program names and file names, cross-checked between interpreter, native and Java where the back end exists. Docs en/zh/ja.

## Time
- 2026-12-23 05:01 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created by splitting T0261 (user: Japanese names are high priority).
- 2026-12-23 05:01 runtime-engineer: started; read brief, T0257 H/I, T0261 Result.

## Result

## Notes for others
