---
id: T1260
title: "Pro*COBOL: a prepared CALL P(:A) with OUT gives nothing back, SQLCODE 0"
short: "Pro*COBOL：预编译的 CALL 取不回 OUT 参数"
state: merged
priority: high
size: M
estimate_h: 4
depends: []
claims: []
branch: t1194-sql
batch: 305
progress: 100
actual_min: 392
commits: [46136c306, 8132114d8, c77d9bfe9, 92056d31f]
updated: 2026-12-31 13:05
---

## Brief

Found by the study of T1194: tried with the interpreter; database and Java by reading. EXECUTE USING, OPEN USING, DESCRIBE BIND, methods 2 to 4.

## Time

- 2026-12-30 18:32 → 2026-12-30 18:50 feasibility-checker (check and design; T1260, T1194 and T1250 in this time)
- 2026-12-30 18:56 → 2026-12-30 19:08 feasibility-checker (designs after the return; all three in this time)
- 2026-12-30 19:12 → 2026-12-30 19:14 feasibility-checker (second return; T1260 and T1250 in this time)
- 2026-12-30 19:16 → 2026-12-30 20:37 procobol-engineer (81 min; code; T1194 and T1260 in this time)
- 2026-12-30 22:47 → 2026-12-31 00:13 procobol-engineer (86 min; resumed after the pause; T1194 and T1260 in this time)
- 2026-12-31 01:32 → 2026-12-31 01:55 procobol-engineer (23 min; after the session restart: precheck re-run, gate submissions)
- 2026-12-31 01:55 → 2026-12-31 03:42 procobol-engineer (101 min; T1260 round 2 fixes, commits 8132114d8 and c77d9bfe9; T1194 unit loop)
- 2026-12-31 03:42 → 2026-12-31 04:08 procobol-engineer (26 min; T1260 unit return: OPEN USING in check/lint/graph, commit 92056d31f, resubmitted T1260 code)
- 2026-12-31 04:08 → 2026-12-31 05:23 procobol-engineer (75 min; T1260 unit loop on 92056d31f)

