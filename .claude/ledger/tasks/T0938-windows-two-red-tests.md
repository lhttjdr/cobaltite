---
id: T0938
title: Windows - two red tests on GitHub (last digit of SIN and others, a path in a literal)
short: Windows 两个红测试
state: ready-to-merge
actual_min: 35
commits: [48c17c402, c942570ee, 87dbb466e]
started: 2026-12-29 03:14
worktree: /home/demo/Workspaces/koopa-rs-t0938-windows
branch: t0938-windows
updated: 2026-12-29 04:14
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
depends: []
claims: []
progress: 100
---

## Brief

Run 52336808620 (152f6237b), Windows:
1. `cobaltite-plsql --test cases`: binary_float.toml, SIN, COS, TAN, ... of a binary number differ from the measured values of Oracle in the last digit, as the C library of Windows computes them. A result must not depend on the system: use one implementation everywhere (for example the crate `libm`, if its values are those Oracle gives; check the licence and the values on Linux), else the point is told as unknown there.
2. `cobaltite-interp --test mf_run_time_directives filetype_in_a_program_hrcdrhcdir37`: "not supported: the literal '": the test writes the path of the temporary folder into a fixed-format line, which is too long on Windows. Give the file by its name in a folder of the run.
Look for the same two patterns elsewhere. Windows itself is tested by GitHub after the push.

## Time

- 2026-12-29 03:14 → 2026-12-29 03:50 runtime-engineer (26 min of the 36, shared with the other of T0938 and T0932)

- 2026-12-29 03:52 → 2026-12-29 04:05 runtime-engineer (6 min of the 13, shared by T0938, T0932, T0946)

- 2026-12-29 04:08 → 2026-12-29 04:14 runtime-engineer (3 min of the 6, shared by T0938 and T0946)

## Log

- 2026-12-29 03:24 runtime-engineer: measured 42000 values on Oracle Free 23.26.4 against glibc, libm, pxfm; pxfm + fdlibm formulas for SINH, COSH, TANH differ in 11; code, cases, evidence and the path test written, tests running (progress by steps of the brief)
- 2026-12-29 03:50 runtime-engineer: committed 48c17c402, precheck ok

- 2026-12-29 04:05 runtime-engineer: c942570ee committed, precheck ok

- 2026-12-29 04:14 runtime-engineer: 87dbb466e committed, precheck ok

## Result

Review 2, all points done in 87dbb466e (on top of 07b04f8d0):
1. Measured: a constant counts as computed by Oracle's compiler only if its own value is (PBN-012); the reviewer's example was wrong here and is right now.
2. Cases for NVL, COALESCE, CAST and NULLIF of a -0 (PBN-009).
3. PBN-011 is tested: TRUNC, NVL and TO_BINARY_DOUBLE of literals are computed; NANVL, GREATEST, LEAST, COALESCE, NULLIF, CAST and CASE, and the default of a parameter, are not. The same at PLSQL_OPTIMIZE_LEVEL 2 and 0.
4. Guides (en, zh, ja): not from the C library, measured on Linux x86-64.
Tests: plsql all, design_cases, cases_of_plsql_by_oracle on Oracle; precheck of 87dbb466e against 07b04f8d0 ok.

Review 1, points 4 to 6 done in c942570ee:
- design/plsql-binary-numbers.md and design/cases/plsql-binary-numbers.tsv (PBN-001 to 011, one of them no-test); the cases of this task are there.
- POWER(-1d, -Inf) is NaN on Oracle, with its case. POWER(-0, -1): the first measurement used a zero without a sign (a quotient). With a real -0 it is -Inf, and ATAN2 looks at the sign too; 48c17c402 had both wrong, corrected with cases.
- Guide in three languages. pxfm gives the same 42000 values bit for bit with FMA at run time, compiled in, and without it (x86-64; ARM not measured); in the evidence.
- Tests: plsql all, cases_of_plsql_by_oracle on Oracle, precheck of 07b04f8d0 against 247fa695b (merged) ok.

