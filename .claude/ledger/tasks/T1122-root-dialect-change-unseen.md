---
id: T1122
title: Root 3: a change for one dialect or way changes others unseen; three_ways records a hash of each run result, precheck names every program that changed
short: 根源：改一个方言影响了别的却没发现
state: review
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1122-run-hashes
branch: t1122-run-hashes
depends: [T1115]
claims: []
progress: 100
batch: 295
---

## Brief

Root and place: ~/.cobaltite/patches/roots.md, no. 3. A baseline file of hashes per program and dialect; precheck lists the changed programs; each is told in the guide or explained. Test of its own.

## Log

- A test of its own, results_of_run, runs all programs only with `run` (cheap: no clang, no Java), so precheck compares all of them, not a selection. A changed result must be told by a commit line `Changed-results:`.

## Time

- 2026-12-29 12:35 → 13:25 runtime-engineer (T0993 beside it while the pool was full)

## Result

Commit 12d8435fb in t1122-run-hashes, on 42d812b12 (T1115, on main).

- Test `results_of_run` (apps/cobaltite-cli/tests/three_ways.rs): all programs of the tests, case tables and generated ones only with `run`, 34,620 in about 95 s. Compared with three_ways/results.tsv (855 KB); each changed one is printed with what changed.
- So precheck compares all programs, not a selection, where code changed (step `results`). It fails unless a commit since the last change of the list has `Changed-results: <dialect, file or file::test>, ...: <why, or the page of the guide>`.
- The clock stands at 2024-12-25 and folders are taken out of the messages. Three machines (two kinds of processor): the first list had 367 refusals with a folder in the message; the corrected list gave 0 changes on another machine.
- After each full test of a batch: copy `~/t/tmp/run-results.tsv` from the machine over three_ways/results.tsv and commit it. pool-lane.sh has to copy it to ~/pm (not done: outside the repository).

## Notes for others
