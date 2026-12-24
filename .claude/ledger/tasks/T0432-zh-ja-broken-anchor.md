---
id: T0432
title: "Fix 4 broken zh/ja links to #points-of-exec-sql"
owner: docs-writer
priority: medium
size: XS
estimate_h: 0.2
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0432-zh-ja-broken-anchor
branch: t0432-zh-ja-broken-anchor
depends: []
claims: [the 4 zh/ja pages with #points-of-exec-sql links only]
---

## Brief

split.mjs --check shows 4 broken links to #points-of-exec-sql in zh/ja pages (present on main before batch 247). Fix the anchors so the check is clean. Source: ec2.md Log 2026-12-25 04:51 merge-247.

## Time

## Log

- 2026-12-25 04:50 pm: created from the batch 247 report.

## Result

## Notes for others
- 2026-12-25 05:03 pm: dispatched (user: medium too, code first). Box is down; each start needs user approval via the PM. When only tests are left write "waiting for box" in the Log and report.
