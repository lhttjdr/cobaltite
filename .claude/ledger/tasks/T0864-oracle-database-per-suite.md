---
id: T0864
title: Oracle tests - a database (PDB) per test suite, then one shared Oracle service
short: Oracle 每套件独立库
state: ready-to-merge
worktree: ../koopa-rs-t0864-oracle-per-suite
branch: t0864-oracle-per-suite
priority: high
owner: procobol-engineer
size: M
estimate_h: 1.5
actual_min: 169
progress: 90
started: 2026-12-29 00:12
updated: 2026-12-29 04:27
depends: [T0842]
claims: [tools/oracle-test.sh, tools/oracle-db.sh, ~/.cobaltite/ec2/pool-lane.sh, ~/.cobaltite/ec2/pool-merge.sh]
---

## Brief

Decided by the user on 2026-12-28, after batch 290 is pushed. No RAC, no k8s.

Step 1, a PDB per suite, not per case:
- One PDB each for the PL/SQL cases (cobaltite-description), every shard of tests/oracle.rs, and tests/settings.rs. The script creates it before the run, passes it in COBALTITE_ORACLE, and drops it after.
- Each PDB has the users COBALTITE and SCOTT as tools/oracle-db.sh makes them now.
- The name carries the run's id, so runs of several branches do not collide. PDBs left by a lost machine are removed before the next run, without touching those of a live run.
- JA16SJIS keeps its own service.
- Measure the time to create a PDB; if slow, clone a prepared template PDB.
- The slot lock of oracle-test.sh is then needed only where suites still share something.

Step 2, measure one service for all pool machines against one per machine: same tree, total time. Keep one service only if it is not slower.

Step 3, only if one service is too slow: more independent Oracle containers on the same machine, suites shared out among them; then another machine.

## Known (read on a pool machine, 2026-12-28)

- Both services: cpu_count 2, max_pdbs 18, processes 400, one user PDB (FREEPDB1), about 2.6 GB of memory each while idle.
- tests/oracle.rs has 69 tests; the PL/SQL cases are 2121 runs in 389 s.

## Done means

The split full test is green with a PDB per suite, two runs at once on one service do not disturb each other, no PDB is left behind, and the times of step 2 are recorded in ec2.md.

## Cases

The full table is design/cases/test-databases.tsv in the branch (TDB01-TDB23). The rows asked for, and how each was tried on 2026-12-29:

| Case | How it was tried | Result |
| --- | --- | --- |
| Two runs at once on one service | two whole `tools/oracle-test.sh`, JA16SJIS too, i-05e0c71f4d977f67c | both exit 0, 208 tests each, 0 refusals |
| A run killed in the middle, another alive | oracle-pdb-test.sh: SIGKILL to one of two real runs of oracle-test.sh, then a third | third drops the lost PDB and says so; the live run keeps its own, exit 0 |
| No PDB left | listed in V$PDBS after the two runs; oracle-pdb-test.sh after each run | none |
| Limit of 18 reached | oracle-pdb-test.sh: 18 asked for with 0 minutes; one too many, then a place freed | message with places and names, exit 1; waits with a message and goes on |
| Creation fails half way | oracle-pdb-test.sh: folder of the second database is a file | ORA- shown, exit 1, no connect string; drop takes the first |
| A failed test | oracle-pdb-test.sh: a `cargo` which fails for one suite | other suites run, exit not 0, no PDB left |
| Database elsewhere | COBALTITE_ORACLE_JA16SJIS with a connect string: oracle-pdb-test.sh. COBALTITE_ORACLE with cargo itself: by reading, the scripts take no part; oracle-test.sh itself overrides it, as before | as now |
| SCOTT, sample tables | SCOTT logs on to each PDB (oracle-pdb-test.sh); samples_of_the_guide green in the PDB of its suite in both runs | ok |
| Tool reports failure (cases.md) | empty or unreadable answers of the database, missing PDB and unknown suite end with exit 1; the first version read the free places wrongly and went on, corrected | ok |
| A test fails without the fix (cases.md) | does not apply: oracle-pdb-test.sh tests a script which is new | - |
| "Common" in cases.md | does not apply: no COBOL, no statement | - |

Not tried: a process id used again by another process; a run on a machine other than that of the service.

## Time

- 2026-12-29 00:12 → 2026-12-29 01:59 procobol-engineer (107 min)
- 2026-12-29 02:58 → 2026-12-29 03:02 procobol-engineer (4 min)
- 2026-12-29 03:25 → 2026-12-29 04:21 procobol-engineer (56 min)
- 2026-12-29 04:25 → 2026-12-29 04:27 procobol-engineer (2 min)

## Log

