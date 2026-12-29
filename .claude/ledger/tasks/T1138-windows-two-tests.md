---
id: T1138
title: Windows: two tests of batch 296 red
short: Windows 两个测试失败
state: running
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1138
branch: t1138-windows-tests
depends: []
claims: []
progress: 0
batch: 297
---

## Brief

GitHub run 52517368785, Windows, 2 failures. (1) apps/cobaltite-cli/tests/call_cases.rs, case calls-257 rc-status-large: RETURN-CODE 263 ends with 263 in run, compiled and Java; the case expects the 8 bits of Linux. A process of Windows has a 32-bit exit code: say in design and docs what holds on each system, and let the case expect it. (2) flow_trace.rs, the_graph_has_what_the_runs_show: 'names-iso-2022-jp-separator-mf: there is nothing to compare: Empty'. Find out why the run gives nothing on Windows (file name, encoding or line end), and whether a user would meet it: then it is a defect of the program, not of the test. Also look at the tests of apps/cobaltite-cli after source_cases (strings_cases ... written_files, three_ways): Windows did not reach them within 120 minutes; name what in them depends on Linux. Loops of README, Stages.

## Log

## Time

- 2026-12-29 23:10 → (open) runtime-engineer

## Result

## Notes for others
