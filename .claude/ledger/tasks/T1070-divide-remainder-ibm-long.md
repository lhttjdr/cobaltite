---
id: T1070
title: IBM: DIVIDE with REMAINDER where the quotient has more than 30 digits - run cuts, Java does not
short: IBM：超长商的 REMAINDER
state: ready-to-merge
priority: medium
size: S
estimate_h: 1.5
actual_min: 37
commits: [c85bab757, fae227a38, 1ec8cc133]
owner: java-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1070-t1089
branch: t1070-t1089
depends: [T0942]
claims: [crates/cobaltite-java]
progress: 100
batch: 302
---

## Brief

Found by reading in T0942 (Notes for others). Settle by the IBM page on intermediate results, make run, compiled and Java equal. Also there: REWRITE of a relative file opened I-O with a record shorter than the shortest one gives 44 in all ways, cobc 3.2 gives 00: for the GC dialects correct it by the measurement.

## Log
- 2026-12-30 13:10 task-investigator: study: true in main, only Java is wrong. 1.5 h, points written. The REWRITE of GC is 00 only for OCCURS DEPENDING ON out of its range: a line for found.md. studies/T1070.md.

- 2026-12-30 14:00 HAND-OVER c85bab757 in t1070-t1089, base f31079017. precheck of 864cc53db: all steps ok but the_table_has_the_cases (words of three rows); corrected, and the order of the rows after it; that and the changed tests are green on 632f64092 (122 passed), which differs from 864cc53db only in design/cases/move-arithmetic.tsv and the title of NUM-716. Golden full 0 differ (510, 459 files), semantics and interp green, results: 0 of 48093 programs changed. three_ways::no_other_program_of_the_tests_has_text_before_it is red in main too (T1177).
- 2026-12-30 14:29 HAND-OVER after return 1, fae227a38 in t1070-t1089. 1 (P11): guide en, zh, ja with old and new, tested program TINY. 2 (P12): own row NUM-725 with the page's value, wrong in each way (T1234), limit in design/move-arithmetic.md. precheck of 71003ab04 against 632f64092: ok, 0 of 48093 results changed.
- 2026-12-30 22:47 java-engineer: full run of batch 302 red in unit_test::every_jvm_is_started_without_a_performance_file because gc_tabs.rs started javac and java without -XX:-UsePerfData; fixed in 1ec8cc133. On the pool: unit_test test green (1 passed), gc_tabs 9 passed. (into_moves.rs:252 of T0948 is also listed by that test in the trial tree; not in this branch.)

## Time
- 2026-12-30 13:11 → 2026-12-30 14:00 java-engineer (25 min, half of a session shared with the other of T1070 and T1089)
- 2026-12-30 14:10 → 2026-12-30 14:29 java-engineer (10 min, half of a shared session, return 1)
- 2026-12-30 22:44 → 2026-12-30 22:47 java-engineer (2 min, half of a session shared with T1089)

## Result
Java cuts quotient, product and difference of DIVIDE with REMAINDER as limited_division does (IBM), only where the numbers can reach 30 digits; warning as run. Rows NUM-710 to 719, a test of the generated text, guide (en, zh, ja) with a tested example. The limit of dmax is written in design/move-arithmetic.md. In NUM-712 the value of the remainder changes too (0 before, .999994 now, as run).

## Notes for others
