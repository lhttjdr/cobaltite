---
id: T0263
title: "LSP: report editor text vs project encoding mismatch and U+FFFD in open documents; semantics currency size refusal"
owner: grammar-engineer
priority: high (user 2026-12-23: Japanese names)
size: S
estimate_h: 0.9
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0263-lsp-encoding
branch: t0263-lsp-encoding
depends: [T0259]
claims: [apps/cobaltite-lsp, crates/cobaltite-semantics/src/build.rs:2023]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: []
updated: 2026-12-23
---

## Brief

Part D-E of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item D-E). Do the sites listed there; invalid bytes are reported naming the file/item and the hex bytes, never silently replaced (except the sites the audit says must stay lossy for Koopa-compatible raw output). Tests with Shift_JIS and EUC-JP input; docs en/zh/ja where behaviour changes.

## Time

## Log

- 2026-12-23 pm: created from the T0257 audit.

## Result

## Notes for others
