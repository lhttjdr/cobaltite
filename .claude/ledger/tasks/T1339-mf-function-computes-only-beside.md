---
id: T1339
title: "MF user functions: a function which only computes, beside operands, receivers and other functions"
short: "MF 自定义函数：纯计算函数可与同一数据项或另一函数同句使用"
state: merge-queue
updated: 2027-01-01 06:10
priority: high
size: M
estimate_h: 4.5
owner: runtime-engineer
worktree: koopa-rs-t1339
branch: t1339
parent: T1144
depends: [T1144]
after: []
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
  - crates/cobaltite-ir/src/activations.rs
  - crates/cobaltite-ir/src/conditions.rs
  - crates/cobaltite-ir/src/reach.rs
  - crates/cobaltite-ir/src/statements.rs
  - apps/cobaltite-cli/tests/user_function_cases.rs
  - design/mf-user-functions.md
  - design/cases/mf-user-functions.tsv
  - docs/using/functions.md
  - docs/zh/using/functions.md
  - docs/ja/using/functions.md
  - docs/using/other-results.md
  - docs/zh/using/other-results.md
  - docs/ja/using/other-results.md
progress: 100
batch: 311
kind: code
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

Named limit of T1144 (MUF-277, 278, 279). `COMPUTE Z = X + ADDUP (X Y)`, `ADD ADDUP (X Y) TO X`, `MOVE F (I) TO T (I)` and `F (1) + F (2)` are refused although a function with `computes_only` changes nothing but its result, so that no order can be seen. T1144 built `computes_only` and prepare/emit for several activations; ask it in `check_beside`, `check_receiver_beside` and `one_in_each_unit`.

- **Rows:** New rows (range in row-ids.md); MUF-277, 278, 279 lose the form. The rows of points (081, 229, 231) stay as they are.
- **Pages:** vka1742953022502, ifj1742953045882 (VC 12.0 en)
- **Left out:** Functions which store into WORKING-STORAGE, show a line or CALL (T1346, T1361, T1363, T1364). One function in the argument of another: T1348. To prove first: an operand in LINKAGE, and an error inside the function (known limit of T1144). Remove the second half of the line in found.md when merged.
- Ground: main with T1144 (delivery 308). Run, compiled, check, guide in three languages; Java refuses a source with a function until T1294.

## Log

- 2027-01-01 03:16 pm: code given out (the new board is usable, 8771); T1394 (forms with STICKY-LINKAGE"2" which run silently) is part of this task

- 2026-12-31 23:02 Model of the three rules (`rule.py`), each statement run in every order: 240000 programs, no accepted one differs; with one condition left out it finds some, for each of the six.
- 2026-12-31 23:11 Found beside the study: with STICKY-LINKAGE"2" the link itself is storage. `PUREF (X) + PUREF (Y K2)` depends on the order though both only compute, and so do links read or written by a function inside a function, or by a program which is called. Rule 3 of the design. Runs today without a word: `K + VIAB (X)` 106 (other order 105), `K + CALLER (X)` 7 (6).
- 2026-12-31 23:19 internal-designer: design committed (22b226fc14); base t1144-sticky (6c8240be46), which is batch308 and the STICKY rule. Programs, generator, scripts: `~/.cobaltite/scratch-moved/T1339/`; logs `selfcheck/T1339-logs/`.
- 2027-01-01 00:13 internal-designer: design handed over, 16e51dd149 on t1339. Tried: 140 programs, run and compiled, on the base (today.log) and on the checker's tree with the gates open (open.log): both ways the same in all, 0 of the rows wrong (rule-against-rows.log); one program (MUF-448-10) only in the form which the check of the study ran. Docs tests 11/11.
- 2027-01-01 00:13 For the code: the list is in the page, "What changes in the code", 1 to 11, and "Tests". `statements.rs` is needed too (EVALUATE, item 10), the study said no.
- 2027-01-01 00:34 internal-designer: second design 11475a0013 after the return (P14 to P18) and the PM decision: rule 3 turned round, no owners. Added to the decision, as the model needs it: two references which write one link stay refused if a reference of the source reads it. Base tried anew: 18 forms which stop, 13 ways out, 14 which stay (today3.log).
- 2027-01-01 01:06 internal-designer: third design eccc42a9f8 after return 2 (P19 to P21): "reads a link" is the default, proven not to by all arguments given and no `can_call`. The item rule is in the commit. Base tried anew (today4.log, 19 programs, run and compiled).

