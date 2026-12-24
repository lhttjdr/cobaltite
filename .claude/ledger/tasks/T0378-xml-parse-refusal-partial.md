---
id: T0378
title: "XML PARSE: refusal partway through a document after events already ran"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0364
claims: crates/cobaltite-description/src/markup.rs
---

## Brief

Refusals of UXJ005, UXJ023, UXJ028 (crates/cobaltite-description/src/markup.rs ~638/650) can happen after earlier XML events already ran the processing procedure: partial execution before a refusal, against the rule "refuse executes nothing". Pre-existing, found in the T0364 review (tasks/done/T0364 or tasks/T0364, Log 2026-12-24). Fix at the source: decide such points before the first event (scan the document first) or prove they cannot follow executed events; test that no event runs before the refusal, interpreter and native.

## Time

## Log

- 2026-12-24 pm: created from the T0364 review.

## Result

## Notes for others
- 2026-12-24 10:53 pm: brief addition (lesson of 2026-12-24 round): every registered point needs a test that drives a program to its refusing place and pins the code (point()/unspecified_text), at the default and a non-default level, test name/comment citing the manual page; an unreachable place is not a point (retire the code). Self-check this before reporting; reviewers reject otherwise.
