---
id: T0535
title: "plsql=database, mixed sets: VARCHAR2 host-table elements and national binds are not checked for a silent cut"
owner: procobol-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 53
progress: 100
started: 2026-12-25 17:40
updated: 2026-12-25 19:17
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0533-bind-sizing
branch: t0533-bind-sizing
depends: T0506
commits: [71ee1c2a6, 3432bb028, 5a9b5b842]
claims: description sql/to_database.rs table and national binds, Java equivalent
---

## Brief

From T0506 (tasks/T0506-db-path-text-bind-cut.md, Notes for others): In mixed character sets, VARCHAR2 host-table elements and national (NCHAR/NVARCHAR2) binds may be cut silently, as single text binds were; neither has been measured on Oracle Free. Measure, then apply USQ056 (or the right point) before any host variable gets a value. Tests name the page IDs; Java equal or refused before running; docs en/zh/ja. Points: ask the PM for a USQ code. Start after T0506 is merged.

## Time
- 2026-12-25 17:40 → 17:43 procobol-engineer (3 min; the measurement itself ran inside the T0533 session)
- 2026-12-25 17:43 → 17:58 procobol-engineer (15 min, less the 3 min of the T0533 fix: 12 min)
- 2026-12-25 18:25 → 18:43 procobol-engineer (18 min; box round, fixes, commit)
- 2026-12-25 18:55 → 19:13 procobol-engineer (18 min; review fix)
- 2026-12-25 19:15 → 19:17 procobol-engineer (2 min; evidence fix)

## Log

- 2026-12-25 pm: created from T0506 report.

- 2026-12-25 17:38 procobol-engineer: measured on Oracle Database Free 23.26.4 (task slot, AL32UTF8 and JA16SJIS dbs; NLS_LANG none/US7ASCII/UTF8/JA16SJIS) with test host_tables_and_national_binds_in_each_character_set_t0535 (description oracle.rs, uncommitted): (a) host-table VARCHAR2 elements (bound as PL/SQL table of VARCHAR2(8000)) in MIXED sets come back cut silently to 8000 chars of NLS_LANG: AL32 db + US7ASCII RPAD 8001/16000/24000 -> 8000 bytes; + UTF8 32767 -> 24000, 8001 x U+30A2 -> 24000; + JA16SJIS 16001.. -> 16000, 8001 x U+30A2 -> 16000; SJIS db + AL32UTF8 32767 -> 32000; + US7ASCII 8001 -> 8000 (16001 ORA-06502); same set: no cut (AL32/AL32 32767 ORA-06502, 8001 x U+30A2 -> 24003; SJIS/SJIS 16001 ORA-06502, 8001 x U+30A2 ORA-06502). (b) national binds (NVARCHAR2(8191)): ASCII N'a' up to 16383 chars whole (32766 bytes), 16384 ORA-06502, in every set; U+30A2 x 10922/10923/16383 -> 21842 bytes (10921 chars) with NLS_LANG AL32UTF8/UTF8/JA16SJIS, i.e. cut silently in SAME and mixed sets (UTF-8 nencoding buffer 32764 bytes?), with US7ASCII 16383 -> 21844. So both are silent cuts; national is not tied to mixed sets: needs its own point (USQ068 proposed) and a finer measurement of the window per set.

- 2026-12-25 17:43 procobol-engineer: WIP, uncommitted in the worktree (not compiled: box went down during the check): oracle.rs Oracle::cut_given_elements (mixed sets: a VARCHAR2 host-table element given back with n + widest > 8000 x widest bytes of NLS_LANG -> maybe_cut -> USQ056 via usq056_after, same as scalars), const TABLE_TEXT = 8000, and the measuring test host_tables_and_national_binds_in_each_character_set_t0535 (writes rows to temp_dir/t0535-measured.txt; should become an asserting test). Still to do: Java parity for table elements (CobolDatabase executeBlock TableOut/plain table routes; cutTo within 8000 x widest), a cli oracle test of a block with a VARCHAR2 host table (default refused, measured cut + notice, run and Java), national: finer measurement of the cut window per NLS_LANG (U+30A2 x 10922 comes back as 21842 bytes in AL32UTF8/UTF8/JA16SJIS, 21844 in US7ASCII), then a point (USQ068 proposed: national bind cut, in every set) with refusal + docs + registry, docs en/zh/ja, compatibility table. Remaining estimate 2.5 h (size S -> M). state waiting-for-box.

