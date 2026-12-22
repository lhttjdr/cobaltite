---
id: T0260
title: "Project: [[override]] encoding for copybooks by their own path; warn when --encoding meets a project encoding"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0260-project-encoding
branch: t0260-project-encoding
depends: [T0259]
claims: [crates/cobaltite-project/src/lib.rs, detect.rs, parser config hook]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: []
updated: 2026-12-23
---

## Brief

Part C of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item C). Do the sites listed there; invalid bytes are reported naming the file/item and the hex bytes, never silently replaced (except the sites the audit says must stay lossy for Koopa-compatible raw output). Tests with Shift_JIS and EUC-JP input; docs en/zh/ja where behaviour changes.

## Time
- 2026-12-23 05:53 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created from the T0257 audit.

## Result

## Notes for others
- 2026-12-23 05:53 pm: dispatched (box up; worktree from main e9025b7b1).