- 2026-12-29 00:12 procobol-engineer: started; machine i-05e0c71f4d977f67c (up since 23:52)
- 2026-12-29 00:29 procobol-engineer: PDB from PDB$SEED takes 8 s (5 create, 3 open and users) once the seed is in memory, a clone of a template the same, so no template; the first on a new machine 34 s (AL32UTF8) and 130 s (JA16SJIS), as the disk is still loaded from the image. tools/oracle-pdb.sh and its test written, green on both services; docs en/zh/ja; two whole runs at once on one pair of services running.
- 2026-12-29 01:10 procobol-engineer: two whole runs at once on one pair of services green (each 107+14+69+9+9 passed, 0 refusals, processes 177 of 400, 1342 and 1345 s; no PDB left). My mistake: all lanes of the full test on one machine, with a second pair of services I had started there, used up the memory of i-05e0c71f4d977f67c (load 1400, 2.8 GB left at 00:59), which T0570 shared; that run gave no result.
- 2026-12-29 01:32 procobol-engineer: commit of step 1 and merge of main cc09d13a7; precheck in the pool ok (6 of 6); oracle-pdb-test.sh ok in AL32UTF8 (206 s) and JA16SJIS (90 s) on a pair of services of my own (slot merge, i-066288a22ad88002b): a restart of the shared pair was refused by the permission check while T0570 tested, rightly. Trial of the Oracle lane runs there.
- 2026-12-29 01:58 procobol-engineer: 12 tests at once in a suite and 6 programs in a test (commit a88274c9e); precheck ok, oracle-pdb-test.sh merge ok (215 s). New Oracle lane alone (all 208 tests, four suites side by side, 12 threads shared) on i-066288a22ad88002b beside other tasks: green, 715 s with build, load about 40 and 48 GB free. A lane stopped by SIGTERM before it left its databases, and the next run dropped them. pool-lane.sh put in place at 01:58, no merge test running; the old one is pool-lane.sh.before-pdb.
- 2026-12-29 02:02 rules-reviewer: first review of step 1 (58067c981, a88274c9e, pool-lane.sh): PASS for batch 291, by reading, nothing was run against a database. No way found to drop a database of a live run, nor to a false green of the lane; 10 points may follow (report to the PM).
- 2026-12-29 03:01 procobol-engineer: branch moved to 566d72cbb; ~/t-t0897-audit-procobol and ~/t-t0864-oracle-per-suite deleted on i-066288a22ad88002b (78 -> 70 % used). The 10 points of the review are written, not committed: nothing was run yet, only `bash -n`. Point 9 and the lane's call of oracle-pdb-test.sh (6) are in a copy of pool-lane.sh, scratchpad t0864b/pool-lane.sh, as pool-merge.sh runs; the measurement is t0864b/measure.sh. Waiting for the machine.
- 2026-12-29 04:21 procobol-engineer: review points of step 1 done, commit be75bccf9 (on main 48bd6cb2c), precheck ok; pool-lane.sh with the script test put in place 04:20, no merge test running, the old one is pool-lane.sh.before-step2. My merge-slot containers, ~/t0864-lane and the folders of the task on i-0cd464944c086fd77 are removed. Progress 85: the measurement is open.
- 2026-12-29 04:27 procobol-engineer: pool-lane.sh and pool-merge.sh corrected and in place at 04:26, no merge test running; old ones *.before-results. A suite is green only with exit 0, a result of each binary which started, and more than 0 tests; 13 made-up bad results red, the good one green (11 of them were judged wrongly by the old lane), verdict.sh and the check of pool-merge.sh agree. oracle-pdb-test.sh runs after the suites, only where the tree differs from main in tools/oracle-*.sh. Not run on a machine. Trials: scratchpad t0864c/trial.sh. Points (a) to (d) of the review are open, for the next branch.

## Result

Points 1 to 10 of the review of step 1: commit be75bccf9, for review.
- oracle-pdb-test.sh green in all four ways: slot task and slot merge, AL32UTF8 and JA16SJIS. Without the check for an ended run it fails with "create after its run", without the kill of `create` with "create outlives its run".
- tools/oracle-test.sh for real, slot task: plsql 113 + 14, sjis 9, settings 9 passed; 0 refusals; no database left. The suite `oracle` was not run (its programs did not change).
- Lane (~/.cobaltite/ec2/pool-lane.sh): tried in slot merge with a cargo which tests nothing. 1/1 green, 2/3 green, a suite whose .raw is gone gives oracle_exit=1. Its first run with the real suites is the next batch.
- The script test takes about 770 s beside the suites on a loaded machine. A database takes 0.6 to 0.9 GB of disk.
- TDB22, TDB33 and TDB34 are tested only in slot merge, so not by the lane, which uses slot task. By hand: `bash tools/oracle-pdb-test.sh merge`.
- Open: the measurement of step 2 (about 75 min on a machine of its own; script scratchpad t0864b/measure.sh), with three runs at once and memory and disk with 9 and more databases.

### Step 1

