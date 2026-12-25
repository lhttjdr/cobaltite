---
id: T0515
title: "UB scanner: count only decide(\"CODE\") at product places, not in tests"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends:
claims: crates/cobaltite-rules/tests/unspecified.rs
---

## Brief

`every_point_is_asked_for_and_every_code_asked_is_registered` (crates/cobaltite-rules/tests/unspecified.rs:106) searches for the text `decide("`. It also counts calls in test files (e.g. `registry().decide("USQ05x", …)` in unspecified_sql.rs), so a point whose place was removed or renamed (e.g. to `decided("…")`) still passes. Found in the T0455 round-3 review (tasks/T0455-plsql-char-bytes-charsets.md, 2026-12-25 13:3x).

Done: the scan skips tests/ dirs and #[cfg(test)] modules (or otherwise counts only product code); every registered code must have a literal decide at a product place; fix any code that then fails (list them in Result). Test of the scanner itself with a fixture. No docs change unless the contract in docs/unspecified-behaviour.md describes the scan (then en/zh/ja).

## Time

## Log

- 2026-12-25 pm: created from T0455 round-3 review.

## Result

## Notes for others
