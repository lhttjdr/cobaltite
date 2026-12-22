---
id: T0262
title: "CICS/DLI names strict, BMS 71-byte cut bug, mapset encoding, SQL RAW/ROWID as bytes; cobsql $SET lines"
owner: procobol-engineer
priority: high (user 2026-12-23: Japanese names)
size: S
estimate_h: 1.6
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0262-description-names
branch: t0262-description-names
depends: [T0258, T0252]
claims: [crates/cobaltite-description/src/cics, dli, sql.rs (RAW/ROWID), crates/cobaltite-rules/src/cobsql.rs]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: []
updated: 2026-12-23
---

## Brief

Part K-M of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item K-M). Do the sites listed there; invalid bytes are reported naming the file/item and the hex bytes, never silently replaced (except the sites the audit says must stay lossy for Koopa-compatible raw output). Tests with Shift_JIS and EUC-JP input; docs en/zh/ja where behaviour changes.

## Time

## Log

- 2026-12-23 pm: created from the T0257 audit.

## Result

## Notes for others
- 2026-12-23 06:13 pm: dispatched from main 626fdc19d (box up).