## Log
- 2026-12-30 18:50 feasibility-checker: Study written and handed to its check (studies/T1260.md): without connect the CALL is not executed at all. Design PCN-001 to 026 is written (9c0e8bb87), but gate.py takes it only after another agent passes the study. Est. 3 h. Code before T1194, same functions.
- 2026-12-30 19:08 feasibility-checker: Design again after the return (d8a1c1d5a), points P13 to P17: Java asks the mode of a parameter before a CALL; CHARF for OUT in Java is not yet. Est. 4 h, Java included.
- 2026-12-30 19:14 feasibility-checker: Design after the second return, 24a158179: a failed question is told apart from a failed CALL (user without DBMS_SQL): PCN-060 to 065.
- 2026-12-30 19:20 review, binding for the code: ask the probe `BEGIN NULL; END;` once for each connection, not for each bind. PCN-060 to 064 need a user without EXECUTE on DBMS_SQL; without one in the pool a stand-in `Database` which gives ORA-06550 to every question, and the rows say so.
- 2026-12-30 19:16 procobol-engineer: code started, both tasks in one go, worktree koopa-rs-t1194-sql at 24a158179.
- 2026-12-30 19:19 procobol-engineer: DESIGN POINT, not decided by me: PCN-012 expects USQ125 for 'CALL P_N(:A,:B)' USING :N, :N with A IN and B OUT. PST-271 (ok, Oracle), one_value (to_database.rs:2040) and "Only read" of the same page give the value of B: a place-holder which is only read gives none. USQ125 is right only for two which are written (PST-272). The row stays open without a test; the code follows PST-271, as is_taken is not changed.
- 2026-12-30 20:37 procobol-engineer: code written with T1194, uncommitted in koopa-rs-t1194-sql: PCN-001 to 039 and 060 to 065 but PCN-012, with their tests; guide databases.md (a prepared CALL) in en, zh, ja.
- 2026-12-30 20:37 procobol-engineer: checked here: cargo check --tests of plsql, description, interp, java and cli with the feature oracle without warnings of ours (selfcheck/T1260-logs/check.log); docs_contents, manual_pages, design_cases green (docs.log); precheck.py text finds nothing; the Java probe of the parameters gives what the Rust test expects (java-probe.txt). NO test of the program has run: no pool. progress 70: code, tests, docs of all rows but one; run and corrections left.
- 2026-12-30 20:37 procobol-engineer: the base 5c24400ea does not compile in Java: isAlphanumeric(int) twice in CobolSql.java, from the trial merge. The second one is taken out here; every branch cut from that base has it (t1257-java, t1256-usage, t1268-places, t1193-forms, t1187-graph, t1236-names, t1269-flags, t1191-index, t1254-from, t1250-sqlda).
- 2026-12-30 20:37 procobol-engineer: a small second point of the design: PLS-00363 can be of a literal of the CALL and not of the bind variable (CALL P(1, :A), the first OUT, by a descriptor): then it is refused as "gives :A a value", though the CALL would fail by itself. No value is lost. Coded as the design says.
- 2026-12-30 20:40 procobol-engineer: PCN-012 as decided by the PM: N has the value of B, SQLCODE 0; two parameters OUT are USQ125. Row corrected, tests in cases.rs (interpreter: EXECUTE, OPEN, static; answers) and oracle.rs (pcn-012, pcn-012-open, pcn-012-two); no product code changed. 6fa19ec44 cherry-picked as 1b3d14397, my own removal is gone from the diff.
- 2026-12-30 20:45 procobol-engineer: code after return 1: P19 mode_of and modeOf ask with a variable for each bind after PLS-00363 too, step 2 and 4 of the design page corrected, PCN-066; P18, P20, P24 told in the guide in en, zh, ja, PCN-067; P21, P22 rows PCN-071, PCN-072 unsettled, questions in design/probes/procobol-calls/questions.sql; P23 PCN-070, two connections in Rust, Java's Jdbc at CONNECT; P25 proof renewed. The Java probe ran here (selfcheck/T1260-logs/java-probe.txt).
- 2026-12-30 21:20 procobol-engineer: PAUSED. NOT submitted again. Everything uncommitted in koopa-rs-t1194-sql on 1b3d14397 (47 files), P18 to P25 corrected.
  - The tree before the P21 change compiled with its tests in the pool (~/.cobaltite/scratch-moved/T1260-code/pool-check.log, "check exit 0"); docs tests were 11/11 before it (docs2.log).
  - P21 measured (design/probes/procobol-calls/questions.txt): a strong cursor parameter takes SYS_REFCURSOR, IN and OUT are told. PCN-071 is ok with three programs in oracle.rs; the exception is out of sql.md (en, zh, ja) and design/procobol-host-variables.md. NOT compiled since: the pool run was lost with its machine (pool-check2.log), none is under way.
  - P22 measured: CALL P(DECODE(1, 1, 2), :A) runs, its question has PLS-00204. So NotCompiled is wrong there: with a descriptor, or a value in Java, the CALL is refused after it ran. PCN-072 is a defect. A design decision, not coded: PLS-00204 as Unknown (refused before it runs; the block is no remedy there, as PL/SQL has no DECODE: write CASE), or a question which parses the CALL itself (not measured).
  - Next: `bash` the two commands in the pool: cargo check --locked --tests -p cobaltite-cli --features cobaltite-cli/oracle, and cobaltite-rules --test docs_contents --test manual_pages --test design_cases; proof line P21 P22 renewed; the decision on P22; then submit.