- 2027-01-01 04:00 runtime-engineer: batch308 joined (fbe7f75b5e). Code of the design's list 1 to 11 written; every program of the design's trials run and compiled alike (T1339-logs/trial.log). Waiting for the pool with the final tests and one build with 18 controls.
- 2027-01-01 04:00 runtime-engineer: one error in the design's rows: `MOVE PUREF (X) TO J`, `IF J = 1 OR CALLER (Y)` was called a way out, tried on the base only; by rule 3 J is an item beside a function which calls. Corrected in the page and row 454: both results are moved. The rule is unchanged. For the reviewer.
- 2027-01-01 04:57 runtime-engineer: code handed over, 897ee3514 on t1339; precheck ok against e7adb9f6de (batch308 has two commits of speed more since).
- 2027-01-01 06:10 runtime-engineer: unit: batch308 at b6f2691c66 joined, 1064de4777 on t1339, no conflict. Tests of the area green: selfcheck/T1339-logs/suites.log (first part, the machine was taken away in the command behind it) and unit.log (the rest, on another machine).
- 2027-01-01 06:18 runtime-engineer: return of unit answered, 3c7149d9fc, tests and rows only: the modifier behind the function (454), results which show that the statement stored (447, 449, 453, 454).

## Time

- 2027-01-01 03:17 → 04:57 runtime-engineer (code; 100 min, a large part of them waiting for a place in the pool)
- 2027-01-01 05:02 → 06:10 runtime-engineer (unit; with a pause by the usage limit until 05:50)
- 2026-12-31 22:49 → 00:13 (next day) internal-designer (84 min, about 45 of them waiting for the pool)
- 2027-01-01 00:18 → 00:34 internal-designer (after the return)
- 2027-01-01 01:03 → 01:06 internal-designer (after return 2, a pause by the usage limit in it)

## Result

Design (sub-task design) at 16e51dd149: design/mf-user-functions.md, "Functions beside operands and each other (slice 2a)"; rows MUF-446 to 455, 656, 657, and 277 to 279, 246 changed.

Code (sub-task code) at 897ee3514 on t1339, batch308 (e7adb9f6de) joined. The design's list 1 to 11, no operation of a run changed (semantics and lowering only). Rows 446 to 455, 656, 657 with tests `beside_each_other`, `beside_a_link`, `graph_and_lint`; 277 to 279 keep every refusal with a function which changes its parameter; 344, 358, 431, 432 as the design says.

Affected: programs with STICKY-LINKAGE"2" whose reference leaves an argument out (itself or inside) or whose function calls a program, beside another function, or beside an item if the function does more than compute: ran, now refused before the run, or stopped in EVALUATE. docs/using/other-results.md, "A function which leaves an argument out", and functions.md (en, zh, ja): give the argument, or MOVE the result. Without the directive nothing stops; forms with functions which only compute, refused before, run.

Changed against the design, for its reviewer: `IF PUREF (X) = 1 OR CALLER (Y)` needs both results moved; the one MOVE of the design was tried on the base only and contradicts rule 3. Page and row 454 corrected, the rule is as it was.

Found, not part of this task: a section used as a function beside a function of the user, `SEC (VALUE 4) + ONE (X)` with a section which sets X, gives 108, by the other order 21, without a word; so on batch308 too (T1339-logs/base-p22.log, sec-0, sec-1).

## Notes for others

- T1338: rule 1 is one condition in `is_reached`; `kept_links` goes, so T1338 has nothing to add for links. T1341: a function which can go beyond its returning item loses `computes_only`. T1352: `computes_only` of a function which refers to itself, a set of seen functions in `links`, results and copies of each activation. T1348: the loop of `emit_leaf` and rule 2. All in the page, "Who relies on this".
- The front matter has `after: [T1338]`, but the PM decided the other order.
- 2027-01-01 00:14 pm: (a) the seven forms with STICKY-LINKAGE"2" stay for this task; delivery 308 names them in the guide as not told yet. (b) T1339 before T1338. Estimate 4.5 h with rule 3.
- 2027-01-01 00:17 pm: return 1: rule 3 turned round: a reference that reads a link (STICKY-LINKAGE"2", argument left out, transitive) stands alone in its unit; owners are not asked.
- 2027-01-01 01:03 pm: cause of return 2: a list of what counts as reading a link; default turned round: reads a link unless proven not (all arguments given, no CALL, INVOKE, CHAIN inside).
- 2027-01-01 01:07 pm: design passed (eccc42a9f8); code follows when an agent is free (P22, P23 for the coder).
