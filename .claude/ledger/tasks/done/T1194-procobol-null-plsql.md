---
id: T1194
title: "Pro*COBOL: a NULL host variable that a block only reads keeps its value"
short: "Pro*COBOL：块只读的 NULL 变量被填空格"
state: merged
priority: high
size: S
estimate_h: 2
depends: []
claims: []
branch: t1194-sql
batch: 305
progress: 100
actual_min: 339
commits: [46136c306, 8132114d8, c77d9bfe9]
updated: 2026-12-31 13:05
---

## Brief

studies/found-2026-12-30.md section 2, No. 8. Prove it first with Oracle Database Free (G9).

## Time

- 2026-12-30 18:12 → 18:31 task-investigator (study; both T1194 and T1250 in this time, 19 min)
- 2026-12-30 18:32 → 2026-12-30 18:50 feasibility-checker (check and design; T1260, T1194 and T1250 in this time)
- 2026-12-30 18:56 → 2026-12-30 19:08 feasibility-checker (designs after the return; all three in this time)
- 2026-12-30 19:16 → 2026-12-30 20:37 procobol-engineer (81 min; code; T1194 and T1260 in this time)
- 2026-12-30 22:47 → 2026-12-31 00:13 procobol-engineer (86 min; resumed after the pause; T1194 and T1260 in this time)
- 2026-12-31 01:32 → 2026-12-31 01:55 procobol-engineer (23 min; after the session restart: precheck re-run, gate submissions)
- 2026-12-31 01:55 → 2026-12-31 03:42 procobol-engineer (101 min; T1260 round 2 fixes, commits 8132114d8 and c77d9bfe9; T1194 unit loop)

## Log

