---
id: T0508
title: "LOB COPY/LOAD >0 into a READ ONLY LOB or an unlocked row: measured points (ORA-22294, ORA-22920)"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1
actual_min: 60
started: 2026-12-25 13:16
updated: 2026-12-25 14:58
commits: [b5801ad5c, f276548f3]
progress: 100
state: merged
worktree: ../koopa-rs-t0508-lob-readonly-points
branch: t0508-lob-readonly-points
depends: T0481
claims: LOB answers mock (Rust/Java), unspecified/sql.toml, tests, docs
---

## Brief

From T0481 Result: COPY or LOAD of more than 0 into a LOB opened READ ONLY, or into a row not locked, is refused today; Oracle Free gives ORA-22294 and ORA-22920, codes DBMS_LOB does not document. Register them as points (refuse default; measured = the Oracle code with a warning), tested at the default and measured level in run and Java; docs en/zh/ja. Next free USQ code after T0473 (USQ057) - check the registry at start.

## Time
- 2026-12-25 13:16 → 13:56 procobol-engineer (40 min)
- 2026-12-25 13:58 → 14:12 procobol-engineer (14 min)
- 2026-12-25 14:52 → 14:58 procobol-engineer (6 min)

## Log
- 2026-12-25 13:17 procobol-engineer: started in worktree at fef5e85fd.
- 2026-12-25 13:30 procobol-engineer: codes USQ058 (READ ONLY) and USQ059 (row not locked) taken: main has up to USQ055, T0455 holds USQ056, T0473 USQ057, T0509 none. Measured on Oracle Free 23.26.4 (task container, sqlplus DBMS_LOB, scratch probe): COPY/LOADFROMFILE >0 RO -> ORA-22294 (LOB stays open, unchanged), unlocked -> ORA-22920, RO+unlocked -> 22294 (mode first), CLOB and BLOB alike; also with nothing left of the source (empty source, src offset past end) -> same errors; temporary RO -> ORA-24823 (also before 22289 of an unopened BFILE); table LOB RO or unlocked with unopened/nonexistent BFILE -> 22289 first; LOADFROMFILE past file end -> ORA-22993/22994 (DB path caps, guide 13-14 says no error: consistent); OPEN READ WRITE of an unlocked row -> ORA-22292 at OPEN (not checked by the mock: follow-up). Code written: lob.rs copied_into/not_temporary_read_only, Java copiedInto, sql.toml USQ058/USQ059, tests cases.rs lob_read_only_and_unlocked, oracle.rs lob_points_measured_usq058_usq059, unspecified_sql.rs; 3-11 -> 3-11, 3-12 (guide 10.2 pdf p. 3-11 COMMIT RELEASE, 3-12 ROLLBACK RELEASE) in lob.rs, CobolSql.java, cases.rs. progress 50 (code+tests written, not compiled; docs left).

- 2026-12-25 pm: created from T0481 Result.

- 2026-12-25 13:42 procobol-engineer: first EC2 run: check 0 warnings; Unspecified.java regenerated (+6 lines); interp sql 172/172, java sql 200/200 passed before the lock change. Found (probe 3, Oracle Free): the database checks the lock of the row at write time, whichever statement of the transaction took it (SELECT FOR UPDATE or UPDATE of the row before or after the locator: no error; FOR UPDATE of another row: 22920); loberr.cbl "can be written without FOR UPDATE" is that case (row locked earlier by FOR UPDATE). So USQ059 measured is applied only when no statement of the transaction may have locked rows (lob::cannot_lock whitelist, Session.locks_maybe, cleared by transaction_ended); else refused at every level. Rust+Java+tests+docs updated. progress 75.

- 2026-12-25 13:48 procobol-engineer: rerun before renumbering: check 0 warnings, rules unspecified_sql 3/3, unspecified 20/20, manual_pages 7/7, java unspecified 2/2, java sql 200/200, interp sql 172/172, description 49+13. PM note: T0509 took USQ058/USQ059, so renumbered mine to USQ060 (lob-read-only-written) and USQ061 (lob-row-not-locked) in code, registry, Unspecified.java, tests, docs, inventory before commit.

