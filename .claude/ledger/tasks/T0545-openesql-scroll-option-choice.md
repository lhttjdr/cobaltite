---
id: T0545
title: "OpenESQL: a cursor declared SCROLL (or DYNAMIC) is refused when the driver lacks that option, though OpenESQL may pick any supported option"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 3
progress: 50
started: 2026-12-25 19:11
updated: 2026-12-25 19:14
state: blocked
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0539-openesql-cursors
branch: t0539-openesql-cursors
depends: T0539 T0541 T0543 T0512
claims: crates/cobaltite-description sql/to_odbc.rs scroll option, docs/using/input/openesql.md
---

## Brief

From the T0511 review (tasks/T0511-openesql-cursors-connections.md, Log 17:12, item a): with psqlODBC, DECLARE ... SCROLL CURSOR gets HYC00 and DYNAMIC gets 01S02, and both are refused, although the OpenESQL page (vrs1742952484075) lets OpenESQL pick any scroll option the driver supports. Valid code is refused. Read the page again: if it says how to choose (e.g. fall back to STATIC/KEYSET), do that; if the choice is unsettled, register a point (ask the PM for a code) whose unguaranteed level picks a supported option with a warning. Tests via tools/odbc-test.sh naming the page; docs en/zh/ja. Start after T0511 is merged.

## Time
- 2026-12-25 19:11 → 19:14 runtime-engineer (3 min; share of the session 18:40-19:14)

## Log
- 2026-12-25 19:14 runtime-engineer: page reread (vrs1742952484075): "SCROLL selects a scroll option, other than FORWARD, that is supported by the driver"; OPTIMISTIC likewise between OPTCC and OPTCCVAL. In T0539 (83ddd4481) SCROLL no longer uses SQL_ATTR_CURSOR_SCROLLABLE: it reads SQL_SCROLL_OPTIONS; one supported option is taken, several are refused (psqlODBC: KEYSET and STATIC, test scrollable_cursors_through_odbc_wyi1742952484157); same for OPTIMISTIC (psqlODBC has OPTCC only, runs). DYNAMIC with 01S02 stays refused: the "any supported option" rule is only on SCROLL and OPTIMISTIC. Left: the point for "several supported options" (unguaranteed picks KEYSET, STATIC, DYNAMIC in that order / OPTCC before OPTCCVAL, with a warning). Blocked: no USQ code yet, and sql.toml (T0541) and docs/unspecified-behaviour.md (T0543) are claimed by running tasks. progress 50 (choice by driver done; point left). Remaining ~1 h.

- 2026-12-25 pm: created from T0511 review.

## Result

## Notes for others
- 2026-12-25 19:14 runtime-engineer: needs a USQ code (USQ077 is T0552) for "SCROLL/OPTIMISTIC when the driver supports several options", and the claims of crates/cobaltite-rules/unspecified/sql.toml (T0541) and docs/unspecified-behaviour.md (T0543) released or shared. Place: to_odbc.rs scroll_choice/optimistic_choice (the 'several' arms).
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0539-openesql-cursors. One agent: T0539, T0545, T0554 in order.
- 2026-12-25 19:14 pm: USQ079 assigned for the several-options point. Waits for T0541 (sql.toml) and T0543 (unspecified-behaviour.md) to merge, to avoid registry conflicts; then continue on top of main. The plain refusal in 83ddd4481 stands until then. Next free USQ080.
- 2026-12-25 22:15 pm: T0512 used USQ081–USQ088; next free USQ089 (T0575 keeps USQ080).
