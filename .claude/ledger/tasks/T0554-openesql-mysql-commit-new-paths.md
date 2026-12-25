---
id: T0554
title: "OpenESQL: does the MySQL implicit-commit check cover T0511's SET CONNECTION and scrolling-cursor paths?"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0539-openesql-cursors
branch: t0539-openesql-cursors
depends:
claims: crates/cobaltite-description OpenESQL ODBC paths (to_odbc.rs, odbc.rs), Java equivalent
---

## Brief

From the batch 267 merge (merge-tester note). T0521 made a MySQL definition statement count as committing on its own. That check was written before T0511 added SET CONNECTION and the scrolling-cursor paths. Both merged in batch 267 (main 1b7641b8d). They compile and pass together, but nobody has checked whether the new paths should also run the commit check.

Check every new path in run and Java:
- If a path should run the check, make it run the check, with a test.
- If not, write down why, with the page.

Done means:
- Tests at each place.
- Docs in en/zh/ja if behaviour changes.
- 0 warnings; commit only green.

## Time

## Log

## Result

## Notes for others
- 2026-12-25 18:38 pm: created from the batch 267 merge note.
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0539-openesql-cursors. One agent: T0539, T0545, T0554 in order.