- 2026-12-25 14:12 procobol-engineer: review fixes written, NOT compiled or tested (box went down at 14:07 during the first cargo check; my ec2.md line removed). (1) partial-text path marks locks_maybe (sql.rs before not_known; CobolSql before notKnown) + test cases.rs lob_lock_after_a_text_known_in_part_13_5. (2) locks_maybe keyed by file_session (context, AT database) in Rust and Java; tests in lob_read_only_and_unlocked: two contexts (UPDATE in CTX1, COMMIT in CTX2 -> still refused), ROLLBACK clears (measured 22920), ROLLBACK TO SAVEPOINT keeps (every level). (3) USQ062 unspecified.sql.lob-temporary-read-only-written (ora-24823): lob.rs temporary_read_only with literal decide("USQ062"), Java temporaryReadOnly; registry, unspecified_sql.rs (34 points), Unspecified.java (3 rows written by hand in generator format; the regeneration test checks them), oracle.rs step COPY into a temporary LOB opened READ ONLY (24823). (4) nothing left: now under USQ060/USQ061 with the same values; every-level refusal and `left` parameter removed. Docs en/zh/ja: unspecified-behaviour (291 points, USQ 34, rows, bullets, inventory 543/53/493, USQ 57/53/50), evidence/sql.md, compatibility; inventory TSV USQ062 row. progress 85: code+docs done; compile, tests, oracle run and commit left.

- 2026-12-25 14:58 procobol-engineer: box up (approved round). check --workspace --tests 0 warnings; rules unspecified_sql 3/3, unspecified 20/20, manual_pages 7/7; java unspecified 2/2 (hand-written Unspecified.java rows pass the regeneration test); description 49+13; interp sql 173/173; java sql 201/201; oracle-test.sh lob_points (task slot) 2/2. Committed f276548f3. EC2 target/tmp and release removed. progress 100.

## Result
- 2026-12-25 13:55 procobol-engineer: committed b5801ad5c in t0508-lob-readonly-points. Tests: check --workspace --tests 0 warnings; rules unspecified_sql 3/3, unspecified 20/20, manual_pages 7/7; java unspecified 2/2, java sql 200/200; interp sql 172/172; description 49+13; oracle-test.sh lob_points (task slot): lob_points_measured_usq006_usq007_usq008 and lob_points_measured_usq060_usq061 2/2. EC2 target/tmp and release removed.

Points: USQ060 unspecified.sql.lob-read-only-written (ora-22294), USQ061 unspecified.sql.lob-row-not-locked (ora-22920); renumbered from 058/059 (taken by T0509).

Refusals added or moved, each with the test that reaches it:
- USQ060 at COPY/LOAD >0 into a table LOB opened READ ONLY (lob.rs copied_into, CobolSql copiedInto): default and unguaranteed refused, measured ORA-22294 -> cases.rs lob_read_only_and_unlocked (interp + Java), oracle.rs lob_points_measured_usq060_usq061 (DB, answers default/measured, Java answers default/measured, Java DB).
- USQ061 at COPY/LOAD >0 into a row not locked: same tests (default, unguaranteed, measured ORA-22920; JAPANESE NLS_LANG refuses at measured for both).
- Every level: row not locked but another statement of the transaction may have locked it (Session locks_maybe, lob::cannot_lock): lob_read_only_and_unlocked (FOR UPDATE before, UPDATE after; COMMIT clears -> measured 22920).
- (review fix, f276548f3) Nothing left of the source (COPY and LOAD from offset 20): USQ060/USQ061 default refused, measured 22294/22920 -> lob_read_only_and_unlocked.
- (review fix, f276548f3) USQ062 temporary LOB opened READ ONLY (lob.rs temporary_read_only, CobolSql temporaryReadOnly): COPY default and unguaranteed refused, measured ORA-24823; LOAD default refused, measured 24823, unopened BFILE at USQ=measured reaches only USQ062 -> lob_read_only_and_unlocked (interp + Java); oracle.rs lob_points_measured_usq060_usq061 (DB step + answers).
- (review fix, f276548f3) Every level after a statement known only in part -> lob_lock_after_a_text_known_in_part_13_5 (interp + Java); per context and ROLLBACK/SAVEPOINT -> lob_read_only_and_unlocked.
- Order: USQ008 ORA-22289 before USQ060/USQ061 (tested at USQ008=measured with both others at default); READ ONLY before lock (tested).
- Unchanged: ERASE/TRIM/WRITE/APPEND into READ ONLY or unlocked stay refused at every level (tested for TRIM).

