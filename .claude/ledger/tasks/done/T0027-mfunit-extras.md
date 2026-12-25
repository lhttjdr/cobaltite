---
id: T0027
title: "MF Unit Testing Framework: reports of failed cases, metadata, data-driven, coverage"
owner: runtime-engineer
state: merged
priority: medium
size: M
estimate_h: 1
actual_min: 37
progress: 100
started: 2026-12-22 02:07
finished:
worktree: ../koopa-rs-t0027-mfunit-reports
branch: t0027-mfunit-reports
depends: []
claims: [MF Unit runner reports and metadata (cobaltite mfunit), docs mfunit.md]
  - crates/cobaltite-interp/src/**
  - docs/mfunit.md
evidence: [GUID-E3D17BF8, GUID-E6B7EBE0, GUID-F0EE10E3, GUID-82AD0B05, GUID-15EA3CE8, GUID-2C988499 (VC/ED 7.0-12.0 en/ja on docs.rocketsoftware.com)]
commits: [889da5dad, fbb036cd6]
updated: 2026-12-22 02:59
---

## Brief

todo.md "Coverage and debugging": beyond `cobaltite test`: the reports of a failed test case (once a page shows them), metadata, data-driven tests and fixture files of MFUnit, coverage counted while tests run. Later zUnit of IBM as far as its manuals tell. The DAP debugger is not a task: only if the user asks.

## Time
- 2026-12-22 02:07 → 02:35 runtime-engineer (28 min)
- 2026-12-22 02:50 → 02:59 runtime-engineer (9 min)

## Log

- 2026-12-21 pm: entered from docs/todo.md

- 2026-12-22 02:06 pm: dispatched (user: finish high priority quickly); worktree from main; estimate raw 4 h x 0.26
- 2026-12-22 02:07 runtime-engineer: started; worktree created
- 2026-12-22 02:12 runtime-engineer: failed-case reports: searched docs.rocketsoftware.com (search API /api/khub/clustered-search, VC/ED 7.0-12.0 en+ja): GUID-F0EE10E3 (12.0) still only passed/errored; GUID-82AD0B05 no value of MFU-FAIL-RETURN-CODE; Jenkins example (ja 7.0-9.0) shows console only ("Completed test case : X - Failed"). Refusal stays. Metadata pages (GUID-15EA3CE8, GUID-2C988499) name MFU-MD fields but give no PICs: still refused
- 2026-12-22 02:14 runtime-engineer: chose the part that needs no vendor page: coverage counted while tests run (Cobaltite's own, AI loop). Edits also in apps/cobaltite-cli/src/unit_test.rs, main.rs (usage), tests/unit_test.rs, docs/coverage.md, evidence.md, compatibility.md row MFUnit, todo.md (no running task claims them; T0123 claims only Pro*COBOL rows of compatibility.md)
- 2026-12-22 02:25 runtime-engineer: EC2 run 1: unit_test 6/6 (incl. new test_cases_count_coverage, compiled part ran, not skipped), interp entries 8/8, interp coverage 3/3, cli coverage 7/8: dump_and_reset_while_running failed (60 s listen wait on the loaded shared box); rerun alone ok; untouched code path
- 2026-12-22 02:33 runtime-engineer: EC2 run 2 after docs: cli unit_test 6/6, cli coverage 8/8, interp coverage 3/3, entries 8/8, rules manual_pages 2/2; cargo check --workspace --tests: no warnings. Commit 889da5dad. progress 50% (basis: 4 brief items - coverage done, failed reports re-searched and still refused; metadata and data-driven blocked by missing item layouts)
- 2026-12-22 02:48 reviewer: 889da5dad approved with minor findings: run_entries_counted and session naming correct, refusals cite the searched pages, test names GUID-E3D17BF8/E6B7EBE0, docs en/zh/ja + CJK spacing ok. Minor: comma-in-file refusal (unit_test.rs counting) has no test; COBALTITE_COVERAGE with --java is ignored silently while --coverage is refused (32). dump_and_reset_while_running is fragile, not from this commit: coverage.rs:461 serve_tcp returns silently when bind fails (the port the test reserves by bind-and-drop can be lost), so the run goes on without listening and the test only times out after 60 s

- 2026-12-22 02:59 runtime-engineer: review fixes (commit fbb036cd6): test --java + COBALTITE_COVERAGE refused 32; tests for comma refusal and tcpserver message; output=tcpserver binds before the program, bind failure exits 2 naming the address (run.rs, coverage::listen); coverage dump read timeout 60 s; dump_and_reset_while_running retries a port taken between choice and bind, readiness = answered dump (its failures at coverage.rs:399 were the dump step, consistent with another listener holding the freed port); signal check: native writes counts only in Ctx::exit (described.rs), so a killed test-case process writes none: stated in coverage.md en/zh/ja. EC2: cli unit_test 6/6, cli coverage 9/9 (and 3 more runs 9/9), interp coverage 3/3, manual_pages 2/2, check 0 warnings

## Result

- Commit fbb036cd6 (review fixes): see log 02:59.
- Commit 889da5dad in t0027-mfunit-reports: `cobaltite test --coverage[=<file>]` / `COBALTITE_COVERAGE` count each test case in a session of its name (`<sessionid>/<case>` with a sessionid), interpreted and `--compiled` (same file, ids, hash, sessions; checked equal by the test); refused with 32: with `--java` (JaCoCo counts) and `output=tcpserver`. Interpreter: `run_entries_counted` (testing.rs), `Coverage::fit` (lib.rs).
- Tests: test_cases_count_coverage (apps/cobaltite-cli/tests/unit_test.rs); related suites green (see log).
- Docs: coverage.md "Unit tests", mfunit.md (option paragraph, Not yet, What was looked for), evidence.md "the reports of a failed MFUnit test case" (anchor mfunit-failed-test-cases), compatibility.md MFUnit row, todo.md item reworded (coverage removed), all en/zh/ja except todo (en only).
- Open (not doable from the manuals, so left refused): text/JUnit report of a failed test case (no page shows it), metadata MFUM_/MFUGM_ and data-driven MFUDS_/MFU_GET_FILE (MFU-MD-/MFU-DD- items have no PICTURE on any page), fixture files, zUnit (not started).
- Not downloaded: the Jenkins example page "例 - MFUnit テストの実行" (VC 7.0-9.0 ja, docs.rocketsoftware.com) shows only the console; decides nothing, recorded in evidence.md.

## Notes for others

- PM: cli coverage test `dump_and_reset_while_running` failed once on the shared loaded box (program did not listen within 60 s), passed alone; may flake in a merge run under load.

- 2026-12-22 03:45 pm: review approved; sent back for: silent no-op of COBALTITE_COVERAGE with --java (refuse 32), tests for comma/tcpserver refusals, serve_tcp bind failure must end the run with an error, signal-death counts doubt.

- 2026-12-22 04:28 pm: fixes fbb036cd6 checked by PM against the review list (all 5 points + flaky test root cause); ready. Remaining parts stay refused with their search record (evidence.md#mfunit-failed-test-cases); task closes with this merge.

- 2026-12-22 06:10 pm: merged in batch 191 (main 9dee63d7e).
