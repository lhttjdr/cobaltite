---
id: T1115
title: Tests: run one case, or only the changed ones, of every case table and of three_ways
short: 测试只跑改动的 case
state: merged
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree:
branch:
depends: []
claims: []
progress: 100
batch: 295
---

## Brief

User, 2026-12-29: adding one case must not run all the others. Today only arithmetic_cases can take a selection (COBALTITE_CASES=NUM-024,NUM-199); the other tables run whole (100 to 450 cases, each in run, compiled and Java).
Wanted: 1. COBALTITE_CASES=<ids> in every table test, by one shared helper. 2. COBALTITE_CASES=changed: the cases whose text or row differs from the merge base (list given by the script on the devbox, as the pool has no git). 3. the same for three_ways: only the programs of tests which changed, and a file or test name. 4. A selection that matches nothing fails; a selected run says 'n of m cases' so that it is never taken for a whole run; the batch's full test refuses a selection. 5. tools/dev/pool-run.sh or a small script prints the test commands for a diff: which tables and tests a changed source file needs. 6. .claude/rules/testing.md and design/README.md say how.

## Log
- 2026-12-29 12:05 ec2-runner: no source changed (its role excludes that). In ~/.cobaltite/patches/batch295/t1115/: `harness.md` (each place and the helper for points 1 to 4), `prove.sh` (run list for the machine), `tests_for.py` (draft for point 5, not finished).
- 2026-12-29 12:10 runtime-engineer: points 1 and 4 for the tables written, commit b65e0a7e2 on t1115-case-selection (/home/demo/Workspaces/koopa-rs-t1115-case-selection), not compiled. Helper: apps/cobaltite-cli/tests/selection/mod.rs.
- 2026-12-29 12:26 runtime-engineer: flow_trace, format and graph_warnings take COBALTITE_CASES (188701518); t1115-tests-for merged into t1115-case-selection (b15616e2f); `tests-for.py --check` is clean. t1115-three-ways has no commit yet, so it is not joined.
- 2026-12-29 12:31 ec2-runner: checked on i-0d52693e7ee1cfb95. b65e0a7e2 (12 test binaries) and 188701518 (flow_trace, format, graph_warnings) compile without a warning; unit test, one case of each table, the row checks and the selections which have to fail: as wanted. One changed case in a built tree: 0.6 to 12 s on the machine; from the development machine 65 and 63 s, with `pool-run-known-head.patch` 22 and 19 s. Open: `PST-009` is unknown to procobol_statements (statements/mod.rs:44 takes the hyphen out); `PST001` passes programs_which_are_refused without running a program; `cargo test` waits for a build place also when nothing is to be built. Not run: three_ways, whole tables.
- 2026-12-29 12:33 runtime-engineer (three_ways): 57af903b9 in t1115-three-ways. COBALTITE_THREE_WAYS=<name>,…: `x.rs`, `x.cbl`, `x_cases.txt`; `x.rs::test`, with `*` for a beginning; `x.rs::test#hash`; `generated::…`; a row id (`NUM-024`, `IXF-011b`); any other text. Forms: design/three-ways.md.
- 2026-12-29 12:47 ec2-runner: f345ac28e checked on i-0cf62056fb373ce80: PST-009 and PST009 run, PST001 fails on programs_which_are_refused, COBALTITE_THREE_WAYS runs one program and refuses an unknown name, an empty one and a full run. One changed case from the development machine: 8 s (three_ways 15 s). Patch for pool-run.sh (no wait for a build place when nothing is to be built, `any` as machine, exit code 75 when it goes away) and the ec2 skill: ~/.cobaltite/patches/batch295/t1115/pool-run-any-and-places.patch.

## Time
- 2026-12-29 12:07 → 2026-12-29 12:10 runtime-engineer (case tables)
- 2026-12-29 12:02 → 12:05 ec2-runner, 3 min (preparation only)
- 2026-12-29 12:11 → 12:31 ec2-runner, 20 min (checks on the machine)
- 2026-12-29 12:31 → 12:47 ec2-runner (pool-run.sh, second check)
- 2026-12-29 12:38 runtime-engineer: ids with or without hyphen, procobol_statements selects after its filter, three_ways joined, batch 294 merged: f345ac28e on t1115-case-selection. On i-0b8a0116242c19232: PST-009 passes, PST001 of a row that does not run fails ("there is no case PST001"), one case of compile, flow_trace, format, graph_warnings and table_cases, three_ways with two names 14 passed, design_cases 4 passed. precheck stopped by order of the PM after commit, text, check, clippy and rules, all ok. Not run: a selection on file_cases (the id I gave is of T0921).

## Result

## Notes for others