Reviewed, in batch 291: commits 58067c981, cc09d13a7 (merge of main), a88274c9e.
- Not tried: the whole split full test with the new lane (one attempt on one machine ran out of memory, no result), so the next batch is its first; the new lane with a tree that has no tools/oracle-pdb.sh.
- Step 2 is not begun. Port 1521 is closed between pool machines (tried from i-05e0c71f4d977f67c to two others): one service for all machines needs a change of the security group in the rdp repository, which is the user's. Without it: two services against one on one machine.


## Notes for others

## Decision of the PM on step 2

After batch 291: two services against one on a single machine first (no change of the network needed). Only if one service is fast enough there, the user is asked to open port 1521 between the machines of the pool. No tunnel around the closed port.

## Added by the PM: from the review of step 1 (a88274c9e, passed), to do with step 2
Paths and lines are those of the reviewed tree.
1. oracle-test.sh:49-51: `COBALTITE_ORACLE_SUITES` with a newline, a tab or only blanks runs no test and exits 0. A run that selects nothing fails.
2. oracle-test.sh:61: two runs without `COBALTITE_ORACLE_KEEP=1` both want port 1521; oracle-db.sh:39 says they do not disturb each other.
3. oracle-test.sh:81, oracle-pdb.sh:99-111: `create` in the background outlives a run ended by SIGTERM or Ctrl-C and makes databases for it.
4. oracle-db.sh:195-197: databases of a lost run block the restart for PROCESSES; only the later `create` drops them.
5. Tests missing: "there is no process <pid>" (oracle-pdb.sh:98, :142; also a row); TDB08 with a live pid and another start time; TDB16 with JA16SJIS; TDB20 message and "nothing started"; `COBALTITE_ORACLE_JA16SJIS=start`.
6. No lane runs oracle-pdb-test.sh.
7. databases.md:440 and line 229 in zh and ja say "up to 16 threads"; it is 6.
8. oracle-pdb.sh:85-88: match the whole name pattern, not `CBL_R...`.
9. ~/.cobaltite/ec2/pool-lane.sh:179: list the expected .raw files instead of those that exist.
10. Two Linux users on one machine cannot share the lock files in /tmp: an error, or a folder of its own.
Measure in step 2: three runs at once; memory and disk with 9 and more databases.

## Review 1 (PASS)

T0864 second review: RETURN, for ~/.cobaltite/ec2/pool-lane.sh only. Commit be75bccf9 itself passes; its points below may follow. By reading, plus a local run of lines 187-191 of the lane on made-up files; nothing was run against a database.

**To correct before the batch: false green in pool-lane.sh:187-190**
1. A missing or empty .raw prints `error: oracle-2.raw is not there` but does not set `e=1`. Input: no oracle-2.raw, .exit = 0. Result: `oracle_exit=0`; verdict.sh does not read "error:" lines, so it stays green. The author's trial went red only because its fake cargo killed the shell, so .exit was missing too. Point 9 is therefore only half closed.
2. Exit 0 with no `test result` line, or with 0 tests, is green. Input: oracle-2.raw with only "running 9 tests", .exit = 0. Result: `oracle_exit=0`. The author's trial "one" shows it too: plsql, settings and sjis each "0 passed", `oracle_exit=0`. pool-merge.sh:156-159 counts only oracle-3, and verdict.sh checks for result lines only in the debug lane.
Correction for both: set `e=1` in the else branch; for oracle-1, -2 and -sjis require a `test result` line for each binary that ran, and more than 0 tests in the suite. Try both inputs.

Otherwise I found no false green: a crash, a missing .exit, a failed `create` or `drop`, a missing database ("Skipped") and a failed script test all turn it red.

**The 10 points:** 1-5, 7, 8 and 10 closed. 6 closed for the slot task only (see b). 9 half closed.

**Databases, containers and locks of a live run:** no way found with the default settings. The name pattern, pid plus start time, the shared lock and the end of `create` hold.

**May follow**
a. oracle-db.sh:207-212: the PDB lock is free again between `lost` and SHUTDOWN, and a PDB not yet open is not counted. A run with a higher COBALTITE_ORACLE_PROCESSES can stop the instance while another run is in `create`. Needs differing PROCESSES values; the gap between query and SHUTDOWN is older than this commit.
b. TDB22, TDB33 and TDB34 are "ok" in the case table, but no lane runs them (slot merge, by hand). design/test-databases.md:22 does not say so.
c. New refusals without a test or a row in the design: `the lock … cannot be read` (oracle-pdb.sh:72, oracle-db.sh:109), `<name> has no port`, `the databases of lost runs … were not dropped`. The design's lock table also omits `lost`.
d. databases.md:402 (zh and ja :196) says the merge test runs tools/oracle-test.sh. The lane calls cargo itself; only the script test calls it, with a fake cargo. Not from this commit.

**Doubt:** the script test has not run beside the real suites. It took 773 s with fake ones, and its waits end after 120 s, so on a loaded machine it could go red without a defect.

**Docs:** the changed statements (own container on a free port, KEEP, 6 threads) are the same in en, zh and ja and match the code. Apart from b and c, the design and case table match it too.