Commit 48c17c402 in t0938-windows.
- crates/cobaltite-plsql/src/elementary.rs: pxfm 0.1.30 (BSD-3 or Apache-2.0) and libm 0.2.16 (MIT) in place of the C library; unit test only_here keeps std out of the crate. libm alone differs from Oracle in 2820 of 42000 values, this in 11 (glibc: 40).
- Also measured and followed: POWER of 1 and -1 with an infinite exponent (NaN), POWER(-Inf, Inf) (-Inf), no -0 from these functions. These change results of today.
- filetype_in_a_program_hrcdrhcdir37 names its file by the description of the input. The whole of cobaltite-interp passes with a TMPDIR of 41 characters, so no other test there has the fault at that length.
- Tests: 71 binaries, 1769 passed, 0 failed, 7 ignored (plsql, interp, cli copybooks and help, cases_of_plsql_by_oracle on Oracle). Precheck of 78f13ca02 ok.
- Not run on Windows: GitHub after the push.

## Notes for others

- The sign of a zero in plain arithmetic: done with T0946.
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

## Review 2 (RETURN)

T0932 (07b04f8d0): PASS. Points 1 to 3 are done; help.rs now compares the layout list with real runs and the `--unspecified` heading with its message.
T0938 with T0946 (c942570ee): RETURN, small. Points 4 to 6 are done. The rules for `+ - *`, `/`, MOD, unary minus, CEIL, ROUND, TO_BINARY_FLOAT, ATAN2 and POWER agree with the author's Oracle logs (z4.log, z5.log), each has a case, and evidence, design and the three guides say the same.
1. crates/cobaltite-plsql/src/binary.rs:445, by reading, not run: `is_folded` takes every CONSTANT as known to the compiler, also one whose value comes at run time. With `K CONSTANT BINARY_DOUBLE := M * A; D BINARY_DOUBLE := K;` D loses the sign, though `D := M * A` keeps it. Only `K := 0d` is tested (C5). Measure it on Oracle, make a constant fold only if its own initial value does (or as measured), and add the case.
2. docs/evidence/plsql.md:283 says NVL, COALESCE and CAST keep the sign: z4.sql measures them, but binary_float.toml has no case. Add three lines to "the sign of a zero in conversions".
3. PBN-011 (design/cases/plsql-binary-numbers.tsv:12, `no-test`): other functions in an initial value keep the sign without a word, although Oracle can answer. Measure at least TRUNC, NVL, NANVL, GREATEST and POWER of literals in the same run, and turn the row into a tested one. Also there: the default of a parameter (`P BINARY_DOUBLE := -5d * 0d`); z6.sql asks for it, but I found no log of z6, no case and no word in the docs.
Later: the guides say the last digit is "the same on every system", while the evidence (line 308) says ARM was not measured. Windows is unproven until GitHub runs.
Tests: only the author's counts read (precheck ok, plsql cases 26 passed); nothing run by me.

## Review 3 (PASS)

T0938 with T0946 (87dbb466e): PASS. All three points are done, and they agree with the author's Oracle log (z7.log, optimize levels 2 and 0).
1. A constant counts as computed only if its own value is (run.rs:11140, binary.rs:446; PBN-012). 2. NVL, COALESCE, CAST and NULLIF have cases (PBN-009). 3. PBN-011 is tested, with the default of a parameter.
Wording: evidence, design and the guides in en, zh and ja now say "not from the C library, measured on Linux x86-64"; they agree.
Tests, from the author's logs, not run by me: precheck ok, plsql lib and cases 26 passed, `cases_of_plsql_by_oracle` ok on Oracle.
Later, not blocking: a constant of a package never counts as computed (binary.rs:447, `Some(_) => false`), so `D BINARY_DOUBLE := -5d * PKG.K` keeps the sign. I found no measurement, case or word in the docs for it: measure it, or name it under "Known limits" in design/plsql-binary-numbers.md.
Windows is still unproven until GitHub runs.
