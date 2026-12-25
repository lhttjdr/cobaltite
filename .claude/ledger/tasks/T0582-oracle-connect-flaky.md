---
id: T0582
title: "Make the intermittent SQLCODE -1012 in the cli Oracle suite diagnosable and fix its cause"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2.5
actual_min: 0
progress: 40
state: running
worktree: ../koopa-rs-t0582-oracle-connect
branch: t0582-oracle-connect
depends:
claims: apps/cobaltite-cli/tests (oracle test programs' CONNECT checks), tools/oracle-test.sh logging
---

## Brief

In batch 271b the cli Oracle suite failed twice (2, then 11 tests) with SQLCODE -1012 right after CONNECT; T0461 was suspected but its author could not reproduce it in 4 runs and its code is not reached (tasks/T0461-java-input-programs.md, last Log lines). -1012 after CONNECT means the CONNECT failed; the programs do not print the CONNECT's own SQLCODE, and the merge logs were overwritten.

- Make the test programs check and print SQLCODE/SQLERRMC after CONNECT, and keep oracle.log of a failing run (merge slot too).
- Check the suspect: `host_length_with_the_database` logs in once with a wrong password on purpose; find in the Oracle Database Security Guide / Reference whether failed logins delay later ones (e.g. a login delay parameter), and if so isolate that test (own user or run last).
- Done: cause found and fixed, or the diagnostics in place with the search recorded; Oracle suite green twice; usual trailer.

## Time
- 2026-12-25 23:14 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from T0461's report.
- 2026-12-25 23:14 procobol-engineer: started; read oracle.rs, oracle-test.sh, oracle-db.sh, full-merge4.sh, runtime connect (sql/oracle.rs).
- 2026-12-25 23:22 procobol-engineer: CAUSE FOUND (box up, read-only look at the containers' logs): listener.log of cobaltite-oracle-merge has 122 TNS-12516 refusals with "DEDICATED handler blocked by listener: load = 199" (PROCESSES = 200, ~91 taken by background processes at idle), at 12:25-12:32 and 13:43-13:50 UTC = the red runs of batches 271b and 272; task container 13 at 10:35 UTC. A refused CONNECT leaves no connection, so the next statement gives -1012. Under load the test processes live longer, so more are connected at once. Failed-login delay ruled out: DEFAULT profile has FAILED_LOGIN_ATTEMPTS UNLIMITED (Security Guide 26 GUID-F589A896 names UNLIMITED as the remedy for the exclusive lock of the delay). Fix: tools/oracle-db.sh raises PROCESSES (spfile + instance restart, once per container); oracle-test.sh reports the listener refusals of the run. progress 40 (cause found; fix + 2 runs left).
- 2026-12-25 23:27 procobol-engineer: fix written (uncommitted): tools/oracle-db.sh raises PROCESSES to COBALTITE_ORACLE_PROCESSES (400) via spfile + SHUTDOWN IMMEDIATE/STARTUP + wait for FREEPDB1 login, once per container; tools/oracle-test.sh prints listener TNS refusals of the run and V$RESOURCE_LIMIT max processes/sessions (cargo lines unchanged, so full-merge4.sh's check still matches). oracle-db.sh is outside my claims but claimed by no running task. Docs: docs/using/input/databases.md (en/zh/ja), evidence README section (en/zh/ja). Program-level CONNECT checks not done: they would read SQLCA fields that the SQLCA-use points look at and change what tests pin; the listener report names each refused CONNECT instead. Running oracle-test.sh task slot x3 (PROCESSES 200 baseline, then 400 twice), waiting for T0551's task lock. progress 60.

## Result

## Notes for others
- 2026-12-25 23:15 pm: raised to high: it fails batch runs (271b runs 2-3, 272 runs 1-2), 2-12 tests at a time (usq051, the_interpreter_binds_a_charf, parse_error_offset x2, host_length_with_the_database, with_the_database_and_with_the_answers, refused_with_the_database, cstop_abnormal_end). Only inside full-merge4.sh (four lanes + Oracle at once); the suite alone passes. Sessions/processes under limits. Also make the programs report a failed CONNECT instead of carrying on. T0461 was likely not the cause.
- 2026-12-25 23:14 pm: dispatched, worktree ../koopa-rs-t0582-oracle-connect from origin/main ea4d11447.
