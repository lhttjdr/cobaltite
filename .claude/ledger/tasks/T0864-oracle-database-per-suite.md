---
id: T0864
title: Oracle tests - a database (PDB) per test suite, then one shared Oracle service
short: Oracle 每套件独立库
state: running
worktree: ../koopa-rs-t0864-oracle-per-suite
branch: t0864-oracle-per-suite
priority: high
owner: procobol-engineer
size: M
estimate_h: 1.5
actual_min: 0
progress: 60
started: 2026-12-29 00:12
updated: 2026-12-29 00:12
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

- 2026-12-29 00:12 → (open) procobol-engineer

## Log

- 2026-12-29 00:12 procobol-engineer: started; machine i-05e0c71f4d977f67c (up since 23:52)
- 2026-12-29 00:29 procobol-engineer: PDB from PDB$SEED takes 8 s (5 create, 3 open and users) once the seed is in memory, a clone of a template the same, so no template; the first on a new machine 34 s (AL32UTF8) and 130 s (JA16SJIS), as the disk is still loaded from the image. tools/oracle-pdb.sh and its test written, green on both services; docs en/zh/ja; two whole runs at once on one pair of services running.
- 2026-12-29 01:10 procobol-engineer: two whole runs at once on one pair of services green (each 107+14+69+9+9 passed, 0 refusals, processes 177 of 400, 1342 and 1345 s; no PDB left). My mistake: all lanes of the full test on one machine, with a second pair of services I had started there, used up the memory of i-05e0c71f4d977f67c (load 1400, 2.8 GB left at 00:59), which T0570 shared; that run gave no result.
- 2026-12-29 01:32 procobol-engineer: commit of step 1 and merge of main cc09d13a7; precheck in the pool ok (6 of 6); oracle-pdb-test.sh ok in AL32UTF8 (206 s) and JA16SJIS (90 s) on a pair of services of my own (slot merge, i-066288a22ad88002b): a restart of the shared pair was refused by the permission check while T0570 tested, rightly. Trial of the Oracle lane runs there.

## Result

## Notes for others
