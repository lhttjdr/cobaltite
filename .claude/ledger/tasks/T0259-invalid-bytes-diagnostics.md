---
id: T0259
title: "Report invalid source/copybook bytes (parser, backend, format, grammar files)"
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0259-invalid-bytes-diagnostics
branch: t0259-invalid-bytes-diagnostics
depends: [T0258]
claims: [crates/cobaltite-parser/src/parser.rs, preprocessing/copy_include.rs, preprocessing/sql_include.rs, crates/cobaltite-backend/src/session.rs, apps/cobaltite-cli/src/format.rs, crates/cobaltite-kg/src/lib.rs, crates/cobaltite-grammars/src/lib.rs]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: []
updated: 2026-12-23
---

## Brief

Part B of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item B). Do the sites listed there; invalid bytes are reported naming the file/item and the hex bytes, never silently replaced (except the sites the audit says must stay lossy for Koopa-compatible raw output). Tests with Shift_JIS and EUC-JP input; docs en/zh/ja where behaviour changes.

## Time

## Log

- 2026-12-23 pm: created from the T0257 audit.

## Result

## Notes for others
