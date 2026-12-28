---
id: T0969
title: Windows - 10 tests fail in the GitHub run of batch 291
short: Windows 上 10 个测试失败
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t0969-windows
branch: t0969-windows
depends: []
claims: [crates/cobaltite-rules/src/options, apps/cobaltite-cli/tests/user_rules.rs]
progress: 50
batch: 293
started: 2026-12-29 05:15
updated: 2026-12-29 05:15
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

## Time
- 2026-12-29 05:15 → (open) runtime-engineer

## Result

## Notes for others
