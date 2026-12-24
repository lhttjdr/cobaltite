---
id: T0403
title: "MF: DBSPACE in a later $SET takes effect from that point (HHBUCHCOMP08), per statement"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0403-dbspace-later-set
branch: t0403-dbspace-later-set
depends: T0398 merged
claims: crates/cobaltite-semantics, crates/cobaltite-interp (DBCS space in SPACE, padding, CONVSPACE), crates/cobaltite-rules/src/options.rs (remove the limit)
---

## Brief

T0398 keeps refusing a DBSPACE inside a program that changes the setting, as a Cobaltite limit: HHBUCHCOMP08 of ED 2.3 ja says a directive in a later $SET takes effect from that $SET on, so the behaviour is specified. Implement it per statement, as SPZERO does (`Program::spaces_zero`): the DBCS space in SPACE, padding and the CONVSPACE reading follow the setting at the statement's position. Test: a mid-program $SET DBSPACE changes the result of later statements only (levels up to 17 and MF:2.1-2.3). Remove the refusal and update docs en/zh/ja.

## Time

## Log

- 2026-12-25 pm: created from T0398's review.

## Result

## Notes for others
- 2026-12-25 07:21 pm: dispatched code-first from origin/main 36c1ae5ff.
