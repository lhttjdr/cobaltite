---
id: T0969
title: Windows - 10 tests fail in the GitHub run of batch 291
short: Windows 上 10 个测试失败
state: ready-to-merge
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t0969-windows
branch: t0969-windows
depends: []
claims: [crates/cobaltite-rules/src/options, apps/cobaltite-cli/tests/user_rules.rs]
progress: 100
batch: 293
started: 2026-12-29 05:15
updated: 2026-12-29 06:22
finished: 2026-12-29 06:22
actual_min: 67
commits: [7b6704136]
---

## Brief

GitHub run 52359970558, log ~/.cobaltite/logs/win-291.log (core.autocrlf gives CR LF):
- user_rules.rs (7 tests): the blocks of the guide are searched with LF.
- cobaltite-rules options::dump::options_do_what_they_did: 45 lists have another hash. Find out whether only the hash has the CR or whether the lists of a Windows build really hold a CR (then a defect of the product).
- mf_run_time_directives.rs filetype_in_a_program_hrcdrhcdir37: "not supported: the literal '".
- cobaltite-plsql cases, binary_float.toml: SIN, COS, TAN … differ in the last digits, or NaN is written otherwise. A user on Windows gets another result than Oracle: correct the function, do not loosen the case without a reason.
Look for the same pattern in the tests of batch 292 (guide blocks, tables read by tests: files.tsv, file_cases.txt, status.md) before they fail on Windows, and add to tools/dev/precheck.py a note for a test which reads a repository file without taking CR LF into account, if it can be found by its text.

## Cases

No behaviour of a program changes. One line for each of the 10:

| Test | Wrong is | State |
| --- | --- | --- |
| user_rules (7) | the test: blocks of the guide searched with LF | pages read with LF |
| options_do_what_they_did (45 lists) | the product: the lists of directive-sets/MF.toml of a Windows build hold CR LF, as toml_edit keeps it in texts of several lines; no effect on a run, the items are split at any blank | releases.rs `text` gives LF; test a_file_with_cr_lf_gives_the_same_lists |
| filetype_in_a_program_hrcdrhcdir37 | the test: a path in a fixed-format line | corrected by T0938, in batch 292 |
| plsql cases, SIN, COS, TAN ... | the product: C library of the system | corrected by T0938 (pxfm, libm), in batch 292 |

## Log
- 2026-12-29 05:18 runtime-engineer: two of the four were corrected by T0938, which is in the branch; the other two written, precheck note for tests which search a repository file for LF; a CR LF copy of the tree (../koopa-rs-crlf0969, git clone with core.autocrlf=true) runs on i-0a94cfdbb3aaaaa7b
- 05:28 runtime-engineer: branch fast-forwarded to batch292 (94d0b1adb); committed 7b6704136
- 05:45 runtime-engineer: precheck of 7b6704136 against 94d0b1adb ok
- 2026-12-29 06:22 runtime-engineer: CR LF runs done, see Result

## Time
- 2026-12-29 05:15 → 2026-12-29 06:22 runtime-engineer (67 min)

## Result

Commit 7b6704136 in t0969-windows, on 94d0b1adb (batch 292).
- Changed outside the claims: crates/cobaltite-rules/src/releases.rs, tests/directive_sets.rs, tools/dev/precheck.py and precheck_test.py.
- precheck, 7b6704136 against 94d0b1adb: ok (commit, text, check, clippy, rules, tests); 40, 12 and 143 passed, 0 failed.
- CR LF copy, 7b6704136: rules, plsql, lint, 5 test files of interp, 2 of parser, 12 of cli: 806 passed, 2 failed (flow_trace the_graph_has_what_the_runs_show, unit_test every_jvm_is_started_without_a_performance_file). Neither is of line ends: the old base had them, main has the corrections (de77d60b7, 8017eaf7e).
- CR LF copy, main of 06:19 with this commit: flow_trace, unit_test, user_rules and all of cobaltite-rules: 374 passed, 0 failed.
- arithmetic_cases passed with CR LF too, in a run stopped after it (end of the time on the machine).
- The CR LF copy shows only line ends. Paths, the C library and process behaviour of Windows are shown by GitHub after the push.

## Notes for others

- Not decided: a text of several lines in a user's TOML with CR LF (description of the input) reaches the program with CR LF, as toml_edit keeps it. Found by reading, not run. Mapsets (`cics.mapsets`) take either.

## Review 1 (PASS)

T0969 review
Done: all 10 failures are accounted for; not yet proven on Windows itself (GitHub, after the push).
- user_rules (7): the tests were wrong. They searched the guide with LF; they now read it with LF.
- options_do_what_they_did (45 lists): the product was wrong. In a Windows build the DIALECT lists really held CR LF, because toml_edit keeps it in multi-line texts. `text` in crates/cobaltite-rules/src/releases.rs now gives LF; new test `a_file_with_cr_lf_gives_the_same_lists`.
- FILETYPE test (test wrong) and SIN, COS, TAN (product wrong: C library of the system): T0938 had already corrected both, in batch 292. I changed nothing there.
- precheck.py has a new note, with tests, for a changed test that reads a repository file and searches it for \n without handling CR LF.
Commits: 7b6704136 in t0969-windows, on 94d0b1adb (batch 292); main has moved on since
Tests: precheck of 7b6704136 against 94d0b1adb → ok (195 passed, 0 failed).
- CR LF copy of 7b6704136 (rules, plsql, lint; selected interp, parser and cli tests, with those of batch 292 that read guides and tables) → 806 passed, 2 failed: `the_graph_has_what_the_runs_show`, `every_jvm_is_started_without_a_performance_file`. Not line ends: main already has the corrections (de77d60b7, 8017eaf7e).
- CR LF copy of main (about 06:20) plus this commit: flow_trace, unit_test, user_rules, all of cobaltite-rules → 374 passed, 0 failed. No further CR LF failure in the batch 292 tests I ran.
Docs: none
Affected: none. The lists are split at any blank, so CR LF in them changed no run.
Time: 67 minutes, progress 100%
Open: a multi-line text in a user's input description saved with CR LF should reach the program with CR LF (found by reading, not run). Whether it should be LF is undecided; mapsets take either.
Needs: read the GitHub Windows run after batch 293. Changed outside the claims: releases.rs, tests/directive_sets.rs, tools/dev/precheck.py and precheck_test.py; no other running or review task claims them.
Details: /home/demo/Workspaces/koopa-rs/.claude/ledger/tasks/T0969-windows-tests-red.md
