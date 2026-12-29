---
id: T1016
title: The test samples_of_the_guide passes without testing anything when its folder is not set
short: 指南示例测试空跑也算通过
state: merged
priority: high
size: S
estimate_h: 1
owner: procobol-engineer
worktree: ../koopa-rs-t1016-guide-samples
branch: t1016-guide-samples
depends: [T0933]
claims: [apps/cobaltite-cli/tests/oracle.rs, tools/dev/pool-run.sh, "one check each in apps/cobaltite-cli/tests/compile.rs, crates/cobaltite-interp/tests/markup/cases.rs, crates/cobaltite-semantics/tests/understood.rs, tests/stages.rs of cobaltite-grammars and cobaltite-kg"]
progress: 100
actual_min: 7
updated: 2026-12-29
batch: 296
---

## Brief

samples_of_the_guide passes when COBALTITE_PROCOBOL_GUIDE is not set; pool-lane.sh sets it, pool-run.sh does not. It hid ORA-24333. Set it in pool-run.sh too, print Skipped as other tests do, and let the full merge test fail on a skip. Look for other tests which return early in silence when a variable or folder is missing.

## Cases

- samples_of_the_guide without the guide → fails, with the places looked at; a program of SAMPLE_PROGRAMS without `.out` → fails with its name; `<program>-<case>.out` counts for the program.
- A folder or list with nothing, or fewer than now, → fails with the number: tests/oracle, tests/oracle-refused, tests/compile, tests/inline, the six lists of understood, cobc.txt, the .stage folders. More → passes.
- pool-run.sh: a machine without the manuals gets them; one which has them gets nothing; no reference/ here → stops with the folder.

## Log

- 2026-12-29 08:19 procobol-engineer: written, no cargo and no machine. The full merge test sees the skip already: the Oracle lane runs with --show-output, pool-merge.sh greps "skipped" in any case, and pool-lane.sh stops without the guide. The gap was pool-run.sh.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 08:12 → 2026-12-29 08:19 procobol-engineer

## Result

Written, not compiled and not run (rustfmt and bash -n find no syntax error; the step which unpacks the manuals was tried here twice). ~/.cobaltite/patches/batch294/: `t1016.patch` on 6392beb6e, `t1016-after-t0934.patch` on the tree of T0933, T0954 and T0934.

- Needs T0933 first: sample12 has its `.out` files only there, and without them the test now fails, rightly.
- Read and left, as they fail on nothing already: the tests of the guides (fixed number of blocks), arithmetic, call, control, file and graph cases, procobol_statements, oracle_sjis, the measured tables of PL/SQL, diagrams, every_form.
- Tests which print Skipped (no JA16SJIS, clang, javac) stay: the full merge test rejects them.

To run: cargo check --tests; compile, markup, understood, both stages; pcw (the manual comes with pool-run.sh now); Oracle: samples_of_the_guide, also once with COBALTITE_PROCOBOL_GUIDE at an empty folder and the test alone, which has to fail.

## Notes for others

- T0931 has pool-run.sh as well: here one line in `settings`, the step `manuals` and its call.
- cases_of_plsql_by_oracle has no count of its own; `cases` of cobaltite-plsql reads the same folder and fails when it is empty.

