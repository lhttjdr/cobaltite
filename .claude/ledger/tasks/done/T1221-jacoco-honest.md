---
id: T1221
title: "coverage jacoco tells branches, paragraphs and copies wrongly"
short: "JaCoCo 覆盖率：已执行的分支、段落被报成未执行"
state: merged
priority: high
size: S
estimate_h: 3
depends: [T1189]
claims: []
branch: t1221-jacoco
worktree: /home/demo/Workspaces/koopa-rs-t1221-jacoco
commits: [35cfc9c2f, eb0bfff9a, 8731ca708, 3d0679e5f, 1007b862a, f1d39771e, 32829f0ba, d4ebfe4ec, df2fe9303, dec6b286d, a1d24f667, 84ab89883, bcf0018c3, 43f968eb6]
actual_min: 478
progress: 100
batch: 306
updated: 2026-12-31 18:02
kind: code
phases: [study, design, code, unit]
---

## Brief

Split off T1189 (review 1, points 1 to 4). (1) A PERFORM not covered although its procedure was executed (STOP RUN, GOBACK, ABEND): unknown, not 0, with everything derived from it (branch, WHEN, loop, paragraph). (2) Copies keyed by class: COV-005, 013 told exactly; a class in the folder of another source. (3) What is not known is told by `coverage jacoco` and `coverage report` (number, places); the 0 stays where every copy has Java code. (4) Guide with an example before and after. Doubt: is_copied for parameterized sections.
- 2026-12-30 pm: COV-023: yes, each copy its own statement (P2). Points are written; first the table of all combinations (selfcheck/T1221-matrix.tsv).

## Time

- 2026-12-30 14:27 → 14:44 T1189 author (design; 17 min, with the return of T1211)

- 2026-12-30 14:51 → 15:07 T1189 author (design 2; 16 min)

- 2026-12-30 15:20 → 16:07 T1189 author (design 3; paused at the usage limit from about 15:22 to 15:59)

- 2026-12-30 16:11 → 16:28 T1189 author (design 4; 17 min)

- 2026-12-30 16:29 → 16:53 T1189 author (design 5, code of the record; 24 min)

- 2026-12-30 16:53 → 17:07 T1189 author (code; 14 min)

- 2026-12-30 17:17 → 17:28 T1189 author (code 2; 11 min)

- 2026-12-30 17:29 → 17:38 T1189 author (code 3; 9 min)

- 2026-12-30 22:42 → 2026-12-31 00:13 T1221 author (91 min)

- 2026-12-31 01:31 → 02:28 T1221 author (57 min)

- 2026-12-31 02:50 → 03:01 T1221 author (code round 1 fixes; 11 min)

- 2026-12-31 03:11 → 03:28 T1221 author (code round 1 fixes and tests; 17 min)

- 2026-12-31 03:29 → 03:50 T1221 author (code round 2 fixes and logs; 21 min)

- 2026-12-31 03:52 → 06:35 T1221 author (unit loop: COV-142, cut-short fix, precheck, full sweep, logs; 163 min)

## Log

