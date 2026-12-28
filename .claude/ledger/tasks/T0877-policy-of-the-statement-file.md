---
id: T0877
title: A point reached while running takes the policy of its own file, not of the first program
short: 设置按文件生效
state: ready-to-merge
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0877-policy-of-file
branch: t0877-policy-of-file
depends: [T0698]
started: 2026-12-29 01:56
claims: [the policy of a point at run time: cobaltite-interp, -llvm, -native, -java]
size: S
estimate_h: 2
actual_min: 249
commits: [65fad9da7, 57189d60d, 880b205da, b50c11bb0]
progress: 100
updated: 2026-12-29
---

## Brief

docs/unspecified-behaviour.md, "Configuration": the policy of a point is that of the file of the statement. Run takes that of the first program: UCA001 `refuse` for `sub/**` and `measured` elsewhere, yet the CALL in sub/B.cbl is accepted; with the levels swapped it is refused (tried by T0873).

Places: `programs[0].unspecified` in cobaltite-interp (lib.rs, objects.rs, opentp1.rs), cobaltite-llvm and cobaltite-native; Java to be looked at. Every point which is decided while running, nested programs and copybooks included. Row "defect 4" of design/cases/unspecified-behaviour.tsv.

## Time

- 2026-12-29 01:56 → 04:37 runtime-engineer (161 min of clock, with T0698 in between; T0877 alone is less)
- 2026-12-29 04:42 → 05:38 runtime-engineer (Review 1; T0893 beside it while tests ran)
- 2026-12-29 05:41 → 06:13 runtime-engineer (Review 2; T0893 and T0979 beside it while tests ran)

## Cases

A.cbl in the root is the first program, sub/B.cbl the other file. Each case runs with `refuse` for A and the accepting level for `sub/**`, and the other way round. "Own" is the policy of the source file which has the statement; a nested program and a declarative have that of their file; a statement out of a copybook has that of the program which copies it, as only `encoding` of an `[[override]]` applies to a copybook.

| # | Point | Where the statement is | run | compiled | Java |
|---|---|---|---|---|---|
| 1 | UCA001 | program called from A | own | own (accepted: refused to compile, as today) | n/a: not a point there |
| 2 | UCA001 | program nested in B; copybook copied by B; declarative of B | own | own | n/a |
| 3 | UCA001 | A again, after B has come back | own of A | own of A | n/a |
| 4 | UCA002, UCA018 | B | own | own | n/a |
| 5 | UCA021 | INVOKE in a method of a class in sub | own | own | n/a |
| 6 | UCA040 | CALL in B | own | own | own (translated text) |
| 7 | UOO points of the class library | method in sub | own | own | n/a |
| 8 | UDI016 | arithmetic in B | own | own | refused altogether |
| 9 | UFI015, UFI033, UFI037, UFI038 | OPEN, READ, WRITE in B; EXTERNAL file of A and B | own of the program which runs the statement | same | n/a |
| 10 | UTP006, UTP028, UTP009 | CALL of OpenTP1 in B | own | not compiled | n/a |
| 11 | UTP008, UTP010, UTP011 | service program in sub, served | own of the service program | not compiled | n/a |
| 12 | run-time configuration, command line | no statement | first program | first program | n/a |

## Log

- 2026-12-29 02:52 runtime-engineer: code, tests, docs (en, zh, ja) and design written, uncommitted, on 631d65196; the first compile showed three findings, corrected and not compiled again. Waits for a place on machine C.
- 2026-12-29 03:55 runtime-engineer: T0698 d32de38a3 merged in, uncommitted work on it; UNS-017 set to ok, case table in the new form. cargo check of the workspace runs on i-0cd464944c086fd77; the new tests (policy_of_file.rs, opentp1.rs, xopen/mod.rs) have not run yet. Next: those, the tests of interp, runtime, native and java which are touched, commit, precheck against d32de38a3.
- 2026-12-29 04:06 runtime-engineer: first run of the new tests: all but one pass (353 passed, 2 failed: UCA040 in Java, where X"AF" and the unit test routines cannot be used, now with SQLPRC and not run again; a page of the case table, corrected). The tests of the touched crates run on i-08c0835d41f384824 (scratchpad d2.txt). Still uncommitted; to do: merge 3aca5b0c6, run, commit, precheck.
- 2026-12-29 04:37 runtime-engineer: committed 65fad9da7 (policy) and 57189d60d (encoding warning) on 3aca5b0c6; precheck ok.

