---
id: T0864
title: Oracle tests - a database (PDB) per test suite, then one shared Oracle service
state: running
worktree: ../koopa-rs-t0864-oracle-per-suite
branch: t0864-oracle-per-suite
priority: high
owner: procobol-engineer
size: M
estimate_h: 1.5
actual_min: 0
progress: 40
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

## Time

- 2026-12-29 00:12 → (open) procobol-engineer

## Log

- 2026-12-29 00:12 procobol-engineer: started; machine i-05e0c71f4d977f67c (up since 23:52)
- 2026-12-29 00:29 procobol-engineer: PDB from PDB$SEED takes 8 s (5 create, 3 open and users) once the seed is in memory, a clone of a template the same, so no template; the first on a new machine 34 s (AL32UTF8) and 130 s (JA16SJIS), as the disk is still loaded from the image. tools/oracle-pdb.sh and its test written, green on both services; docs en/zh/ja; two whole runs at once on one pair of services running.
- 2026-12-29 01:10 procobol-engineer: two whole runs at once on one pair of services green (each 107+14+69+9+9 passed, 0 refusals, processes 177 of 400, 1342 and 1345 s; no PDB left). My mistake: all lanes of the full test on one machine, with a second pair of services I had started there, used up the memory of i-05e0c71f4d977f67c (load 1400, 2.8 GB left at 00:59), which T0570 shared; that run gave no result.

## Result

## Notes for others