- 2026-12-30 18:31 task-investigator: Study done: studies/T1194.md, 3 h in 2 slices. Database cases are done already (PHV-266, PHV-267); left: the interpreter (blanks) and SQLCODE -1405 for an empty text to a parameter IN. New finding: a prepared CALL with OUT gives nothing back (section 4). Open: web search, one program at Oracle Free, decisions 1 to 4.
- 2026-12-30 18:50 feasibility-checker: Study passed, design handed over: PCN-040 to 057 in design/procobol-calls-and-nulls.md. Est. 3 h stays (code, Java, docs). Open: one run at Oracle Free (assumption 1), web search.
- 2026-12-30 19:08 feasibility-checker: Design again (d8a1c1d5a), P19 to P21. The database is right already for an empty text (T0662); only the interpreter is left. No second compilation: it would take the answers which the block needs. Est. 2 h.
- 2026-12-30 19:16 procobol-engineer: code started, both tasks in one go, worktree koopa-rs-t1194-sql at 24a158179.
- 2026-12-30 20:37 procobol-engineer: code written with T1260, uncommitted in koopa-rs-t1194-sql: read_binds of the interpreter after its one compilation, `joined` in to_database.rs, Java by parametersOfCall; PCN-040 to 059 with their tests; guide sqlca.md in en, zh, ja.
- 2026-12-30 20:37 procobol-engineer: checked here: cargo check --tests of plsql, description, interp, java and cli with the feature oracle without warnings of ours (selfcheck/T1260-logs/check.log); docs_contents, manual_pages, design_cases green (docs.log); precheck.py text finds nothing; the Java probe of the parameters gives what the Rust test expects (java-probe.txt). NO test of the program has run: no pool. progress 70: code, tests, docs of all rows but one; run and corrections left.
- 2026-12-30 20:37 procobol-engineer: the base 5c24400ea does not compile in Java: isAlphanumeric(int) twice in CobolSql.java, from the trial merge. The second one is taken out here; every branch cut from that base has it (t1257-java, t1256-usage, t1268-places, t1193-forms, t1187-graph, t1236-names, t1269-flags, t1191-index, t1254-from, t1250-sqlda).
- 2026-12-30 20:37 procobol-engineer: a small second point of the design: PLS-00363 can be of a literal of the CALL and not of the bind variable (CALL P(1, :A), the first OUT, by a descriptor): then it is refused as "gives :A a value", though the CALL would fail by itself. No value is lost. Coded as the design says.
- 2026-12-30 20:45 procobol-engineer: code after return 1: P22 order of the sentences in sql.md in en, zh, ja; P23 PCN-068, PCN-069 and two lines in sqlca.md in three languages; P24 proof renewed. No product code changed.
- 2026-12-30 21:20 procobol-engineer: PAUSED. NOT submitted again. P22 to P24 corrected, uncommitted in koopa-rs-t1194-sql, same tree as T1260 (see there). No pool run is under way. Next: the compile check named there, then submit; it does not depend on the decision on P22 of T1260.
- 2026-12-30 22:47 procobol-engineer: resumed after the pause; 32-core pool machine i-0092a60435f5f4496 (seed c0ba18f03) up. Checking compile with tests and the docs tests in the pool, then the test list, commit, precheck, submit.
- 2026-12-30 23:14 procobol-engineer: compile check (cli with oracle) and docs tests (5+3+3) green in the pool; local-run docs and check description/java/cli green. Tests 1-7 running in the pool; after they are green commit and precheck, then submit T1194.
- 2026-12-30 23:39 procobol-engineer: first pool run green for cobaltite-plsql + cobaltite-description (111) and compile/format/rules; interp sql 3 of our failures fixed in tests: PCN-068 expected +00002 for PIC S9(4); PCN-018/034 repeated answer; guide RATE VALUE 0 in three languages; our SQLDA test needed OCCURS 1 TIMES. After that the targeted interp and Java tests pass (tests2/tests3 logs). Java sql needed the base fix of Cobol.java:307 from 32829f0ba (T1221); 5 base reds of the trial tree remain (T1192 dynamic_statements, T1212 GI x2 + with_for_one_item, flow_trace the_graph). Oracle suites running.
- 2026-12-31 00:12 procobol-engineer: commit 46136c306 in t1194-sql (both tasks). Oracle green: 9 oracle.rs tests (prepared CALL including PCN-072 to PCN-074 after the line-length/rounding test fixes, not-told, java prepare, answers, Java db, T0526, T0662, usq051, statements, samples) and the plsql suite 144 passed (both databases). Logs in selfcheck/T1194-logs (tests, unit, suites; raw oracle logs). precheck 24a158179: commit/text/check/clippy/rules ok; results red only on trial-base changes (331 programs); tests step red only on trial-base reds (T1192 dynamic_statements, T1212 GI x2 and with_for_one_item); own rows green. Submitted T1194 code at the gate.
- 2026-12-31 01:42 procobol-engineer: full precheck re-run on the new machine after the session restart; log /tmp/T1260/precheck2.log and selfcheck/T1194-logs/precheck-base-reds.log: `precheck of 46136c306 against 24a158179: FAILED: results tests (1106 s); commit ok, text ok, check ok, clippy ok, rules ok, results FAILED, tests FAILED`. results: 331 programs differ only on the trial base; tests: interp sql 502 passed, 4 failed (T1212 GI x2 and with_for_one_item, T1192 dynamic_statements), java lib names from the trial T1221/T1125 code, java sql 544 passed, 5 failed (the same four + T1192 comments password). Own tests green; precheck-base-reds.log has the full block.
- 2026-12-31 02:26 procobol-engineer: commit 8132114d8 with the T1260 round 2 fixes (shared branch; also the interpreter q-quote/non-ASCII call_block fix in interpreted.rs, tested by call_block_skips_q_quotes_and_non_ascii). T1194 unit loop: running the task's steps 1 to 13 on the commit in the pool, logs to selfcheck/T1194-logs; then submit T1194 unit.
- 2026-12-31 03:42 procobol-engineer: T1194 unit loop on 8132114d8 done: steps 1 (plsql 14, description 112), 2 (interp sql 502 passed, 4 base reds), 3 (java sql 544 passed, 5 base reds), 4 compile, 5 format, 6 guide_sqlerrd 8 and procobol_statements 4 green (flow_trace base red), 7 rules 411 passed; Oracle 8-12 all green (a_prepared_call_with_database 1, not-told 1, java prepare 1, answers 1, Java db 1, T0526 1, T0662 1, usq051 6, statements 1, samples 1); plsql 145 passed; precheck 8132114d8 vs 46136c306 red only results (331 trial base) and interp tests (4 base reds) + text (zh/ja without en), fixed by c77d9bfe9; precheck c77d9bfe9 vs 8132114d8 ok (83 s). Logs in selfcheck/T1194-logs (tests/unit/suites/precheck.log, unit-full-raw.log, precheck-base-reds.log). Submitting T1194 unit.

## Result

- Commit 46136c306 in `t1194-sql` (with T1260): a host variable which a block only reads, or gives only to a parameter IN, keeps its value with the interpreter too; `read_binds` after its one compilation, `joined` and `raw_kept` leave it as sent. A short VARRAW to a parameter IN and one item for IN and OUT of a block behave as with a database (PST-271).
- Tests: compile check with oracle, docs tests 5+3+3; cobaltite-plsql + cobaltite-description 111; targeted interp and Java sql tests; compile/format; guide_sqlerrd and procobol_statements; rules; Oracle 9 tests and plsql suite 144. Logs in `selfcheck/T1194-logs/` (`tests.log`, `unit.log`, `suites.log`, raw Oracle runs).
- Docs: sqlca.md, sql.md, interpreters.md, java.md and compatibility in en, zh, ja; design/procobol-calls-and-nulls.md, design/procobol-host-variables.md, design/cases/procobol-calls-and-nulls.tsv.
- Open: precheck `results` and `tests` are red only on base faults of the trial tree (331 results, T1192 dynamic_statements, T1212 GI x2 and with_for_one_item); log `selfcheck/T1194-logs/precheck-base-reds.log`. Note for others: the trial base fails `javac -Xlint:all -Werror` at `Cobol.java:307`; the fix of 32829f0ba (T1221) was taken in this commit.