## Result

- 65fad9da7: a point decided while a program runs takes the policy of the source file of its statement, in run, compiled programs, Java and the service programs of OpenTP1. Design and cases: design/policy-at-run-time.md, design/cases/policy-at-run-time.tsv (PRT-001 to 012); UNS-017 is ok.
- 57189d60d: `check.encoding.environment-disagrees` in the documents of check, lint, run and test, one for each file; standard error still has only the first. json.md in en, zh and ja, drill.py.
- Who is affected: a run stops where only the first program's file accepted the point and the file of the statement refuses it; the other way round it now goes on with a warning.
- Tests: touched crates (runtime, ir, llvm, native, java, interp) and cli opentp1, unit_test, compile, two_runs, unspecified: 3130 passed, 2 failed (110 binaries), before 3aca5b0c6 was taken in; both corrected and passing since. On 3aca5b0c6: cli copybooks, input, json, opentp1, user_rules, project_encoding, policy_of_file, cobaltite-rules (4 test files), cobaltite-semantics: 532 passed, 1 failed (UCA040 in Java, the format of the test), then policy_of_file 10 and project_encoding 10 passed, 0 failed.
- Precheck of aec22e0ec against 3aca5b0c6: ok, all six steps, 625 s; 40, 131, 2, 4, 6, 2, 0, 211, 35 passed, 0 failed. 57189d60d is that tree without a compiled Python file which was committed by mistake.
- Not run: whole workspace, golden, NIST. drill.py: syntax only.

### After review 1 (880b205da)

- Java: each program has `POINTS_OF_FILES`; a statement on an EXTERNAL file goes through a method of its program which gives the file these points first (`decidedBy`). PRT-008, PRT-009 and UNS-017 have a Java test in both orders (UFI033, UFI038, UFI020 to UFI022). docs/unspecified-behaviour.md:151 holds now, so it is unchanged.
- Guide: "A point accepted for some files only" in docs/using/input/README.md (en, zh, ja), with the message and the `[[override]]`; `examples_of_the_guide_on_a_point_for_some_files_ufi038_hrlhlhpdfb03` takes them from the three pages and runs them (run, compiled; Java by its own levels).
- Two-file tests: UFI015, UFI020 to UFI022 of an EXTERNAL file, UCA021 of an entryCallback, the return to the first program compiled (UDI016). Rows PRT-002, PRT-013 to PRT-016.
- Affected, checked with main's binary: files which are not EXTERNAL took the policy of their own program before too. Changed are the points of calls (UCA001, UCA002, UCA018, UCA040) and those of EXTERNAL files.
- Tests: cobaltite-java and cobaltite-rules before the last edit: 1264 passed, 1 failed (editions missing in the new rows, corrected). On 880b205da: 9 CLI test files 315 passed, 0 failed.
- cobaltite-java on 880b205da: 938 passed, 0 failed (31 binaries).
- Precheck of 880b205da against 3aca5b0c6: ok, six steps, 411 s; 40, 136, 2, 4, 6, 2, 0, 211, 35 passed, 0 failed.

## Review 1 (RETURN)

RETURN: T0877, 3aca5b0c6..57189d60d. Run and compiled code are right as far as I read them (tests not repeated). Java and the guide are not.