Item 2: 3-11 -> 3-11, 3-12 in lob.rs, CobolSql.java, cases.rs, evidence en/zh/ja, compatibility en/zh/ja (10.2 pdf: COMMIT RELEASE on 3-11, ROLLBACK RELEASE on 3-12).

Item 3 (not done, reported): guide 10.2 says only "must log on to Oracle before querying or manipulating data" (3-1) and RELEASE "logs off the database" (3-11, 3-12); nothing on what a statement then gives (the DB path gives ORA-01012 itself). Refusing every statement after RELEASE until CONNECT in the mock touches the general dispatch (sql.rs in_context, CobolSql) and needs a per-statement exemption list (CONNECT, CONTEXT, ALLOCATE/FREE of locators, ENABLE THREADS ...): not small, follow-up task.

Other follow-ups found: (a) mock OPEN READ WRITE of a LOB whose row is not locked, without a transaction, succeeds; Oracle gives ORA-22292 at OPEN (wrong result, high). (b) DB path skips COPY/LOAD when nothing is left (no error) even into READ ONLY/unlocked, where DBMS_LOB gives 22294/22920; mock now refuses that case. (c) mock COPY of nothing at an offset after the end pads with fillers, the DB path writes nothing. (d) docs/using/input/databases.md "A locator which SELECT got without FOR UPDATE can be written" (loberr.cbl) is because the row was locked earlier by FOR UPDATE in the same transaction; wording should say so.

## Notes for others
- 2026-12-25 13:03 pm: from T0481 review: fix the citation "10.2 guide 3-11" to "3-11, 3-12" (ROLLBACK RELEASE is on 3-12) at lob.rs SessionChange::Ended doc + refusal ~708, CobolSql.java ~11079, docs en/zh/ja. Also: after RELEASE only FILE CLOSE ALL is refused; other statements still run with answers as if logged on -> check the guide and refuse them (not yet / per page) in this task if small, else report.
- 2026-12-25 13:16 pm: dispatched (main fef5e85fd).
- 2026-12-25 13:46 pm: note: USQ058/059 taken by T0509; use USQ060+.
- 2026-12-25 13:56 pm: b5801ad5c verified; review dispatched. Follow-ups T0522 (after RELEASE), T0523 (OPEN READ WRITE unlocked), T0524 (db path COPY/LOAD of nothing, padding, databases.md wording).
- 2026-12-25 14:00 pm: review returned (a7b44a915506e8cf9): (1) partial-text path misses locks_maybe; (2) locks_maybe keyed per db not (context, db); + ROLLBACK/SAVEPOINT tests. PM decisions: temp LOB READ ONLY -> point USQ062 (measured ORA-24823); nothing-left-to-copy -> under USQ060/061, reword. Sent back to adf0dae72abb7df44.
- 2026-12-25 14:11 pm: fixes coded, uncommitted (box stopped 14:07 mid check). Resume author adf0dae72abb7df44 at next box start to compile/test/commit, then re-review a7b44a915506e8cf9.
- 2026-12-25 14:52 pm: box up 14:47; author resumed to compile/test/commit.
- 2026-12-25 14:59 pm: f276548f3 verified; re-review sent to a7b44a915506e8cf9.
- 2026-12-25 15:00 pm: re-review PASS (a7b44a915506e8cf9) on f276548f3. ready-to-merge (batch 262 with T0515). Merge: point counts conflict in unspecified-behaviour.md; regenerate Unspecified.java, inventory, count tests.
- 2026-12-25 15:10 pm: batch 262 merge started.
- 2026-12-25 15:27 merge: batch 262 green, merged in main 7052c33a7 (pushed); fm4 260 binaries 3533/0, check 0 warnings x3, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 108, mq 21.
- 2026-12-25 15:27 merge: conflicts with USQ056/058/059 of main resolved as union (306 points, USQ 37); inventory.tsv also got the missing USQ056 row (548 rows); Unspecified.java union matches the registry (java unspecified tests green).
- 2026-12-25 15:27 pm: merged in batch 262 (main 7052c33a7), closed.