## Run after midnight (T1194 and T1260 together)

Worktree /home/demo/Workspaces/koopa-rs-t1194-sql, code uncommitted. `R=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh; W=/home/demo/Workspaces/koopa-rs-t1194-sql`

Without a database, in this order:

1. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-plsql -p cobaltite-description'`
2. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-interp --test sql'` (rows: `a_prepared_call`, `a_host_variable_which_a_block_only_reads`, `the_guide_of_a_prepared_call`)
3. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql'` (the same rows with answers, `the_parameters_of_a_call_in_java`, `binds_a_block_may_give_values_in_java`)
4. `$R any $W 'COBALTITE_CASES=sql-oracle-prepared-call cargo test --locked --no-fail-fast -p cobaltite-cli --test compile -- --exact compiled_programs_do_what_run_does'`
5. `$R any $W 'COBALTITE_CASES=sql-oracle-prepared-call cargo test --locked --no-fail-fast -p cobaltite-cli --test format -- --exact the_programs_of_the_compile_tests_run_the_same'`
6. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test guide_sqlerrd --test flow_trace --test procobol_statements'`
7. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-rules'`

First of all with Oracle, before the tests 8 to 13 (P21, P22 of T1260; nothing is coded for either answer):

`$R any $W 'until [ -e /run/oracle-ready ]; do sleep 2; done; sudo docker exec -i cobaltite-oracle sqlplus -s -L COBALTITE/COBALTITE@//localhost:1521/FREEPDB1 < design/probes/procobol-calls/questions.sql'`, the output into design/probes/procobol-calls/questions.txt.

- 071, a parameter of a strong REF CURSOR type given SYS_REFCURSOR:
  - "strong ..., variables" compiles, and "strong IN, expression" too: the question tells it. PCN-071 becomes ok with a Java test; sql.md:424, docs/using/input/databases.md and design/procobol-host-variables.md:69 lose "a cursor variable of a strong type" as an exception.
  - It does not compile (PLS-00306): evidence/plsql.md:696 holds only for what it measured. In Java modeOf gives NOT_COMPILED, and a CALL with a value beside such a cursor would stop after it ran: back to the design, as UNKNOWN before the CALL (refused before it runs, with the block) where a cursor variable is among the bind variables.
- 072, DECODE or VSIZE in a CALL ("TWO ran with" is printed, or an error):
  - The CALL gives an error: NotCompiled is right, PCN-072 becomes ok with its SQLCODE.
  - The CALL runs: NotCompiled is wrong for it, and a descriptor or Java stops after it ran: back to the design. A CALL whose question fails with PLS-00204 would be Unknown (refused before it runs).

With both Oracle databases, once 1 to 7 are green. Each command begins with `until [ -e /run/oracle-ready ]; do sleep 2; done;`:

8. `$R any $W 'until [ -e /run/oracle-ready ]; do sleep 2; done; COBALTITE_ORACLE_SUITES=oracle tools/oracle-test.sh a_prepared_call_with_the_database_6_16_9_22'`
9. The user without the right to DBMS_SQL: `… COBALTITE_ORACLE_SUITES=oracle tools/oracle-test.sh parameters_of_a_call_which_the_database_does_not_tell_9_23`. It is CBL_PLAIN of tools/oracle-pdb.sh; the programs make a package DBMS_SQL in its schema after PREPARE, which hides that of SYS, so no other user is needed. PCN-031 and PCN-064 make one whose PARSE fails.
10. `… tools/oracle-test.sh prepare_in_java_needs_dbms_sql_9_14` (shares the package, now behind one lock)
11. `… tools/oracle-test.sh with_the_database_and_with_the_answers` and `… in_java_with_the_database` (precall, call, stored, hostnull-in; whole, as raw_reads and CALL of Java changed)
12. `… tools/oracle-test.sh a_raw_in_a_block_or_call_t0526`, `an_empty_text_which_a_block_only_reads_t0662`, `usq051`, `statements_of_pro_cobol`, `samples_of_the_guide`
13. The interpreter against Oracle: `… COBALTITE_ORACLE_SUITES=plsql tools/oracle-test.sh`

Then commit, `tools/dev/precheck.sh 24a158179` in the pool, logs to selfcheck/T####-logs.

What to look at first when red:

- call.jdbc.out and stored.jdbc.out are worked out from the form of the other .jdbc.out files, not measured: Java refused both programs before.
- pcn-023 of the database: Oracle and the JDBC driver with a comment before CALL and behind it.
- PCN-052 in Java, and pcn-037 (DATE and VARRAW of a CALL in Java).
- PIC N against the literal N"new".
- 2026-12-31 13:05 pm: merged in main b5e9126f3; batch 305 pushed (full test pm-20261231-105428 green; ODBC 37+99; release cost test ok; precheck rc=0 on afc8804a5).