- 2026-12-25 17:58 procobol-engineer: USQ068 approved by PM (national cut, every set). Written, UNCOMMITTED, untested (box down): Rust oracle.rs national_given (any set: a PIC N value given back with more than NATIONAL_BIND-4 = 32760 bytes of UTF-8 -> national_cut), Database::national_maybe_cut (trait default None, Logged forwards), to_database usq068_after at the 3 USQ056 sites; cut_given_elements (USQ056 for VARCHAR2 host-table elements, mixed sets, 8000 x widest). Java: Jdbc.cutGivenElements (cutTo within 8000 x widest), Jdbc.nationalGiven (cutTo within 32764 bytes UTF-8) + nationalMaybeCut, CobolSql.usq068After at the 5 usq056After sites, wrapped national local NVARCHAR2(16383) (was 8191, which gave ORA-06502 where run gives 16383 chars), Logged.textMaybeCut @Override nit fixed. Registry: sql.toml USQ068 (ORACLE, measured oracle-free 23.26.4), Unspecified.java rows written by hand (regenerate with COBALTITE_WRITE_UNSPECIFIED=1 on the box), rules tests (43 points, ORACLE list, a_national_bind_cut_to_the_bind_of_the_client_guid_2a4c92cd). Tests: cli oracle a_text_bind_cut_in_a_host_table_usq056_t0535 and a_national_bind_cut_usq068_with_the_database_t0535 (default refused/no row, measured + notice + row, control runs; run and Java); measuring test host_tables_and_national_binds_in_each_character_set_t0535 now asserts two facts and that each cut value is caught. Docs: unspecified-behaviour (USQ056 bullet, USQ068 paragraph, inventory 554 rows/USQ 66 + tsv row), evidence/sql (new T0535 section), translation/java (local types), compatibility, en/zh/ja. Note: the PM ledger (T0510 log) once assigned USQ068-069 to T0523/T0524; the coordinator approved USQ068 here, check for a clash. Claims: also touched cobaltite-rules registry/tests, Unspecified.java, docs inventory. progress 75 (code+tests+docs written; box runs and fixes left). state waiting-for-box.
- 2026-12-25 18:30 first box round: national measured refused (NLS_NCHAR missing in the test description: environment NLS_LANG/NLS_NCHAR added); measuring test made-closure picked 32767 (now parses after "1.."); rules unspecified failed docs_list_the_points_of_the_registry (USQ068 row added to the registry table en/zh/ja).
- 2026-12-25 18:45 rerun: oracle-test.sh t0535 description 1/1 (measuring test) + cli 2/2 (host-table USQ056, national USQ068, default refused and measured, run = Java); Unspecified.java regenerated identical; rules unspecified 21/21, unspecified_sql 13/13, manual_pages 3/3, docs_contents 3/3; java sql 218/218; check 0 warnings.
- 2026-12-25 18:49 commit 71ee1c2a6.

