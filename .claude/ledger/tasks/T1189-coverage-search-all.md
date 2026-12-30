---
id: T1189
title: "Coverage: SEARCH ALL runs, and a copybook copied twice tells nothing false"
short: "覆盖率：SEARCH ALL 被误拒，重复 COPY 统计不对"
state: running
priority: high
size: S
estimate_h: 2
depends: []
claims: [crates/cobaltite-ir/src/searching.rs, apps/cobaltite-cli/src/coverage_java.rs, apps/cobaltite-cli/tests/coverage.rs, docs/execution/coverage.md, design/coverage.md]
branch: t1189-coverage
worktree: /home/demo/Workspaces/koopa-rs-t1189-coverage
progress: 70
batch: 302
updated: 2026-12-30 13:05
---

## Brief

studies/found-2026-12-30.md section 2, No. 3, with the assumption of G2 (section 4).

## Time

- 2026-12-30 13:05 → (open) T1189 author

## Log
- 2026-12-30 13:15 T1189 author: G2 proved by reading every match on `Condition` in ir, llvm, interp, java, cli: only `split`/`compared_keys` (searching.rs) looks at the parts without `Observed`. `Compared::of` (conditions.rs) works before `observed` is put around; Java lowers with `coverage: false` (cobaltite-java/src/lib.rs), so it never meets it.
- 13:15 JaCoCo, reproduced with target/debug/cobaltite of 12:41: false 1 for a copybook of two programs (statements, branch, procedure), false 1 for the paragraph of the first copy when only the second ran, false 0 for a copied STOP RUN without Java code. Programs in ~/.cobaltite/scratch-moved/T1189 (jac.sh).
- 13:20 code, tests, design/coverage.md with COV-001 to 009, docs en/zh/ja written; docs tests 11/11 on the development machine.
- Points: selfcheck/T1189-points.md is not there; a reviewer has to write it before gate.py takes the work.

## Notes for others

- Not this task: JaCoCo does not cover a line whose call ends by an exception, so `PERFORM P` where P does STOP RUN is told as not executed (`coverage jacoco` count 0, run 1). Program: ~/.cobaltite/scratch-moved/T1189/one/cc.cbl, `PERFORM ENDS`.
