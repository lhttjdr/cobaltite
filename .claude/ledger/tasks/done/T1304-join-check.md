---
id: T1304
title: Join check: a script for each merge, and typed calls of native functions
short: 尽早发现合并冲突：合并检查脚本与接口公告
state: merged
priority: high
size: S
estimate_h: 4
owner: -
worktree:
branch:
depends: []
claims: []
progress: 100
updated: 2026-12-31 21:00
batch: 307
---

## Brief

User 2026-12-31: problems of a delivery are found too late, in the full test. (1) tools/dev/join-check.sh <worktree>: the join check of the ledger README in one command on one machine, its list kept in one place, about 15 minutes. (2) An early warning: for each branch in work a trial merge with main in the background (git merge-tree, then cargo check of the result for branches which touch the same crates), a line per conflict or compile error to the PM. (3) Native functions called from generated LLVM: one table of name and argument types which emit.rs and cobaltite-native both use, so that a changed argument does not compile; T1134's CHAIN read a garbage index because cbl_move_to had got one more argument. (4) design/README.md and the skill task-work: a design names 'Interfaces changed'. Cases: the reds of B306.

## Log

- 2026-12-31 21:00 pushed with delivery 307 (main 29a360b0dc).

- 2026-12-31 18:49 pm: review round 2 passed but for one test, corrected in the tip of t1304-join-check; goes into delivery 307; its full test is started from ~/.cobaltite/ec2/t1304/pool-merge.sh, the installed one is the way back.
- 2026-12-31 18:06 A 7c03c1b16, B 1aa456af6, locks dc2bbcb9de, D 15:45 tree tried; precheck of 9cda3efc7 ok. Gate on the tree of pm-20261231-154522: 8 of its 12 reds in 239 s. Copies for C: ~/.cobaltite/ec2/t1304/ (not installed, never run by a whole pool-merge). Old rows: selfcheck/T1304-old-rows.txt (111).
- 2026-12-31 18:48 rules-reviewer: code RETURN, round 2, 9017c08ae and the copy of pool-merge.sh: the six points are answered, pool_merge_test.py green. One point left: join_check_test.py asks the real free space of TMPDIR (FREE_GB build 8), so 5 of its 13 tests are red on the devbox, whose /tmp has 7.7 GB in all; green with TMPDIR on /home. Set FREE_GB in the test. The copy itself may be used for delivery 307

## Time

## Result

## Notes for others
- 2026-12-31 16:12 pm: user: why did the full test find lists and texts which did not follow? Because no check was demanded before it. So first of all: (0) pool-merge.sh starts with a gate on ONE machine, about 5 minutes, and does not start the other machines when it is red: cargo check --workspace --tests, cobaltite-rules whole, cli help, json, unspecified, copy_left, docs tests, rows_and_programs of the case tables, precheck --no-tests. It is the script which demands it, not the memory of the PM. (5) precheck of a task: when a task makes a dialect run, adds an id, retires a name or adds a compiled example, the lists which count them (help::dialects_of_run, json::ids_in_the_docs, unspecified::old_names…, guide_*) belong to its tests: tests-for.py has to name them.
- 2026-12-31 16:14 pm: tests-for.tsv: help for the rule files, json and lint for cli/src/ids.rs, a line for ir/src/reach.rs. Still to do: precheck runs `tests-for.py --check` and is red when a source file has no line (nobody ran it: ids.rs had none, so T1142 and others never ran ids_in_the_docs).
- 2026-12-31 16:32 pm: tests-for.py run inside a worktree reads the old table of that branch: read main's table (git show main:tools/dev/tests-for.tsv) when it is newer.
- 2026-12-31 16:39 pm: (6) the commonest return of today: a row says `yes` for a way which no test drives (T1203, T1213, T1223, before them T1227). precheck only notes it ("look again"), with false alarms where a test calls through a helper. Make it exact enough to be red: the cases of a table say their ways themselves, so a `yes` whose program has no case line with that way, and no named test which calls it, fails.
- 2026-12-31 16:42 pm: (7) coverage_of_java_is_that_of_run (new in delivery 306) runs all programs once more under the same lock as three_ways, so the lane passed its 1800 s; the limit is 3000 s now. Give it a lane of its own on the machine which is ready first (release, 581 s), about 10 minutes less for each full test.
- 2026-12-31 16:44 pm: (8) a change of directive_cases.txt does not make tests-for.py or the precheck name the test directive_cases (T1254, MDN-074); see whether other tables have the same gap.
- 2026-12-31 16:57 pm: (9) a line `Changed-results: MF: ...` (e915fbdd8 and others) names a whole dialect, so the results step of precheck cannot catch an untold change of any program of it until the list is replaced; the list was last replaced at batch 301. precheck refuses a bare dialect of a new commit unless the dialect did not run before; the delivery replaces results.tsv each time and tools/dev/results-between.py (new) compares its full test with that of the delivery before.
- 2026-12-31 17:08 pm: (10) tests-for.tsv lists `-p cobaltite-cli --lib -- reading::`, which runs no test (the test is in main.rs: --bins); a command which runs 0 tests has to be an error. (11) a quick check which is cut off by a lost Spot machine goes on with the suites it has not done, on another machine.
