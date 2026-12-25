---
id: T0551
title: "Pro*COBOL: size a text bind to its value, so texts over 8191 characters run instead of being refused"
owner: procobol-engineer
priority: high
size: M
estimate_h: 1.2
actual_min: 91
progress: 100
state: ready-to-merge
worktree: ../koopa-rs-t0551-size-text-bind
branch: t0551-size-text-bind
depends: T0533 T0535
claims: crates/cobaltite-description/src/sql/oracle.rs (bind sizing, TEXT_BIND), Java Jdbc/CobolDatabase bind sizing
commits: [cae454de2, b3a648d1b, 2e65eb9f2, fd353cc73]
---

## Brief

T0533 refuses a text host value longer than Cobaltite's fixed 8191-character client bind. The bind size is Cobaltite's own choice: OCI 19c GUID-2A4C92CD leaves it to the program, and Pro*COBOL sends a long VARCHAR. So valid code is refused, which makes this high.

Size each text bind to its value, up to the limit of the Oracle type, so the refusal is left only where Oracle itself has a limit. Apply this on every path: execute, block, RETURNING, OPEN, batch, and Java. Remove the T0533 refusals that become unreachable, together with their tests, or keep them only at the real Oracle limits with tests at those places.

Done means:
- Oracle tests show texts over 8191 characters running in run and Java on every path.
- Docs updated in en/zh/ja.
- 0 warnings; commit only green.

Raw estimate 3.5 h × factor 0.33 ≈ 1.2 h.

## Time
- 2026-12-25 19:43 → 2026-12-25 20:31 procobol-engineer (48 min)
- 2026-12-25 20:32 → 2026-12-25 20:37 reviewer (5 min, review)
- 2026-12-25 20:36 → 2026-12-25 20:42 procobol-engineer (6 min)
- 2026-12-25 21:15 → 2026-12-25 21:40 procobol-engineer (28 min)
- 2026-12-25 20:42 → 2026-12-25 20:45 reviewer (3 min, re-review)
- 2026-12-25 21:41 → 2026-12-25 21:50 reviewer (9 min, re-review of merge 2e65eb9f2)
- 2026-12-25 23:14 → 2026-12-25 23:19 procobol-engineer (5 min)
- 2026-12-25 23:19 → 2026-12-25 23:27 procobol-engineer (wait for EC2 not counted, 4 min)

## Log
- 2026-12-25 19:43 procobol-engineer: started; read T0533 result, oracle.rs bind sizing, Java Jdbc fits/cutGiven/wrapped.
- 2026-12-25 19:56 procobol-engineer: code: oracle.rs text_chars (8191 chars where they fit, else floor(32767/widest), else dynamic), bound sizes Text and National, fits removed, cut_given/national_given/failed_block per-bind sizes, batch set_type per column; Java textChars/sizes/textType(k)/plsqlBytes, fits+tooLongText removed. cli test a_text_bind_sized_to_its_value_guid_2a4c92cd (measuring first). Open: host-table elements of a block stay VARCHAR2(8000) (TABLE_TEXT, measured T0535), interpreter text_bind does not follow grown binds. progress 45 (code written, unmeasured).
- 2026-12-25 20:09 procobol-engineer: measured on Oracle Free (US7ASCII client, AL32UTF8 db): 9000/32767 run in run+Java on all paths; >32767 bytes = LONG: SQL ORA-01461 (insert, returning, open, batch) both, CLOB insert ok both, block/give 40000 run ok but Java ORA-06502; PIC N 33000 SQL: run ORA-01461, Java ok (NCLOB); nblock 33000 run ok, Java 6502. Java now refuses (Jdbc.sendable) text >32767 in block/CALL and PIC N >32764 UTF-8, before sending. Test pinned. Docs en/zh/ja (interpreters.md, compatibility). Full check + unit + oracle-test.sh running. progress 75.