- 2026-12-30 22:47 procobol-engineer: resumed after the pause; 32-core pool machine i-0092a60435f5f4496 (seed c0ba18f03) up. Checking compile with tests and the docs tests in the pool. P22 decision of the PM: measure at Oracle whether asking by parsing the CALL itself tells the modes; if not, PLS-00204 is Unknown (refused before the CALL runs) with CASE as the remedy.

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
- 2026-12-30 20:37 PM: PCN-012 as PST-271 has it: one host variable at an IN and an OUT parameter gets the OUT value, SQLCODE 0; USQ125 only for two OUT parameters. The row is corrected by the coder with a test.
- 2026-12-30 23:14 procobol-engineer: compile check (cli with oracle) and docs tests (5+3+3) green in the pool (log /tmp/T1260/check-docs.log); local-run docs and check description/java/cli green with Java runtime. P22 measured (design/probes/procobol-calls/call-parse.txt): parsing the SQL CALL itself does not tell the modes: DBMS_SQL.PARSE accepts a literal at OUT, a wrong name and a wrong number of arguments, and expressions at OUT give ORA-06577, not PLS-00363. So per the PM decision PLS-00204 is Unknown/UnknownSqlOnly, refused before the CALL runs with CASE as the remedy: descriptor (CASE + USING host variables), raw_reads for a NULL text or short VARRAW (CASE), Java value (CASE) and Java CHARF (CASE + block). PCN-072 to PCN-074; design, case table, guide en/zh/ja, compatibility, java.md; tests 1-7 running in the pool.
- 2026-12-30 23:39 procobol-engineer: first pool test run: cobaltite-plsql + cobaltite-description 111 passed (unit tests of mode_of, raw_reads with DECODE green); compile and format tests green; cobaltite-rules green; interp sql 498 passed, 8 failed: 3 ours (PCN-018/034 answer consumed also by DESCRIBE INPUT: test needs repeat=true; PCN-068 expectation had one zero less; guide example RATE without VALUE 0 invalid before the CALL) and 5 base reds of the trial tree (T1192 dynamic_statements, T1212 GI ambiguous x2 + with_for_one_item, and our SQLDA test missing OCCURS 1 TIMES). Java sql failed on base Cobol.java:307 (javac -Xlint:try unused lock, fixed in 32829f0ba of T1221), applied that fix here; after fixing the tests, the 3 cases tests and the Java probe pass (targeted pool run). Base reds remaining on the trial base: dynamic_statements, GI ambiguous x2, with_for_one_item, flow_trace the_graph_has_what_the_runs_show. Oracle suites running.
- 2026-12-31 00:12 procobol-engineer: commit 46136c306 in t1194-sql (both tasks). Test fixes after the first Oracle run: pcn-072-charf-case line had text past column 72 (split); pcn-037 expected 1.55 for the DISPLAY item where a DISPLAY without SIGN LEADING SEPARATE rounds 1.555 to 1.56 (the COMP-3 item cuts to 1.55), row corrected. Oracle green: a_prepared_call_with_the_database_6_16_9_22 (with PCN-072 to PCN-074), parameters_of_a_call_which_the_database_does_not_tell_9_23, prepare_in_java_needs_dbms_sql_9_14, with_the_database_and_with_the_answers, in_java_with_the_database, a_raw_in_a_block_or_call_t0526, an_empty_text_which_a_block_only_reads_t0662, usq051, statements_of_pro_cobol, samples_of_the_guide, and the plsql suite 144 passed. Logs in selfcheck/T1260-logs. precheck 24a158179: commit/text/check/clippy/rules ok; results red only on trial-base changes (331); tests step red only on trial-base reds; own rows green. Submitted T1260 code at the gate.
- 2026-12-31 01:42 procobol-engineer: full precheck re-run on the new machine after the session restart; log /tmp/T1260/precheck2.log and selfcheck/T1260-logs/precheck-base-reds.log: `precheck of 46136c306 against 24a158179: FAILED: results tests (1106 s); commit ok, text ok, check ok, clippy ok, rules ok, results FAILED, tests FAILED`. results: 331 programs differ only on the trial base; tests: interp sql 502 passed, 4 failed (T1212 GI x2 and with_for_one_item, T1192 dynamic_statements), java lib names from the trial T1221/T1125 code, java sql 544 passed, 5 failed (the same four + T1192 comments password). Own tests green; precheck-base-reds.log has the full block.
- 2026-12-31 02:26 procobol-engineer: code returned round 2; P26 to P29 corrected, commit 8132114d8 on t1194-sql. P26: interpreters.md en/zh/ja and design/plsql-interpreter-database.md say program-level EXECUTE IMMEDIATE of a CALL runs it, only inside a block refused. P27: A prepared CALL in databases.md en/zh/ja qualifies the DECODE rows, bullet and changed-program rows with a database and says that with plsql = interpreter the CALL runs and gives ORA-06550 PLS-00204 (SQLCODE -6550); sql.md zh/ja qualify the database; every row names its backend; design/procobol-calls-and-nulls.md and procobol-host-variables.md likewise. P28: design line 63 says blocks and CALL in Java. P29: cause lines of both rounds in T1260-code.tsv and P26-P29 lines; tests PCN-072/PCN-073 with the interpreter in cases.rs; doubt fixes in interpreted.rs call_block/bind_order (q'[...]', non-ASCII tails) + unit test. tests4 green: description 112, interp prepared 1, guide 1; docs/text precheck green. Full T1194 unit list and precheck 46136c306 running in the pool.
- 2026-12-31 03:42 procobol-engineer: T1260 code round 3 PASSED at the gate. Full test list on 8132114d8: steps 1-13 as for T1194 (description 112, Oracle 10 tests green, plsql 145 green); precheck 8132114d8 vs 46136c306 red only results (331 base), interp tests (4 base reds) and text (zh/ja without en); commit c77d9bfe9 adds the English sql.md sentence with the interpreter clause so zh/ja match, precheck c77d9bfe9 vs 8132114d8 ok (83 s). Logs in selfcheck/T1260-logs; submitting T1260 unit.
- 2026-12-31 04:00 procobol-engineer: T1260 unit returned to code: flow_trace the_graph_has_what_the_runs_show failed at sql-oracle-prepared-call.cbl line 111 OPEN C1 USING :V:I of a prepared CALL: check/lint/graph took OPEN USING as read only. Fixed in embedded.rs (opened_using, declared_prepared_cursor) and uses.rs (cursor_statements, executed statement by OPEN cursor; ancestor executeUsing or inputUsing gives Any/in_out only for Pro*COBOL/OpenESQL prepared block or CALL which gives); tests/uses.rs row host_variables_of_a_prepared_call_opened_by_open_using; matrix check/graph rows; proof reader/valid/control lines; design sentence precise. Running uses + flow_trace and precheck in the pool.
- 2026-12-31 04:08 procobol-engineer: commit 92056d31f; pool uses 54/54 and flow_trace 48/48 green; precheck 92056d31f vs c77d9bfe9: commit/text/check/clippy/rules/tests ok, results red only 331 trial-base programs; logs selfcheck/T1260-logs (unit-return-tests.log, precheck-open-using.log). Resubmitted T1260 code at the gate.
- 2026-12-31 05:23 procobol-engineer: T1260 code round 4 PASSED. Full unit loop on 92056d31f: STEP0 semantics uses 54; STEP1 description 112/plsql 14+24+2+15+7+33+4; STEP2 interp sql 502 passed, 4 trial-base reds; STEP3 java sql 544 passed, 5 trial-base reds; STEP4 compile 1; STEP5 format 1; STEP6 guide_sqlerrd 8, flow_trace 48, procobol_statements 4; STEP7 rules 411; Oracle steps 8-13 all green (steps 8-11a on 92056d31f before the Spot machine went away; 11b-13 rerun green on the next machine; plsql 145); precheck 92056d31f vs c77d9bfe9 commit/text/check/clippy/rules/tests ok, results red only 331 trial-base. Logs distinct: selfcheck/T1260-logs tests.log (92056d31f), unit.log, suites.log, precheck.log, unit-92056d31f-raw.log. Submitting T1260 unit.

