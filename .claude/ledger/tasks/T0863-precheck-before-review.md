---
id: T0863
title: Our own checks before a review - clippy, exhaustive matches, refusals without a test, docs in three languages
state: running
worktree: ../koopa-rs-t0863-precheck
branch: t0863-precheck
priority: high
owner: general-purpose
size: M
estimate_h: 1.2
actual_min: 0
progress: 0
depends: []
claims: [tools/dev/precheck.sh, workspace lints in Cargo.toml, skill task-work, rules/testing.md]
---

## Brief

Asked by the user on 2026-12-28: can a linter rule out part of the review returns? Now: no clippy or fmt settings, neither runs in CI or in the skills; our own checks (dialect_questions, manual_pages, docs_contents, unspecified) run only with the whole crate, so in batch 290 they came after the reviews.

One command, tools/dev/precheck.sh, that an author runs before a commit goes to review, on the changed files against main:

1. cargo check with 0 warnings, and clippy with a small set of lints chosen for real defects. First clippy::wildcard_enum_match_arm for the matches on Operation and other enums of the IR (undefined.rs `_ => Vec::new()` was returned twice in T0707). Existing hits get a baseline; only new ones fail. No style lints, no mass reformatting.
2. The four own checks named above.
3. New: a refusal text or code added in the diff which no test names; a changed docs page whose zh or ja page did not change; ledger ids and dates in docs.
4. The related tests of the changed crates, and that the committed tree compiles without uncommitted files.

Measure it on the commits returned in batch 290 (5c7839e27, d2be68043, 2a066e083, d7aaaaad0 + 01796c94a, 90bb6b465): which returns would it have stopped? Drop a check which finds nothing or cries wolf.
Beside it, for file sharing: tests that generate the order of OPEN/CLOSE of two descriptions and compare with a simple model (T0844 and T0859 had only hand-picked orders). Own task if it is large.

## Time

- 2026-12-29 00:01 → (open) general-purpose

## Log

- 2026-12-28 23:13 pm: created at the user's question.

## Result
