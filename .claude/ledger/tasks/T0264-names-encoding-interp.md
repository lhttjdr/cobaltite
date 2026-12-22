---
id: T0264
title: "Names in the source encoding (G): interpreter, runtime, MCS"
owner: runtime-engineer
priority: high (user 2026-12-23: Japanese names)
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0264-names-interp
branch: t0264-names-interp
depends: [T0261]
claims: [crates/cobaltite-interp (files.rs, lib.rs:789, objects.rs, communication.rs), crates/cobaltite-runtime (outside.rs, objects/deep.rs), crates/cobaltite-mcs/src/cd.rs]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: []
updated: 2026-12-23 05:05
started: 2026-12-23 05:05
---

## Brief

Part G of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item G): decode names in the program's source (run-unit) encoding, strictly, using T0261's helper and the encoding recorded in ir::Program; invalid bytes → refusal naming the item and the hex bytes. Japanese (Shift_JIS, EUC-JP) names in CALL/CANCEL, ASSIGN, INVOKE, ENTRY, EXTERNAL must resolve exactly; tests with Shift_JIS program names and file names, cross-checked between interpreter, native and Java where the back end exists. Docs en/zh/ja.

## Time
- 2026-12-23 05:01 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created by splitting T0261 (user: Japanese names are high priority).
- 2026-12-23 05:01 runtime-engineer: started; read T0257 item G and T0261 Result (Program::source_encoding, name_of_bytes).

## Result

## Notes for others
