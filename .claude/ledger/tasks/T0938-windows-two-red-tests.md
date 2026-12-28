---
id: T0938
title: Windows - two red tests on GitHub (last digit of SIN and others, a path in a literal)
short: Windows 两个红测试
state: running
started: 2026-12-29 03:14
worktree: /home/demo/Workspaces/koopa-rs-t0938-windows
branch: t0938-windows
updated: 2026-12-29 03:24
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
depends: []
claims: []
progress: 70
---

## Brief

Run 52336808620 (152f6237b), Windows:
1. `cobaltite-plsql --test cases`: binary_float.toml, SIN, COS, TAN, ... of a binary number differ from the measured values of Oracle in the last digit, as the C library of Windows computes them. A result must not depend on the system: use one implementation everywhere (for example the crate `libm`, if its values are those Oracle gives; check the licence and the values on Linux), else the point is told as unknown there.
2. `cobaltite-interp --test mf_run_time_directives filetype_in_a_program_hrcdrhcdir37`: "not supported: the literal '": the test writes the path of the temporary folder into a fixed-format line, which is too long on Windows. Give the file by its name in a folder of the run.
Look for the same two patterns elsewhere. Windows itself is tested by GitHub after the push.

## Time

- 2026-12-29 03:14 → (open) runtime-engineer

## Log

- 2026-12-29 03:24 runtime-engineer: measured 42000 values on Oracle Free 23.26.4 against glibc, libm, pxfm; pxfm + fdlibm formulas for SINH, COSH, TANH differ in 11; code, cases, evidence and the path test written, tests running (progress by steps of the brief)

## Result

## Notes for others
