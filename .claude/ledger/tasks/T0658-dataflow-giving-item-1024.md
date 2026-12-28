---
id: T0658
title: Data flow - the RETURNING item of a CALL with convention 1024 is also read by the called program
state: running
worktree: ../koopa-rs-t0652-graph-small
branch: t0652-graph-small
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.2
depends: [T0595]
---

## Brief

crates/cobaltite-semantics/src/uses.rs:679 has the item as Write only; with convention 1024 it is the first parameter by reference, so the callee can read it (graph export, lint of unused stores). Test in dataflow.rs; docs/ai if described.

## Log

- 2026-12-26 11:12 pm: created from the review of T0595.

## Time
- 2026-12-29 00:12 → (open) grammar-engineer
