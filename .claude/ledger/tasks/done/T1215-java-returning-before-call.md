---
id: T1215
title: "Java, Micro Focus: CALL ... RETURNING an item without an address runs the called program first"
short: "Java：RETURNING 目标无地址时先跑了子程序才停"
state: merged
priority: high
size: S
estimate_h: 1
depends: []
owner: java-engineer
worktree: ../koopa-rs-t1215-returning
branch: t1215-returning
claims: []
progress: 100
actual_min: 117
batch: 302
updated: 2026-12-30 23:02
---

## Brief

Slice 3 of studies/T1125.md (H2), with its section Feasibility: only Micro Focus, only after the program called is found, so ON EXCEPTION still works. run and compiled stop before the CALL.

## Cases

design/cases/calls.tsv, CALLS-1445 to 1479 (branch t1215-returning).

| Point | Rows |
| --- | --- |
| P1 RETURNING, GIVING, element, part, never set, GLOBAL, too short, gone, varying length, pointer | 1445 to 1451, 1465, 1467; with storage 1455, 1464; files 1463 |
| P2 no such program; ON EXCEPTION with one; name in an item; pointer; recursive; parameter; argument first | 1454; 1446; 1452; 1453; 1459; 1460; 1466 |
| P3 no RETURNING in the header; IBM; GC | 1456; 1457; 1458 |
| P4 INVOKE | 1461, 1462, 1468 |
| P5 guide | docs/using/returning.md, tested by 1463 |

## Log

- 2026-12-30 13:50 trials of about 50 programs in three ways before the change (selfcheck/T1215-logs/before.log). Two findings against the study: INVOKE is wrong in the same way, and Java ends with status 0 where the called program stores nothing or ends with STOP RUN.
- 2026-12-30 14:00 rule: only where the header has RETURNING (one storage). Without it run and compiled run the program first too.
- 2026-12-30 14:10 controls in one build (controls.log); three_ways on call_cases.txt: 0 differ, the same two red tests as main.
- 2026-12-30 22:45 batch 302 full run (trial tree 6fa19ec44): reads `the_graph_has_what_the_lowered_programs_use` red with 10 differences; five IBM programs of t0048 hide the RETURNING item of the GOBACK (cause `returning` of known.tsv, graph has no USES there, T1187 RIF-074 keeps the line). Added them to the `returning` line of tests/flow/known.tsv (b13830636); no crates/cobaltite-graph or semantics touched.
- 2026-12-30 23:02 reads test on 6fa19ec44 with b13830636 cherry-picked: 1 passed, 1254 programs, 0 differences (scratch-moved/T1215/reads-fix.log). Precheck of b13830636 against ec2320727 on the pool: ok (91 s) — commit, text, check, clippy, rules, tests; 45 passed (scratch-moved/T1215/precheck-b13830636.log).

## Time

- 2026-12-30 13:40 → 14:30 java-engineer (50 min)
- 2026-12-30 14:37 → 15:20, 15:57 → 16:02 java-engineer (48 min)
- 2026-12-30 22:45 → 23:02 java-engineer (17 min)

## Result

Java looks at the item after RETURNING or GIVING after the arguments and before the program or method runs (`check_returned_is_there`), for CALL and INVOKE, where the header has RETURNING (Micro Focus). Commits on t1215-returning, last b13830636: the five t0048 programs whose IBM header has RETURNING are named in the `returning` line of tests/flow/known.tsv. Tests: selfcheck/T1215-logs/tests.log, precheck.log; the reads test on 6fa19ec44 with b13830636 cherry-picked: 1254 programs, 0 differences (scratch-moved/T1215/reads-fix.log); precheck of b13830636 against ec2320727: ok, 91 s (scratch-moved/T1215/precheck-b13830636.log).

## Notes for others

- On main, `COBALTITE_THREE_WAYS=call_cases.txt … --test three_ways` is red: calls-289, 774, 909 (not in not_yet.tsv), and no_other_program_of_the_tests_has_text_before_it for program_address.rs (control-three-ways-of-main.log).
- studies/T1125.md, H2: "INVOKE is right" and "never came to a normal end" are both wrong.
- Hand-over: gate.py took the design (small, with code and tests, 6de4000f6). It takes the code only once the design is passed; the text for that call: `submit T1215 code java-engineer "small: 6de4000f6 on t1215-returning (2 commits)"`. The proof is whole.
- 1329 tests ran on f92c9ee73; the precheck, with call_cases, compile and micro_focus, on 6de4000f6, which changes only the case CALLS-1446.

## Review 1

The missing dimension was "what the program called does with its own item: stores, names, never names". selfcheck/T1215-matrix.tsv has it now, with RENAMES and 24 kinds of items: 432 cells, no result differs; 114 are refused, and the same 114 on main.

1. RENAMES, item never named: runs again, CALL and INVOKE (CALLS-1469, 1471, 1472, 1477).
2. RENAMES of one number: its place is looked at (CALLS-1470).
3. For RETURNING one place, `find_shared` in sharing.rs: corrected (CALLS-1473, 1475, 1476). A second place, for USING only, is not: CALLS-1478.
4. design/calls.md tells the order; CALLS-1473, 1474.
5. selfcheck/T1215-code.tsv: both sentences corrected; the comment stands at the internal error.

For a task of its own (T1243), both on main too: CALLS-1478, a parameter which has OCCURS UNBOUNDED itself and is never named (`areas.rs:398`, javac refuses the class); CALLS-1479, an argument after USING beyond the storage at its address, for a parameter never named: Java runs the program.

## Not run yet (no machine): one command

Commit ec2320727. The precheck ran on it. The rows and the suites of cobaltite-java ran on 59c6cacb9, which differs in two cells of calls.tsv. Expected: 3 passed, 34 of 955 cases.

```
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1215-returning 'export COBALTITE_CASES=$(seq -s, -f "calls-%.0f" 1445 1462),$(seq -s, -f "calls-%.0f" 1464 1479); cargo test --locked --no-fail-fast -p cobaltite-cli --test call_cases -- --nocapture --exact call_cases table_and_cases a_program_called_does_nothing_without_an_address_for_returning_hrlhlhdpf602'
```
