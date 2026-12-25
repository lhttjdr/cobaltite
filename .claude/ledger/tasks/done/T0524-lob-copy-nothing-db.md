---
id: T0524
title: "LOB COPY/LOAD of nothing: database path skips, answers pad; databases.md wording"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2
actual_min: 25
progress: 100
state: merged
worktree: ../koopa-rs-t0523-lob-open-copy
branch: t0523-lob-open-copy
depends: T0508
claims: crates/cobaltite-description/src/sql (database LOB path), lob answers, docs/using/input/databases.md
---

## Brief

(b) With a database, run skips COPY or LOAD when nothing is left in the source and gives no error, even into READ ONLY or unlocked; DBMS_LOB gives the error there. (c) The answers pad with fillers for a COPY of nothing at an offset past the end; the database path writes nothing. Make run (database), answers and Java agree with the guide (13-10, 13-14) or with the T0508 decision for 'nothing left to copy'. (d) databases.md en/zh/ja: 'a locator got without FOR UPDATE can be written' (loberr.cbl) holds only because FOR UPDATE already locked that row in the same transaction; reword.

Source: tasks/T0508-lob-readonly-unlocked-points.md (Result, follow-ups). Done: code checklist of the ledger README (refusals tested at their place at default and non-default level; Java same or refused before running; docs en/zh/ja; compatibility table; measured behaviour only from Oracle Free on the task slot).

## Time
- 2026-12-25 16:28 → 16:53 procobol-engineer (25 min)

## Log

- 2026-12-25 pm: created from T0508 report.

