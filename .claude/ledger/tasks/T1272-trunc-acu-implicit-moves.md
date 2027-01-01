---
id: T1272
title: "TRUNC"ACU" and HOST-NUMMOVE do not reach the implicit moves of INITIALIZE REPLACING, UNSTRING INTO, PERFORM VARYING FROM, ACCEPT FROM DATE"
short: "Micro Focus：TRUNC"ACU"、HOST-NUMMOVE 对隐式传送不生效"
state: blocked
wait_reason: "等空出人手：单元评审（T1272、T1317）或补测试行（T1262）"
priority: high
size: M
estimate_h: 3.5
depends: [T1254]
worktree: koopa-rs-t1272
claims: []
progress: 45
updated: 2027-01-01 11:31
kind: code
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

found.md, 2026-12-30 T1254: 234567 for 034567. Use the one function which T1254 makes for MOVE, INTO and FROM; look for every other place which stores without it. Wrong result, rare directives. Batch 305.

## Time
- 2027-01-01 06:53 → 2027-01-01 09:03 runtime-engineer (code; about half was waiting for the pool)
- 2026-12-31 21:18 → 2026-12-31 22:06 task-investigator (48 min)
- 2026-12-31 23:05 → 2027-01-01 00:07 internal-designer (T1272 and T1282 together; about 40 min were waiting for the pool)
- 2027-01-01 00:15 → 2027-01-01 00:28 internal-designer (return, both designs)

## Log

- 2027-01-01 02:31 pm: paused since the usage limit of 00:35; code half done and uncommitted in koopa-rs-t1272, keep; needs moved.rs of T1369 (in correction) and gives way to T1297
- 2026-12-31 22:06 task-investigator: study written: 8 statements, 7.5 h in 3 slices; PERFORM VARYING is a decision; trials with main of 21:52 (30 min were waiting for that build). studies/T1272.md
- 2026-12-31 22:08 pm: cut: T1272 is slice 1 (INITIALIZE, SOURCE, screen FROM, ACCEPT, 3.5 h), slice 2 T1368, slice 3 T1369. PERFORM VARYING FROM stays as is, told in the guide after a web search. SOURCE and screens stop as MOVE does under HOST-NUMMOVE; the guide names who is affected.
- 2026-12-31 23:03 feasibility-checker: slice 1 passes: A1, A2, A6, A7 proved by a trial in three ways; a literal after BY is cut in `initial`, not by moves; only alphanumeric receivers stop anew, no test of the repo does. studies/T1272.md "Checked"
- 2026-12-31 23:04 pm: study passed for slice 1; the literal after BY is cut in `initial`; first find out why 11 IBM programs with COPY went from refused to stopped (P13).
- 2027-01-01 00:07 internal-designer: design in branch t1272 (e8995bf03d, d4be2e38fe): move-arithmetic.md "Moves which another statement makes"; rows MDR-700 to 725, SCR-300 to 306; all tried three ways with a throwaway patch. New: the guard is asked once for a run of moves, as Java cannot compile 3000 of them; the 11 IBM programs are 0 changed on main and end before lowering (P13).
- 2027-01-01 00:28 internal-designer: return answered (81e9f26926): the guard once for each sender, both programs of the reviewer compile, MDR-726 to 728; page of the cut corrected
- 2027-01-01 09:03 runtime-engineer: code d28003bc26 and 7e5035f252 on the join with delivery 310 (299d04eff2); 45 programs of MDR-700 to 730, 10 of the screen; controls for 25 rules; found while coding: Java needs one packed number for each sender (MDR-729), in the design for the review. No program of the repository which both trees have gives another result with run. Progress 85%

- 2027-01-01 13:19 test-reviewer: unit returned (back to code, fault test/evidence): rows, controls (25 rules red, 26 with VARYING), screen and guide tests green; missing at 7e5035f252: the tests-for.py suites (cobaltite-java --test reports/programs/micro_focus/gnucobol, cobaltite-interp micro_focus*/reports/screens*, cli strings_cases/string_subscripts/evaluate_when/table_cases/control_cases, semantics prototypes, rules unspecified_files/files, arithmetic_cases/call_cases) and results_of_run; the 64616-programs claim cites precheck.log with no results step (only precheck-first.log at d28003bc26, 64736 programs, 3367 all as told). Condition: those runs when pool machines return.

## Result

- INITIALIZE REPLACING, SOURCE, FROM and USING of the screen and ACCEPT FROM DATE, DAY, DAY-OF-WEEK, TIME store by the rules of MOVE: HOST-NUMMOVE asks, TRUNC"ACU" cuts; run, compiled, Java.
- Affected: docs/using/other-results.md, "Numbers which another statement moves": who, old, new, what to do, with tested examples.
- 2027-01-01 13:24 unit review returned (tests/evidence; code right): runs named by tests-for.py were never done: cobaltite-java --test reports programs micro_focus gnucobol; cobaltite-interp --test micro_focus_prototypes micro_focus_conventions micro_focus_bits micro_focus reports screens screens_gnucobol unspecified_screens micro_focus_probes; cobaltite-cli --test strings_cases string_subscripts evaluate_when table_cases control_cases; cobaltite-semantics --test prototypes; cobaltite-rules --test unspecified_files files; arithmetic_cases and call_cases guide tests. And the 64616-unchanged claim: precheck.log has no results step; results_of_run at 7e5035f252 not run (the only results log at d28003bc26 says 64736 programs, 3367 changed as told before, 1 vary). When machines return: run these, store logs, resubmit unit.
