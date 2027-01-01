---
id: T1386
title: Tool: precheck and tests-for give the changed case ids to every table; a table without one of them ends red
short: 工具：precheck 把用例编号发给没有它们的表，误报红
state: ready-to-merge
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t1386
branch: t1386
depends: []
claims: [tools/dev/precheck.sh, tools/dev/tests-for.py, apps/cobaltite-cli/tests/selection/mod.rs]
progress: 100
commits: [5d6985896b, 8e376a2594]
actual_min: 28
batch: -
sprint: 2027-01-01
---

## Brief

Met by T1150 and T1135 (2026-12-31, 2027-01-01). tests-for.py:627, apps/cobaltite-cli/tests/selection/mod.rs:49. Wanted: each table gets only ids it has; an id which no table has stays an error.

## Log

- 2027-01-01 02:03 pm: code review returned (a6d9…): of_its_files and not_run pass changed cases silently; no gate for a tool task, verdicts stand here

- 2027-01-01 01:43 runtime-engineer: cause: a shared helper (`all_ways` reads call_cases.txt too) and a row which names several tests give one list to all; and a cell `compile.rs::…[x.cbl]` gave the id of the row, not x. Plan: the table decides at run time; precheck asks that each id ran somewhere.
- 2027-01-01 01:59 runtime-engineer: 5d6985896b committed; precheck against e7adb9f6de in selfcheck/T1386-logs/precheck.log. Trial with a real change of call_cases.txt, address_cases.txt and rows CALLS-1160/1194 green (trial-two-tables.log; the commit was dropped).
- 2027-01-01 02:15 runtime-engineer: return answered, 8e376a2594; precheck ok against 5d6985896b (precheck-2.log); trial with rows CHK-046, SHS-146, RKL-001 (trial-rows.log; commit dropped). Over all rows: 517 dropped before, 290 now, all named.

## Time

- 2027-01-01 01:43 → 2027-01-01 01:59 runtime-engineer (16 min)
- 2027-01-01 02:03 → 2027-01-01 02:15 runtime-engineer (12 min)

## Result

- selection/mod.rs: a table runs the ids which it has and names the others (`not in this table: …`, or `0 of m cases …, this table has none of: …`); an id which no table has (programs of `*_cases.txt`, tests/compile, tests/flow/programs, rows of design/cases) is an error.
- precheck.sh / precheck.py `selected`: red for an id which none of the tables ran that it was given to; tables without any are shown in the block.
- tests-for.py: `compile.rs::…[x.cbl]` gives `x`, not the id of the row, which compile never had.
- format.rs: no failure when none of the ids is a program (its folder was removed without being made).
- Changed outside the claims: precheck.py, precheck_test.py, tests_for_test.py, format.rs, design/README.md.
- precheck.py `asked_of`: parts (CHK-046a) belong to the id, as `is_of` in selection/mod.rs; ids without a program, and ids whose tests said no number of cases, stand under "look at again" (not red: 1334 rows have only tests which run whole and say none).
- Affected: none, only tests and tools.

## Notes for others
