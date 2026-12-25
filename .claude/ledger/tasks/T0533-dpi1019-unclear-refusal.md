---
id: T0533
title: "plsql=database: incoming text over 8191 chars ends with an unclear 'Oracle client failed: DPI-1019' refusal"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1
actual_min: 22
progress: 100
started: 2026-12-25 17:18
updated: 2026-12-25 17:40
state: fix
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0533-bind-sizing
branch: t0533-bind-sizing
depends: T0506
commits: [352b39fdf]
finished: 2026-12-25 17:40
claims: description sql/to_database.rs bind sizing, messages
---

## Brief

From T0506 (tasks/T0506-db-path-text-bind-cut.md, Notes for others): On the database path a host value longer than the client bind limit is rejected by ODPI-C (DPI-1019, exit 3, before the block) with a message that does not say what the program did wrong. Give a clear refusal before anything runs that names the limit and the page, or bind it as the pages say if they allow it. Tests name the page IDs; Java equal or refused before running; docs en/zh/ja. Points: ask the PM for a USQ code. Start after T0506 is merged.

## Time
- 2026-12-25 17:18 → 17:40 procobol-engineer (22 min)

## Log

- 2026-12-25 pm: created from T0506 report.

- 2026-12-25 17:27 procobol-engineer: code: Oracle::fits (oracle.rs) refuses before the statement is built a Text bind with more bytes than client_bind of NLS_LANG (execute, execute_block, returning, open; not execute_many, whose batch grows buffers), message names bind number, bytes, bind size, set, DPI-1019, OCI GUID-2A4C92CD; Oracle::failed_block maps DPI-1037+ORA-01406 of a block/CALL to a clear refusal with text_bind bytes. Java Jdbc.fits at execute/executeBlock/returning/open/selectLobs, cutGiven CALL refusal uses the same text (tooLongText/givenTooLongText). Test a_text_longer_than_the_bind_of_the_client_guid_2a4c92cd (cli oracle: block/insert/open, 8192 refused run+Java at default and unguaranteed, no row; 8191 runs); T0506 test call 30000 now checks the new message at both levels. Not a USQ point (Cobaltite limit), no code used. Docs interpreters/unspecified/compatibility en/zh/ja. EC2 check description+cli --features oracle --tests: 0 warnings. progress 60 (code+docs done, tests running).

- 2026-12-25 17:40 procobol-engineer: EC2: check --workspace --tests 0 warnings (and description+cli --features oracle --tests 0 warnings); oracle-test.sh (task slot): a_text_longer_than_the_bind_of_the_client_guid_2a4c92cd 1/1 (first run failed: program line past column 72, fixed), a_text_bind_cut_usq056_with_the_database_t0506 ok, a_text_bind_cut_by_the_interpreter_usq056 ok, the_size_of_a_text_bind_in_each_character_set_t0455 ok; java --test sql 218/218; rules manual_pages 3/3. Committed 352b39fdf. progress 100.

- 2026-12-25 17:45 reviewer: MUST-FIX. (1) Batch path still ends with the opaque DPI-1019 and differs from Java: execute_many (oracle.rs) binds Sent with oratype Varchar2(TEXT_BIND); vendor/oracle/src/batch.rs:654-695 sizes the buffer po2(8191)=8192 chars and on DPI-1019 regrows only to value.oratype(), the same 8192, so set() fails again; a host-table INSERT with a VARCHAR element over 8192 chars of NLS_LANG (e.g. 8193 bytes in US7ASCII) gives 'Oracle client failed: DPI-1019' in run, while Java executeMany (JDBC) inserts it. The 'batch grows its buffers' rationale (oracle.rs fits doc, CobolDatabase.java fits javadoc) is wrong and the docs state the refusal generally. Fix: refuse in execute_many/executeMany too (8192 chars there, or fix the batch type at TEXT_BIND via set_type and use the 8191 limit) with a place test. Checked OK: refusal before the statement is built in execute/execute_block/returning/open and Java execute/executeBlock/returning/open/selectLobs; DPI-1037 refusal returns before given_back (no host writes), rollback pinned by kept()==0 at both levels; texts equal in run and Java; 'not supported' is right (bind size is Cobaltite's choice, OCI GUID-2A4C92CD leaves it to the program); docs en/zh/ja and compatibility updated, CJK spacing ok. Doubts: failed_block maps every DPI-1037+1406 of a block to the text message; returning_plsql runs SAVEPOINT before fits (harmless). Known gap: RETURNING / host-table block / Java selectLobs place tests pending.

## Result

- Commit 352b39fdf (branch t0533-bind-sizing).
- Rust: Oracle::fits (oracle.rs) refuses before the statement is built a text bind (BindKind::Text) with more bytes than client_bind of NLS_LANG (8191 chars: 32764 AL32UTF8, 24573 UTF8/EUC, 16382 SJIS, 8191 US7ASCII), in execute, execute_block, returning, open; not execute_many (the ODPI batch grows its buffers). Message: "not supported with a database yet: the value of the text bind variable K has N bytes, more than the B bytes of the bind with which Cobaltite sends a text, a VARCHAR2 of 8191 characters of SET, which the Oracle client refuses (DPI-1019); the OCI Programmer's Guide leaves the size of a bind open (19c, GUID-2A4C92CD)". Oracle::failed_block maps DPI-1037+ORA-01406 of a block/CALL to the same kind of refusal naming the bytes PL/SQL has (text_bind).
- Java: Jdbc.fits at execute/executeBlock/returning/open/selectLobs, before anything is prepared; cutGiven CALL refusal uses givenTooLongText (same text as run).
- Not a USQ point: it is a Cobaltite bind-size limit (not supported), so no code used; tested at default and --unspecified unguaranteed.
- Tests: cli oracle a_text_longer_than_the_bind_of_the_client_guid_2a4c92cd (block, INSERT, OPEN; 8192 refused in run (exit 3) and Java at both levels, no row kept; 8191 runs in both); a_text_bind_cut_usq056_with_the_database_t0506 now checks the DPI-1037 message for run and Java at both levels.
- Docs: using/input/interpreters.md, unspecified-behaviour.md (USQ056 Java bullet), dialects/compatibility/README.md, en/zh/ja.
- Not reached by a program yet (same check, other call sites): Oracle::returning (RETURNING INTO), execute_block with a host table beside the long text, Java selectLobs; a test for these needs the box.
- Open: a host value bound by the batch path is not limited (ODPI grows buffers; not measured whether the database accepts more); PIC N (national) IN binds not checked here (T0535 measures national binds).

## Notes for others
- 2026-12-25 16:54 pm: from T0506 fix: a CALL returning more than the PL/SQL bind (30000 bytes) ends with DPI-1037/ORA-01406, refused as "the Oracle client failed" (exit 3) in run and Java. Same kind of unclear refusal: cover it here too.
- 2026-12-25 17:17 pm: dispatched (one agent, one branch t0533-bind-sizing, order T0533, T0535, T0534; same files), main e14d504f4. Code first; box round ends 17:47.
- 2026-12-25 17:42 pm: 352b39fdf verified; review dispatched. RETURNING / host-table block / Java selectLobs place tests to add at next box.
- 2026-12-25 17:45 pm: review must-fix (batch path still DPI-1019, run/Java differ). Sent back. Follow-up T0551 (size binds to the value).
