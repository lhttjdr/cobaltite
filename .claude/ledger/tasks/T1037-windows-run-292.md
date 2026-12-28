---
id: T1037
title: Windows - 5 tests fail in the GitHub run of batch 292 which batch 293 does not correct
short: Windows 上另外 5 个测试失败
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1037-windows-run-292
branch: t1037-windows-run-292
depends: []
claims: [apps/cobaltite-cli/tests/call_cases.rs, apps/cobaltite-cli/tests/copybooks.rs, apps/cobaltite-cli/tests/flow_trace.rs]
progress: 0
batch: 294
---

## Brief

GitHub run 52384149347 (Windows, batch 292), saved in ~/.cobaltite/logs/win-292.log. user_rules (12) and options_do_what_they_did are corrected by T0969 in batch 293. Left: call_cases (7 of 270, a negative exit status), copybooks copydir_before_copypath and copydir_for_sql_include (path separators), flow_trace the_graph_has_what_the_runs_show (names-iso-2022-jp-separator-mf is refused on Linux and has a record on Windows: find out why, it may be a defect of the product), index_leaves_other_files. For each: is the test wrong or the product? Another result for a user on Windows is a defect of the product and is corrected there. Look in the tests of batch 293 and in the patches of 294 for the same patterns, and add a note to tools/dev/precheck.py where a pattern can be seen by words. Windows itself is seen only in the GitHub run after a push.

## Log

## Time

## Result

## Notes for others