## Result

- Commit 46136c306 in `t1194-sql` (with T1194): a prepared CALL gives its values back by EXECUTE USING, OPEN USING, DESCRIBE BIND and answers, with a database, the interpreter and Java. The parameter of each bind is asked before a descriptor or in Java; a literal at OUT gives NotCompiled and the database SQLCODE; a user without DBMS_SQL is told once per connection; a CALL which succeeds after NotCompiled is refused saying it ran.
- Commit 8132114d8 (review round 2): P26 to P29: program-level EXECUTE IMMEDIATE of a CALL runs (only inside a block refused) in interpreters.md en/zh/ja and design/plsql-interpreter-database.md; A prepared CALL in databases.md en/zh/ja qualifies the DECODE rows, bullet and changed-program rows with a database and says that with plsql = interpreter the CALL runs and gives ORA-06550 PLS-00204 (SQLCODE -6550), sql.md zh/ja and the design page likewise; design "Only read" names blocks and CALL in Java; cause lines of both rounds in the proof; PCN-072/PCN-073 interpreter tests; doubt fixes in call_block/bind_order (q'[...]', non-ASCII) with unit test.
- Commit 92056d31f (unit return): OPEN ... USING of a prepared block or CALL is set or used in check, lint and graph (embedded.rs opened_using/declared_prepared_cursor, uses.rs cursor_statements and ancestor inputUsing), queries and other precompilers read only; tests/uses.rs row; design Parts sentence and T1260 matrix check/graph rows. Tests: uses 54 passed, flow_trace 48 passed; precheck 92056d31f vs c77d9bfe9 commit/text/check/clippy/rules/tests ok, results red only 331 trial-base programs.
- P21: a strong cursor variable is SYS_REFCURSOR in the question (measured: design/probes/procobol-calls/questions.txt).
- P22: parsing the SQL CALL itself tells no modes (design/probes/procobol-calls/call-parse.txt: DBMS_SQL.PARSE accepts a literal at OUT, a wrong name and a wrong number of arguments); PLS-00204 is Unknown/UnknownSqlOnly, refused before the CALL runs, with CASE as the remedy: descriptor (CASE and USING host variables), raw_reads (CASE), Java value (CASE) and Java CHARF (CASE and block). PCN-072 to PCN-074.
- Tests: description 111 (mode_of, raw_reads with DECODE); targeted interp and Java sql tests including the Java probe; compile/format; guide_sqlerrd and procobol_statements; rules; Oracle `a_prepared_call_with_the_database_6_16_9_22` (with PCN-072 to PCN-074), `parameters_of_a_call_which_the_database_does_not_tell_9_23`, `prepare_in_java_needs_dbms_sql_9_14`, `with_the_database_and_with_the_answers`, `in_java_with_the_database`, `a_raw_in_a_block_or_call_t0526`, `an_empty_text_which_a_block_only_reads_t0662`, `usq051`, `statements_of_pro_cobol`, `samples_of_the_guide`, and plsql suite 144. Logs in `selfcheck/T1260-logs/`.
- Docs: databases.md, sql.md, compatibility, translation/java.md in en, zh, ja; design/procobol-calls-and-nulls.md, design/procobol-host-variables.md, design/cases/procobol-calls-and-nulls.tsv.
- Open: precheck `results` and `tests` red only on base faults of the trial tree; log `selfcheck/T1260-logs/precheck-base-reds.log`. The trial base needs the Cobol.java lock fix of 32829f0ba (taken here).
- 2026-12-31 13:05 pm: merged in main b5e9126f3; batch 305 pushed (full test pm-20261231-105428 green; ODBC 37+99; release cost test ok; precheck rc=0 on afc8804a5).
