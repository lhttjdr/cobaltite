---
id: T0317
title: "Java description give: JUSTIFIED RIGHT, pointer/float items refused, 'initialized' zeroes numeric-edited (as Rust)"
owner: java-engineer
priority: medium
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0317-java-give
branch: t0317-java-give
depends: T0299
claims: crates/cobaltite-java runtime (CobolSql/CobolDescription give paths), java sql tests
evidence: tasks/T0299-java-description-texts.md (Result)
updated: 2026-12-23
---

## Brief

T0299 found three places where Java's description `give` differs from the Rust interpreter (given.rs give_in): JUSTIFIED RIGHT is ignored; pointer and floating items accept text that Rust refuses; `rest = 'initialized'` does not zero numeric-edited items. Make Java do what Rust does, with cross-check tests (run vs Java) for each, citing the description-file docs/manual pages Rust's behaviour rests on. Docs en/zh/ja if java.md lists differences.

## Time

## Log

- 2026-12-23 pm: created from T0299 Result.

## Result

## Notes for others
