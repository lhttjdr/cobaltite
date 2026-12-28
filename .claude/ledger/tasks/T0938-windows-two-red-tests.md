---
id: T0938
title: Windows - two red tests on GitHub (last digit of SIN and others, a path in a literal)
short: Windows 两个红测试
state: running
actual_min: 26
commits: [48c17c402]
started: 2026-12-29 03:14
worktree: /home/demo/Workspaces/koopa-rs-t0938-windows
branch: t0938-windows
updated: 2026-12-29 03:52
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
depends: []
claims: []
progress: 95
---

## Brief

Run 52336808620 (152f6237b), Windows:
1. `cobaltite-plsql --test cases`: binary_float.toml, SIN, COS, TAN, ... of a binary number differ from the measured values of Oracle in the last digit, as the C library of Windows computes them. A result must not depend on the system: use one implementation everywhere (for example the crate `libm`, if its values are those Oracle gives; check the licence and the values on Linux), else the point is told as unknown there.
2. `cobaltite-interp --test mf_run_time_directives filetype_in_a_program_hrcdrhcdir37`: "not supported: the literal '": the test writes the path of the temporary folder into a fixed-format line, which is too long on Windows. Give the file by its name in a folder of the run.
Look for the same two patterns elsewhere. Windows itself is tested by GitHub after the push.

## Time

- 2026-12-29 03:14 → 2026-12-29 03:50 runtime-engineer (26 min of the 36, shared with the other of T0938 and T0932)

- 2026-12-29 03:52 → (open) runtime-engineer

## Log

- 2026-12-29 03:24 runtime-engineer: measured 42000 values on Oracle Free 23.26.4 against glibc, libm, pxfm; pxfm + fdlibm formulas for SINH, COSH, TANH differ in 11; code, cases, evidence and the path test written, tests running (progress by steps of the brief)
- 2026-12-29 03:50 runtime-engineer: committed 48c17c402, precheck ok

## Result

Commit 48c17c402 in t0938-windows.
- crates/cobaltite-plsql/src/elementary.rs: pxfm 0.1.30 (BSD-3 or Apache-2.0) and libm 0.2.16 (MIT) in place of the C library; unit test only_here keeps std out of the crate. libm alone differs from Oracle in 2820 of 42000 values, this in 11 (glibc: 40).
- Also measured and followed: POWER of 1 and -1 with an infinite exponent (NaN), POWER(-Inf, Inf) (-Inf), no -0 from these functions. These change results of today.
- filetype_in_a_program_hrcdrhcdir37 names its file by the description of the input. The whole of cobaltite-interp passes with a TMPDIR of 41 characters, so no other test there has the fault at that length.
- Tests: 71 binaries, 1769 passed, 0 failed, 7 ignored (plsql, interp, cli copybooks and help, cases_of_plsql_by_oracle on Oracle). Precheck of 78f13ca02 ok.
- Not run on Windows: GitHub after the push.

## Notes for others

- 1 / z of a BINARY_DOUBLE z which is -0 is Inf in Oracle (measured); arithmetic in binary.rs (outside the functions) may still give -Inf. Not run here; needs a task.
- 11 of 42000 values differ from Oracle by one unit in the last place (EXP 8, SIN 2, COSH 1); told in the evidence and the guide.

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
