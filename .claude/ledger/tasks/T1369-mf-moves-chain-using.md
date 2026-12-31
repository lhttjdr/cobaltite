---
id: T1369
title: Micro Focus: CHAIN USING moves with the rules of MOVE
short: MF：CHAIN USING 按 MOVE 规则
state: ready-to-merge
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1369
branch: t1369
depends: []
claims: []
progress: 100
batch: 310
sprint: 2027-01-01
---

## Brief

Slice 3 of studies/T1272.md.

## Log

- 2027-01-01 01:47 pm: checked: its test run in the pool goes on since 01:19

- 2026-12-31 22:25 feasibility-checker: feasibility: PASS; one free function in the ir crate, taken out of move_to (no call of move_to possible); more wrong data (sign lost, COMP-3), and CHAIN "T" USING Q P gives def/def in run only; estimate 5 h; "Checked" in studies/T1305.md
- 2026-12-31 23:19 internal-designer: design 86401539dd in t1369 (design/calls.md "The values of CHAIN USING", design/move-arithmetic.md), rows CALLS-2010 to 2042; 572 pairs of kinds as CHAIN and as MOVE; found beside the study: the table of kinds (PIC A), the length of OCCURS DEPENDING ON, a called program which chains back is wrong in compiled too
- 2026-12-31 23:34 internal-designer: design again, f68173cae3: each stop held against the table of HRLHLHPDFA02 (NotInMove goes on), level 66 a group for MOVE too but not GnuCOBOL (cobc 3.2 measured), remedies with sign, decimals, group; new rows CALLS-2043 to 2045, NUM-786 to 789
- 2026-12-31 23:39 internal-designer: 61b93b0ec8: remedy by type (CALLS-2024), also X(8) COMP-X over 9(20) (CALLS-2025); each type with its largest and smallest value in run and compiled; P18 to P20 answered
- 2027-01-01 00:14 runtime-engineer: batch308 merged (e3a0f9e6bc); code, 151 case programs, guide in en, zh, ja written, first run green but for faults of my test programs; waiting for a place in the pool. For T1272: moved.rs has `is_comp_5(item, kind)` and `packed_number(n)`, `check_moved` keeps its name
- 2027-01-01 00:34 runtime-engineer: 15a69725aa: code and tests; precheck red in three points: moved.rs without a line in tests-for.tsv, the test of move.md, GnuCOBOL's level 66 asked as a dialect and not a rule. results: 11 changed, all told before this branch, none by it
- 2027-01-01 00:56 runtime-engineer: for T1272: 15a69725aa has moved.rs with `is_comp_5(item, kind)`, `packed_number(n)`, `cut_number(sends_group, to, cuts)`, and `check_moved`, which calls `stops`; signatures final. New rule `run.renames-moves` ("group", GC "alphanumeric") in place of the question
- 2027-01-01 00:56 runtime-engineer: changed in the design (to be looked at in the code review): CALLS-2015 shows -012, not 012-, as DISPLAY of COMP-3 has the sign in front; two object references are `Moves`; edited to COMP-2 with DE-EDIT"1" and a point in the picture is UDI033; cases in files of their own
- 2027-01-01 02:26 runtime-engineer: return 1 corrected, 982450c98d: `run.renames-moves` is asked only where it decides (`needs_renames`), guide and test; precheck ok against a053e64fe6
- 2027-01-01 03:16 runtime-engineer: return 2 corrected, 6543d74a8: every caller of is_plain_group listed (selfcheck, lines round 2; design/calls.md, table), each asks the rule; INTO and Java's GIVING had been missed too. NUM-790 to 796, CALLS-2046 to 2048. precheck: all steps ok but tests, where the tool gave the ids of call_cases.txt to ten functions with tables of their own (as in T1135); the whole of call_cases without a selection behind it in the log: 18/18
- 2027-01-01 03:27 runtime-engineer: return 3 (words): 57e68d966: INTO and FROM named in move.md and other-results.md, WRITE FROM in NUM-796; precheck ok; unit suites of tests-for.py under way at this commit
- 2027-01-01 03:50 runtime-engineer: unit: suites of tests-for.py at 57e68d966: 3266 passed, 0 failed; the whole of three_ways left to the batch, its call_cases tables run

## Time

- 2026-12-31 23:39 → 2027-01-01 00:35 runtime-engineer (then the usage limit)
- 2027-01-01 00:51 → 2027-01-01 01:59 runtime-engineer (T1369 and T1305 together; about half of it waiting for the pool)
- 2026-12-31 22:27 → 2026-12-31 23:19 internal-designer (T1369 and T1305 together)
- 2026-12-31 23:27 → 2026-12-31 23:34 internal-designer (both, after the return)
- 2027-01-01 02:03 → 2027-01-01 02:26 runtime-engineer (return 1 and the unit logs of T1305)
- after return 2 → 2027-01-01 03:16 runtime-engineer (start not noted; about half of it waiting for tests)
- 2027-01-01 03:23 → 2027-01-01 03:50 runtime-engineer (return 3, unit; mostly waiting for the suites)

## Result

- Commits in t1369 on batch308 (6433c349e0): 15a69725aa (code, cases, guide), 1e3882fac3 (rule `run.renames-moves`), 982450c98d (asked only where it decides), 6543d74a8 (a level 66 of a group everywhere a group counts), 57e68d966 (words, NUM-796).
- `of_items` of moved.rs is asked by MOVE and CHAIN USING; `stops`, `cut_number`, `packed_number`, `is_comp_5`, `all_digits` beside it, without a word of CHAIN. `chains::values` has every refusal for run and compiled.
- 133 cases of CHAIN values, 18 of level 66 (MF, IBM, ISO 1985, RM, Hitachi, four of GnuCOBOL).
- Affected: docs/using/calls.md "Programs whose CHAIN USING stops or gives another value" (12 stops, 7 changed values, each with its remedy as a case), docs/using/move.md "A level 66 of several items or of a group" and "Where else a level 66 of a group counts as the group", other-results.md; en, zh, ja. A rule file of a user which extends none of ours needs `run.renames-moves` for a program which moves such a level 66 (move.md).
- T1391, not corrected here (on main too): a parameter which is a number and which a longer record redefines (`01 P PIC 9(3). 01 Q REDEFINES P PIC X(10).`) gets its digits over the whole longer record: CHAIN USING 123 shows 000. The slot has the size of `chain_parameter_size`; the move has to go to the size of the item.

## Notes for others
- 2026-12-31 22:08 pm: Also slice 1 of studies/T1305.md (its study holds for this task): CHAIN USING bypasses MOVE (interp/lib.rs:1354-1400, llvm/emit.rs:4062); COMP-1/COMP-2 to PIC X and COMP-2 to a group panic, COMP-5 to a group shows a wrong value. Does not wait for T1368: use the same function as T1272.
- 2026-12-31 22:26 pm: refusals stay at the statement; the defect of a chained program's own CHAIN USING (run) belongs here; 5 h.
- 2026-12-31 23:23 pm: decisions on return 1: allowed by the page and only not done in MOVE keeps running; UAR021, UDI033 by the user's policy (refused, acceptable); level 66 THRU is a group for MOVE and CHAIN, corrected here.
- 2026-12-31 23:36 pm: cause of return 2: a remedy for a row of four types was run with one of them.
