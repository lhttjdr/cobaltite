---
id: T0545
title: "OpenESQL: a cursor declared SCROLL (or DYNAMIC) is refused when the driver lacks that option, though OpenESQL may pick any supported option"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 14
progress: 100
started: 2026-12-25 19:11
updated: 2026-12-26 04:32
state: merged
worktree: ../koopa-rs-t0624-openesql-options
branch: t0624-openesql-options
commits: bcbcc0dc4
depends: T0539 T0541 T0543 T0512
claims: crates/cobaltite-description sql/to_odbc.rs scroll option, docs/using/input/openesql.md
---

## Brief

From the T0511 review (tasks/T0511-openesql-cursors-connections.md, Log 17:12, item a): with psqlODBC, DECLARE ... SCROLL CURSOR gets HYC00 and DYNAMIC gets 01S02, and both are refused, although the OpenESQL page (vrs1742952484075) lets OpenESQL pick any scroll option the driver supports. Valid code is refused. Read the page again: if it says how to choose (e.g. fall back to STATIC/KEYSET), do that; if the choice is unsettled, register a point (ask the PM for a code) whose unguaranteed level picks a supported option with a warning. Tests via tools/odbc-test.sh naming the page; docs en/zh/ja. Start after T0511 is merged.

## Time
- 2026-12-26 04:19 → 2026-12-26 04:32 runtime-engineer (3 min; share of one EC2 session of 13 min)
- 2026-12-26 04:10 → 2026-12-26 04:11 runtime-engineer (1 min)
- 2026-12-26 03:28 → 2026-12-26 03:35 runtime-engineer (7 min)
- 2026-12-25 19:11 → 19:14 runtime-engineer (3 min; share of the session 18:40-19:14)

## Log
- 2026-12-26 04:32 runtime-engineer: EC2: T0545 alone, in a tree of its own: check without warnings; rules 3+21+18, description 64, java sql 259 and unspecified 2, through ODBC with PostgreSQL 16 (description) and 40 (interp sql), all passed. Nothing had to be fixed. Commit bcbcc0dc4.
- 2026-12-26 04:11 runtime-engineer: the USQ079 notice in scrollable_cursors_through_odbc is read with cobaltite_interp::reached(); the other new tests checked, none has the mistake; both patches refreshed.
- 2026-12-26 04:08 runtime-engineer: wording of the KEYSET default corrected (other DBMS than SQL Server) in sql.toml and Unspecified.java; patch T0545-openesql-scroll-option-choice.patch refreshed, still applies to 6a8986354.
- 2026-12-25 19:14 runtime-engineer: page reread (vrs1742952484075): "SCROLL selects a scroll option, other than FORWARD, that is supported by the driver"; OPTIMISTIC likewise between OPTCC and OPTCCVAL. In T0539 (83ddd4481) SCROLL no longer uses SQL_ATTR_CURSOR_SCROLLABLE: it reads SQL_SCROLL_OPTIONS; one supported option is taken, several are refused (psqlODBC: KEYSET and STATIC, test scrollable_cursors_through_odbc_wyi1742952484157); same for OPTIMISTIC (psqlODBC has OPTCC only, runs). DYNAMIC with 01S02 stays refused: the "any supported option" rule is only on SCROLL and OPTIMISTIC. Left: the point for "several supported options" (unguaranteed picks KEYSET, STATIC, DYNAMIC in that order / OPTCC before OPTCCVAL, with a warning). Blocked: no USQ code yet, and sql.toml (T0541) and docs/unspecified-behaviour.md (T0543) are claimed by running tasks. progress 50 (choice by driver done; point left). Remaining ~1 h.

- 2026-12-26 03:35 runtime-engineer: USQ079 written (code, tests, registry, inventory, Unspecified.java, docs en/zh/ja, compatibility), self-checked, not compiled; patch saved /c/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0624/T0545-openesql-scroll-option-choice.patch. progress 90 (all steps but the test run). Blocked: needs EC2.
- 2026-12-25 pm: created from T0511 review.

