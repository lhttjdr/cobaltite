---
id: T1351
title: "Micro Focus: ALTER of an outer activation is seen in the inner one of a recursive program"
short: "Micro Focus：递归程序中 ALTER 影响到内层调用，跳错段落"
state: blocked
wait_reason: "代码已提交；等机器跑测试（今天的机器额度用完）"
priority: high
size: L
estimate_h: 4
owner: internal-designer
worktree: koopa-rs-t1350
branch:
parent: T1047
depends: []
after: [T1350, T1333]
claims:
  - crates/cobaltite-ir/src/lower.rs
  - crates/cobaltite-java/src/recursion.rs
  - crates/cobaltite-interp/src/lib.rs
  - crates/cobaltite-llvm/src/emit.rs
  - crates/cobaltite-native/src/programs.rs
  - design/control-flow.md
  - design/cases/control-flow.tsv
  - apps/cobaltite-cli/tests/control_cases.rs
  - apps/cobaltite-cli/tests/control_cases.txt
progress: 80
batch: -
kind: code
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

Root 1 of studies/T1047.md (assumption A4): each activation begins with GO TO as written and the outer one keeps its change. Missing in run (`Loaded.altered`), LLVM (`@alt` globals, reset before every call and never restored) and Java.

- **Rows:** MUF-166, its half for programs; new rows in control-flow.tsv.
- **Pages:** lyz1742953030681 (VC 12.0 en)
- **Left out:** GO TO without ALTER: T1333 (doing, same places). The study checks what the page says of programs, not only of functions.
- Ground: main after delivery 308. Guide in three languages.

## Where it stands

- Committed on t1350: 62435e5818, 5ce6f4523a, 10b3577b9b. T1351 code, cases CTL-402..414 (control_cases + alter_cics.rs) and guide/evidence committed on t1350 after T1350 commit. Next: same tests/precheck/submit. Blocked: no pool machine.
- Uncommitted: none in the worktree; this ledger note only.

## Log

- 2027-01-01 12:53 runtime-engineer: code loop: ALTER per call: interp frames/map/leave/cics unwind/segment depth; compiled enter stack/alters table/method reset; Java saveFrame ALTER+segment; IBM ALTER refusal in RECURSIVE/method; cases CTL-402..414 (12 control + alter_cics test); guide/evidence en/zh/ja; docs tests 11/11 green locally; compile check of changed crates + cli tests green locally. Tests/precheck NOT run: pool has no machine. commits 62435e5818, 5ce6f4523a; blocked on the pool for loop 3 (needs a machine: tests and precheck in the pool).

- 2027-01-01 05:57 task-investigator: study in studies/T1350.md (both tasks). The page names programs too (lyz1742953030681, HRLHLHCPRO01U958). ALTER shared in run, compiled and Java, also in an independent segment. Not the root of T1350, and no common cause with T1333 (D5). Pages contradict for a program called again after it came back (D2). 4 h stays.

- 2027-01-01 06:00 pm: study: studies/T1350.md. D2 (a) a program called again after it came back keeps the change, as today; the contradiction of the pages goes to the evidence, searched on the web before it becomes a point; D4 (b) IBM: ALTER in a RECURSIVE program is refused, as its page does (LR 6.4 p. 345), with its test and the guide; D5 only the order for the shared files.

- 2027-01-01 07:11 feasibility-checker: study PASS, points 9 to 13 of studies/T1350.md "Feasibility" binding; selfcheck/T1351-points.md. IBM's page carries the refusal (LR 6.4 PDF p. 345, p. 131).

- 2027-01-01 08:35 internal-designer: design in t1350, 6a0bb4d6a3: design/control-flow.md "ALTER, for each call", rows CTL-402 to 414. New against the study: a method keeps its ALTER from one INVOKE to the next in run and compiled today, which the page forbids: CTL-404. Guide and evidence entry: selfcheck/T1351-guide.md.

## Time

- 2027-01-01 12:40 → 2027-01-01 12:53 runtime-engineer (14 min)

- 2027-01-01 05:58 → 2027-01-01 07:11 feasibility-checker (counted in T1350)

- 2027-01-01 04:51 → 2027-01-01 05:57 task-investigator (study, both tasks together: 21 min of work, stopped by the usage limit about 05:05 to 05:50)

- 2027-01-01 07:30 → 2027-01-01 08:35 internal-designer, loop 1 design (counted in T1350)

## Result

## Notes for others
- Needs a pool machine for loop 3: rows T1351 cases, three_ways subset, precheck.sh; no machine is running (12:49 JST, budget note says new machines after 00:00 JST). Branch t1350 has commits 62435e5818, 5ce6f4523a; worktree clean.