- 2026-12-25 20:36 reviewer: cae454de2 RETURN, must-fix: (1) Java refusal places not reached by a test: CobolDatabase.java:1719 (executeBlock; block/give go through execute():1655, which refuses first; add blocktable 40000 to java_refused), and the national refusal via executeMany:1983, returning:2032, open:2138 (only execute's site is reached; add national >32764 cases for table/returning/open at default and unguaranteed). (2) docs/unspecified-behaviour.md:772-776 and :783-786 (en/zh/ja) still say the database path binds a fixed VARCHAR2/NVARCHAR2 of 8191 chars and USQ056 starts above 8190 bytes in US7ASCII; now the threshold is per bind (give 9000 no longer the point) and a text/PIC N over 32767/32764 bytes is dynamic and never the point. Checked OK: fits/too_long_text/tooLongText and the old test gone, no doc cites them; text_chars Rust==Java, unit-tested; batch set_type = max chars per column, before the first row; Java refusals run before connection(); GUID-2A4C92CD supports a program-chosen size, sizes measured (US7ASCII) and the ODPI-C 32767 limit stated. Doubts: sizing by value under-sizes OUT binds of a VARCHAR host variable with a short current length (Pro*COBOL 10.2 4-21 binds the declared length), so differing-charset blocks still hit USQ056; grown non-dynamic branch (JA16SJIS/UTF8 clients, plsqlBytes formula, Java VARCHAR2(32766 BYTE)) unmeasured = open (3)/T0570.

- 2026-12-25 20:40 procobol-engineer: review fixes: (1) java_refused gains blocktable 40000 (executeBlock), ntable/nreturning/nopen at 33000 (executeMany, returning, open), each default + unguaranteed; (2) docs/unspecified-behaviour.md USQ056/USQ068 en/zh/ja rewritten for per-bind sizes and dynamic buffers. Doubt 1 (IN OUT VARCHAR by declared length, 10.2 p. 4-21): not small: database::Bind carries only the value and kind, no declared length; adding it changes Bind and every producer (cobaltite-interp executing, plsql-base Bind, Java Bind, Interpreted), outside the claims. Today a value that fits 8191 chars keeps the measured 8191-char bind, so only a VARCHAR whose current value is over the 8191-char bind and which a block lengthens is affected. Needs a task (PM).
- 2026-12-25 20:45 reviewer: re-review b3a648d1b: must-fix (1) closed: java_refused reaches executeBlock (blocktable 40000, bind 2), executeMany (ntable), returning (nreturning), open (nopen) at default and unguaranteed, run outcome pinned next to each; author log 20:42 shows the test 1/1 and 0 warnings. Must-fix (2) closed in substance: USQ056/USQ068 en/zh/ja describe per-bind sizes, per-bind thresholds (8190/32766 in US7ASCII) and dynamic buffers never the point. One remaining nit, must-fix (trivial): docs/ja/unspecified-behaviour.md USQ056 paragraph has "しかしPL/SQL" with no half-width space (CJK spacing rule); everything else PASS.

- 2026-12-25 21:25 procobol-engineer: merging t0541-raw-varraw (0c3c60641, no rebase): conflicts were main-vs-t0541 registry/doc counts (USQ076+USQ068 vs USQ078): union, counts recomputed from base 0275ebe50 (points 332, USQ 50, SQL 27, rows 568, unknown 518). Measured JDBC (new cli test the_text_binds_of_the_jdbc_driver_ora_17157, ojdbc11, Oracle Free): ORA-17157 only for setFixedCHAR at >=32767 chars (32766 ok) in SQL, LONG, CLOB and block; setString/setCHAR/setCharacterStream take 40000 (SQL gives ORA-1460 beyond 32767, LONG/CLOB/block ok); setNString 40000 ok in SQL (NCLOB). So T0544's Java refusal narrowed to CHARF via setFixedCHAR with >32766 chars (indminus2-long still refused, message 'the CHARF text ...'); docs java.md/sql.md/compatibility en/zh/ja corrected. Checks + full oracle-test.sh (KEEP=1, JA16SJIS) running.
- 2026-12-25 21:50 reviewer: re-review merge 2e65eb9f2 (t0541-raw-varraw 0c3c60641 into t0551): PASS. Narrowed Java refusal (CobolDatabase.bind, fixed branch: CHARF outside PL/SQL, length > 32766, before setFixedCHAR) matches the_text_binds_of_the_jdbc_driver_ora_17157 (17157 only setFixedCHAR at 32767/40000; setString/setCHAR/setCharacterStream bind 40000 in LONG/CLOB/block); reached by indminus2-long (PIC X(32768), default PICX=CHARF, message checked) in REFUSED_IN_JAVA at the default level, as T0544 had it (a not-yet refusal, no policy point, so no other level needed); not weakened: indminus2/indminus2-long .out/.toml kept, only the refusal text changed. fn-name union holds in tests/oracle.rs (+the new probe), unspecified_sql.rs, interp sql/cases.rs, java tests/sql.rs; no conflict markers; registry union USQ068/USQ076/USQ078, counts 332/USQ 50/SQL 27 pinned by unspecified_sql (author: rules 15+21 passed). T0551 sendable unchanged. Docs java.md, sql.md, compatibility en/zh/ja agree (CHARF, >32766, setFixedCHAR, T0551 measurement). Author EC2 run 21:40: check 0 warnings, cli oracle 33 incl. the probe, all passed.
- 2026-12-25 23:18 procobol-engineer: merged origin/main 8dbffacf6 into the worktree (uncommitted, merge in progress): 8 conflicts (Unspecified.java, unspecified_sql.rs, sql.toml, docs unspecified-behaviour en/zh/ja, compatibility zh/ja) taken from merge-1225v-with-t0551; non-ledger tree == merge-1225v-with-t0551, .claude == origin/main. Cause of the failure: not a defect of the OPEN. OPEN C1 with a 40000-byte text is ORA-01461 from Oracle (SQL takes a bind over 32767 bytes as a LONG; measured 20:09, same as insert/returning/table 40000), which leaves C1 not open; the old expectation (FETCH then ORA-01001) predates USQ077 (T0552), which now refuses FETCH of a cursor whose OPEN failed by default (sql.rs:2779, CobolSql.java:5940). Test fix (oracle.rs a_text_bind_sized_to_its_value_guid_2a4c92cd): open 40000 (run+Java) and nopen 33000 (run; Java refuses before, T0551 sendable) moved to a failed_open block: default = stdout BEFORE, non-zero exit, stderr "FETCH Cn INTO :N, as the cursor Cn is not open: it was not opened, or its OPEN failed" + "USQ077 unspecified.sql.closed-cursor-statement", no row; USQ077=unguaranteed = FETCHED 0, AFTER -000001001, warning USQ077. This also reaches the "OPEN failed" place of USQ077 with a real database (only the mock reached it before: interp sql/cases.rs:5173). Docs unchanged (no T0551 doc spoke of the FETCH). progress 90 (code written, untested). Needs: box -- run: ec2.sh t0551-size-text-bind check --locked --workspace --tests; java --test sql; rules --test unspecified_sql --test unspecified --test manual_pages; tools/oracle-test.sh (KEEP=1) for cli oracle (a_text_bind_sized_to_its_value_guid_2a4c92cd, statements_on_a_closed_cursor_usq077) + description. Commit the merge only after green.
- 2026-12-25 23:27 procobol-engineer: EC2 (box up by PM): check --workspace --tests 0 warnings; java sql 247 + unspecified 2; rules unspecified_sql 16, unspecified 21, manual_pages 3; oracle-test.sh task slot KEEP=1: description 75+13, cli oracle 36/36 (incl. a_text_bind_sized_to_its_value_guid_2a4c92cd, statements_on_a_closed_cursor_usq077), oracle_sjis 8 (JA16SJIS not started, skipped inside). Committed fd353cc73 (merge + test fix). target/tmp removed; ec2.md line removed, box left up (merge test running).
- 2026-12-25 23:30 reviewer: re-review merge fd353cc73 (origin/main 8dbffacf6 into t0551): PASS. Non-ledger tree == merge-1225v-with-t0551 except the oracle.rs test change; .claude == main; sql.toml, unspecified_sql.rs, Unspecified.java == main (USQ077/USQ078 kept); USQ inventory 52 is right (tsv: 8 oracle-free + 44 oracle-free? of 73; main's 53 was wrong), zh/ja say 52. fn-name union holds in every changed .rs (only intended removals: a_text_longer_than_the_bind_of_the_client_guid_2a4c92cd, fits, too_long_text by T0551; odbc/files fns by main); no markers. Test not weaker: open 40000 (run+Java) and nopen 33000 (run) keep FETCHED 0 / AFTER -000001001 / ROWS 0 exactly at USQ077=unguaranteed (exit 0, warning USQ077) and add the default refusal (stdout BEFORE, non-zero exit, place + code, no row); Java nopen still refused at both levels; other cases unchanged.

## Result
- 2026-12-25 20:31 procobol-engineer: done. Commit cae454de2 (branch t0551-size-text-bind). EC2: cargo check --workspace --tests 0 warnings; description lib 59 passed (sized_binds unit test); java --test sql 230 passed; oracle-test.sh (KEEP=1, task slot): description 72, cli oracle 32, oracle_sjis 8 (JA16SJIS=start) all passed; manual_pages 3 passed.
- Rust oracle.rs: text_chars sizes Text (NLS_LANG) and National (UTF-8) binds: 8191 chars if they fit, else floor(32767/widest), else dynamic (LONG). Removed fits/too_long_text (T0533 DPI-1019 refusal, unreachable). cut_given/national_given skip dynamic binds, use per-bind size; failed_block names the smallest text bind's size; execute_many sets each text column to its longest value (Batch::set_type).
- Java: textChars/sizes/textType(k)/plsqlBytes/bindOf mirror run; fits/tooLongText removed; Jdbc.sendable refuses as not yet in Java (before sending, default and unguaranteed tested): text >32767 bytes in block/CALL (run: PL/SQL takes the LONG; Java local VARCHAR2 gives 6502), PIC N >32764 UTF-8 bytes (run ORA-01461 in SQL, JDBC NCLOB succeeds).
- Test: cli a_text_bind_sized_to_its_value_guid_2a4c92cd (block 8191/9000/32767, give, blocktable, insert, clob, returning, open, table at 9000/32767/40000, national 32764; run==Java==pinned output; 4 Java-refused cases). T0533 test replaced.
- Docs en/zh/ja: using/input/interpreters.md, dialects/compatibility/README.md.
- Open: (1) host-table elements in a block stay VARCHAR2(8000) (TABLE_TEXT, T0535-measured), so an element over 8000 chars of a block host table may still hit DPI-1019; (2) the PL/SQL interpreter's text_bind does not follow grown binds (a value given back between 24573 and 32767 bytes differs from the db path); (3) failed_block's grown-size branch (JA16SJIS/UTF8 edge 32766 vs 32767) has no Oracle test.

- 2026-12-25 20:42 procobol-engineer: review fixes committed b3a648d1b. cli oracle a_text_bind_sized_to_its_value_guid_2a4c92cd 1/1 passed (KEEP=1, task slot) with the 4 new Java refusal places at both levels; cargo check -p cobaltite-cli --features oracle --tests 0 warnings. Doubt 1 needs a task (see log).
- 2026-12-25 21:40 procobol-engineer: merge 2e65eb9f2 (t0541-raw-varraw into t0551). EC2: check --workspace --tests 0 warnings; description lib 59, java sql 233, java unspecified 2, rules unspecified_sql 15, unspecified 21, manual_pages 3; oracle-test.sh (KEEP=1, JA16SJIS=start): description 72, cli oracle 33 (incl. the_text_binds_of_the_jdbc_driver_ora_17157, a_text_bind_sized_to_its_value_guid_2a4c92cd, indminus2-long Java refusal), oracle_sjis 8, all passed. Measured limit: ORA-17157 only by setFixedCHAR at >=32767 chars.
- 2026-12-25 23:27 procobol-engineer: merge of origin/main 8dbffacf6 committed fd353cc73; open 40000 / nopen 33000 now pin the USQ077 refusal of the FETCH after the failed OPEN (default) and ORA-01001 (unguaranteed). Tests: see Log 2026-12-25 23:27, all passed.
## Notes for others
- 2026-12-25 17:45 pm: created from the T0533 review (reviewer follow-up idea; valid code refused, so high).
- 2026-12-25 18:51 pm: note from T0533: fits does not check IN binds of PIC N (national) values; cover national binds too.
- 2026-12-25 19:43 pm: dispatched from main 88b4df16d (T0533/T0535 merged). Includes the PIC N IN-bind check over 32764 bytes of UTF-8 (run DPI-1019, Java accepts) noted by the T0535 reviewer.
- 2026-12-25 20:32 pm: cae454de2 verified; review dispatched. Follow-ups T0569 (host-table elements >8000 chars in a block) and T0570 (PL/SQL interpreter text_bind sizes).
- 2026-12-25 20:35 pm: review must-fix sent back to author (Java refusal places not reached: executeBlock, executeMany, returning, open; USQ056/USQ068 docs stale en/zh/ja). Doubt 1 (IN OUT VARCHAR bind by declared length, 10.2 p. 4-21) asked to fix if small, else a task.
- 2026-12-25 20:41 pm: b3a648d1b verified; re-review sent to a1b816d2644a832d6. Doubt 1 -> T0571.
- 2026-12-25 20:42 pm: re-review PASS after the ja spacing fix (done by PM, docs only); ready-to-merge at d7895ee7f.
- 2026-12-25 21:15 pm: batch 271 red: Java text limit contradicts T0541 (ORA-17157 <32766 vs this test 32767/40000); author merges t0541-raw-varraw in and settles the JDBC limit by measurement.
- 2026-12-25 21:41 pm: merge 2e65eb9f2 (t0541 into t0551) verified; JDBC limit measured (ORA-17157 only from setFixedCHAR at >=32767); T0544 refusal narrowed to CHARF outside PL/SQL >32766. Re-review sent to a1b816d2644a832d6.
- 2026-12-25 21:43 pm: re-review PASS; ready-to-merge at 2e65eb9f2 (contains t0541-raw-varraw).
- 2026-12-25 23:15 pm: left out of batch 272 again: a_text_bind_sized_to_its_value_guid_2a4c92cd fails against main USQ077 (OPEN C1 with a 40000-char bind does not leave C1 open; FETCH refused "cursor C1 is not open", run and Java). Merge-tester kept merge-1225v-with-t0551 with conflicts resolved. Also: inventory "perhaps Oracle Free" count is 52 on this branch (main says 53).
- 2026-12-25 23:14 pm: re-dispatched to fix against USQ077 (new procobol-engineer); box stopped, Needs: box when testing.
- 2026-12-25 23:27 pm: fd353cc73 verified (clean); re-review of merge + test change dispatched.
- 2026-12-25 23:30 pm: re-review PASS (adc2ddedd706d131a); ready-to-merge at fd353cc73 (batch 274).
