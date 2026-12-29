---
id: T1037
title: Windows - 5 tests fail in the GitHub run of batch 292 which batch 293 does not correct
short: Windows 上另外 5 个测试失败
state: review
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1037-windows-run-292
branch: t1037-windows-run-292
depends: []
claims: [apps/cobaltite-cli/tests/call_cases.rs, apps/cobaltite-cli/tests/copybooks.rs, apps/cobaltite-cli/tests/flow_trace.rs]
progress: 100
batch: 294
---

## Brief

GitHub run 52384149347 (Windows, batch 292), saved in ~/.cobaltite/logs/win-292.log. user_rules (12) and options_do_what_they_did are corrected by T0969 in batch 293. Left: call_cases (7 of 270, a negative exit status), copybooks copydir_before_copypath and copydir_for_sql_include (path separators), flow_trace the_graph_has_what_the_runs_show (names-iso-2022-jp-separator-mf is refused on Linux and has a record on Windows: find out why, it may be a defect of the product), index_leaves_other_files. For each: is the test wrong or the product? Another result for a user on Windows is a defect of the product and is corrected there. Look in the tests of batch 293 and in the patches of 294 for the same patterns, and add a note to tools/dev/precheck.py where a pattern can be seen by words. Windows itself is seen only in the GitHub run after a push.

## Log

- 2026-12-29 08:14 written on 6392beb6e, not compiled and not run (no machine). Patch: ~/.cobaltite/patches/batch294/t1037.patch. The unit tests of precheck.py: 24 passed.
- Earlier batches: only copybooks.rs had paths with / in messages; the patches of batch 294 have none, and no status of 128 or more.

## Time

- 2026-12-29 08:11 → 08:14 runtime-engineer (without a machine)
- 2026-12-29 09:32 → 09:40 runtime-engineer (to the commit 33458de46)
- 2026-12-29 10:09 → 10:12 runtime-engineer (Windows numbers, commit 2be74f33b)

## Result

| Test | Wrong | Why |
| --- | --- | --- |
| index_leaves_other_files | product, on every system | names were compared as text: `out\calls.csv` and `out/calls.csv`, on Linux also `./out/calls.csv`. The table was written over the index. Now by place (`targets::place`) |
| call_cases (7) | product and test | `run` cut the return code to 8 bits on Windows, and so did compiled programs; Java did not. `run`, compiled programs and `exit` of --json give the whole number there now; the cases have `windows <n>` |
| copydir_before_copypath, copydir_for_sql_include | test | the messages have the separator of the system |
| the_graph_has_what_the_runs_show | test | UFI015 is refused on UNIX alone, as the program says; on Windows the file is written |

To run: written_files, json, call_cases, copybooks, flow_trace, design_cases, manual_pages, docs_contents, micro_focus_conventions (status guide), precheck.

## Notes for others

## Review 1 (RETURN)

T1037, review by reading: **RETURN. One must-fix: compiled programs still cut the status to 8 bits.**

**Must-fix**
1. crates/cobaltite-native/src/lib.rs:565 ends with `ctx.exit(code as u8 as i32)`, and the patch does not touch it. On Windows a compiled program with RETURN-CODE 300 ends with 44, and one with -1 ends with 255.
   - status.md (en, zh, ja), design/calls.md and the seven `windows <n>` cases all say compiled programs give the whole number.
   - The Windows log could not show it: before, the cases expected 44, which compiled programs gave.
   - Remedy: `ctx.exit(code)`; UNIX cuts the number itself. Then name compiled programs in status.md under "Who is affected" and in the column of the old result: today both name only `run`.

**Minor**
2. targets.rs, `checked`: `to_string_lossy` gives two Linux names that differ only in bytes that are not UTF-8 one text, so two files are taken as one (older defect). Compare the `OsString`, and lower case only on Windows and macOS.
3. written-files.md (en, zh, ja) does not tell the old result: `export -o out --index ./out/calls.csv` ended with 0 and the table took the place of the index (I ran it on the older main binary). One sentence is enough.

**Right**
- `place`: `.`, `..`, separators, links, absolute paths, upper and lower case, and a folder that is not there yet. An index named by a link to a table not yet written lost nothing in my run on the older binary.
- Every command that writes several files at once calls `targets::checked`: java, probe, export, parse, the coverage report, `test`. `compile` writes one file per call.
- `run` and `run --json`: the whole i32 on Windows, set only when the program returned; errors keep 3. Linux is unchanged. Java gives the whole number (Windows log).
- `cobaltite test` has its own exit codes and does not use this path. I found no CALL "SYSTEM" path that this changes, and CICS programs end through the same two places as others.
- UFI015: told. docs/using/input/README.md says the refusal is for UNIX and does not apply on Windows; unspecified-behaviour.md also names UNIX.
- json.md and the table in status.md agree in the three languages, and json.rs checks the table for `run`.

## After review 1 (2026-12-29 08:24, not compiled, not run)

- native/src/lib.rs: `ctx.exit(code)`; status.md (en, zh, ja) names compiled programs under who is affected and in the old result.
- targets.rs compares the OsString, lower case only on Windows and macOS; new unit test `targets::tests::names_are_compared_by_their_bytes` (Linux).
- written-files.md (en, zh, ja): the old result.
- Patch renewed: `~/.cobaltite/patches/batch294/t1037.patch`. To run, besides the list above: `-p cobaltite-cli targets::`, and call_cases on Windows with compiled programs.

## Compiled and run (2026-12-29)

- Commits: 33458de46, and on it 2be74f33b (design only: CALLS-326 and 330 say that the Windows numbers are not measured and follow from the exit status of 32 bits). Both on 6392beb6e.
- 33458de46 on i-00fed5add32d3fd2d: `precheck of 33458de46 against 6392beb6e: ok (141 s); commit ok, text ok, check ok, clippy ok, rules ok, tests ok`; cobaltite-rules 40 passed, cobaltite-cli (--lib, call_cases, copybooks, flow_trace, json, written_files) 75 passed, 0 failed.
- 2be74f33b on i-07b21e4471a5edd82, -j 8: design_cases 4, manual_pages 3, cobaltite-cli --lib 8, call_cases 1, copybooks 14, flow_trace 10, json 26, written_files 16: 0 failed.
- Not run: Windows itself; the GitHub run after the push shows it.
- Affected: on Windows `run` and compiled programs give the whole return code instead of its low 8 bits, and an index in the place of a table is refused (docs/using/status.md, json.md, written-files.md, three languages).

## Windows run of batch 293 (2026-12-29)

- Log: `~/.cobaltite/patches/batch294/windows-293.log`, 7 red files. 33458de46 is meant for call_cases, copybooks (2), flow_trace, written_files.
- 73e614ea9 (on 2be74f33b) is for the other three:
  - grammars start (2): a `.kg` file with both LF and CR LF did not parse; a product defect on every system. Corrected in `parse_grammar` (crates/cobaltite-kg/src/lib.rs); new test `a_file_with_two_kinds_of_line_ends_is_read`, KGFILE-018, red without the correction.
  - policy_of_file ufi038, user_rules the_example_of_the_guide: tests only (`\` in a path, `\\?\` before a canonical one).
- On i-07b21e4471a5edd82: cobaltite-grammars and cobaltite-kg whole, policy_of_file 18, user_rules 12, design_cases 4, manual_pages 3: 0 failed. start.rs also with all `.kg` files as CR LF: 6 passed.
- Not run: Windows, clippy, whole precheck.
