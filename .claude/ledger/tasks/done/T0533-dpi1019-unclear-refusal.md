---
id: T0533
title: "plsql=database: incoming text over 8191 chars ends with an unclear 'Oracle client failed: DPI-1019' refusal"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1
actual_min: 45
progress: 100
started: 2026-12-25 17:18
updated: 2026-12-25 18:51
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0533-bind-sizing
branch: t0533-bind-sizing
depends: T0506
commits: [352b39fdf, 84a8a706d]
finished: 2026-12-25 17:40
claims: description sql/to_database.rs bind sizing, messages
---

## Brief

From T0506 (tasks/T0506-db-path-text-bind-cut.md, Notes for others): On the database path a host value longer than the client bind limit is rejected by ODPI-C (DPI-1019, exit 3, before the block) with a message that does not say what the program did wrong. Give a clear refusal before anything runs that names the limit and the page, or bind it as the pages say if they allow it. Tests name the page IDs; Java equal or refused before running; docs en/zh/ja. Points: ask the PM for a USQ code. Start after T0506 is merged.

## Time
- 2026-12-25 17:18 → 17:40 procobol-engineer (22 min)
- 2026-12-25 17:46 → 17:49 procobol-engineer (3 min)
- 2026-12-25 18:05 → 18:25 procobol-engineer (20 min; box round, review fix tests, split commits)

## Log

- 2026-12-25 pm: created from T0506 report.

- 2026-12-25 17:27 procobol-engineer: code: Oracle::fits (oracle.rs) refuses before the statement is built a Text bind with more bytes than client_bind of NLS_LANG (execute, execute_block, returning, open; not execute_many, whose batch grows buffers), message names bind number, bytes, bind size, set, DPI-1019, OCI GUID-2A4C92CD; Oracle::failed_block maps DPI-1037+ORA-01406 of a block/CALL to a clear refusal with text_bind bytes. Java Jdbc.fits at execute/executeBlock/returning/open/selectLobs, cutGiven CALL refusal uses the same text (tooLongText/givenTooLongText). Test a_text_longer_than_the_bind_of_the_client_guid_2a4c92cd (cli oracle: block/insert/open, 8192 refused run+Java at default and unguaranteed, no row; 8191 runs); T0506 test call 30000 now checks the new message at both levels. Not a USQ point (Cobaltite limit), no code used. Docs interpreters/unspecified/compatibility en/zh/ja. EC2 check description+cli --features oracle --tests: 0 warnings. progress 60 (code+docs done, tests running).

- 2026-12-25 17:40 procobol-engineer: EC2: check --workspace --tests 0 warnings (and description+cli --features oracle --tests 0 warnings); oracle-test.sh (task slot): a_text_longer_than_the_bind_of_the_client_guid_2a4c92cd 1/1 (first run failed: program line past column 72, fixed), a_text_bind_cut_usq056_with_the_database_t0506 ok, a_text_bind_cut_by_the_interpreter_usq056 ok, the_size_of_a_text_bind_in_each_character_set_t0455 ok; java --test sql 218/218; rules manual_pages 3/3. Committed 352b39fdf. progress 100.

