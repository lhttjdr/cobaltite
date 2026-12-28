---
id: T0932
title: The help of the command says what runs now
short: 命令帮助过时
state: ready-to-merge
actual_min: 12
commits: [78f13ca02, 07b04f8d0]
started: 2026-12-29 03:14
worktree: /home/demo/Workspaces/koopa-rs-t0938-windows
branch: t0938-windows
updated: 2026-12-29 04:05
priority: medium
size: S
estimate_h: 0.4
owner: runtime-engineer
depends: []
progress: 100
---

## Brief

`cobaltite help` contradicts README and docs in three places: "MF:LEVEL-1 to MF:LEVEL-22" (levels go to 24, and products such as MF:VC-12.0 have names), Java "no EXTERNAL data", `run` names only IBM, GC and ISO:1985 (Micro Focus runs too). Correct them, look through the rest of the help the same way, and add a test that takes the level range and the list of dialects from the data they come from, so that the text cannot go out of date again.

## Time

- 2026-12-29 03:14 → 2026-12-29 03:50 runtime-engineer (10 min of the 36, shared with the other of T0938 and T0932)

- 2026-12-29 03:52 → 2026-12-29 04:05 runtime-engineer (2 min of the 13, shared by T0938, T0932, T0946)

## Log

- 2026-12-29 03:24 runtime-engineer: help corrected, tests/help.rs written (dialects, versions, options, pages), tests running (progress by steps of the brief)
- 2026-12-29 03:50 runtime-engineer: committed 78f13ca02, precheck ok

- 2026-12-29 04:05 runtime-engineer: 07b04f8d0 committed, precheck ok

## Result

Review 1, points 1 to 3 done in 07b04f8d0: RM is among the dialects with a layout; --unspecified has a heading of its own with its six commands; help.rs runs layout with each dialect and compares the heading of --unspecified with its message (6 tests). Precheck of 07b04f8d0 ok.

Commit 78f13ca02 in t0938-windows (on top of T0938).
- Help: run names IBM, MF, GC, ISO:1985 and RM (in part); levels to 24, products of Micro Focus; Java points to the compatibility page in place of "no EXTERNAL data"; --project also for format and test; --fixed-format; the pointer to the command dialects, which needs sources, is gone. README (en, zh, ja): RM/COBOL in the sentence on run.
- apps/cobaltite-cli/tests/help.rs, 5 tests: dialects by running a program with each, versions from releases/*.toml and pro_cobol::VERSIONS, options from the parser, commands from the messages, pages exist.
- Tests: help 5/5; precheck of 78f13ca02 ok.

## Notes for others

## Review 1 (RETURN)

T0938 (48c17c402): RETURN, small; the code is right and nothing else is open. T0932 (78f13ca02): RETURN. By reading only; the two help faults were shown with an older built binary (t0871 worktree).
1. T0932, confirmed, apps/cobaltite-cli/src/main.rs:320-325: the help says "Also, but not for layout, ILE, ACU, RM ...", but `layout --dialect RM` prints a layout (`storage_of` has RM; docs/dialects/compatibility/README.md:269 has its rules). ILE, ACU, TANDEM and ISO do refuse. Take RM out of that list.
2. T0932, confirmed, same file: `--unspecified` stands under "Options for all commands", but main.rs:1340 takes it only for check, run, test, ir, java and compile (`parse --unspecified measured` is refused).
3. T0932, tests/help.rs: it does compare with real data (run per dialect, releases/*.toml, options of `parse_args`, pages), not only its own words. It misses 1, as it looks only for the dialect's name, and 2, as it checks the commands of only `--project` and `--json`. Add: layout per dialect against the "not for layout" list; the commands of `--unspecified` against its message.
4. T0938, rule of testing.md: results change (POWER with infinities, no -0), but there is no "## Cases" in the task and no row in design/cases/ or page in design/; plsql-binds is another area. Add a short area for binary numbers, with "Java: n/a".
5. T0938, docs/evidence/plsql.md:290 says `POWER(-1, ±Inf)` is NaN; binary_float.toml:494 tests -1 only with +Inf. Add `POWER(-1d, -Inf)`, and `POWER(z, -1)` of a -0 (elementary.rs:49 gives Inf, no test), both measured.
6. T0938, guide interpreters.md:601 (en, zh, ja) tells the last digit but not the changed results: POWER of ±1 with an infinite exponent is NaN, `POWER(-Inf, Inf)` is -Inf. One line in each language.
In order: licences (pxfm BSD-3 or Apache-2.0, libm MIT; the project has no list of third-party licences), Cargo.lock, no Java counterpart (Java has no PL/SQL interpreter), the 11 of 42000 told in evidence and all three guides, measurement named, CJK spacing. The FILETYPE test tests what it did, and now also that file F is written.
Later: a list of third-party licences for binary releases; `1 / z` of a -0 in binary.rs (author's note); evidence line 301 says pxfm has "as many differences" without FMA: say whether the values are the same, as "the same on every system" rests on it. Windows is still unproven until GitHub runs.

## Review 2 (PASS)

T0932 (07b04f8d0): PASS. Points 1 to 3 are done; help.rs now compares the layout list with real runs and the `--unspecified` heading with its message.
T0938 with T0946 (c942570ee): RETURN, small. Points 4 to 6 are done. The rules for `+ - *`, `/`, MOD, unary minus, CEIL, ROUND, TO_BINARY_FLOAT, ATAN2 and POWER agree with the author's Oracle logs (z4.log, z5.log), each has a case, and evidence, design and the three guides say the same.
1. crates/cobaltite-plsql/src/binary.rs:445, by reading, not run: `is_folded` takes every CONSTANT as known to the compiler, also one whose value comes at run time. With `K CONSTANT BINARY_DOUBLE := M * A; D BINARY_DOUBLE := K;` D loses the sign, though `D := M * A` keeps it. Only `K := 0d` is tested (C5). Measure it on Oracle, make a constant fold only if its own initial value does (or as measured), and add the case.
2. docs/evidence/plsql.md:283 says NVL, COALESCE and CAST keep the sign: z4.sql measures them, but binary_float.toml has no case. Add three lines to "the sign of a zero in conversions".
3. PBN-011 (design/cases/plsql-binary-numbers.tsv:12, `no-test`): other functions in an initial value keep the sign without a word, although Oracle can answer. Measure at least TRUNC, NVL, NANVL, GREATEST and POWER of literals in the same run, and turn the row into a tested one. Also there: the default of a parameter (`P BINARY_DOUBLE := -5d * 0d`); z6.sql asks for it, but I found no log of z6, no case and no word in the docs.
Later: the guides say the last digit is "the same on every system", while the evidence (line 308) says ARM was not measured. Windows is unproven until GitHub runs.
Tests: only the author's counts read (precheck ok, plsql cases 26 passed); nothing run by me.