## Result
Committed as bcbcc0dc4 in t0624-openesql-options (on 6a8986354) and tested on EC2: T0545 alone, in a tree of its own: check without warnings; rules 3+21+18, description 64, java sql 259 and unspecified 2, through ODBC with PostgreSQL 16 (description) and 40 (interp sql), all passed. The notes below on "uncommitted", "not compiled" and "tests left" are from before.
Code, tests and docs of the point USQ079 written on top of main 6a8986354, uncommitted, NOT compiled (box off). Worktree koopa-rs-t0624-openesql-options, together with T0624; T0545 alone is the patch /c/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0624/T0545-openesql-scroll-option-choice.patch (applies to 6a8986354).
- several options supported: USQ079, refused by default and at measured before the query runs; unguaranteed takes the first of KEYSET, STATIC, DYNAMIC / OPTCC, OPTCCVAL with the warning. One option is taken, none refused (as before).
- tests: scrollable_cursors_through_odbc_wyi1742952484157 (place, 3 levels, PostgreSQL), cursor_types_and_concurrencies_through_odbc_bkdbdbesql08f004 (RO_CURSOR/UPD_CURSOR=SCROLL), scroll_and_optimistic_options_through_odbc_vrs1742952484075 (OPTIMISTIC only here: psqlODBC has only OPTCC), option_of_the_driver_of_openesql_vrs1742952484075 (registry).
- Java: OpenESQL through ODBC is not in Java; the tests have their NOT_YET lines already.
- registry 352 points (USQ 62), inventory 575 rows; Unspecified.java rows made by a script which reproduces the 23 existing MF rows byte for byte.

Tests left (EC2):
- cargo check --locked --workspace --tests
- cargo test --locked --no-fail-fast -p cobaltite-rules --test unspecified --test unspecified_sql --test manual_pages
- cargo test --locked --no-fail-fast -p cobaltite-description --lib odbc
- cargo test --locked --no-fail-fast -p cobaltite-java --test unspecified
- tools/odbc-test.sh with the tests scrollable_cursors_through_odbc, cursors_through_odbc_by_behavior, cursor_types_and_concurrencies_through_odbc of -p cobaltite-interp --test sql

## Notes for others
- 2026-12-25 19:14 runtime-engineer: needs a USQ code (USQ077 is T0552) for "SCROLL/OPTIMISTIC when the driver supports several options", and the claims of crates/cobaltite-rules/unspecified/sql.toml (T0541) and docs/unspecified-behaviour.md (T0543) released or shared. Place: to_odbc.rs scroll_choice/optimistic_choice (the 'several' arms).
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0539-openesql-cursors. One agent: T0539, T0545, T0554 in order.
- 2026-12-25 19:14 pm: USQ079 assigned for the several-options point. Waits for T0541 (sql.toml) and T0543 (unspecified-behaviour.md) to merge, to avoid registry conflicts; then continue on top of main. The plain refusal in 83ddd4481 stands until then. Next free USQ080.
- 2026-12-25 22:15 pm: T0512 used USQ081–USQ088; next free USQ089 (T0575 keeps USQ080).
- 2026-12-26 03:28 pm: dispatched (t0624-openesql-options), code first without the box; estimate 0.5 h.
- 2026-12-26 03:56 pm: review dispatched.

## Review
- 2026-12-26 04:01 reviewer (from 03:57, read-only, not compiled): **PASS**, once the EC2 tests are green.
  - vrs1742952484075 read: SCROLL and OPTIMISTIC take an option "supported by the driver", no order given; USQ079 is a real open point.
  - SCROLL is driven by a program at the default, `measured` (both stop at BEFORE, no OPEN) and `unguaranteed` (rows and the notice). OPTIMISTIC with several options only by unit test, as psqlODBC has OPTCC only: accepted, it uses the same `picked`.
  - Registry, Unspecified.java, inventory, docs en/zh/ja and the compatibility table agree.
  - Not blocking: `why` in sql.toml [USQ079.unguaranteed] says "KEYSET is the default of UPD_CURSOR (HRDBRHSQLO08)". That is table 2 (other DBMS); for SQL Server the default is DYNAMIC (table 1). Add "for other DBMS than SQL Server" (and to Unspecified.java).
- 2026-12-26 04:02 pm: review PASS; ready for the EC2 round of batch 279 (commit apart from T0624).
- 2026-12-26 04:10 reviewer: **MUST-FIX**, my PASS of 04:01 missed it (found by reading, not run). crates/cobaltite-interp/tests/sql/cases.rs:10166 reads the notice of USQ079 with `cobaltite_rules::unspecified::take_reached()`. The point is met at OPEN, and the interpreter moves the notices out of there after each operation (cobaltite-interp/src/lib.rs:593, unspecified.rs `place`), so the list is empty and `assert_eq!(noticed, ["USQ079"])` fails with PostgreSQL. Use `cobaltite_interp::reached().reached`, as the USQ059 test (line 9647) does and says. `take_reached` is right only for USQ055, noted at the end of the run. The KEYSET wording is fixed.
- 2026-12-26 04:10 pm: one test line (cases.rs:10166) sent back; then ready.
- 2026-12-26 04:32 pm: aea3f922f verified; batch 279.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