- 2026-12-25 18:55 reviewer: MUST-FIX. (1) Java and run differ for USQ068 with NLS_LANG US7ASCII: evidence/sql.md and the oracle.rs doc of national_given record that 16383 x U+30A2 came back as 10922 characters (32766 bytes of UTF-8) with US7ASCII, but Jdbc.nationalGiven cuts every set to the whole characters within NATIONAL_BIND = 32764 bytes, giving 10921 (32763). Run refuses with 'came back with 32766 bytes', Java with '32763'; at USQ068=measured run's NAT gets 10922 characters and Java's gets 10921. The place test covers only AL32UTF8, and unspecified-behaviour.md (en/zh/ja) says Java cuts 'as OCI does, within 32764 bytes', which the measurement contradicts. Fix: model the US7ASCII cut (and check UTF8/JA16SJIS rows) in Java, or refuse in Java where it cannot reproduce the cut, plus a US7ASCII place test. (2) unspecified-behaviour.md line 5 (en/zh/ja) still says 313 points, USQ 42; now 314 and 43 (unspecified_sql asserts 43). The intro of Points of EXEC SQL does not name USQ068 (minor). Checked OK: USQ068 in sql.toml with measured oracle-free 23.26.4 and test path; Unspecified.java rows; registry test at all three levels; place test for USQ068 and for USQ056 host-table elements at default and measured, run and Java, rows not kept, control run; inventory 554/504/USQ 66 updated in all three languages; NVARCHAR2(16383) Java local is consistent with the measured 16383/16384 limit. Doubt: national IN binds over 32764 bytes are still not checked before sending (DPI-1019 in run, accepted in Java).
- 2026-12-25 19:00 review fix: USQ068 message names "more than 32760 bytes" instead of the length that came back (run and Java), Java cut kept only for NLS_LANG AL32UTF8/UTF8/JA16SJIS (NATIONAL_CUT_SETS); in another set an accepted USQ068 is refused in Java after the block (not supported in Java yet). US7ASCII place test (16383 x U+30A2: default refused in both; measured run WHOLE, Java refused, row not kept). Docs line 5 314/USQ 43, EXEC SQL opening names USQ068, Java bullet corrected (en/zh/ja). progress 85: tests running.
- 2026-12-25 19:10 first rerun: run with NLS_LANG US7ASCII and NLS_NCHAR AL16UTF16 (as PIC N needs) gave 10921 of 16383 U+30A2 (CUT), like Java; the 10922 of the measuring test came from its with_client codec without NLS_NCHAR. So NATIONAL_CUT_SETS = AL32UTF8, US7ASCII, UTF8, JA16SJIS (each checked by the place test), Java refusal for other sets reached with JA16EUC. Docs corrected.
- 2026-12-25 19:12 EC2: workspace check 0 warnings, oracle-feature check 0 warnings, rules unspecified 21/21, unspecified_sql 13/13, docs_contents 3/3, manual_pages 3/3, java sql 218/218, java unspecified 2/2; oracle-test.sh a_national_bind_cut_usq068 1/1 (5 sets x default/measured x run/Java), earlier t0535 host-table test 1/1. Commit 3432bb028.

- 2026-12-25 19:16 reviewer: re-review 3432bb028: MUST-FIX (docs only). Code OK: the USQ068 text now names 'more than 32760 bytes' in run (to_database.rs usq068_after) and Java (CobolSql.usq068After), the same in every set; NATIONAL_CUT_SETS gates Java's cut; nationalCutUnknown is thrown only when USQ068 accepts, before noted() and before tableSets/host writes; the place test covers 5 sets x default/measured x run/Java and expects 0 rows for the Java JA16EUC refusal (ran 1/1 at 19:12). The Java refusal after the block is acceptable: run decides USQ056/USQ068 after the block too, the earlier Java cutGiven refusal (T0506) set this precedent, the value cannot be known before the block runs, and the rollback is pinned by kept()==0. Caveat, already in the docs for USQ056: what the block commits itself, or does outside the transaction, stays. Without NLS_NCHAR a non-ASCII PIC N value is refused at the host write (sql.rs national_charset) in both run and Java, so the 10922 case cannot reach a host variable. Must-fix: docs/evidence/sql.md:754 (en, zh, ja line 758) still says 16383 U+30A2 'come back as 10922 with US7ASCII', without saying this was without NLS_NCHAR, and does not record the 10921 result with NLS_NCHAR AL16UTF16 in AL32UTF8, US7ASCII, UTF8 and JA16SJIS from a_national_bind_cut_usq068_with_the_database_t0535. The doc comment of national_given in oracle.rs (lines 280-281) has the same unqualified claim. unspecified-behaviour.md (en/zh/ja) and the Java comments already have the corrected claim, so the evidence record contradicts them.
- 2026-12-25 19:17 re-review docs fix: evidence/sql.md en/zh/ja says the US7ASCII 10922 was without NLS_NCHAR and adds the 10921 result with NLS_NCHAR AL16UTF16 in four sets (Oracle Free 23.26.4, a_national_bind_cut_usq068_with_the_database_t0535); national_given doc comment likewise. cargo check (description, oracle feature) clean. Commit 5a9b5b842 (4 files).