**Must change**
1. **Java: a statement on an EXTERNAL file takes the policy of the program that made the file object, not its own.** `CobolFile.external` (CobolFile.java:89) keeps the first object. `cobaltite-java/src/files.rs:380` puts `.pipes(PIPES)` inside it, with the levels of the program being translated.
   - Tried with the main checkout's binary; this branch changes only calls.rs in Java. A.cbl does OPEN OUTPUT of EXTERNAL F, assigned to `">cat; exit 3"`; sub/B.cbl does CLOSE.
   - UFI020 `refuse` for A, `unguaranteed` for sub: Java ends with exit 3 at sub/B.cbl:15. Levels swapped: Java prints `AFTER 00`, warns, exit 0. By the new rule both are the wrong way round, and `run` on this branch must differ (running.rs `decide`).
   - By reading only: `.onOnePath` (UFI024) is inside the object too. `.locksRecords` (UFI025, UFI033 to UFI037) is set again by each program made, so the last one counts.
   - Three places claim otherwise: docs/unspecified-behaviour.md:151 (en, zh, ja) names EXTERNAL files with no exception for Java; PRT-008 and PRT-009 say Java `n/a`; UNS-017 says Java `yes`/`ok`. Take the level at the statement, or refuse differing levels before the run, with a Java test in both orders.
2. **The guide does not tell who is affected.** In docs/using only json.md changed. Missing in en, zh and ja: a run now stops where only the first program's file accepted the point, the message, and the `[[override]]` to set, with an example that a test runs. The three new lines in unspecified-behaviour.md give only the rule.
3. **Changed places without a two-file test:**
   - UFI015, promised in row 9 of the task's table: native lib.rs:1444 now asks the running program. It is absent from policy_of_file.rs and the PRT table.
   - Pipes UFI020 to UFI022 (pipes.rs:90). An EXTERNAL file with OPEN in A and CLOSE in B shows the change, and also covers finding 1.
   - UCA021 at `"invoke"` of an entryCallback (interp objects.rs:1800, llvm emit.rs:3694).
   - PRT-002 compiled is only `read`: `the_caller_again_after_a_call_uca001` never compiles, so the return in `cbl_performs_end` has no test of its own.

**May follow (older than this patch)**
- A pipe left open at the end of a run loses UFI020 without a word. With STOP RUN in B, the main checkout's `run` gives exit 0 and no message at `refuse` and at `unguaranteed`; `close_all` (interp files.rs:843) never takes the refusal. Needs its own task.

**Your other questions**
- Q1: apart from Java, I found no place that wrongly asks the first program: nested, copybook, CALL back, OpenTP1 and `start` (resets per run) are right. CICS points ignore the policy, but no level accepts them (cics/exec.rs:150).
- Q4: told. UCA001 in compatibility/execution.md:225, UCA018 in unspecified-behaviour.md:646, and in both compiler messages.
- Q5: nothing wrong. The JSON entry is documented in three languages and tested for check, lint, run and test, with one line on standard error.

## Review 2 (RETURN)

T0877 review (answers to review 1) and T0893 review (audit)

**T0877 review**
Done: All three review points are answered. In Java, a statement on an EXTERNAL file now takes the policy of its own program. The guide says who is affected. The missing two-file tests are written.
Commits: 65fad9da7, 57189d60d, 880b205da in t0877-policy-of-file (base 3aca5b0c6)
Tests: on 880b205da, cobaltite-java 938 passed, 0 failed; 9 cobaltite-cli test files 315 passed, 0 failed. Workspace, golden and NIST not run.
Precheck of 880b205da against 3aca5b0c6: ok (411 s); commit, text, check, clippy, rules, tests ok; 40, 136, 2, 4, 6, 2, 0, 211, 35 passed, 0 failed.
Docs: docs/using/input/README.md (en, zh, ja), design/policy-at-run-time.md; case rows PRT-002, PRT-008, PRT-009, PRT-013 to PRT-016 and UNS-017. unspecified-behaviour.md:151 is unchanged, as it now holds for Java too.
Affected: runs of several programs whose files have different levels in `cobaltite.toml`.
- Which points: those of calls (UCA001, UCA002, UCA018, UCA040) and those of EXTERNAL files.
- Old: the level of the first program's file counted. New: the level of the statement's file counts, so a run can stop with exit code 3, or go on with a warning.
- What to do: add an `[[override]]` for the file the message names. Guide section "A point accepted for some files only"; its example is tested.
Time: 56 min by the clock since the return, T0893 beside it; progress 100%
Open: a pipe left open at the end of a run (T0952).
Needs: review
Details: /home/demo/Workspaces/koopa-rs/.claude/ledger/tasks/T0877-policy-of-the-statement-file.md

