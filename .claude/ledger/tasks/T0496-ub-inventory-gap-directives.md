---
id: T0496
title: "UB inventory gap: 'no page tells' directive refusals still plain Refused (PERFORMTYPE MVS, DBCS, OOCTRL -F/+G, DBSPACE after MIXED, PREXML, SYMBSTART, NUMPROC, SIGNFIXUP)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 2
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0361
claims: crates/cobaltite-rules/src/options.rs (those refusals), unspecified/directives.toml, inventory, docs unspecified-behaviour en/zh/ja
---

## Brief

From the T0361 review (tasks/T0361-ub-arith-display.md): refusals that say no page tells remain plain Refused and are not in the inventory: PERFORMTYPE"MVS" (options.rs:4525), plain DBCS (:4699), OOCTRL -F/+G (:4917-4918), DBSPACE after MIXED (:1888), PREXML options (:2081), SYMBSTART, NUMPROC, SIGNFIXUP. For each: re-check the manuals (record searches), then either implement what a page settles, or register a point (literal decide, tests at default and non-default level), or make it a not-yet refusal if it is a Cobaltite limit. Docs en/zh/ja.

## Time

## Log

- 2026-12-25 pm: created from the T0361 review.

## Result

## Notes for others