## Result

- Commit 71ee1c2a6, review fix 3432bb028 (branch t0533-bind-sizing). Review fix: USQ068 message names "more than 32760 bytes" (same in run and Java in every set); Java cuts only for NLS_LANG in AL32UTF8/US7ASCII/UTF8/JA16SJIS and refuses an accepted USQ068 in other sets ("not supported in Java yet", after the block, before host variables get values); docs 314 points / USQ 43.
- Measured on Oracle Free 23.26.4 (host_tables_and_national_binds_in_each_character_set_t0535): VARCHAR2(8000) host-table elements of a block are cut in mixed sets to 8000 x the widest character of NLS_LANG (8000 US7ASCII, 16000 JA16SJIS, 24000 UTF8, 32000 AL32UTF8), not in the same set; the national bind is cut in every set (10922 x U+30A2 back as 10921 chars).
- Rust: cut_given_elements feeds USQ056; national_given + usq068_after give the new point USQ068 unspecified.sql.block-national-bind-cut (refuse default, measured oracle-free 23.26.4). Java: cutGivenElements, nationalGiven, usq068After, NVARCHAR2(16383) locals.
- Tests: cli oracle a_text_bind_cut_in_a_host_table_usq056_t0535, a_national_bind_cut_usq068_with_the_database_t0535 (default refused before anything is kept, measured, control; run = Java); rules unspecified_sql a_national_bind_cut_to_the_bind_of_the_client_guid_2a4c92cd.
- Docs en/zh/ja: unspecified-behaviour.md (USQ056 bullet, USQ068 paragraph, registry row, counts), evidence/sql.md section, translation/java.md, dialects/compatibility/README.md; unspecified-inventory.tsv; sql.toml; Unspecified.java.

## Notes for others
- 2026-12-25 17:17 pm: dispatched (one agent, one branch t0533-bind-sizing, order T0533, T0535, T0534; same files), main e14d504f4. Code first; box round ends 17:47.
- 2026-12-25 17:42 pm: USQ068 approved for the national-bind cut (all sets). Re-estimated 2.5 h. Continue code; box next round.
- 2026-12-25 17:58 pm: checked: no other branch uses USQ068/069 (T0523/T0524 did not take them). USQ068 stays with T0535. Needs 30-40 min box, commit order T0533 fix, T0535, T0534.
- 2026-12-25 18:51 pm: verified 84a8a706d/71ee1c2a6/1ea108ffb; review sent.
- 2026-12-25 18:54 pm: must-fix (US7ASCII cut parity, point counts) sent to author.
- 2026-12-25 19:14 pm: 3432bb028 verified; re-review sent.
- 2026-12-25 19:15 pm: re-review: code PASS (after-block Java refusal accepted); evidence sql.md + oracle.rs comment must record the 10921/NLS_NCHAR measurement. Sent back.
- 2026-12-25 19:17 pm: 5a9b5b842 verified (evidence en/zh/ja + oracle.rs comment record the 10921/NLS_NCHAR measurement), meeting the reviewer condition; ready-to-merge, in batch 269.
- 2026-12-25 19:41 pm: merged in batch 269 (main 88b4df16d).
