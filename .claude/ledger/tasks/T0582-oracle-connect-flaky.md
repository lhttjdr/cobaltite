---
id: T0582
title: "Make the intermittent SQLCODE -1012 in the cli Oracle suite diagnosable and fix its cause"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2.5
actual_min: 0
progress: 0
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

## Log

- 2026-12-25 pm: created from T0461's report.

## Result

## Notes for others
- 2026-12-25 23:15 pm: raised to high: it fails batch runs (271b runs 2-3, 272 runs 1-2), 2-12 tests at a time (usq051, the_interpreter_binds_a_charf, parse_error_offset x2, host_length_with_the_database, with_the_database_and_with_the_answers, refused_with_the_database, cstop_abnormal_end). Only inside full-merge4.sh (four lanes + Oracle at once); the suite alone passes. Sessions/processes under limits. Also make the programs report a failed CONNECT instead of carrying on. T0461 was likely not the cause.
- 2026-12-25 23:14 pm: dispatched, worktree ../koopa-rs-t0582-oracle-connect from origin/main ea4d11447.
