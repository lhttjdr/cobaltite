---
id: T1391
title: "Micro Focus: CHAIN USING into a numeric parameter that a longer record redefines writes the value over the whole longer record"
short: "Micro Focus：CHAIN USING 的数值参数被更长的记录重定义时，得到 000"
state: merge-queue
owner: runtime-engineer
worktree: koopa-rs-t1391
branch: t1391
priority: high
size: S
estimate_h: 2
batch: 311
depends: [T1369]
claims: [crates/cobaltite-interp/, crates/cobaltite-native/]
sprint: 2027-01-01
---

## Brief

- `01 P PIC 9(3). 01 Q REDEFINES P PIC X(10).` shows 000 after CHAIN USING 123 (run and compiled; on main too, found by T1369). Expected 123.
- Ask the same for every other place which writes a parameter by the length of the storage instead of the item (first program of a run, CALL, entry points). Row beside CALLS-2015.

## Log

- 2027-01-01 04:05 runtime-engineer: design 7ab7d69887 in t1391 (design/calls.md "A parameter which a longer record redefines"), rows CALLS-2049 to 2058, matrix, self-check, programs in selfcheck/T1391-logs. More than the brief: 7 of 19 kinds of parameter wrong, 5 end in an internal error; CHAIN is the only place which writes by the storage. The bytes behind the item: HRLHLHDPF602 "unpredictable", so the rule which CALL and the first program have, no new point
- 2027-01-01 04:05 runtime-engineer: `gate.py submit T1391 design` is refused: selfcheck/T1391-points.md is missing, which a reviewer writes
- 2027-01-01 04:15 runtime-engineer: design again, cf2238c69f: P1 to P7 answered. The storage is as long as what was passed where the MOVE copies characters (PM's decision on P2), as long as the parameter where it makes another value; rows CALLS-2059 to 2064; remedy for numbers MOVE P TO N, tried
- 2027-01-01 04:50 runtime-engineer: code c66976a03b on cf2238c69f, P1 to P10 answered in selfcheck/T1391-code.tsv. Precheck ok (661 s), tests.log ok. Progress 90%
- 2027-01-01 05:58 runtime-engineer: unit at c66976a03b: suites of tests-for.py against cf2238c69f and micro_focus_chain, 1102 passed, 0 failed, 6 ignored (43 binaries); CALLS-2061-again in both orders, run and compiled (--optimize 0 and 2), in unit.log and again.log. Progress 95%
- 2027-01-01 06:03 runtime-engineer: return of unit answered, ec46780937: tests only. again-longer shows Q(1:8) ABCDEFGH before the whole Q, again-shorter stops at Q(1:6); row CALLS-2061 says both. calls-2061 7 cases and design_cases 5/5 ok (suites.log)

## Time

- 2027-01-01 03:50 → 2027-01-01 04:05 runtime-engineer (design)
- 2027-01-01 04:07 → 2027-01-01 04:15 runtime-engineer (design, points P1 to P7)
- 2027-01-01 04:17 → 2027-01-01 04:50 runtime-engineer (code)
- 2027-01-01 04:54 → 2027-01-01 05:07 runtime-engineer (unit)
- 2027-01-01 05:53 → 2027-01-01 05:58 runtime-engineer (unit)
- 2027-01-01 06:02 → 2027-01-01 06:03 runtime-engineer (unit, return 1)

## Result

- CHAIN USING gives a parameter storage of the size of the item, or of what was passed (up to the longest record over it) where the MOVE copies characters. Run and compiled alike; Java refuses CHAIN as before. Only programs with such a redefinition get code for it.
- Affected: a chained program which uses the longer record beyond what was passed now stops with "Q goes up to byte N, but the program was called with something of M bytes" (HRLHLHDPF602, HRLHLHPDF806); before, it got wrong values or an internal error. Remedy: `MOVE P TO N` for numbers, the longer record in the header for characters. docs/using/calls.md, "A longer record which redefines the parameter"; docs/using/other-results.md.
- Tests: precheck of c66976a03b ok (rules 46, cli 90, interp 2, ir 28, llvm 2). Unit: suites of tests-for.py 1102 passed, 0 failed. Not run: golden full, NIST, the whole of three_ways.

## Notes for others
