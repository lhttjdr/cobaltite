---
id: T0261
title: "Names in the source encoding (F): IR records the encoding; strict name helper; IR name sites"
owner: runtime-engineer
priority: high (user 2026-12-23: Japanese names)
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0261-names-encoding
branch: t0261-names-encoding
depends: [T0258]
claims: [crates/cobaltite-ir (entries.rs, lower.rs:1130, objects.rs, cics.rs:927, Program encoding)]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: []
updated: 2026-12-23
---

## Brief

Part F of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item F-J). Do the sites listed there; invalid bytes are reported naming the file/item and the hex bytes, never silently replaced (except the sites the audit says must stay lossy for Koopa-compatible raw output). Tests with Shift_JIS and EUC-JP input; docs en/zh/ja where behaviour changes.

## Time

## Log

- 2026-12-23 pm: created from the T0257 audit.

## Result

## Notes for others
