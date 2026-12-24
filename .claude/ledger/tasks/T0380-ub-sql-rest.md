---
id: T0380
title: "UB SQL follow-up: measure USQ006/007/008 on Oracle Free; move USQ012/014/015/048/050; inventory siblings"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 2.0
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0380-ub-sql-measure
branch: t0380-ub-sql-measure
depends: T0362
claims: crates/cobaltite-rules/unspecified/sql.toml, crates/cobaltite-runtime/src/sql*, docs/unspecified-inventory.tsv (USQ rows)
---

## Brief

Left open by T0362 (see its Result and Log 07:25): USQ006/007/008 can be measured on Oracle Free (allowed source) but need recorded values and code; USQ012, 014, 015, 048, 050 are not yet routed through the registry; sibling refusals missing from the inventory. Measured values go in the registry with source and version; tests at each place; docs en/zh/ja. Oracle runs under flock /tmp/cobaltite-oracle.lock.

## Time

## Log

- 2026-12-24 pm: created from T0362's Open item.

## Result

## Notes for others
- 2026-12-24 10:05 pm: from T0362 review: USQ013 (to_database.rs:579) refuses after the database already ran the statement (no row returned); move the decision before execution.
- 2026-12-24 10:53 pm: brief addition (lesson of 2026-12-24 round): every registered point needs a test that drives a program to its refusing place and pins the code (point()/unspecified_text), at the default and a non-default level, test name/comment citing the manual page; an unreachable place is not a point (retire the code). Self-check this before reporting; reviewers reject otherwise.
- 2026-12-25 07:21 pm: dispatched code-first from origin/main 36c1ae5ff.