**T0893 review**
Done: 223 cases, each run with `run`, compiled, Java, check and analyze: 179 ok, 20 refused as they should be, 24 defects. All 267 open forms of the area have a row. Compiled programs match `run` in every case.

Silent wrong results:
1. **Java only (TABLE-073, TABLE-088):** a SEARCH or SEARCH ALL stands before the first paragraph, and its WHEN does GO TO that paragraph. The Java program then ends without a word; `run` is right.
2. **INITIALIZE of a group with OCCURS DEPENDING ON, count outside the group (TABLE-043):** only the occurrences up to the count are set. HRLHLHPDF90B says the maximum number from version 7.0 on; 2.1 to 6.0 have the older rule.
3. **The same INITIALIZE under ODOSLIDE (TABLE-054):** it runs, although the page forbids it from 7.0 on.

Valid code refused or stopped, the ones most likely to block use:
- a group with an item behind its variable-length table, under the default NOODOSLIDE (TABLE-047)
- subscripts such as `e(i * j)` (TABLE-013, TABLE-014)
- an SD with RECORD VARYING ... DEPENDING ON, with a message that wrongly points at the SELECT (TABLE-146, 148, 179, 194)
- a missing USING file, which stops the run without performing its USE procedure (TABLE-125)

The other defects are in the task file. TABLE-196 and TABLE-197 are the weakest: their pages do not mention qualified names.
Commits: e564d4ad9 in t0893-audit-tables-sort, on bbe682b59 (tip of batch292)
Tests: table_cases 1 passed, 0 failed (all 223 cases, about 5 min on the busy machine).
Precheck of e564d4ad9 against bbe682b59: ok (721 s); all six steps ok; 40 and 1 passed, 0 failed.
Docs: design/tables-sort.md, design/cases/tables-sort.tsv
Affected: none, no product code changed.
Time: 61 min by the clock, T0877 beside it; progress 100%
Open: 27 cases are not yet supported in Java, which says so (mostly SORT of a table and SORT-RETURN). `check` does not report 18 programs that the others refuse.
Needs: review, and tasks for the defects, the three silent ones first.
Details: /home/demo/Workspaces/koopa-rs/.claude/ledger/tasks/T0893-audit-tables-sort.md

My folders are removed from both machines.

## Answer to review 2

1. `POINTS_OF_OBJECTS` in crates/cobaltite-java/src/files.rs: a program has every point which the object of an EXTERNAL file can ask for, whatever its own dialect and organization. A unit test compares the list with the codes in CobolFile.java and KeyedFile.java. Test `external_file_of_two_dialects_ufi020_ufi030_bkfhfhnames015` in both orders, run and Java. Compiled programs refuse the mix, as they did before: "EXTERNAL files in programs with different rules for the case of their names".
2. UTP018 in the guide (en, zh, ja), PRT-017, test `order_of_a_hash_table_takes_the_policy_of_its_file_utp018_pcbl0134`. The guide test runs both TOML blocks in Java too, and compares the message up to `(UFI038 `.

Found beside it: `run` refuses a CALL from a Micro Focus to a GnuCOBOL program without RETURNING ("the size of the system area of P is not known"), and Java executes it. It was so before.

## Review 3 (PASS)

T0877 is ready for the third review. T0893 needs a run of table_cases. T0979 is written but not compiled. T0893 and T0979 need a machine.

**T0877 review**
Done: both points and the two smaller ones.
Commits: b50c11bb0 in t0877-policy-of-file (base 3aca5b0c6)

Changed places:
- `crates/cobaltite-java/src/files.rs`: `POINTS_OF_OBJECTS`, `points_of`, `is_shared` in `find_files`. A program decides every point the object of an EXTERNAL file can ask for, whatever its own dialect and organization. A unit test compares the list with the codes in CobolFile.java and KeyedFile.java.
- `crates/cobaltite-java/src/keyed.rs`: `points_of_keys`, `reads_backwards` (EXTERNAL branches dropped).
- `apps/cobaltite-cli/tests/policy_of_file.rs`: new `external_file_of_two_dialects_ufi020_ufi030_bkfhfhnames015`, in both orders. The guide test runs both TOML blocks in Java too and compares the message with its `(UFI038 ` bracket.
- `apps/cobaltite-cli/tests/opentp1.rs`: new `order_of_a_hash_table_takes_the_policy_of_its_file_utp018_pcbl0134`.
- `docs/using/input/README.md` (en, zh, ja): UTP018 in the list; the quoted message.
- `design/policy-at-run-time.md`; rows PRT-017 to PRT-019.

