---
id: T0545
title: "OpenESQL: a cursor declared SCROLL (or DYNAMIC) is refused when the driver lacks that option, though OpenESQL may pick any supported option"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0539-openesql-cursors
branch: t0539-openesql-cursors
depends: T0511
claims: crates/cobaltite-description sql/to_odbc.rs scroll option, docs/using/input/openesql.md
---

## Brief

From the T0511 review (tasks/T0511-openesql-cursors-connections.md, Log 17:12, item a): with psqlODBC, DECLARE ... SCROLL CURSOR gets HYC00 and DYNAMIC gets 01S02, and both are refused, although the OpenESQL page (vrs1742952484075) lets OpenESQL pick any scroll option the driver supports. Valid code is refused. Read the page again: if it says how to choose (e.g. fall back to STATIC/KEYSET), do that; if the choice is unsettled, register a point (ask the PM for a code) whose unguaranteed level picks a supported option with a warning. Tests via tools/odbc-test.sh naming the page; docs en/zh/ja. Start after T0511 is merged.

## Time

## Log

- 2026-12-25 pm: created from T0511 review.

## Result

## Notes for others
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0539-openesql-cursors. One agent: T0539, T0545, T0554 in order.
