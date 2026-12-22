---
id: T0258
title: "Checked decoding in cobaltite-core (decode_checked_with, decode_strict_with, read_source_file_checked)"
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.7
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0258-checked-decoding
branch: t0258-checked-decoding
depends: []
claims: [crates/cobaltite-core/src/util.rs]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: []
updated: 2026-12-23 04:41
started: 2026-12-23 04:55
---

## Brief

Part A of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item A). Do the sites listed there; invalid bytes are reported naming the file/item and the hex bytes, never silently replaced (except the sites the audit says must stay lossy for Koopa-compatible raw output). Tests with Shift_JIS and EUC-JP input; docs en/zh/ja where behaviour changes.

## Time
- 2026-12-23 04:41 → (open) grammar-engineer

## Log

- 2026-12-23 pm: created from the T0257 audit.
- 2026-12-23 04:41 grammar-engineer: started; plan: checked decoders beside the lossy ones in util.rs, text identical to the lossy result

## Result

## Notes for others