- 2026-12-25 17:45 reviewer: MUST-FIX. (1) Batch path still ends with the opaque DPI-1019 and differs from Java: execute_many (oracle.rs) binds Sent with oratype Varchar2(TEXT_BIND); vendor/oracle/src/batch.rs:654-695 sizes the buffer po2(8191)=8192 chars and on DPI-1019 regrows only to value.oratype(), the same 8192, so set() fails again; a host-table INSERT with a VARCHAR element over 8192 chars of NLS_LANG (e.g. 8193 bytes in US7ASCII) gives 'Oracle client failed: DPI-1019' in run, while Java executeMany (JDBC) inserts it. The 'batch grows its buffers' rationale (oracle.rs fits doc, CobolDatabase.java fits javadoc) is wrong and the docs state the refusal generally. Fix: refuse in execute_many/executeMany too (8192 chars there, or fix the batch type at TEXT_BIND via set_type and use the 8191 limit) with a place test. Checked OK: refusal before the statement is built in execute/execute_block/returning/open and Java execute/executeBlock/returning/open/selectLobs; DPI-1037 refusal returns before given_back (no host writes), rollback pinned by kept()==0 at both levels; texts equal in run and Java; 'not supported' is right (bind size is Cobaltite's choice, OCI GUID-2A4C92CD leaves it to the program); docs en/zh/ja and compatibility updated, CJK spacing ok. Doubts: failed_block maps every DPI-1037+1406 of a block to the text message; returning_plsql runs SAVEPOINT before fits (harmless). Known gap: RETURNING / host-table block / Java selectLobs place tests pending.

- 2026-12-25 17:49 procobol-engineer: review fix written, UNCOMMITTED, untested (box down): Oracle::execute_many checks every row with fits before the batch is built (one 8191-char limit for all paths; doc corrected: the ODPI batch buffer is po2(8191)=8192 chars and is not grown beyond the value type); Java executeMany calls fits for each row before connection/prepare (javadoc corrected). failed_block narrowed: the text message only when the block has a Text bind and no CHARF (Char bind or CHARF table), else the ODPI failure as is. Java selectLobs has no caller (dead code): its fits call removed, nothing to test there. Test a_text_longer_than_the_bind_of_the_client_guid_2a4c92cd extended: blocktable (block with :NUMS(1) host table, Rust execute_block), returning (INSERT ... RETURNING N INTO :N, Oracle::returning), table (host table PIC X(n) OCCURS 2 with PICX=VARCHAR2, INSERT = batch); USR/PWD now PIC X(9). Docs interpreters.md en/zh/ja list the paths incl. host tables. Kept separate as stash@{0} "T0533 review fix" (also applied in the worktree together with T0535 WIP). Next box round: check, oracle-test.sh a_text_longer + a_text_bind_cut, java sql; then commit alone. state waiting-for-box.

- 2026-12-25 17:59 procobol-engineer: next box round plan (worktree t0533-bind-sizing): stashes stash@{0} = full WIP (T0533 fix + T0535 + T0534, also applied in the worktree), stash@{1} = T0533 review fix alone. Run on the full tree: check --workspace --tests and description+cli --features oracle; COBALTITE_WRITE_UNSPECIFIED=1 java unspecified (regenerate Unspecified.java); rules unspecified/unspecified_sql/manual_pages/docs_contents; java sql; oracle-test.sh with COBALTITE_ORACLE_JA16SJIS=start filtered: a_text_longer, a_text_bind_cut, t0535, t0534, the_size_of_a_text_bind. Then commit in order: T0533 fix (oracle.rs/CobolDatabase.java hunks of stash@{1}, test, docs), T0535, T0534. Place tests asked by the PM are in the T0533 fix: returning, blocktable, table (batch); Java selectLobs has no caller, so its fits call was removed instead of tested.
- 2026-12-25 18:20 review fix: execute_many/executeMany check every row (fits) before any is sent (ODPI batch buffer po2(8191)=8192 chars, not grown past the value type); failed_block narrowed to blocks with text binds and no CHAR/CHARF binds; Java selectLobs fits removed (no caller, dead code); fits doc corrected. Test cases added: blocktable (bind variable 2), returning, table (host-table elements, batch path).
- 2026-12-25 18:45 EC2: check --workspace --tests 0 warnings; description+cli --features oracle --tests 0 warnings; oracle-test.sh a_text_longer 1/1 (6 paths x 2 levels x run/Java), a_text_bind_cut 3/3, the_size_of_a_text_bind_t0455 ok; java sql 218/218; rules manual_pages 3/3, unspecified 21/21, unspecified_sql 13/13, docs_contents 3/3.
- 2026-12-25 18:48 commit 84a8a706d (fix alone; oracle-feature check of that tree 0 warnings).

- 2026-12-25 18:55 reviewer: re-review 84a8a706d: PASS. execute_many/executeMany run fits on every row before the batch/connection; failed_block only with Text binds and no Char/CHARF binds; Java selectLobs has no caller but the logging wrapper (fits removal fine); place tests now reach blocktable (bind variable 2), returning, table (batch) at both levels, run and Java, rows not kept; docs en/zh/ja updated. Minor: docs say UPDATE/DELETE host tables too, only INSERT is tested (same execute_many path). Open (not this task): PIC N IN binds over 32764 bytes of UTF-8 are not checked by fits (run DPI-1019, Java accepts).

## Result

- Commits 352b39fdf, 84a8a706d (branch t0533-bind-sizing).
- Rust Oracle::fits refuses a text bind longer than client_bind of NLS_LANG (DPI-1019 made clear) in execute, execute_block, returning, open and execute_many (every row before any is sent); failed_block maps DPI-1037+ORA-01406 of a block/CALL with text binds (no CHAR binds) to the same kind of refusal. Java Jdbc.fits at execute, executeBlock, returning, open, executeMany; same messages.
- Not a USQ point (a Cobaltite bind-size limit, "not supported"); tested at default and --unspecified unguaranteed.
- Tests: cli oracle a_text_longer_than_the_bind_of_the_client_guid_2a4c92cd: block, block with a host table, INSERT, RETURNING, OPEN, host-table elements (batch); 8192 refused in run (exit 3) and Java at both levels, stdout only BEFORE, no row kept; 8191 runs. T0506 test checks the DPI-1037 message.
- Docs: using/input/interpreters.md, unspecified-behaviour.md, dialects/compatibility/README.md (en/zh/ja).
- Open: PIC N IN binds are not checked by fits (T0535 covers the national cut given back).

## Notes for others
- 2026-12-25 16:54 pm: from T0506 fix: a CALL returning more than the PL/SQL bind (30000 bytes) ends with DPI-1037/ORA-01406, refused as "the Oracle client failed" (exit 3) in run and Java. Same kind of unclear refusal: cover it here too.
- 2026-12-25 17:17 pm: dispatched (one agent, one branch t0533-bind-sizing, order T0533, T0535, T0534; same files), main e14d504f4. Code first; box round ends 17:47.
- 2026-12-25 17:42 pm: 352b39fdf verified; review dispatched. RETURNING / host-table block / Java selectLobs place tests to add at next box.
- 2026-12-25 17:45 pm: review must-fix (batch path still DPI-1019, run/Java differ). Sent back. Follow-up T0551 (size binds to the value).
- 2026-12-25 17:58 pm: checked: no other branch uses USQ068/069 (T0523/T0524 did not take them). USQ068 stays with T0535. Needs 30-40 min box, commit order T0533 fix, T0535, T0534.
- 2026-12-25 18:51 pm: verified 84a8a706d/71ee1c2a6/1ea108ffb; review sent.
- 2026-12-25 18:54 pm: review PASS; branch waits for T0535 fix (same branch t0533-bind-sizing).
- 2026-12-25 19:17 pm: 5a9b5b842 verified (evidence en/zh/ja + oracle.rs comment record the 10921/NLS_NCHAR measurement), meeting the reviewer condition; ready-to-merge, in batch 269.
- 2026-12-25 19:41 pm: merged in batch 269 (main 88b4df16d).
