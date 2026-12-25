---
id: T0530
title: "cobaltite-core: keywords in scope skip later Scoped rules of the same short name; %not inner match taken as furthest match in errors"
owner: grammar-engineer
priority: high
size: M
estimate_h: 3
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0530-core-keywords
branch: t0530-core-keywords
depends: T0485
claims: crates/cobaltite-core (grammar.rs keywords in scope, error position), golden expectations
---

## Brief

From T0485 Notes for others (tasks/T0485-mf-syntax-refused-3-8-16.md): (1) grammar.rs add_all_keywords_in_scope / add_all_leading_keywords mark Scoped rules as seen by their unqualified name, so every later `where private def body` (same short name) is skipped: keywords of those rules are missing from scope, which can misparse valid code (T0485 hit it with COPY in SM103A). (2) The inner match of a `%not` lookahead counts as the furthest match for error messages, giving misleading messages. Fix both at the source in cobaltite-core; COBALTITE_GOLDEN=full plus -p cobaltite-semantics -p cobaltite-interp and NIST samples; any golden message change is explained per file in Result. Start after T0485 is merged.

## Time

## Log

- 2026-12-25 15:53 pm: created from T0485 notes.

## Result

## Notes for others
- 2026-12-25 16:53 pm: dispatched after batch 265 (main 6c6a8c9d7).
