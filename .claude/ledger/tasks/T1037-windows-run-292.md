---
id: T1037
title: Windows - 5 tests fail in the GitHub run of batch 292 which batch 293 does not correct
short: Windows 上另外 5 个测试失败
state: blocked
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1037-windows-run-292
branch: t1037-windows-run-292
depends: []
claims: [apps/cobaltite-cli/tests/call_cases.rs, apps/cobaltite-cli/tests/copybooks.rs, apps/cobaltite-cli/tests/flow_trace.rs]
progress: 80
batch: 294
---

## Brief

GitHub run 52384149347 (Windows, batch 292), saved in ~/.cobaltite/logs/win-292.log. user_rules (12) and options_do_what_they_did are corrected by T0969 in batch 293. Left: call_cases (7 of 270, a negative exit status), copybooks copydir_before_copypath and copydir_for_sql_include (path separators), flow_trace the_graph_has_what_the_runs_show (names-iso-2022-jp-separator-mf is refused on Linux and has a record on Windows: find out why, it may be a defect of the product), index_leaves_other_files. For each: is the test wrong or the product? Another result for a user on Windows is a defect of the product and is corrected there. Look in the tests of batch 293 and in the patches of 294 for the same patterns, and add a note to tools/dev/precheck.py where a pattern can be seen by words. Windows itself is seen only in the GitHub run after a push.

## Log

- 2026-12-29 08:14 written on 6392beb6e, not compiled and not run (no machine). Patch: ~/.cobaltite/patches/batch294/t1037.patch. The unit tests of precheck.py: 24 passed.
- Earlier batches: only copybooks.rs had paths with / in messages; the patches of batch 294 have none, and no status of 128 or more.

## Time

- 2026-12-29 08:11 → 08:14 runtime-engineer (without a machine)

## Result

| Test | Wrong | Why |
| --- | --- | --- |
| index_leaves_other_files | product, on every system | names were compared as text: `out\\calls.csv` and `out/calls.csv`, on Linux also `./out/calls.csv`. The table was written over the index. Now by place (`targets::place`) |
| call_cases (7) | product and test | `run` cut the return code to 8 bits on Windows, Java and compiled programs did not. `run` and `exit` of --json give the whole number there now; the cases have `windows <n>` |
| copydir_before_copypath, copydir_for_sql_include | test | the messages have the separator of the system |
| the_graph_has_what_the_runs_show | test | UFI015 is refused on UNIX alone, as the program says; on Windows the file is written |

To run: written_files, json, call_cases, copybooks, flow_trace, design_cases, manual_pages, docs_contents, micro_focus_conventions (status guide), precheck.

## Notes for others
