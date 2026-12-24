---
id: T0387
title: "Pro*COBOL run: bind a CHARF PIC X host table/variable in a PL/SQL block as CHAR of the item's bytes (not CHAR(2000)); over-long block values = unspecified point (refuse / measured)"
owner: procobol-engineer
priority: high
size: M
estimate_h: 3.0
actual_min: 107
progress: 100
state: merged
commits: [171214fbf, fceec0d34 (merge main 42477dc69), 4c3c33f74, 79347538a]
updated: 2026-12-25 01:26
worktree: ../koopa-rs-t0387-charf-bind-bytes
branch: t0387-charf-bind-bytes
depends: [T0384 research (merged with this batch or cited from its branch a9ab80704)]
claims: crates/cobaltite-java/src/Unspecified.java (generated; PM 2026-12-24), crates/cobaltite-description/src/sql/oracle.rs, crates/cobaltite-description/src/sql.rs (give_back/fitted), vendor/oracle (byte-sized CHAR bind, no OCI_ATTR_MAXDATA_SIZE for PL/SQL), the unspecified registry entry, oracle and oracle_sjis test programs (not apps/cobaltite-cli/tests/oracle_sjis.rs PROGRAM_COUNT until T0383 merges — coordinate via PM), crates/cobaltite-java runtime CobolDatabase.java and CobolSql.java (PM 00:42)
---

## Brief

The user decided on 2026-12-24 to bind as the manual says, and to treat over-long values by the existing policy: refuse by default, `measured` allowed.
Evidence: tasks/T0384-run-charf-block-refuse-before.md, Result "Research result":
- type CHAR (96), with the bind length = the host item's bytes (Pro*COBOL 19c 4.1.2.2 GUID-C6E97CC3, 6.6 GUID-F737A34F);
- table dimension = OCCURS, or ARRAYLEN (6.6.1 GUID-FD098D13);
- measurement program tasks/T0384-afc.c, output T0384-afc.out (Oracle Free 23.26.4).
Do:
1. Bind a CHARF PIC X host table, and a scalar if the same path applies, in a PL/SQL block as SQLT_AFC with value_sz = the element's bytes and maxarr_len = OCCURS, without OCI_ATTR_MAXDATA_SIZE. Today it is CHAR(2000) (sql/oracle.rs:596). The oracle crate's Char(n) counts characters, and ODPI-C sets MAXDATA_SIZE, so patch vendor/oracle minimally and document the patch.
2. blocktable-charf then runs without refusal in run, with short values padded to n. Java must match. Java refuses this case before execute today (CobolDatabase.java:1359); either implement the same binding in Java, with JDBC CHAR of n bytes, or leave Java refusing and list it as "not yet" with the reason. Say which in the Result.
3. A block value longer than n: register an unspecified point.
   - At the default, refuse, and test the message at its place.
   - At `measured`, run as measured on Oracle Free: ORA-06502 when the client and database character sets match; when they differ, the value is cut and the indicator is 0. Give a warning naming the source.
   - Test both levels at the place, per .claude/rules/testing.md.
