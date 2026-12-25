---
id: T0535
title: "plsql=database, mixed sets: VARCHAR2 host-table elements and national binds are not checked for a silent cut"
owner: procobol-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 15
progress: 75
started: 2026-12-25 17:40
updated: 2026-12-25 17:58
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0533-bind-sizing
branch: t0533-bind-sizing
depends: T0506
claims: description sql/to_database.rs table and national binds, Java equivalent
---

## Brief

From T0506 (tasks/T0506-db-path-text-bind-cut.md, Notes for others): In mixed character sets, VARCHAR2 host-table elements and national (NCHAR/NVARCHAR2) binds may be cut silently, as single text binds were; neither has been measured on Oracle Free. Measure, then apply USQ056 (or the right point) before any host variable gets a value. Tests name the page IDs; Java equal or refused before running; docs en/zh/ja. Points: ask the PM for a USQ code. Start after T0506 is merged.

## Time
- 2026-12-25 17:40 → 17:43 procobol-engineer (3 min; the measurement itself ran inside the T0533 session)
- 2026-12-25 17:43 → 17:58 procobol-engineer (15 min, less the 3 min of the T0533 fix: 12 min)

## Log

- 2026-12-25 pm: created from T0506 report.

- 2026-12-25 17:38 procobol-engineer: measured on Oracle Database Free 23.26.4 (task slot, AL32UTF8 and JA16SJIS dbs; NLS_LANG none/US7ASCII/UTF8/JA16SJIS) with test host_tables_and_national_binds_in_each_character_set_t0535 (description oracle.rs, uncommitted): (a) host-table VARCHAR2 elements (bound as PL/SQL table of VARCHAR2(8000)) in MIXED sets come back cut silently to 8000 chars of NLS_LANG: AL32 db + US7ASCII RPAD 8001/16000/24000 -> 8000 bytes; + UTF8 32767 -> 24000, 8001 x U+30A2 -> 24000; + JA16SJIS 16001.. -> 16000, 8001 x U+30A2 -> 16000; SJIS db + AL32UTF8 32767 -> 32000; + US7ASCII 8001 -> 8000 (16001 ORA-06502); same set: no cut (AL32/AL32 32767 ORA-06502, 8001 x U+30A2 -> 24003; SJIS/SJIS 16001 ORA-06502, 8001 x U+30A2 ORA-06502). (b) national binds (NVARCHAR2(8191)): ASCII N'a' up to 16383 chars whole (32766 bytes), 16384 ORA-06502, in every set; U+30A2 x 10922/10923/16383 -> 21842 bytes (10921 chars) with NLS_LANG AL32UTF8/UTF8/JA16SJIS, i.e. cut silently in SAME and mixed sets (UTF-8 nencoding buffer 32764 bytes?), with US7ASCII 16383 -> 21844. So both are silent cuts; national is not tied to mixed sets: needs its own point (USQ068 proposed) and a finer measurement of the window per set.

- 2026-12-25 17:43 procobol-engineer: WIP, uncommitted in the worktree (not compiled: box went down during the check): oracle.rs Oracle::cut_given_elements (mixed sets: a VARCHAR2 host-table element given back with n + widest > 8000 x widest bytes of NLS_LANG -> maybe_cut -> USQ056 via usq056_after, same as scalars), const TABLE_TEXT = 8000, and the measuring test host_tables_and_national_binds_in_each_character_set_t0535 (writes rows to temp_dir/t0535-measured.txt; should become an asserting test). Still to do: Java parity for table elements (CobolDatabase executeBlock TableOut/plain table routes; cutTo within 8000 x widest), a cli oracle test of a block with a VARCHAR2 host table (default refused, measured cut + notice, run and Java), national: finer measurement of the cut window per NLS_LANG (U+30A2 x 10922 comes back as 21842 bytes in AL32UTF8/UTF8/JA16SJIS, 21844 in US7ASCII), then a point (USQ068 proposed: national bind cut, in every set) with refusal + docs + registry, docs en/zh/ja, compatibility table. Remaining estimate 2.5 h (size S -> M). state waiting-for-box.

- 2026-12-25 17:58 procobol-engineer: USQ068 approved by PM (national cut, every set). Written, UNCOMMITTED, untested (box down): Rust oracle.rs national_given (any set: a PIC N value given back with more than NATIONAL_BIND-4 = 32760 bytes of UTF-8 -> national_cut), Database::national_maybe_cut (trait default None, Logged forwards), to_database usq068_after at the 3 USQ056 sites; cut_given_elements (USQ056 for VARCHAR2 host-table elements, mixed sets, 8000 x widest). Java: Jdbc.cutGivenElements (cutTo within 8000 x widest), Jdbc.nationalGiven (cutTo within 32764 bytes UTF-8) + nationalMaybeCut, CobolSql.usq068After at the 5 usq056After sites, wrapped national local NVARCHAR2(16383) (was 8191, which gave ORA-06502 where run gives 16383 chars), Logged.textMaybeCut @Override nit fixed. Registry: sql.toml USQ068 (ORACLE, measured oracle-free 23.26.4), Unspecified.java rows written by hand (regenerate with COBALTITE_WRITE_UNSPECIFIED=1 on the box), rules tests (43 points, ORACLE list, a_national_bind_cut_to_the_bind_of_the_client_guid_2a4c92cd). Tests: cli oracle a_text_bind_cut_in_a_host_table_usq056_t0535 and a_national_bind_cut_usq068_with_the_database_t0535 (default refused/no row, measured + notice + row, control runs; run and Java); measuring test host_tables_and_national_binds_in_each_character_set_t0535 now asserts two facts and that each cut value is caught. Docs: unspecified-behaviour (USQ056 bullet, USQ068 paragraph, inventory 554 rows/USQ 66 + tsv row), evidence/sql (new T0535 section), translation/java (local types), compatibility, en/zh/ja. Note: the PM ledger (T0510 log) once assigned USQ068-069 to T0523/T0524; the coordinator approved USQ068 here, check for a clash. Claims: also touched cobaltite-rules registry/tests, Unspecified.java, docs inventory. progress 75 (code+tests+docs written; box runs and fixes left). state waiting-for-box.

## Result

## Notes for others
- 2026-12-25 17:17 pm: dispatched (one agent, one branch t0533-bind-sizing, order T0533, T0535, T0534; same files), main e14d504f4. Code first; box round ends 17:47.
- 2026-12-25 17:42 pm: USQ068 approved for the national-bind cut (all sets). Re-estimated 2.5 h. Continue code; box next round.
- 2026-12-25 17:58 pm: checked: no other branch uses USQ068/069 (T0523/T0524 did not take them). USQ068 stays with T0535. Needs 30-40 min box, commit order T0533 fix, T0535, T0534.
