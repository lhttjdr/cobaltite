---
id: T0432
title: "Fix 4 broken zh/ja links to #points-of-exec-sql"
owner: docs-writer
priority: medium
size: XS
estimate_h: 0.2
actual_min: 3
progress: 100
state: merged
worktree: ../koopa-rs-t0432-zh-ja-broken-anchor
branch: t0432-zh-ja-broken-anchor
depends: []
updated: 2026-12-25 05:07
commits: [f0b0dbc50]
claims: [the 4 zh/ja pages with #points-of-exec-sql links only]
---

## Brief

split.mjs --check shows 4 broken links to #points-of-exec-sql in zh/ja pages (present on main before batch 247). Fix the anchors so the check is clean. Source: ec2.md Log 2026-12-25 04:51 merge-247.

## Time

- 2026-12-25 05:04 → 05:07 docs-writer (3 min)

## Log

- 2026-12-25 04:50 pm: created from the batch 247 report.
- 2026-12-25 05:05 docs-writer: check showed 4 broken (zh/ja evidence/sql.md:197, using/input/procobol-options.md:158); replaced #points-of-exec-sql with the CJK heading slugs #exec-sql-的点 / #exec-sql-の点, as other zh/ja links already use. Commit f0b0dbc50. split.mjs --check: 0 broken. progress 100.

## Result

Fixed: the 4 zh/ja links use their pages' own heading slug. `node tools/docs-split/split.mjs --check` → 0 broken links or anchors. No cargo test needed (no page ID cited or changed).

## Notes for others
- 2026-12-25 05:03 pm: dispatched (user: medium too, code first). Box is down; each start needs user approval via the PM. When only tests are left write "waiting for box" in the Log and report.
- 2026-12-25 05:06 pm: f0b0dbc50 checked (4 one-line anchor fixes, split.mjs --check clean); trivial docs fix, no review; ready-to-merge.
- 2026-12-25 06:43 pm: merged in batch 248 (main f863807b4), moved to done.