- 2026-12-31 18:02 pushed with delivery 306 (main 73113778d).
- 2026-12-30 14:44 design 35cfc9c2f: design/coverage.md, COV-030 to 065; matrix (1064 lines) and proof whole. gate.py takes the design only after the study (submitted 14:27) has passed.
- Tried on raw lines of JaCoCo (selfcheck/T1221-logs/raw-lines.log): when an exception leaves a line, the condition before it and a PERFORM which came back before it are uncovered too, so the false 0 is wider than review 1 says. After a run-time error more is not known.
- Size: new estimate 5 hours (SMAP with program, COPY and hash; a new derivation; the reports; the statement of each copy in run and compiled).
- 2026-12-30 pm: size 5 h agreed; classes of an older cobaltite are refused with exit 2 and the remedy in the message: agreed.
- 2026-12-30 15:07 design round 2: 8731ca708. The runtime records the lines (tried with a throwaway copy of Cobol.java: patch.py, trial.sh, trial.log). T1248 and T1249: studies/T1221.md. New estimate for this slice: 3 hours.
- 2026-12-30 16:07 design round 3: 3d0679e5f, by the rules of the PM. Model of the rules for statements: 0 wrong of 1867 on a sample of tests/compile.
- 2026-12-30 16:28 design round 4: 1007b862a. Rows from COV-066 up are COV-100 up. Model: 0 wrong of 18422 zeros and 2917 ones on generated programs.
- 2026-12-30 16:53 design round 5: f1d39771e submitted. Code begun, not committed (patch: selfcheck/T1221-logs/code-begun.patch): the record in the Java runtime (`Cobol.Left`), its reader, the states of lines and statements (`jacoco_lines.rs`), tests. `cargo check` of cobaltite-java and cobaltite-cli green but for one warning: `places` is not used yet. No test has run; the record itself was tried by hand with javac and JaCoCo for whole, other-main, running, cut, full, dumped, excludes, two runs, no agent, no property, a file which is no record.
- Left: edges, paragraphs, sections (after the pass of the design), `--record` and the messages, `coverage_java.rs` on the new states, the guide, the sweep COV-132, a line in tests-for.tsv. For the pool: selfcheck/T1221-logs/tomorrow.sh.
- 2026-12-30 17:07 all of the code, the tests and the guide written, not committed (copy: selfcheck/T1221-logs/code-written.patch). cargo check of cobaltite-cli and cobaltite-java without warnings, docs tests 11/11. No test of the code has run: selfcheck/T1221-logs/tomorrow.sh, one command for the pool.
- After it: ai-loop.md measured again, commit, precheck, hand-over.
- 2026-12-30 17:28 code round 2: the points of T1221-review-code-1.md are corrected in the worktree, not committed (code-written.patch; that of round 1: code-round1.patch). cargo check of both crates without warnings, docs tests 11/11; full memory and static block tried by hand with their controls (controls-record.log). No test of the code has run: tomorrow.sh, which also runs the drill for the numbers of ai-loop.md.
- 2026-12-30 17:38 code round 3: P22, P23 corrected, patch renewed, tomorrow.sh unchanged but still valid. Controls: controls-record-2.log.
- 2026-12-30 22:46 T1221 author: javac -Xlint:all -Werror failed at Cobol.java:307 (auto-closeable resource lock never referenced); the lock is now released in finally. javac clean. Whole work committed 32829f0ba on t1221-jacoco. Tests started in the pool (tomorrow.sh, i-0092a60435f5f4496); progress 85 (code committed, tests not run yet).
- 2026-12-30 23:19 T1221 author: first pool run (i-0cf817116765b1558, tests-round1b.log): 7 jacoco_lines + record + coverage passed; jacoco 14/15 (classes_which_a_run_did_not_measure: bad text of Other.java not attributed to OTHER when the SMAP is of another text); unit_test 19/21 (every_jvm...: new test invocations without -XX:-UsePerfData; records_of_test_cases_in_java: javac inherited the JaCoCo agent via JAVA_TOOL_OPTIONS and added a session without a record); three_ways coverage sample 297/750 passed; drill java_batch failed because a description without [files] needs other-files = "environment". Fixes written (not committed): perf flags, javac without -javaagent:, Places.without_text attributed by class name, drill adds other-files; local check cobaltite-cli clean. Targeted pool test queued (fixes-round1.log).
- 2026-12-31 00:11 T1221 author: full sweep (tests-round1b.log) failed on 38 cases: 17 unique other-main (empty translated classes have no COBOL_LINES), cut in record.rs's deep case, run-refusal-before-start cases, a message-difference case, and JNU-095 (a nested statement's extent reached its sibling; `behind` fixes it). Fixed in d4ebfe4ec after selected cases passed (selected3.log); all targeted tests (jacoco_lines 7, record 5, jacoco 15, unit_test 21, Java suites 991) passed on it. Drill now runs both Java coverage and batch; docs/ai/ai-loop.md measured: suites 28/26/92 statements, batch 242 statements, 11 procedures, 56 branches, none different (df2fe9303). Full sweep on d4ebfe4ec running; then precheck.

