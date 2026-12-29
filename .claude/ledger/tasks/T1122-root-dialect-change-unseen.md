---
id: T1122
title: Root 3: a change for one dialect or way changes others unseen; three_ways records a hash of each run result, precheck names every program that changed
short: 根源：改一个方言影响了别的却没发现
state: running
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1122-run-hashes
branch: t1122-run-hashes
depends: [T1115]
claims: []
progress: 0
batch: 295
---

## Brief

Root and place: ~/.cobaltite/patches/roots.md, no. 3. A baseline file of hashes per program and dialect; precheck lists the changed programs; each is told in the guide or explained. Test of its own.

## Log

- A test of its own, results_of_run, runs all programs only with `run` (cheap: no clang, no Java), so precheck compares all of them, not a selection. A changed result must be told by a commit line `Changed-results:`.

## Time

- 2026-12-29 12:35 –

## Result

## Notes for others
