---
id: T0582
title: "Make the intermittent SQLCODE -1012 in the cli Oracle suite diagnosable and fix its cause"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2.5
actual_min: 61
progress: 100
started: 2026-12-25 23:14
finished: 2026-12-26 00:18
state: merged
worktree: ../koopa-rs-t0582-oracle-connect
branch: t0582-oracle-connect
depends:
claims: apps/cobaltite-cli/tests (oracle test programs' CONNECT checks), tools/oracle-test.sh logging
commits: [33ef98ef7, 3b266954c]
updated: 2026-12-26 00:18
---

## Brief

In batch 271b the cli Oracle suite failed twice (2, then 11 tests) with SQLCODE -1012 right after CONNECT; T0461 was suspected but its author could not reproduce it in 4 runs and its code is not reached (tasks/T0461-java-input-programs.md, last Log lines). -1012 after CONNECT means the CONNECT failed; the programs do not print the CONNECT's own SQLCODE, and the merge logs were overwritten.

- Make the test programs check and print SQLCODE/SQLERRMC after CONNECT, and keep oracle.log of a failing run (merge slot too).
- Check the suspect: `host_length_with_the_database` logs in once with a wrong password on purpose; find in the Oracle Database Security Guide / Reference whether failed logins delay later ones (e.g. a login delay parameter), and if so isolate that test (own user or run last).
- Done: cause found and fixed, or the diagnostics in place with the search recorded; Oracle suite green twice; usual trailer.

## Time
- 2026-12-25 23:14 → 23:57 procobol-engineer (43 min)
- 2026-12-26 00:00 → 00:18 procobol-engineer (18 min, review fix)

## Log

- 2026-12-25 pm: created from T0461's report.
- 2026-12-25 23:14 procobol-engineer: started; read oracle.rs, oracle-test.sh, oracle-db.sh, full-merge4.sh, runtime connect (sql/oracle.rs).
- 2026-12-25 23:22 procobol-engineer: CAUSE FOUND (box up, read-only look at the containers' logs): listener.log of cobaltite-oracle-merge has 122 TNS-12516 refusals with "DEDICATED handler blocked by listener: load = 199" (PROCESSES = 200, ~91 taken by background processes at idle), at 12:25-12:32 and 13:43-13:50 UTC = the red runs of batches 271b and 272; task container 13 at 10:35 UTC. A refused CONNECT leaves no connection, so the next statement gives -1012. Under load the test processes live longer, so more are connected at once. Failed-login delay ruled out: DEFAULT profile has FAILED_LOGIN_ATTEMPTS UNLIMITED (Security Guide 26 GUID-F589A896 names UNLIMITED as the remedy for the exclusive lock of the delay). Fix: tools/oracle-db.sh raises PROCESSES (spfile + instance restart, once per container); oracle-test.sh reports the listener refusals of the run. progress 40 (cause found; fix + 2 runs left).
- 2026-12-25 23:27 procobol-engineer: fix written (uncommitted): tools/oracle-db.sh raises PROCESSES to COBALTITE_ORACLE_PROCESSES (400) via spfile + SHUTDOWN IMMEDIATE/STARTUP + wait for FREEPDB1 login, once per container; tools/oracle-test.sh prints listener TNS refusals of the run and V$RESOURCE_LIMIT max processes/sessions (cargo lines unchanged, so full-merge4.sh's check still matches). oracle-db.sh is outside my claims but claimed by no running task. Docs: docs/using/input/databases.md (en/zh/ja), evidence README section (en/zh/ja). Program-level CONNECT checks not done: they would read SQLCA fields that the SQLCA-use points look at and change what tests pin; the listener report names each refused CONNECT instead. Running oracle-test.sh task slot x3 (PROCESSES 200 baseline, then 400 twice), waiting for T0551's task lock. progress 60.
- 2026-12-25 23:57 procobol-engineer: tools/oracle-test.sh task slot KEEP=1 JA16SJIS=start, 3 runs (load 34-142): PROCESSES 200: description 74+13, cli oracle 35/35, oracle_sjis 8/8, 0 listener refusals, max processes 110/200 (sjis 101); PROCESSES 400 (restart of both task instances worked, logged on stderr): run 2 and run 3 each 74+13, 35/35, 8/8, 0 refusals, max processes 125/400 (sjis 104), sessions 165/622. The merge test did not overlap (no /tmp/fm4/7.oracle yet), so the load of the red merge runs (199 processes) was not reproduced in the task slot. Committed 33ef98ef7. No Rust changed (cargo check not needed); docs cite no new page ID outside docs/evidence (not scanned by manual_pages). target/tmp removed, ec2.md line removed, box left up. progress 100.
- 2026-12-26 00:01 reviewer: review of 33ef98ef7 -> MUST-FIX 1: tools/oracle-test.sh `logged[$c]=$(listener_log "$c" | wc -l)` under set -euo pipefail aborts silently before any cargo test when a listed container is absent (COBALTITE_ORACLE_JA16SJIS=<connect string> without local container $sjis, a documented mode); the final V$RESOURCE_LIMIT pipeline likewise (exit code replaced, no message). Citations verified (GUID-B757AF80 Modifiable No; GUID-F589A896 exclusive lock + UNLIMITED remedy); oracle-db.sh raise idempotent and fails loud; docs en/zh/ja, anchors, CJK spacing, trailer OK. Doubts in the review report (~12 min).
- 2026-12-26 00:12 procobol-engineer: review fix (uncommitted): the report is two functions called with `|| true` (errexit off inside), only for containers of the slot that run here (docker inspect), `declare -A logged=()` (an empty declared array was unbound under set -u: found by the unit check); oracle-db.sh: lock note (the raise restarts the instance, so it runs under the slot lock which oracle-test.sh and the merge test hold; the script takes none, as taking it would deadlock under oracle-test.sh), docker rm -f hint on a failed start. Unit check on EC2 with absent containers and a failing docker exec: report prints, script exit 7 kept. Two real runs started (normal; COBALTITE_ORACLE_JA16SJIS=dummy connect string).
- 2026-12-26 00:18 procobol-engineer: committed 3b266954c (also docs en/zh/ja: report only on the slot's local containers, never stops the run or changes the exit code). Runs, task slot KEEP=1: (a) JA16SJIS=start: exit 0, description 74+13, cli oracle 35/35, oracle_sjis 8/8, report printed, 0 refusals, max processes 125/400; (b) COBALTITE_ORACLE_JA16SJIS=//localhost:1599/NONE: cargo ran, cli oracle 35/35, the JA16SJIS cases failed on the dummy as they must (description 4, oracle_sjis 8), exit 1 = the tests' code, report printed. Unit check: absent containers + failing docker exec, script exit 7 kept. ec2.md line removed, box left up.
- 2026-12-26 00:21 reviewer: re-review of 3b266954c (33ef98ef7..3b266954c) -> PASS. The report functions are called with `|| true`, so errexit is off inside them and a missing or failing container cannot stop the run or change `exit $failed`. Only running slot containers are covered (docker inspect); `declare -A logged=()` and `${!logged[@]}` are safe under set -u on bash 5. oracle-db.sh now has the lock comment and the `docker rm -f` hint on both failure paths; databases.md changed in en/zh/ja, CJK spacing OK, trailer OK. Remaining doubts (not must-fix): log rotation could hide refusals; non-KEEP runs restart the instance each time (~6 min).

## Result

- Cause: the listener refused CONNECT with TNS-12516 ("DEDICATED handler blocked by listener: load = 199") because PROCESSES = 200 of the images (about 90 background) were all taken under the load of full-merge4.sh; the refused program goes on and its next statement gives -1012. 122 refusals in cobaltite-oracle-merge's listener.log exactly at the red runs of batches 271b and 272. The failed-login delay is ruled out (FAILED_LOGIN_ATTEMPTS UNLIMITED in DEFAULT, Security Guide 26 GUID-F589A896).
- Fix 33ef98ef7 + review fix 3b266954c (branch t0582-oracle-connect; the report is best-effort and never changes the result): tools/oracle-db.sh raises PROCESSES to 400 (COBALTITE_ORACLE_PROCESSES) once per container, which keeps it; tools/oracle-test.sh prints the listener refusals of the run and V$RESOURCE_LIMIT max processes/sessions. Cargo lines of oracle-test.sh unchanged (full-merge4.sh check still matches); full-merge4.sh sources oracle-db.sh, so the merge-slot containers get PROCESSES 400 (one restart, ~1 min) at the next merge test.
- Tests: oracle-test.sh task slot 3 runs green (one before, two after the raise), 0 refusals.
- Docs: docs/using/input/databases.md, docs/evidence/README.md (en/zh/ja).
- Not done: CONNECT checks inside the test programs (210 CONNECTs in 201 programs plus ~40 inline): reading SQLCA after CONNECT can touch the SQLCA-use points the tests pin; the listener report names each refused CONNECT instead.

## Notes for others
- 2026-12-25 23:57 procobol-engineer → pm: full-merge4.sh (outside the repo) runs its own Oracle commands, so it does not print the new refusal report; suggest adding after the lane-O tests: `sudo docker exec cobaltite-oracle-merge sh -c 'grep -c TNS-12516 /opt/oracle/diag/tnslsnr/*/listener/trace/listener.log'` (before/after). The first merge test after merging 33ef98ef7 restarts the two merge-slot instances once (PROCESSES 400), under the merge lock. Program-level CONNECT checks left out (see Result): decide if still wanted.
- 2026-12-25 23:15 pm: raised to high: it fails batch runs (271b runs 2-3, 272 runs 1-2), 2-12 tests at a time (usq051, the_interpreter_binds_a_charf, parse_error_offset x2, host_length_with_the_database, with_the_database_and_with_the_answers, refused_with_the_database, cstop_abnormal_end). Only inside full-merge4.sh (four lanes + Oracle at once); the suite alone passes. Sessions/processes under limits. Also make the programs report a failed CONNECT instead of carrying on. T0461 was likely not the cause.
- 2026-12-25 23:14 pm: dispatched, worktree ../koopa-rs-t0582-oracle-connect from origin/main ea4d11447.
- 2026-12-25 23:58 pm: 33ef98ef7 verified; review dispatched. PM decision: no program-level CONNECT checks (the listener report names refused CONNECTs; SQLCA-use points stay as they are). PM adds the refusal grep to full-merge4.sh after batch 274 finishes.
- 2026-12-26 00:00 pm: review must-fix (oracle-test.sh report can exit silently under set -e) sent back with the cheap doubts.
- 2026-12-26 00:20 pm: 3b266954c verified (clean); re-review sent to af0af7e041e4f032b.
- 2026-12-26 00:21 pm: re-review PASS; ready-to-merge at 3b266954c (batch 275).
- 2026-12-26 00:40 pm: merged in batch 275 (main 38dfd64b1).
