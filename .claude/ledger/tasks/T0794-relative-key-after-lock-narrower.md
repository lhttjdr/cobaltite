---
id: T0794
title: Micro Focus - UFI037 (RELATIVE KEY after 9/068) asks only where the item is used, not at the READ
state: running
worktree: ../koopa-rs-t0794-relative-key-doubt
branch: t0794-relative-key-doubt
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.8
progress: 0
depends: [T0672]
claims: [record_locks.rs, unspecified marks]
commits: []
---

## Brief

By default a READ NEXT loop over a relative file with a RELATIVE KEY stops at a locked record, although most such loops never look at the key then. Mark the item as doubtful and refuse where it is read, as `mark_accepted` does, until something sets it. Tests for both; guide in three languages.

## Time

- 2026-12-29 00:49 → (open) runtime-engineer

## Log

- 2026-12-27 03:47 pm: created from the second review of T0672.

## Result

## Notes for others
