---
id: T0266
title: "Names in the source encoding (J): Java translation and runtime"
owner: java-engineer
priority: high (user 2026-12-23: Japanese names)
size: S
estimate_h: 0.7
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0266-names-java
branch: t0266-names-java
depends: [T0261]
claims: [crates/cobaltite-java (calls.rs, objects.rs, sql.rs)]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: []
updated: 2026-12-23 05:05
started: 2026-12-23 05:05
---

## Brief

Part J of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item J): decode names in the program's source (run-unit) encoding, strictly, using T0261's helper and the encoding recorded in ir::Program; invalid bytes → refusal naming the item and the hex bytes. Japanese (Shift_JIS, EUC-JP) names in CALL/CANCEL, ASSIGN, INVOKE, ENTRY, EXTERNAL must resolve exactly; tests with Shift_JIS program names and file names, cross-checked between interpreter, native and Java where the back end exists. Docs en/zh/ja.

## Time

## Log

- 2026-12-23 pm: created by splitting T0261 (user: Japanese names are high priority).

## Result

## Notes for others