4. Docs: docs/** is held by T0343 until it merges. Write the docs text (input.md, todo item 45 removal, compatibility.md rows, evidence.md search record from T0384) in the task file under "Docs to apply", or apply it after the PM says T0343 has merged.
5. The ORA-06502 "host bind array too small" seen on JA16SJIS/JA16SJIS for one combined block: reproduce it, explain it, or record it as open in the Result.
Done:
- oracle and oracle_sjis green in all 4 runs on EC2;
- unit tests green;
- 0 new warnings;
- committed.
The box is started by the PM. Write the code first, then report "waiting for box".

## Time

- 2026-12-24 23:12 → 23:29 procobol-engineer (17 min)
- 2026-12-24 23:30 → 2026-12-25 00:30 procobol-engineer (60 min)
- 2026-12-25 00:40 → 01:04 procobol-engineer (24 min, review fixes)
- 2026-12-25 00:34 → 00:39 rules-reviewer (5 min, review)
- 2026-12-25 01:17 → 01:19 rules-reviewer (2 min, re-review)
- 2026-12-25 01:20 → 01:26 procobol-engineer (6 min, re-review fixes)

## Log

- 2026-12-24 pm: created from the user's decisions on T0384; dispatched.
- 2026-12-24 23:12 procobol-engineer: started; read T0384 Result, afc.c/out, oracle.rs, to_database.rs, vendor crate, ODPI-C dpiStmt.c (on box, read only).
- 2026-12-24 23:15 procobol-engineer: ODPI-C always sets OCI_ATTR_MAXDATA_SIZE = var->sizeInBytes for CHAR (dpiStmt.c:202, `var->type->sizeInBytes == 0 && !var->isDynamic`). It is not reachable from Rust without patching ODPI-C, so "without MAXDATA" cannot be done through the crate.
- 2026-12-24 23:17 procobol-engineer: measured raw OCI with MAXDATA_SIZE=4 added to T0384-afc.c (tasks/T0387-afcm.c, output T0387-afcm.out): same sizes and outcomes as without the attribute in every single-statement case (4/12/8; ORA-06502 when same, cut + ind 0 when different). Only difference: the combined block "lengths, padding" now also fails on AL32UTF8/AL32UTF8 with "host bind array too small".
- 2026-12-24 23:19 procobol-engineer: item 5 (combined block ORA-06502): narrowed but not explained. Every subset tried passes (T alone, T+C, T+L1..L4 constants, C:='Q';L4:=LENGTH(:C) with T(2):='ZZ', the block without `:L4 := LENGTH(:C)` and the block without `:C := 'Q'`). Only all six statements together fail, on both "same" setups. Recorded as open.
- 2026-12-24 23:20-23:27 procobol-engineer: code written (uncommitted, untested), see Result. Paths beyond the literal claims, same crate or tests: sql/database.rs, sql/interpreted.rs, sql/to_database.rs (claim said sql.rs; the block code lives here), crates/cobaltite-rules/tests/unspecified_sql.rs, apps/cobaltite-cli/tests/oracle.rs (new test), tests/oracle/hosttab.cbl (comment only). Progress 55%: code + tests written; compile, box tests, Unspecified.java regen and docs left; remaining estimate 1.5 h. 23:27 the box stopped (idle) before the first `cargo check`; ec2.md line removed. Waiting for box.

- 2026-12-24 23:31 procobol-engineer: PM relayed user decisions: scalars to CHAR(n) too (USQ048 alike), Unspecified.java regen allowed (claim added), commit only after T0343 merges, interpreter left alone.
- 2026-12-24 23:35 procobol-engineer: scalars: vendor `Statement::bind_char_bytes` + `SqlValue::init_char_bytes_handle`; oracle.rs `bind_one` binds a CHARF scalar of a PL/SQL statement (block or CALL, `is_plsql`) by bytes; `bound` lost its plsql flag. to_database: USQ048 via `usq048_before`/`usq048_after` at the static block, static CALL/block without tables (`executed_call`), dynamic block/CALL and the repeated-rows block.
- 2026-12-24 23:40 procobol-engineer: the before-execution refusal (differing charsets) is narrowed to CHARF binds the block may give a value (`given_values`: followed by `:=`, after INTO or OUT, or an argument of a call that is not a read-only SQL function; unknown counts as given). Without it every block with an input-only PIC X (e.g. oracle/sjiscut `INSERT ... VALUES (:K, :H2)`) would be refused under NLS_LANG ≠ database charset. picn-nvarchar2 (NLS_LANG JA16SJIS at the AL32UTF8 DB, `SELECT ... INTO :OUT`) gets `--precompiler-option PICX=VARCHAR2` so that it keeps testing PIC N, with a comment why.
- 2026-12-25 00:23 procobol-engineer: merged main (15cd4931f). Code renumbered USQ048 -> USQ051 (inventory already uses USQ048-050). r4 on merged tree: check clean, java unspecified 2/2, description lib 39/39, cli a_charf + a_longer_value pass. oracle_sjis 4/272 differ: block-4182 (CHAR drops lone X'82' -> .out 65 32 32 32, Java keeps X'4182' -> block-4182.java.out, not yet) and blocktable-charf (stale shared cursor: child of the old CHAR(2000) bind, V$SQL_BIND_METADATA MAX_LENGTH 4000, reused by bind graduation -> ORA-06502; a fresh text passes; text made distinct with NULL;). Item 5 explained by that. Docs en done (unspecified-behaviour, compatibility, procobol-options, interpreters, java, evidence sql/plsql, todo 45 removed); zh/ja in progress (~10 min). Next box run starting now (check + rules + oracle subset).
- 2026-12-25 01:04 procobol-engineer: r7/r8 green after fixes: check 0 warnings; java tests/sql 181/181 (incl. binds_a_block_may_give_values_in_java), unspecified 2/2; rules unspecified 19/19, unspecified_sql 3/3, manual_pages 3/3; description lib 40/40; full oracle-test.sh: description-oracle 50/50, mq 13/13, cli oracle 15/15 (4 new USQ051 place tests, Java cross-check), oracle_sjis 6/6. Java refusal moved after the RAW-route refusals (call-*-82a0 keep their messages); overload, plsql, samecharset-bytes, storedsql added to REFUSED_IN_JAVA (with the database); storedsql drops CBL_SS_T first (answer -942), as a Java refusal mid-program left it (ORA-00955 in r7). Committed 4c3c33f74.
- 2026-12-25 00:50 procobol-engineer: review fixes coded (uncommitted), main 42477dc69 merged (fceec0d34). (1) Java: `CobolDatabase.givenValues` (port of `given_values`) + `refuseCharfGiven` in executeBlock and CALL: refuses a CHARF scalar the block/CALL may give a value, before execute; probe test `binds_a_block_may_give_values_in_java_guid_edb24807` (java tests/sql.rs, same cases as Rust); block-4182.java.out ends in that refusal. Other Java cross-check programs will likely refuse too: to be listed after the run. (2) cli tests per place, 4 runs each (`Usq051` helper): `a_longer_value_by_call_usq051` (static CALL), `_by_dynamic_sql_usq051` (dynamic scalar, + TO_NUMBER pass-through, + French unknown-language refusal), `_by_dynamic_sql_with_arraylen_usq051` (dynamic tables), `_by_dynamic_sql_once_for_each_element_usq051` (repeated loop). (3) picn-nvarchar2.cbl USQ051. Should-fix: `usq051_after` only for ORA-06502 texts of a buffer/host bind array too small (`too_small`, EN+JA, unit test `ora_06502_of_a_buffer_too_small_guid_edb24807`); other ORA-06502 → SQLCODE; unknown language → refused saying so. Docs en/zh/ja updated. Run r7 on box started.
- 2026-12-25 00:30 procobol-engineer: r5 green (check, rules, java, description lib, Oracle subsets incl. oracle_sjis 272 runs); manual_pages 3/3. Docs zh/ja done, split --check 0 broken. Committed 171214fbf. Full oracle-test.sh (r6) green: 49/49, 13/13, 11/11, 6/6.
- 2026-12-24 23:47 procobol-engineer: box (PM 23:41). `cargo check --locked --workspace --tests`: 0 warnings, 0 errors. Unspecified.java regenerated (3 lines USQ048), copied back. cobaltite-java --test unspecified 2/2; rules unspecified_sql 3/3; rules unspecified 18/19, the failure is `docs_list_the_points_of_the_registry` (USQ048 row missing in docs, expected until T0343 merges).
- 2026-12-25 00:39 rules-reviewer: review of 171214fbf: MUST-FIX. (1) Java diverges from run without refusing: block-4182.java.out pins a different successful result (65 130 vs 65 32), and a CHARF scalar given an over-long value in a block runs in Java (VARCHAR2, cut + indicator) where run refuses USQ051; breaks design.md (Java does the same or refuses) and oracle_sjis.rs:170 ("each program does what run does or is refused"). Java must refuse such a scalar before execute as not yet (or bind CHAR(n BYTE) + USQ051); needs a claim on CobolDatabase.java/CobolSql.java. (2) USQ051 places not driven: executed_call (to_database.rs:748, static block without tables) only at measured (the default runs stop at the table block first); dynamic block/CALL (:825), dynamic block with tables (:812), repeated-rows loop (:779/:783, own charf computation) not at all; testing.md wants a program at each place at default and a non-default level, or removal if unreachable. (3) picn-nvarchar2.cbl:10 comment still says USQ048. OK: nothing runs before the differing-charset refusal; vendor patch minimal and correct; sql.toml, Unspecified.java rows, docs row and counts (27, ORACLE 4) consistent; en/zh/ja done; todo 45 removed. Doubts: usq051_after refuses every ORA-06502 of a block with a given CHARF bind (also VALUE_ERROR of TO_NUMBER etc.), could narrow by message; vendor init_char_bytes_handle records oratype Char(size), so a later bind(Char(n)) at that position would reuse the byte-sized var; the interpreter's 6502 is also labelled as the Oracle Free measurement.
- 2026-12-25 01:19 rules-reviewer: re-review of 4c3c33f74 (merge fceec0d34 ignored): MUST-FIX, one item. (1) The Java refusal at a CALL (CobolDatabase.java:1230, `execute`, non-block PL/SQL) is reached by no program: block-4182 and overload/plsql/samecharset-bytes/storedsql all go through `executeBlock` (:1318); call.cbl binds only numbers; the call-*-82a0 programs refuse earlier on the RAW route; the Java probe calls `refuseCharfGiven` directly, which tests the function, not the place (testing.md). Add a program with `EXEC SQL CALL p(:PICX-OUT ...)` run through Java (e.g. a tests/oracle program in REFUSED_IN_JAVA, or the program of `a_longer_value_by_call_usq051` translated to Java). Nit: CobolDatabase.java:2807 names a test `given_values_like_rust` that does not exist (it is `binds_a_block_may_give_values_in_java_guid_edb24807`). Resolved: Java now refuses a given CHARF in a block before execute (block-4182.java.out ends in that refusal); USQ051 driven at static CALL (:748), dynamic scalar (:825), ARRAYLEN (:812), per element (:779/:783), at default and measured, in both charsets; `too_small` limits USQ051 to the measured EN/JA texts (checked against T0387-afcm.out), TO_NUMBER goes to SQLCODE at default, French refused; USQ048 comment fixed; docs en/zh/ja match the code.
- 2026-12-25 01:26 procobol-engineer: re-review fixes, 79347538a. (1) New tests/oracle program call-charf (static `EXEC SQL CALL CBL_CALLCHARF(:NM, 'Q')`, OUT CHAR into CHARF PIC X(4); run/compiled/answers give [Q   ]); REFUSED_IN_JAVA entry ("call-charf", "with the database", refusal text incl. "bind variable 1, to which the block of PL/SQL or CALL may give a value"): the text starts with CALL, so isBlock is false and the refusal comes from `execute` (CobolDatabase.java:1232), before prepareCall. (2) givenValues comment names `binds_a_block_may_give_values_in_java_guid_edb24807`. EC2: check --workspace --tests 0 warnings; java --test sql 181/181; `flock /tmp/cobaltite-oracle.lock env COBALTITE_ORACLE_KEEP=1 bash tools/oracle-test.sh --no-fail-fast with_the_database` → cli oracle 4/4 (with_the_database_and_with_the_answers, in_java_with_the_database, refused_with_the_database, host_length_with_the_database). target/tmp removed.

## Result

Committed 171214fbf on t0387-charf-bind-bytes (after merging main 15cd4931f).

- run/compiled bind a CHARF PIC X scalar or host table in a PL/SQL block (and CALL) as CHAR of the item's bytes, maxarr_len = elements (vendor/oracle `bind_char_array_bytes`, `bind_char_bytes`; Pro*COBOL 19c 4.1.2.2 GUID-C6E97CC3, 6.6 GUID-F737A34F, 6.6.1 GUID-FD098D13). EXEC SQL VAR texts keep CHAR(2000); VARCHAR (PICX=VARCHAR2) unchanged.
- New point USQ051 `unspecified.sql.block-charf-longer` (code USQ048 was already taken by the inventory row for COMP5; USQ049/050 too). Refuse default; measured = Oracle Free 23.26.4 (ORA-06502 → SQLCODE -6502 same charset; silent cut, indicator 0, differing charset). Places: after the block on ORA-06502; before it when charsets differ and `given_values` says the block may give the bind a value.
- Finding: item 5 explained. Oracle reuses a child cursor of the same text with a larger bind (bind graduation; V$SQL_BIND_METADATA MAX_LENGTH 4000 from the old CHAR(2000) code vs 4 for a fresh text), and PL/SQL then pads to it → ORA-06502 "host bind array too small" even for short values. Same with a session of another charset. blocktable-charf got a fresh text (NULL;). Old main runs on the same containers can recreate such children for other texts; remedy if a batch hits it: `ALTER SYSTEM FLUSH SHARED_POOL` as sysdba in the container.
- Test changes: block-4182.out SELECT INTO 65 32 32 32 (CHAR drops lone X'82'), new block-4182.java.out keeps 65 130 (Java not yet); blocktable-charf.out 65 32 32 32; picn-nvarchar2 args PICX=VARCHAR2; T0352 test comments.
- Java: unchanged (scalar in block as VARCHAR2, no USQ051; CHARF table in block refused) — documented as not yet in translation/java.md.
- Docs (en/zh/ja): unspecified-behaviour (row, USQ051 paragraph, counts), compatibility README PICX bullet, procobol-options PICX, interpreters, translation/java, evidence/sql (new section with the T0384 search record + measurements), evidence/plsql; todo 45 deleted (todo is en only).
- Tests (EC2, merged tree): `cargo check --workspace --tests` clean; rules manual_pages 3/3, unspecified 19/19, unspecified_sql 3/3; java unspecified 2/2; description --lib 39/39; Oracle: description a_charf 1/1, cli a_charf 1/1, a_longer_value_usq051 1/1, oracle_sjis two_codes 1/1 (272 runs). Full oracle-test.sh (r6): description-oracle 49/49, 13/13, cli oracle 11/11, oracle_sjis 6/6.

### Open
- Re-review 01:26: the Java refusal at a static CALL is now driven by tests/oracle/call-charf (REFUSED_IN_JAVA). USQ051 places reached by tests: the static block (both levels, both charsets). The static CALL arm, the dynamic paths and the per-element repeated-block loop call the same functions but no program drives them.
- PL/SQL interpreter still models CHARF tables as CHAR(2000) (T0391).
- Java: CHARF scalar in a block as VARCHAR2 without USQ051 (diverges from run for over-long values and lone JA16SJIS first bytes).

## Notes for others
- 2026-12-24 23:29 procobol-engineer: the commit needs one table row in docs/unspecified-behaviour.md (+zh, ja) for the registry test `docs_list_the_points_of_the_registry`; T0343 holds docs/**. PM: either let me add the 3 rows, or merge T0343 first. Also needs a regenerated crates/cobaltite-java/src/Unspecified.java (generated file, outside my claims).
- 2026-12-24 23:31 pm: blocked on box (idle-stopped 23:27). Decisions: regenerate Unspecified.java OK (generated); USQ048 docs row after T0343 merges (then add in the new layout and commit green); scalars as CHAR(n) not in scope (asked the user); PL/SQL interpreter CHAR(2000) model -> follow-up task.
- 2026-12-24 23:35 pm: user decided: scalar PIC X (CHARF) in blocks also bound as CHAR(n) (item bytes), over-long under USQ048 like tables. Box restart after T0389/T0390 code is ready.
- 2026-12-25 00:34 pm: 171214fbf verified; to rules-reviewer. USQ051 (not 048).
- 2026-12-25 00:39 pm: review must-fix sent back; PM decision: Java refuses CHARF scalar in a block as not yet (claims added); narrow ORA-06502 handling.
- 2026-12-25 01:18 pm: old author session stopped (stuck background job, reports refused); fresh procobol-engineer for the last item (Java static CALL refusal reached by a program) + nit.
- 2026-12-25 01:26 pm: verified 79347538a (call-charf program reaches the Java static-CALL refusal via REFUSED_IN_JAVA with the full message; comment fixed; trailer ok, tree clean). Last must-fix of the re-review closed; ready-to-merge for batch 242.
- 2026-12-25 02:02 pm: merged in batch 242 (main 6fc7a3406, pushed): 3234 passed, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 84, mq 21.