Tests: Java and rules suites 949 passed, 0 failed. The new test first failed because it expected compiled programs to run this mix. They refuse it, as before ("EXTERNAL files in programs with different rules for the case of their names"). The test now asserts that refusal and passes. Workspace, golden and NIST not run.
Precheck of b50c11bb0 against 3aca5b0c6: ok (338 s); commit, text, check, clippy, rules, tests ok.
Affected: beyond the last report, only CBLDCTAM on a hash table (UTP018), which now takes the level of the CALL's file. It is in the guide list.
Time: 32 min by the clock, T0893 beside it; progress 100%
Open: `run` refuses a CALL from a Micro Focus to a GnuCOBOL program without RETURNING ("the size of the system area of P is not known"), but Java executes it. It was so before.
Needs: third review. My folder on i-02ce7c4a7bf3fb690 is removed.

**T0893: all points answered, table_cases not run**
Commit: 4a93463f3 in t0893-audit-tables-sort. 246 rows, 23 of them new. I tried the cases with the older program of the main checkout only (`run`; `check` and Java for the new and some changed ones). The changed driver is not compiled.
- Point 0: the NOODOSLIDE sentence covers only groups with an item behind the table, so TABLE-035, 036, 038 to 041 and 050 to 052 stay.
  - In every edition it is the exception to the syntax rule on items behind the table.
  - The general rules on length have no such exception.
  - Micro Focus's own programs with the default rely on the count.
  - The decision is in `design/tables-sort.md`, the search in `docs/evidence/micro-focus.md`.
- Point 3, where I differ from you: for 6.0 I made the rows `unsettled` (TABLE-225, 227), not refused. A general rule of the same page says how many occurrences are set. The notes on 7.0 say that such programs with ODOSLIDE were compiled before. Refusing would stop 2.3 U2 programs which run today.
- New defects: BOUNDOPT (229), MERGE with one file twice (233), USE for GIVING and for MERGE (235 to 237), SORT-RETURN in USE (240), SORT accepted in declaratives and in SORT procedures (241 to 243).

**T0979: code, tests and docs written, 70%**
Uncommitted in the same worktree, because nothing is compiled. Review T0893 by its commit, not by the worktree.
- Java: the jump analysis looks at every phrase of a statement, not at a fixed list which lacked WHEN of SEARCH.
- INITIALIZE for Micro Focus 7.0 and later, and for `MF` without a version: it sets the maximum number of occurrences, and is refused under ODOSLIDE. It asks for the release in code, not through a rule file as the brief says. 6.0 and 7.0 have the same level, and a rule key would need a claim for every other dialect.
- Affected: such programs show zeros behind the count where the old content stayed (`00345` becomes `00000`), or stop before the run under ODOSLIDE. The new page `docs/using/initialize-depending.md` (en, zh, ja) says who, old and new, and what to do. Its test is written, not run.

T0980 is not started.

**Needs**
1. A machine for the worktree koopa-rs-t0893-audit-tables-sort. One run covers T0893 and T0979:
   - cobaltite-cli `table_cases` and `file_cases`
   - cobaltite-rules `releases`, `design_cases`, `docs_contents`, `manual_pages`
   - cobaltite-interp and cobaltite-java
2. Your decision on TABLE-225 and 227 (6.0: unsettled or refused).
3. A new task, high: `VALUE OF FILE-ID` of an ordinary file with a literal in ASSIGN is ignored silently, and the file named in ASSIGN is written. HRLHLHPDF40S says FILE-ID counts. Seen with the older program in `run`.

Details: the three task files in /home/demo/Workspaces/koopa-rs/.claude/ledger/tasks/ (T0877, T0893, T0979). The generator of the case table is in /home/demo/.cobaltite/logs/t0893/g.
