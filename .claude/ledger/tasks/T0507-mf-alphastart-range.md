---
id: T0507
title: "MF ALPHASTART: accept every number the page allows (now only 0 and 1)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0463, T0496
claims: crates/cobaltite-rules options.rs ALPHASTART, crates/cobaltite-ir/src/environment.rs (comment at :232), tests, docs
---

## Brief

Valid MF code refused: ALPHASTART has the same wording as SYMBSTART ("the number to use"), which T0496 implemented for 0-255 (HRCDRHCDIR6W; tasks/T0496-ub-inventory-gap-directives.md Result), but ALPHASTART still refuses numbers other than 0 and 1. Implement it per its page (find its page ID in the same directive book, SE 4.0 SP2 and OC 4.1 too), refuse beyond a Cobaltite limit as not-yet; fix the stale comment at crates/cobaltite-ir/src/environment.rs:232. Tests naming the page; Java the same; docs en/zh/ja.

## Time

## Log

- 2026-12-25 pm: created from T0496 Result.

## Result

## Notes for others
