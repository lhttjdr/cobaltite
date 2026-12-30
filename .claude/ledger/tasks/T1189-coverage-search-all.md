---
id: T1189
title: "Coverage: SEARCH ALL runs"
short: "覆盖率：SEARCH ALL 被误拒，重复 COPY 统计不对"
state: ready-to-merge
priority: high
size: S
estimate_h: 2
depends: []
claims: [crates/cobaltite-ir/src/searching.rs, apps/cobaltite-cli/tests/coverage.rs, docs/execution/coverage.md, design/coverage.md]
branch: t1189-search-all
commits: [4ae9d4cdb]
actual_min: 32
worktree: /home/demo/Workspaces/koopa-rs-t1189-search-all
progress: 100
batch: 302
updated: 2026-12-30 14:00
---

## Brief

studies/found-2026-12-30.md section 2, No. 3, with the assumption of G2 (section 4).

## Time

- 2026-12-30 13:05 → 13:28 T1189 author (23 min)

- 2026-12-30 13:29 → 13:38 T1189 author (9 min)

## Log
- 2026-12-30 13:15 T1189 author: G2 proved by reading every match on `Condition` in ir, llvm, interp, java, cli: only `split`/`compared_keys` (searching.rs) looks at the parts without `Observed`. `Compared::of` (conditions.rs) works before `observed` is put around; Java lowers with `coverage: false` (cobaltite-java/src/lib.rs), so it never meets it.
- 13:15 JaCoCo, reproduced with target/debug/cobaltite of 12:41: false 1 for a copybook of two programs (statements, branch, procedure), false 1 for the paragraph of the first copy when only the second ran, false 0 for a copied STOP RUN without Java code. Programs in ~/.cobaltite/scratch-moved/T1189 (jac.sh).
- 13:20 code, tests, design/coverage.md with COV-001 to 009, docs en/zh/ja written; docs tests 11/11 on the development machine.
- Points: selfcheck/T1189-points.md is not there; a reviewer has to write it before gate.py takes the work.

## Notes for others

- Not this task: JaCoCo does not cover a line whose call ends by an exception, so `PERFORM P` where P does STOP RUN is told as not executed (`coverage jacoco` count 0, run 1). Program: ~/.cobaltite/scratch-moved/T1189/one/cc.cbl, `PERFORM ENDS`.
- Not this task, older: coverage numbers the statements of WHEN before those of AT END of a SEARCH, the graph in the order of the text, so `statement:S//MAIN#3` is another statement in each (COV-010, state defect). Program: ~/.cobaltite/scratch-moved/T1189/ids/proj/s.cbl. Place: search_in_turn and search_sorted lower AT END last; coverage.rs numbers in the order of `Program::statements` (3 places).

## Result

- 2026-12-30 13:28 57125dcf5: SEARCH ALL runs with `run --coverage` and `compile --coverage`; `coverage jacoco` tells nothing false of a copybook copied twice. COV-001 to 009 ok, COV-010 defect. Needed tests all green, precheck ok (selfcheck/T1189-logs/tests.log, precheck.log).
- Hand-over: `gate.py proof T1189 code` lacks only selfcheck/T1189-points.md, which a reviewer writes. Then: gate.py submit T1189 design / code <who> "small: 57125dcf5".
- 2026-12-30 13:38 P1 to P5 answered in selfcheck/T1189-code.tsv; COV-011 to 015 added (13c237f9d); design submitted, code not taken by gate.py: the study (submitted by pm 13:04) has no pass yet. The ids of SEARCH: T1211. PERFORM in which the run ends: told in the guide, COV-014 (defect), only for a PERFORM right behind another one; a CALL there is told right.
- 2026-12-30 14:00 cut after review 1: 4ae9d4cdb on main 2db7fdb57 has SEARCH ALL alone, with a guide example (COV-024). The JaCoCo part stays in t1189-coverage for T1221; its proof is in selfcheck/T1221-from-T1189.tsv.
