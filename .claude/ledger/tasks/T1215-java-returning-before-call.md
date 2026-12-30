---
id: T1215
title: "Java, Micro Focus: CALL ... RETURNING an item without an address runs the called program first"
short: "Java：RETURNING 目标无地址时先跑了子程序才停"
state: review
priority: high
size: S
estimate_h: 1
depends: []
owner: java-engineer
worktree: ../koopa-rs-t1215-returning
branch: t1215-returning
claims: []
progress: 100
actual_min: 52
batch: 302
updated: 2026-12-30 14:30
---

## Brief

Slice 3 of studies/T1125.md (H2), with its section Feasibility: only Micro Focus, only after the program called is found, so ON EXCEPTION still works. run and compiled stop before the CALL.

## Cases

design/cases/calls.tsv, CALLS-1445 to 1468 (branch t1215-returning).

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

## Time

- 2026-12-30 13:40 → 14:30 java-engineer (50 min)

## Result

Java looks at the item after RETURNING or GIVING after the arguments and before the program or method runs (`check_returned_is_there`), for CALL and INVOKE, where the header has RETURNING (Micro Focus). Commits 2 on t1215-returning, last 6de4000f6. Tests: selfcheck/T1215-logs/tests.log, precheck.log.

## Notes for others

- On main, `COBALTITE_THREE_WAYS=call_cases.txt … --test three_ways` is red: calls-289, 774, 909 (not in not_yet.tsv), and no_other_program_of_the_tests_has_text_before_it for program_address.rs (control-three-ways-of-main.log).
- studies/T1125.md, H2: "INVOKE is right" and "never came to a normal end" are both wrong.
- Hand-over: gate.py took the design (small, with code and tests, 6de4000f6). It takes the code only once the design is passed; the text for that call: `submit T1215 code java-engineer "small: 6de4000f6 on t1215-returning (2 commits)"`. The proof is whole.
- 1329 tests ran on f92c9ee73; the precheck, with call_cases, compile and micro_focus, on 6de4000f6, which changes only the case CALLS-1446.