- 2026-12-25 16:06 procobol-engineer: started (after T0523 in the same branch). Measured on Oracle Free 23.26.4 (sqlplus): DBMS_LOB.COPY from src offset > max(len,1) -> ORA-22994 (after 22294/22920/24823 of the target); offset 1 of empty source -> no error, nothing written, no fillers; partial copy past dest end pads (spaces / zero bytes); LOADFROMFILE from offset > file length (also offset 1 of empty file) -> 22994, after 24823 and 22289, before 22294/22920 (T0508). Page: Database Error Messages 19 E95938-07 84-38 names ORA-22994 for LOB COPY / LOADFROMFILE source offset beyond end -> documented error, no USQ point (USQ068/069 not needed).
- 2026-12-25 16:29 procobol-engineer: code: lob.rs COPY 22994 + no fillers for nothing copied, LOAD 22994 before USQ060/061; oracle.rs DB path COPY uncapped, LOAD with nothing left gets the amount asked; Java CobolSql + CobolDatabase same; tests cases.rs lob_after_the_end_of_the_source (LOAD offset 20 now 22994, was USQ061), oracle.rs lob_copy_and_load_after_the_end_84_38; docs sql.md, compatibility, evidence, unspecified-behaviour (nothing-left bullet), databases.md (d) reworded, loberr.cbl comment, sql.toml comments; en/zh/ja. progress 70 (code+docs written; EC2 check running).
- 2026-12-25 16:52 procobol-engineer: EC2: check --workspace --tests 0 warnings; interp sql lob 3/3; java sql lob 4/4; rules unspecified_sql 3/3, unspecified 21/21, manual_pages 9/9. Oracle task slot: first run lob_copy_and_load_after_the_end_84_38 failed on the 72-column check of its own program (LOAD line 73 chars), split; rerun 1/1 ok; T0508 lob tests and T0523 test ok in the same run. Committed 93b115892. EC2 target/tmp, release removed. progress 100.
- 2026-12-25 16:58 reviewer (93b115892): code OK. Answers order matches the measurement (COPY: USQ062/060/061 then 22994; offset 1 of an empty source copies nothing, no fillers; LOAD: 21560, USQ062, USQ008, 22994, then USQ060/061); DB path COPY uncapped, LOAD with the amount asked only when nothing is left (22993 still avoided); Rust and Java equal; default/measured/unguaranteed and NLS refusal tested. T0508 test change justified by T0508's own SQL*Plus row ('LOADFROMFILE ... from its offset 6 or 20 | ORA-22994, also into a LOB opened READ ONLY or a row not locked'); the Oracle test pins only the READ ONLY order, not the unlocked one (doubt). Must-fix (small, docs): evidence/sql.md en/zh/ja, T0508 summary bullet still says the answers take ORA-22294/22920/24823 at measured 'also with nothing left of the source': true for COPY only now. Blocking item is in T0523 (REQUEST BEGIN clears locks_maybe), same branch.
- 2026-12-25 17:07 procobol-engineer: review fixes in aefabdffa: (T0523) REQUEST BEGIN re-marks locks_maybe after transaction_ended (sql.rs, CobolSql.java; 26, 5.10), REQUEST END still clears; tests: OPEN READ WRITE after UPDATE+REQUEST BEGIN refused at default/measured/unguaranteed, after REQUEST END ORA-22292; T0508 COPY into unlocked after REQUEST BEGIN refused at every level, after REQUEST END USQ061 measured 22920; sql.md en/zh/ja sentence. (T0524) evidence/sql.md en/zh/ja T0508 summary: nothing left holds for COPY only. EC2: check 0 warnings, interp sql 182/182, java sql lob 4/4, java sql request 2/2.
- 2026-12-25 17:08 reviewer re-review aefabdffa: PASS. REQUEST BEGIN re-marks locks_maybe after transaction_ended (sql.rs 2472, CobolSql.java 5622, same key), REQUEST END clears it; tests: UPDATE+REQUEST BEGIN -> OPEN RW refused at default/measured/unguaranteed, nothing shown; UPDATE+REQUEST END -> 22292 at each level; T0508 COPY: BEGIN refused everywhere, END -> USQ061 measured 22920. Docs en/zh/ja sql.md and evidence bullet (COPY only) fixed.
## Result
- Commit 93b115892 in t0523-lob-open-copy (after T0523 b6be94adb).
- ORA-22994 is named with its cause ("source offset for a LOB COPY or LOB LOADFROMFILE is beyond the end of the source LOB") by Database Error Messages 19 (E95938-07) 84-38: no USQ point; USQ068/USQ069 not taken. The guide's "end reached -> no error" (10.2, 13-10, 13-14) stays for partial copies.
- (b) DB path (oracle.rs, CobolDatabase.java): COPY is sent as it is (DBMS_LOB.COPY caps itself, GUID-092C14BA); LOAD gets what is left, or with nothing left the amount asked, so the database gives 24823 / 22289 / 22994 / 22294 / 22920 in its order. No more silent skip.
- (c) Answers (lob.rs, CobolSql.java): COPY from offset > max(len,1) -> ORA-22994 after USQ060/USQ061/USQ062; offset 1 of an empty source copies nothing and writes no fillers (was padding); LOAD from offset > file length (also offset 1 of an empty file) -> ORA-22994 after USQ062/USQ008, before USQ060/USQ061 (T0508's "LOAD nothing left -> USQ061 measured 22920" was not what LOADFROMFILE gives; now 22994 at every level, test changed).
- (d) databases.md en/zh/ja reworded: the loberr.cbl write works because an earlier SELECT ... FOR UPDATE locked the row; loberr.cbl comment too.
- Refusals: ORA-22994 text with NLS_LANG JAPANESE refused before the statement -> cases.rs lob_after_the_end_of_the_source. 22994 tested at default, USQ=measured, USQ=unguaranteed (no notice).
- Tests: cases.rs lob_after_the_end_of_the_source (interp + Java); oracle.rs lob_copy_and_load_after_the_end_84_38 (run DB, run answers, Java answers, Java JDBC).
- Docs en/zh/ja: using/input/sql.md, using/input/databases.md, dialects/compatibility/README.md, evidence/sql.md (T0524 entry, table), unspecified-behaviour.md (nothing-left bullet of USQ060/061); sql.toml USQ060/USQ061 comments (comment lines only: possible textual conflict with branches touching sql.toml).

## Notes for others
- 2026-12-25 15:48 pm: dispatched together with T0523 (same lob answers files), same agent and branch, after T0523.
- 2026-12-25 16:54 pm: b6be94adb/93b115892 verified; review dispatched. Note: oracle-test.sh needs COBALTITE_ORACLE_KEEP=1 on the task slot (port clash) -> check in T0402 docs.
- 2026-12-25 16:59 pm: review returned (T0523 REQUEST BEGIN clears locks_maybe; T0524 evidence wording). Sent back.
- 2026-12-25 17:08 pm: aefabdffa verified; re-review sent.
- 2026-12-25 17:09 pm: re-review PASS; ready-to-merge.
- 2026-12-25 17:17 pm: in batch 267.
- 2026-12-25 17:18 pm: batch 267 stopped before the test (registry conflicts with e14d504f4, about 45 min needed, box stops 17:47). Next box round, first thing.
- 2026-12-25 18:38 pm: merged in batch 267 (main 1b7641b8d).
