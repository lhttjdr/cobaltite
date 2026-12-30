---
id: T0374
title: "MF XML/JSON behaviour that differs by version (GUID-EA039140): a rule, not a UB point (was UXJ026)"
owner: runtime-engineer
priority: high
size: S
actual_min: 0
progress: 50
state: running
worktree: ../koopa-rs-t0374-suppress
branch: t0374-suppress
depends: T0364
claims: crates/cobaltite-rules MF rules files, markup lowering
batch: 299
estimate_h: 1
---

## Brief

Split from T0364 (tasks/T0364-ub-xml-json.md Result): the Micro Focus behaviour behind the retired UXJ026 differs by product version (GUID-EA039140), so it belongs in the version rules, with tests per version.

## Time

- 2026-12-30 07:41 → (open) runtime-engineer

## Log

- 2026-12-24 pm: split from T0364.

## Result

## Notes for others
- 2026-12-30 04:24 pm: backlog check: 59 points, next batch: Cheap and valid Micro Focus code: the values are known, only the version rule is missing.