- 2026-12-31 02:28 T1221 author: full sweep on i-0bdd70cc7698a390e ok: 26148 of 73421 programs compared, 0 wrong, told 0: 37696, told 1: 166113 (final-sweep2.log, copied to selfcheck/T1221-logs/suites.log). Precheck df2fe9303: commit/text/check/clippy/rules/results ok, tests red only base three_ways no_other_program_of_the_tests_has_text_before_it (fixed on main 74364d98c) and names::tests::the_runtime_uses_these_of_java_lang (fixed in dec6b286d, 1/1 green). Gate: code submitted (T1221-author); unit waits for the pass of code.
- 2026-12-31 03:28 T1221 author: code round 1 returned; answers in a1d24f667 on t1221-jacoco: docs Times table/phases/step 8 in en/zh/ja, parameterized PERFORM/function enters + design sentence + COV-141, ENTRY section in paragraph unknown, bad_text exact, sweep multiset compare, P23 three constructors, tests-for 3 files, proof lines 7/8/12/24/28. Final commit logs green: jacoco_lines 7/7, coverage 16/16, jacoco 16/16, unit_test 21/21, help 6/6, written_files 16/16, java_names 2/2, record 5/5, java lib 10/10, ir lib 21/21, sample sweep 282/750 0 wrong. Gate code resubmitted.

- 2026-12-31 03:50 T1221 author: code round 2 returned; answers in 84ab89883: Statement::enters is Vec<ProcedureId> (COV-141 two sections in one statement), class_names with Scope suffix (COV-142), proof lines 12/24/28 corrected, controls-size.log (MUT 1/2/3 fail power/divide/float), drill.log restored + drill-rerun.log (same counts, slower times under load) + docs.log 11/11 + tests.log per --test on 84ab89883: jacoco_lines 7/7, coverage 16/16, jacoco 17/17, unit_test 21/21, help 6/6, written_files 16/16, java_names 2/2, record 5/5, java lib 10/10, ir lib 21/21, sample sweep 282/750 0 wrong. Gate code resubmitted.

- 2026-12-31 06:35 T1221 author: unit loop binding done on final tip 43f968eb6: COV-142 test adds CONTINUE and asserts only one NoCode line (ENDS2 is NoText); parameterized section coverage uses its own statements (IR parameterized_sections), cut-short full sweep case fixed; precheck on 43f968eb6 commit/text/check/clippy/rules/results ok, tests red only base three_ways no_other_program (74364d98c) (precheck-base-reds.log); full COBALTITE_GOLDEN=full sweep 1 passed, 26168/73447 compared, 0 wrong (suites.log); tests.log and unit.log distinct and green on 43f968eb6 (jacoco_lines 7, coverage 16, jacoco 17, unit_test 21, help 6, written_files 16, java_names 2, record 5; unit: jacoco_lines 7, java lib 10, ir lib 21); docs.log 11/11; controls-size.log renewed. Gate unit submitted.

## Result

Commits on t1221-jacoco (tip 43f968eb6): 32829f0ba (whole T1221 work; javac blocker fixed), d4ebfe4ec (tests/sweep fixes), df2fe9303 (ai-loop numbers), dec6b286d (JAVA_LANG names), a1d24f667 (code round 1), 84ab89883 (code round 2: enters list, class_names suffix, proof), bcf0018c3 (COV-142 pins the no-code half), 43f968eb6 (parameterized section counted by its own statements; IR parameterized_sections).

Tests on final 43f968eb6: tests.log (jacoco_lines 7/7, coverage 16/16, jacoco 17/17, unit_test 21/21, help 6/6, written_files 16/16, java_names 2/2, record 5/5); unit.log distinct (jacoco_lines 7/7, java lib 10/10, ir lib 21/21); docs.log 11/11; full COBALTITE_GOLDEN=full coverage_of_java_is_that_of_run 1 passed, 26168/73447 compared, 0 wrong, told0 37728, told1 166195 (suites.log); controls-size.log three constructors red under MUT 1/2/3; precheck 43f968eb6 commit/text/check/clippy/rules/results ok, tests red only base three_ways no_other_program fixed on main 74364d98c (precheck-base-reds.log); drill.log matches docs, drill-rerun.log same counts slower under load.

Docs: docs/ai/ai-loop.md (en/zh/ja after round 1), design/coverage.md and design/cases/coverage.tsv (COV-141, COV-142), docs/execution/coverage.md and written-files earlier commits.

Open: unit review at gate (submitted); no other open item.

## Notes for others

- `cobaltite test --java` keeps no .java files, so for a suite `coverage jacoco` tells only what was executed. To tell the rest the command would have to keep its folder (an option): not in this task.
