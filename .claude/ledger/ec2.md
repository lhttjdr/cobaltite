# EC2 build machine: who uses it

One Spot box (`C:/Users/lhttjdr/.cobaltite/ec2/box.sh`). Before using it, add a line under "In use";
when finished, delete your line. Terminate the box (`box.sh down`) only when "In use" is empty after
your line is gone and `box.sh run 'pgrep -x cargo'` prints nothing. Lines older than 3 hours are
stale: check with `pgrep` before trusting them.

## In use














































































































(format: `- T0007 runtime-engineer since 2026-12-21 22:15: cargo test -p cobaltite-interp`)


- 2026-12-27 04:16 pm: box up 04:15 (user approved: at most 3 h, 3-9 USD) for batch 284. Cap 07:15.
- 2026-12-26 00:37 T0588 runtime-engineer used ~10 min (check workspace --tests 0 warnings; graph lib 29/29, cli graph 47/47 (2 ignored), description mq 13/13, cli mq_mode 6/6, rules manual_pages 3/3; target/tmp removed; box left up)
- 2026-12-26 00:39 T0594 runtime-engineer used ~8 min (rules lib 80/80, rules all green, interp micro_focus_dialects 9/9, java dialect_rm 1/1, manual_pages 3/3, grammars green; check workspace --tests 0 warnings; target/tmp removed; box left up: others in use)
- 2026-12-26 00:17 T0576 runtime-engineer used ~20 min (check workspace + description/interp --features odbc 0 warnings; interp sql 223/223, java sql 252/252, odbc-test.sh 16/16 + 35/35, java unspecified 2/2, rules unspecified_sql/manual_pages/docs_contents green; target/tmp removed; box left up: others in use)
- 2026-12-25 20:47 T0559 procobol-engineer used ~12 min (check touched crates + workspace --tests 0 warnings; interp sql 210/210, java sql 239/239 after fix, description 58+13, rules manual_pages 3/3; oracle-test.sh task slot KEEP=1: description 72+13, cli oracle 34/34, oracle_sjis 8/8; target/tmp removed; box left up)
- 2026-12-25 20:20 merge agent batch 270 rerun (merge-1225s + T0552 fix 1dc84b773 + T0539/T0554 60c2d2c1a) used ~17 min: GREEN. T0539 conflicts: odbc.rs trait (both methods sets), options.rs Default (target_postgresql + cursor_type/concurrency fields), todo.md / compat note 19 en/zh/ja (not-yet list: stored procedures, host tables, WHERE CURRENT OF in dynamic SQL, INIT, Java; prefixes sentence and DESCRIBE forms kept), openesql.md en/zh/ja (HEAD list + WHERE CURRENT OF in dynamic SQL); registry unchanged by T0539 (332 points, USQ 50, inventory 567). fm4: checks 0 warnings x3, 261 binaries 3629/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 72+13+0+33+8=126 merge slot (wait 0), mq 13+8=21, total 705 s; main 5b64b76ce pushed; worktree, branch, w/merge-1225s removed; merge-warm kept; box left up; also removed w/t0539, t0540, t0552, t0555 (merged, idle)
## Log
- 2026-12-27 14:33 grammar-engineer: T0441 used ~25 min (check, related crates, golden full after the full test of batch 287); target/tmp and target/release deleted, box left up
- 2026-12-27 14:10 grammar-engineer: T0441 parser tests (diagrams, dialects), 9 short runs 13:37 to 14:06, not registered under In use while running; target/tmp of w/t0487-mf-gaps removed; box left up
- 2026-12-27 10:38 grammar-engineer: T0489 review fixes (rules, parser diagrams; about 2 min); box left up, own folder t0490 removed
- 2026-12-26 16:42 T0656 T0662 procobol-engineer used ~26 min (review fix e28405ca3; Oracle slot task), target/tmp deleted, box left up
- 2026-12-26 16:12 T0653 T0626 T0569 T0526 T0656 T0662 procobol-engineer used ~99 min (Oracle slot task): check workspace --tests 0 warnings; Oracle suite 93/93, 13/13, 53/53, sjis 8/8; java 294/294; commit e91c17a99; target/tmp deleted, box left up
- 2026-12-26 09:42 T0637+T0601 procobol-engineer used ~10 min (0c9587cdf: check workspace --tests and --features odbc 0 warnings; rules 203, java unspecified 2, description 71, interp sql 248, java sql 278, cli compile+input+json 89, odbc-test.sh 22+47; all green). Box left up.
- 2026-12-26 05:28 merge agent batch 279: GREEN on the 2nd run, main d6a30128a pushed (T0607 de235a1e8, T0604+T0638 e98ea9031, T0622+T0631 329cd35fb, T0621+T0619 bafb4c2b1, T0596 ca01eaa94, T0545+T0624 aea3f922f, T0606+T0620+T0636 e173e0a9f, T0575+T0561 03dcbead1, T0623+T0571 8abb6a23a). 1st run: only cobaltite-lsp has_every_list_of_the_parser failed (MF-MANAGED.txt of T0619 not in LISTS), fixed by d6a30128a. Conflicts: unspecified-behaviour en/zh/ja, inventory, sql.toml, Unspecified.java, unspecified_sql.rs, java micro_focus.rs, evidence README and micro-focus.md en/zh/ja, dialects.rs (list form of T0606 kept, it leaves ILGEN, DOTNET, JVMGEN alone). Registry 368 (USQ 67, last USQ094), inventory 591 rows. fm4 835 s and 787 s: checks 0 warnings x3, 267 binaries 3844/0, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 84+13+0+43+8=148 merge slot (0 refusals, peak 161/400 and 106/400 processes, 228/622 and 138/622 sessions), mq 13+8=21; overview no difference. Worktree, branch, w/batch279 removed; merge-warm kept; w/ dirs and worktrees of the merged tasks not removed; box left up.
- 2026-12-26 03:05 T0577 runtime-engineer review fix, used ~7 min (interp sql 230/230, java sql 259/259, odbc-test.sh 16/16 + 40/40, 0 warnings; target/tmp removed; box left up)
- 2026-12-26 02:55 T0577 runtime-engineer used ~9 min (check workspace 0 warnings; interp sql 230/230, java sql 259/259, odbc-test.sh 16/16 + 40/40; target/tmp removed; box left up)
- 2026-12-26 03:24 merge agent batch 278 used ~15 min: GREEN on the 1st run, main 5c52be314 pushed (T0605 e6e325617, T0577 b76b67f6b; T0621 not in it). No conflicts, no fn lost, docs en/zh/ja in step, no Cargo, diagram or .claude change. fm4 897 s: checks 0 warnings x3, 264 binaries 3747/0, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 80+13+0+38+8=139 merge slot (wait 0; 0 refusals, peak 119/400 and 106/400 processes, 164/622 and 135/622 sessions), mq 13+8=21. T0605 JA16SJIS half ran: its CBL_T0605S* tables were made and dropped in the merge-ja16sjis database 03:16:16-03:17:59. Worktree, branch, w/merge-1226d removed; merge-warm kept; box left up.
- 2026-12-26 02:39 merge agent batch 277: GREEN on the 1st run, main c89bf5c76 pushed (T0618 1fa8c7f6b, T0580 79211537a, T0589 22668ec80, T0603 81994242a, T0602 e67628377, T0564 5dc05ce37). Conflicts: reference/SHA256SUMS (T0618 + T0580 rows, both kept); unspecified-behaviour en/zh/ja totals (T0580, T0589, T0603) and unspecified-inventory.tsv (T0589 + T0603 rows, all kept). Recounted from the files: registry 351 (USQ 61, UTP 5, UDT 8) = the three docs = Unspecified.java; inventory 574 rows (47 undefined, 7 unspecified, 520 unknown). No fn lost; T0602 itself replaced 2 tests in graph mq.rs. No Cargo change; overview regenerated, no difference. fm4 863 s: checks 0 warnings x3, 264 binaries 3743/0, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 80+13+0+36+8=137 merge slot (wait 0; 0 refusals, peak 112/400 and 106/400 processes, 142/622 and 135/622 sessions), mq 13+8=21. Worktree, branch, w/merge-1226c removed; merge-warm kept; w/ dirs and worktrees of the merged tasks not removed; box left up.
- 2026-12-26 01:06 merge agent batch 276 used ~14 min of box time: GREEN on the 1st run, main a480da89b pushed (T0551 108c0a712, T0588 09cfa48eb, T0594 2acf328fa incl. T0592 5d47c93a4, T0597 cd49b6626). Conflicts only append-on-append: evidence README en/zh/ja (T0582 + T0592 + T0597 sections), evidence micro-focus.md en/zh/ja (T0592 + T0597), reference/SHA256SUMS (T0592 + T0597 rows); all kept, 0 lines lost vs either side. Registry 344 = unspecified-behaviour en/zh/ja = Unspecified.java; no Cargo or diagram changes; todo.md still deleted. fm4 706 s: checks 0 warnings x3, 263 binaries 3693/0, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 80+13+0+36+8=137 merge slot (wait 0), mq 13+8=21. full-merge4.sh now prints the T0582 listener report: merge 0 refusals, peak 115/400 processes, 154/622 sessions; merge-ja16sjis 0 refusals, 112/400, 139/622. Worktree, branch, w/merge-1226b and w/t0551, t0588, t0594, t0592, t0597 removed (disk 56%); merge-warm kept; box left up.
- 2026-12-26 00:40 merge agent batch 275 used ~16 min: GREEN on the 1st run, main 38dfd64b1 pushed (T0581 9e92dd2ec, T0582 3b266954c, T0576 b6c529152). Conflicts: evidence README en/zh/ja (T0567 ISO-2022-JP section and T0582 Oracle CONNECT section both kept). Registry 343 -> 344 (USQ089 only from T0576); unspecified-behaviour en/zh/ja and Unspecified.java agree, no regeneration needed. fm4 743 s: checks 0 warnings x3, 263 binaries 3682/0, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 79+13+0+35+8=135 merge slot (wait 0), mq 13+8=21, no overview change needed. Merge slot already at PROCESSES 400 (restarted 14:18 UTC); listener.log: 0 refusals during the run (122 old TNS-12516, last 13:50 UTC), peak 109/400 processes, 131/622 sessions (fm4 does not run the oracle-test.sh report itself). Worktree, branch, w/merge-1226a and w/t0576, t0581, t0582 removed; merge-warm kept; box left up (T0551 cargo running).
- 2026-12-26 00:37 T0551 procobol-engineer used ~15 min (task slot KEEP=1: ora_17157 3/3 alone, full oracle-test.sh x2 green 78+13+36+8; check --workspace --tests 0 warnings; 108c0a712; target/tmp removed; box left up)
- 2026-12-26 00:18 merge agent batch 274 used ~30 min: run 1 (T0551 fd353cc73 + T0578 7ea5e6dc1 + T0579 90f297e5a) red only in T0551's new probe the_text_binds_of_the_jdbc_driver_ora_17157 (oracle.rs:4261: 32766 setNString into LONG gave 1, expected ORA-1401); passed alone twice on the merge slot, so intermittent under load; logs in w/batch274-run1. T0551 dropped. Run 2 (T0578 + T0579) GREEN, 691 s: checks 0 warnings x3, 263 binaries 3676/0, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 77+13+0+35+8=133, mq 21, overview pages unchanged. Conflicts: docs/todo.md modify/delete (deleted), translation/java.md en/zh/ja STOP paragraph (main kept; T0578 PL/SQL lines kept). main 321bf9908 pushed; worktree and w/merge-1225x removed; merge-warm kept; box left up (other cargo running).
- 2026-12-25 23:39 merge agent batch 273 used ~20 min: GREEN on the 1st run, main 91307ac59 pushed (T0512 9a7568fc9, T0566 30d0186ed, T0568 860a3a75e, T0461 92b455f14, T0567 070244500). Conflicts: T0512 vs main registry (sql.toml, cases.rs, Unspecified.java: both kept; unspecified_sql.rs 59 points; unspecified-behaviour en/zh/ja 341 then 343 with USC 31 and UFI 1 for T0567, SQL paragraph USQ078 plus USQ081-088), evidence README en/zh/ja (T0574 and T0567 sections both kept). T0567 had not regenerated Unspecified.java (UFI015, USC047, UCI001/002 texts): regenerated on EC2, 290c22bba. fm4 742 s: checks 0 warnings x3, 263 binaries 3676/0, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 77+13+0+35+8=133 merge slot (no -1012 flake), mq 13+8=21, overview test current without WRITE_OVERVIEW. Worktree and w/merge-1225w removed; merge-warm kept; box left up (another cargo pid 253691 was running at 23:39).
- 2026-12-25 23:13 merge agent batch 272 used ~65 min: GREEN on 3rd full run, main ea4d11447 pushed (T0548 8d23c3b5c, T0378 f99022115, T0574 458296e54; T0551 2e65eb9f2 left out). T0551 conflicts resolved (registry/test/Unspecified.java = main, which already has USQ078 and USQ077; behaviour docs main + USQ row 52 perhaps Oracle Free (8 oracle-free + 44 oracle-free?), which corrects the 53 of batch 271; compat zh/ja T0551 lines), branch merge-1225v-with-t0551 kept. Run 1 (with T0551): T0551 a_text_bind_sized_to_its_value_guid_2a4c92cd fails on the USQ077 refusal (FETCH C1 after its OPEN 40000 failed/not open, run and Java) plus 4 usq051 -1012. Runs 2 and 3 (without T0551): 2 and 12 cli oracle failures, all SQLCODE -1012 or an OPEN that failed (usq051 x5, interpreter_binds_a_charf, parse_error_offset x2, host_length, with_the_database_and_with_the_answers, refused_with_the_database, cstop_abnormal_end): intermittent, the same tree passed cli oracle alone 35/35 twice and plain main 35/35; run 4 green: checks 0 warnings x3, 262 binaries 3657/0, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 74+13+0+35+8=130, mq 13+8=21, overview test current, 629 s. origin/main had moved (.claude only, 3 commits): merged, no code change. Worktrees, w/merge-1225v and w/merge-1225w removed; merge-warm kept; box left up
- 2026-12-25 22:05 merge agent batch 271b used ~50 min: GREEN, main 45294fdc8 pushed (T0541/T0544/T0542, T0556, T0558, T0497, T0478, T0394, T0547, T0559; T0461 left out). Resolutions reused from merge-1225t (registry 333 points, USQ 51, inventory 568; Unspecified.java +USQ078); T0559 evidence sql.md en/zh/ja both kept. Runs: #2 (with T0461+T0559) and #3 (T0461, no T0559) red, 11 cli oracle tests with SQLCODE -1012 (usq051 x5, the_interpreter_binds_a_charf..., parse_error_offset x2, host_length_with_the_database, with_the_database_and_with_the_answers, refused_with_the_database) and in #2 only 2; #4 without T0461 green: checks 0 warnings x3, 261 binaries 3651/0, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 74+13+0+35+8=130 merge slot, mq 13+8=21, 643 s; overview regenerated, only EOL noise. Worktree and w/merge-1225u removed; branch merge-1225u-with-t0461 kept; merge-warm kept; box left up
- 2026-12-25 21:25 merge agent batch 271 (merge-1225t: T0541 T0551 T0556 T0558 T0497 T0548 T0478 T0394 T0547) used ~30 min: RED, main not touched. Conflicts: T0541 vs main registry (sql.toml/inventory both kept; unspecified_sql.rs 51 points, SQL 28 last USQ078; unspecified-behaviour en/zh/ja totals 333/USQ 51, inventory 568, row + SQL paragraph), compat zh/ja (T0541 USQ078 line + T0551 PL/SQL line), T0556 SQL paragraph (+USQ076); Unspecified.java regenerated (+3 USQ078 rows) d89021c23. fm4 798 s: checks 0 warnings x3, 262 binaries 3646/5 failed, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 75+13+0+33/1+8 merge slot, mq 11/2+8. Failures: T0548 99183bd31 (alone too) java micro_focus declare, parameterized_section_with_its_argument_by_name, files_and_calls/keyed_and_sorted what_it_looks_like (PROGRAM-ID. SD/REPORT, sd section: incomplete parse), cli mq_mode q100010 x2 (CALL ... SD: not understood); T0541 x T0551 oracle a_text_bind_sized_to_its_value_guid_2a4c92cd (T0541 Java refuses texts of 32766+ chars, ORA-17157; T0551 expects Java to bind 32767/40000). Worktree and w/merge-1225t removed, branch merge-1225t kept; merge-warm kept; t0548 target/tmp removed; box left up
- 2026-12-25 19:34 T0540 review fixes used ~6 min (check 0 warnings, interp sql 202/202, java prefix 1/1, manual_pages, parser openesql; target/tmp removed; box left up)
- 2026-12-25 20:00 merge agent batch 270 (merge-1225s: T0552 b375e940d, T0540/T0546 89bb2add6, T0555/T0557 0c0dc6cee) used ~18 min: RED, main not touched. Conflicts resolved (T0552: oracle.rs fn union, unspecified_sql.rs 50 points/SQL 27 last USQ077, sql.toml +USQ077, to_database.rs comment+INVALID_CURSOR with offset: None, Unspecified.java regenerated identical, unspecified-behaviour en/zh/ja row + totals 332/USQ 50; T0540: evidence sql.md en/zh/ja, reference README, SHA256SUMS both-add). fm4: checks 0 warnings x3, 261 binaries 3619/1 FAILED input::pro_cobol_release_of_the_command_line (input.rs:2135 expects "whether the cursor C1 is still open after ROLLBACK", gets USQ077 refusal from T0552 not_closed; test already in T0552 base, so T0552 b375e940d brings it), golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 71+13+0+33+8=125, mq 13+8=21, total 690 s. Worktree and w/merge-1225s removed (disk 75%), local branch merge-1225s kept for its resolutions; merge-warm kept; box left up; also removed w/t0539, t0540, t0552, t0555 (merged, idle)
- 2026-12-25 19:24 T0546/T0540 grammar/runtime agent used ~40 min (check 0 warnings; odbc-test, interp/java sql, rules, parser, grammars, semantics+interp, golden full 510+459 0 differ, NIST samples; dropped a leftover cbl_odbc_my table in the cobaltite PostgreSQL db from a concurrent run; target/tmp removed; box left up for others)
- 2026-12-25 19:14 T0539/T0554 runtime-engineer used ~30 min (psqlODBC C probes in /tmp/t0539, removed; check --workspace --tests 0 warnings; odbc-test interp 28/28, description lib 13/13; interp sql 201/201; rules, ir, runtime green; java sql not_yet 1/1; manual_pages 3/3; 83ddd4481, 9504a23a5; target/tmp removed; box left up)
- 2026-12-25 17:42 T0533 procobol-engineer used ~17 min (T0533 352b39fdf: check --workspace --tests 0 warnings, description+cli --features oracle check 0 warnings, oracle-test.sh a_text_ 3 cli + 2 description ok, java sql 218/218, rules manual_pages 3/3; T0535 measurement run; box went down during the last check; target/tmp not removed)
- 2026-12-25 18:51 T0533 procobol-engineer used ~45 min (T0533 fix 84a8a706d, T0535 71ee1c2a6, T0534 1ea108ffb: check 0 warnings, oracle check 0 warnings, rules 4 suites green, java sql 218/218, oracle-test.sh a_text_longer/t0535/t0534 green; target/tmp removed)
- 2026-12-25 19:13 T0535 procobol-engineer used ~15 min (review fix 3432bb028: check 0 warnings, oracle check 0 warnings, rules 4 suites green, java sql 218/218, oracle-test.sh t0535 national 1/1 over 5 sets; target/tmp removed)
- 2026-12-25 17:21 T0529 procobol-engineer used ~11 min (review fixes 4a7f3c5bf: check 0 warnings, odbc-test, interp sql 191, java sql 219, rules; target/tmp removed; box left up for others)
- 2026-12-25 17:07 T0528 runtime-engineer used ~9 min (review fixes bd75d6182: check 0 warnings, runtime --lib 148/148, interp micro_focus_3_2_files 6/6 + mf_run_time_directives 9/9 + micro_focus 2/2, rules unspecified+manual_pages+docs_contents 21+3+3, java unspecified 2/2 after regeneration, cli compile 1/1; target/tmp removed; box left up)
- 2026-12-25 16:53 T0527/T0528 runtime-engineer used ~20 min (T0527 93e3329a7: check --workspace --tests 0 warnings, runtime --lib 147/147, interp micro_focus_3_2_files 6/6 + mf_run_time_directives 9/9, java micro_focus 2/2, rules manual_pages 3/3, cli compile 1/1; T0528 bf22bc4ce: check 0 warnings, runtime configuration:: 11/11, interp micro_focus 2/2, rules unspecified+manual_pages+docs_contents 21+3+3, java unspecified 2/2 after COBALTITE_WRITE_UNSPECIFIED=1; target/tmp and target/release removed; box left up for the PM)
- 2026-12-25 19:17 merge agent batch 269 (merge-1225r: T0532 f804d2956, T0533/T0534/T0535 5a9b5b842, T0543 72666a7ed, T0038 07e829269) used ~25 min: green first run; conflicts unions: oracle.rs (end-of-file appends, fn union checked with comm), unspecified_sql.rs (49 points: ORACLE +USQ068, SQL 26 last USQ076, exclusion +USQ068/USQ076; fn union checked), sql.toml, Unspecified.java (COBALTITE_WRITE_UNSPECIFIED=1: identical), inventory.tsv (+USQ076 +USQ068; T0543 5 URR rows clean), evidence sql.md en/zh/ja, unspecified-behaviour en/zh/ja (USQ056 first line of T0506 kept, USQ076 and USQ068 sections, values paragraph names USQ068), compat zh/ja (T0525 RAW line + T0533 PL/SQL line), SHA256SUMS append; totals: 331 points (URR 20, USQ 49), inventory 567 rows, area 77 (+T0532 1, T0535 1, T0543 5), unknown 517, USQ row 72/68/52, URR row 49. fm4: check 0 warnings x3, 261 binaries 3605/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 71+13+0+32+8=124 merge slot (wait 0), mq 13+8=21; total 711 s; main 88b4df16d pushed; worktree, branch, w/merge-1225r removed (disk 82%, 18G free); merge-warm kept; box left up; also removed w/t0539, t0540, t0552, t0555 (merged, idle)
- 2026-12-25 18:56 merge agent batch 268 (merge-1225q: T0530 1f8b6e779, T0550 43e7d713c, T0011 f13890a5f, T0015 4138a0cd3) used ~14 min: green first run; only conflicts end-of-file appends in docs/{,zh/,ja/}evidence/README.md and reference/SHA256SUMS, both sides kept, no markers left; no test file conflicted; no registry/spec changes (no recount, no overview). fm4: check 0 warnings x3, 261 binaries 3598/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 70+13+0+26+8=117 merge slot (wait 0), mq 13+8=21; total 665 s; main 9aeef6825 pushed; worktree, branch, w/merge-1225q, w/t0530-core-keywords, w/t0550-typedef-77 removed; merge-warm kept; box left up; also removed w/t0539, t0540, t0552, t0555 (merged, idle)
- 2026-12-25 18:36 merge agent batch 267 (merge-1225p: T0511 d33a8e343, T0525 54dbee2d1, T0518 87b90a963, T0523/T0524 aefabdffa, T0527/T0528 bd75d6182, T0521/T0529 4a7f3c5bf, T0536/T0505 b66ed7f79, T0538 3ef6549ea) used ~28 min: green first run; conflicts resolved as unions: unspecified_sql.rs 47 points (SQL 25, last USQ071; MF + USQ072/074/075), exclusion list + USQ072/074/075, fn union checked with comm in each conflicted test/code file; odbc.rs trait + Scrolling/Orientation/set_connection (T0511) and Described/Sqlvar/sqlvar_of (T0529), driver.rs imports, to_odbc.rs odbc_set_connection + commit/describe fns; Java tests NOT_YET union; sql.toml, evidence sql.md/README, inventory, compat en/zh/ja (RAW cut line, LOB lines, RELEASE line, OpenESQL DESCRIBE + SET CONNECTION), openesql.md, todo.md line merged; totals recounted from registry and tsv: 324 points (URR 15, USQ 47), inventory 560 rows, area 70 (+T0511 1, T0525 1, T0518 1, T0503 2, T0529 2), unknown 510, USQ 71/67; Unspecified.java regenerated on EC2 (order only, 1b7641b8d). fm4 with WRITE_OVERVIEW: check 0 warnings x3, 260 binaries 3591/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 70+13+0+26+8=117 merge slot (wait 0), mq 13+8=21; total 695 s; overview only CR, no commit; main 1b7641b8d + ledger 0275ebe50 pushed; worktree, branch, w/merge-1225p and w/ of the 8 tips removed (disk 66%); merge-warm kept; box left up; also removed w/t0539, t0540, t0552, t0555 (merged, idle)
- 2026-12-25 17:18 merge agent batch 266 (merge-1225o: T0506 12c837864, T0522 d6dde855c) used ~21 min: green first run; T0506 vs main: unspecified-behaviour en/zh/ja (USQ063-065 kept + new USQ056 text), compat zh/ja (T0516/T0519 RAW line + T0506 sentence); T0522: Unspecified.java, inventory, table, evidence sql.md union; unspecified_sql.rs 42 points, SQL 23 (both sides had written 22), last USQ067, exclusion list union, fn union checked with comm; status line 313 points / USQ 42; inventory 553 rows, area tasks 63 (+T0522), unknown 503, USQ row 65/61/51; Unspecified.java regenerated: unchanged. fm4: check 0 warnings x3, 260 binaries 3560/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 68+13+0+23+8=112 merge slot (wait 0 s), mq 13+8=21; total 665 s; main e14d504f4 pushed (last commit doc-only recount after the test); worktree, branch, w/merge-1225o, w/t0506-text-bind-cut, w/t0522-after-release removed (disk 76%); merge-warm kept; box left up; also removed w/t0539, t0540, t0552, t0555 (merged, idle)
- 2026-12-25 16:52 merge agent batch 265 (merge-20261225n: T0485 358ace011, T0473 f677d7e02) used ~15 min: green first run; T0485 clean; T0473 vs main (T0510): unspecified_sql.rs 41 SQL points, exclusion list and comments combined, fn union checked with comm; unspecified-behaviour en/zh/ja 312 points / USQ 41, inventory 552 rows, area tasks 62 (+T0473), unknown 502, USQ row 64/60/51; evidence README and sql.md en/zh/ja both sections kept; Unspecified.java and overview regenerated: unchanged. fm4: check 0 warnings x3, 260 binaries 3556/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 68+13+0+21+8=110 merge slot (wait 0 s), mq 13+8=21; total 653 s; main 6c6a8c9d7 pushed; worktree, branch, w/merge-20261225n, w/t0485-mf-grammar-t04850, w/t0473-sqlerrd-point removed (disk 73%); merge-warm kept; box left up; also removed w/t0539, t0540, t0552, t0555 (merged, idle)
- 2026-12-25 16:20 merge agent batch 264 (merge-20261225m: T0510 f188df0e7, T0503 6fc2299d2) used ~18 min: green first run; conflicts only T0510 vs main (T0508): sql.toml and Unspecified.java union (USQ060-062 + USQ063-065), unspecified_sql.rs (40 SQL points, ORACLE 8, MF 10, exclusion list union, doc comments merged; fn union checked with comm), unspecified-behaviour en/zh/ja (table union, EXEC SQL paragraph names both, inventory 551 rows, area tasks 61, unknown 501, USQ row 63/59/51), inventory.tsv union; T0503 merged clean but had not updated the status count nor Unspecified.java: fixed in cb0154339 (311 points, URR 9, USQ 40; Unspecified.java regenerated with COBALTITE_WRITE_UNSPECIFIED=1, +URR043/URR044 rows, USQ union identical). URR043/URR044 have no inventory.tsv rows (T0503 added none). fm4: check 0 warnings x3, 260 binaries 3548/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 68+13+0+21+8=110 merge slot (wait 0 s), mq 13+8=21; total 647 s; ledger commit 78bd8878c merged in; main c15f90841 pushed; worktree, branch, w/merge-20261225m, w/t0510-openesql-dynamic, w/t0503-mf32-tuner-list removed on EC2 (disk 69%); merge-warm kept; box left up; also removed w/t0539, t0540, t0552, t0555 (merged, idle)
- 2026-12-25 16:12 merge agent batch 263 (merge-20261225l: T0520 ada8781b7, T0516/T0517/T0519 b3f6593a0) used ~22 min: green first run; no conflicts (oracle.rs fn union checked with comm, none lost). fm4: check 0 warnings x3, 260 binaries 3535/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 67+13+0+21+8=109 merge slot (wait 0 s), mq 13+8=21; total 575 s; main 7810f2180 pushed; worktree, branch, w/merge-20261225l removed on EC2 (disk 66%); merge-warm kept; box left up for the PM
- 2026-12-25 15:27 merge agent batch 262 (merge-20261225k: T0508 f276548f3, T0515 356a3934b, T0507 190eb4993) used ~17 min: green first run; conflicts only T0508 vs main: sql.toml and Unspecified.java union (USQ056/058/059 + USQ060-062), unspecified_sql.rs (37 SQL points, ORACLE 8, MF 7, exclusion list union, fn union checked), unspecified-behaviour en/zh/ja (306 points / USQ 37, table and sections union, inventory 548 rows, unknown 498, area tasks 58, USQ row 60/56/51), inventory.tsv union plus the missing USQ056 row; T0515 and T0507 clean. fm4: check 0 warnings x3, 260 binaries 3533/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 67+13+0+20+8=108 merge slot (wait 0 s), mq 13+8=21; total 646 s; main 7052c33a7 pushed; worktree, branch, w/merge-20261225k and w/t0507-*, w/t0508-*, w/t0515-* removed on EC2 (disk 64%); merge-warm kept; box left up for the PM
- 2026-12-25 15:08 merge agent batch 261 (merge-20261225j: T0509 1fc08a9c4, T0499 67c896be3) used ~16 min: green first run; conflicts only T0509 vs main (T0455): sql.toml and Unspecified.java union (USQ056 + USQ058/059), unspecified_sql.rs (34 SQL points, ORACLE +USQ056, MF +USQ058/059, exclusion list union; fn union checked), unspecified-behaviour en/zh/ja (status 303 points / USQ 34, table union, EXEC SQL paragraph names both, inventory 544 rows, unknown 494, area tasks 54, USQ row 56/52); T0499 merged clean, callers of located/path(creating) checked; Odbc trait has one impl (Driver). fm4: check 0 warnings x3, 260 binaries 3529/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 67+13+0+19+8=107 merge slot (wait 0 s), mq 13+8=21; total 675 s; main e293fbb5e pushed; worktree, branch, w/merge-20261225j and stale w/merge-20261225i removed on EC2 (disk 67%); merge-warm kept; box left up. Note: USQ056 (T0455) has no row in unspecified-inventory.tsv (pre-existing in main).
- 2026-12-25 14:09 merge agent batch 260 (merge-20261225i: T0455 5b9352de1, T0501 4dbbc1ad6, T0500 3a66fa704) used ~25 min: green after a merge fix; conflicts unspecified_sql.rs (32 points, ORACLE +USQ056, MF +USQ055, exclusion USQ054+USQ055+USQ056, fn union checked), sql.toml and Unspecified.java union (USQ053-056), unspecified-behaviour en/zh/ja (table and sections union, status 301 points / USQ 32, summary names USQ056), compatibility zh/ja (VAR line of T0500, RAW line of T0501, PL/SQL line of T0455), todo items 41 and 44 deleted; first run red: InSet test database of T0455 lacked the raws parameter T0501 added to Database::open/nationals (E0050), fixed in 3721bd05d; rerun fm4: check 0 warnings x3, 259 binaries 3503/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 66+13+0+19+8=106 merge slot, mq 13+8=21; total 590 s; main dc4fe1c8c pushed (ledger 3d2b6f219 merged in first); local worktree and branch removed; w/merge-20261225i NOT removed on EC2 (box shutting down at its 3-hour cap); merge-warm kept.
- 2026-12-25 13:41 T0500 procobol-engineer used ~8 min (refused_with_the_database on origin/main 633b12815 and on the branch, then cli oracle 18/18 on the branch; scratch worktree and its target dir removed; box left up)
- 2026-12-25 13:37 T0455 procobol-engineer used ~5 min (round 3: check --workspace --tests and description oracle feature 0 warnings; description lib, plsql lib, interp sql 160/160, java sql 188/188, java unspecified, rules unspecified/unspecified_sql/manual_pages; target/tmp removed; box left up)
- 2026-12-25 13:32 T0500 procobol-engineer used ~35 min (check 0 warnings; interp sql 162/162, java sql 190/190, java unspecified 2/2, rules, description, ir; oracle-test.sh task slot; target/tmp and release removed; box left up)
- 2026-12-25 13:32 T0463 grammar-engineer used ~4 min (cli check --tests 0 warnings, index_cache 3/3; target/tmp removed; box left up)
- 2026-12-25 13:28 T0463 grammar-engineer used ~13 min (re-review fixes: check --workspace --tests 0 warnings; semantics+interp 62 binaries ok; cli index_cache 3/3, compile 18/18; rules manual_pages/unspecified/docs_contents ok; java micro_focus 73/73, programs 34/34, unspecified 2/2 after COBALTITE_WRITE_UNSPECIFIED=1; target/tmp removed; box left up)
- 2026-12-25 13:43 merge agent batch 259 (merge-20261225h: T0484 58f49c003, T0463 bc5934a3e) used ~11 min: green; conflicts T0484 vs main (T0496): directives.toml, Unspecified.java and unspecified-behaviour tables union (UDI061-068 + UDI069), options.rs test PREXML from main + BASIS from T0484, todo.md BASIS paragraph dropped with main gap counts; T0463: copy_include.rs (has_word dropped with its only use, basis_not_taken kept), java micro_focus.rs and evidence README en/zh/ja union (fn union checked); registry 300 (UDI 49, UDT 7, USR 10), inventory 542 rows (UDT 43, UNC 20, unknown 492, area tasks 52) in docs en/zh/ja; full-merge4 with WRITE_OVERVIEW (overview only EOL noise): check 0 warnings x3, 259 binaries 3492/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 59+13+0+18+8=98 merge slot (wait 1 s), mq 13+8=21; total 320 s; main cd52e41c3 pushed (ledger commit 633b12815 merged in first); w/merge-20261225h, worktree and branch removed, merge-warm kept; disk 78% (22 GB free); box left up.
- 2026-12-25 13:14 merge agent batch 258 (merge-20261225g: T0144 37dd1e15c, T0481 2a51adb99, T0496 22c452f19) used ~10 min: green; conflicts unspecified_sql.rs (count 31, MF list +USQ055, exclusion USQ054+USQ055, both tests kept, fn union checked), sql.toml and Unspecified.java (union; regenerated with COBALTITE_WRITE_UNSPECIFIED=1, identical), evidence/sql.md en/zh/ja (T0471, T0481, USQ055 kept), unspecified-behaviour en/zh/ja, inventory TSV, SHA256SUMS (union, 13 new lines sha256sum -c OK); registry 288 (USQ 31, UDI 48) and inventory 540 rows (USQ 54, unknown 490, area tasks 50) fixed in docs en/zh/ja; full-merge4: check 0 warnings x3, 258 binaries 3462/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 59+13+18+8=98 merge slot (wait 0), mq 13+8=21; total 303 s; main fef5e85fd pushed; w/merge-20261225g, local worktree and branch removed, merge-warm kept; disk 81% (19 GB free); box left up.
- 2026-12-25 13:11 T0463 grammar-engineer used ~13 min (review fixes: check --workspace --tests 0 warnings; interp micro_focus 187, parser dialects/diagrams, interp+semantics+rules+ir all 79 binaries ok; java micro_focus 73/73, programs 34/34; cli index_cache 3/3, compile 18/18 no Skipped; COBALTITE_GOLDEN=full golden 3/3; target/tmp and release removed; box left up)
- 2026-12-25 13:01 T0496 runtime-engineer used ~3 min (review fixes: workspace check 0 warnings; rules lib 79/79, unspecified 20/20, manual_pages 3/3, mf_directives 4/4; interp micro_focus_defaults 7/7; java unspecified 2/2 after regenerating; target/tmp removed; box left up)
- 2026-12-25 12:50 T0496 runtime-engineer used ~6 min (rules check + workspace check 0 warnings; rules lib 79/79, unspecified 20/20, manual_pages 3/3, mf_directives 4/4; java unspecified 2/2 after regenerating; interp micro_focus 182/182, micro_focus_defaults 7/7; target/tmp removed; box left up, others in use)
- 2026-12-25 12:48 T0463 grammar-engineer used ~12 min (run5+run6: workspace check 0 warnings; parser/rules/ir/interp/semantics all binaries ok with COBALTITE_WRITE_OVERVIEW=1; java micro_focus 73/73, programs 34/34; COBALTITE_GOLDEN=full golden 3/3 + nist 5/5; target/tmp and target/release removed; box left up)
- 2026-12-25 12:39 T0243 runtime-engineer used ~3 min (java check 0 warnings; java micro_focus external_names+filename_mapping 4/4; target/tmp removed; box left up)
- 2026-12-25 12:36 T0243 runtime-engineer used ~6 min (review fixes: check 0 warnings; runtime lib 142/142, interp micro_focus_3_2_files 3/3, micro_focus 181/181, dialects/objects/pcw green, java micro_focus filename_mapping+external_names 4/4; target/tmp removed; box left up)
- 2026-12-25 12:26 T0463 grammar-engineer used ~28 min (4 runs: workspace check 0 warnings; interp+semantics+parser+rules all binaries ok; java micro_focus/programs ok; COBALTITE_GOLDEN=full golden 3/3 + nist 5/5 ok; target/tmp removed; box left up)
- 2026-12-25 12:23 T0243 runtime-engineer used ~12 min (workspace check 0 warnings x3; runtime lib 142/142, interp micro_focus_3_2_files 3/3 + micro_focus 181/181 + 7 other MF binaries green, java filename_mapping 3/3, manual_pages 3/3; target/tmp removed; box left up)
- 2026-12-25 12:15 T0144 procobol-engineer used ~25 min (check 0 warnings x4, description lib 47/47, rules 79/79 + manual_pages 3/3, interp sql 165/165, java sql 193/193, odbc-test.sh 6/6 + 7/7; target/tmp and release removed; box left up)
- 2026-12-25 12:15 T0486 grammar-engineer used ~15 min (diagrams 10/10, manual_pages 3/3, overview rewrite, workspace check 0 warnings; target/tmp and target/release removed; box left up)
- 2026-12-25 11:22 T0477 grammar-engineer used ~12 min (check 0 warnings x2, related tests green; target/tmp removed; box left up)
- 2026-12-25 10:02 T0454 java-engineer used ~5 min (follow-up: workspace check 0 warnings, description lib nls 16/16, oracle_sjis 7/7; target/tmp removed; box left up)
- 2026-12-25 12:54 merge agent batch 257 (merge-20261225f: T0486 776513d2b, T0495 f3d9a61dc, T0243 faf9076bb, T0445 1f6860e5e, T0482 c56ed29ed) used ~12 min: green; conflicts SHA256SUMS (union, 276 new lines sha256sum -c OK), evidence README en/zh/ja (sections of T0483, T0495, T0243 all kept), reference/README (both rows), diagrams.rs MF_STRICT + compatibility en/zh/ja (MF:19 535/169/76, verified by diagrams test 10/10); registry 279 (USQ 30) = docs en/zh/ja fixed in merge; full-merge4 with WRITE_OVERVIEW: check 0 warnings x3, 258 binaries 3429/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 51+13+18+8=90 merge slot (wait 0), mq 13+8=21; total 340 s; overview unchanged; main d2e1916dd pushed; w/merge-20261225f, local worktree and branch removed, merge-warm kept; disk 84% (16 GB free); box left up.
- 2026-12-25 12:25 merge agent batch 256 (merge-20261225e: T0471 49b0edafb, T0393 6e72f3712, T0483 372893e47, T0361 15a1a66d3, T0480 be3b04cf9) used ~8 min: green; no conflicts (operands.rs auto-merged); registry 277 = docs; full-merge4 with WRITE_OVERVIEW: check 0 warnings x3, 257 binaries 3414/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 51+13+18+8=90 merge slot (wait 0), mq 13+8=21; total 329 s; overview CRLF-only, no commit; main f0f88393e pushed; w/merge-20261225e, local worktree and branch removed, merge-warm kept (disk 23G free); box left up.
- 2026-12-25 11:50 merge agent batch 255 (merge-20261225d: T0477 56b2245a4, T0479 4033b342b) used ~15 min: green; no conflicts; check 0 warnings x3, 257 binaries 3403/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 51+13+18+8=90 merge slot, mq 13+8=21; total 280 s; main 62c1b2e6a pushed; w/merge-20261225d, local worktree and branch removed, merge-warm kept; box left up.
- 2026-12-25 10:44 merge agent batch 254 (merge-20261225c: T0453 8f01473d9, T0462 aaa581dad, T0447 8e5333f46) used ~8 min: green; conflicts: sql.rs/CobolSql.java sent_text doc (T0453+T0454 combined; Rust exact path now decode_sent, as Java decodeSent), docs/todo.md x3 (resolved items dropped, T0462 GC items kept), cobsql.rs imports (union), evidence/sql.md en/zh/ja (T0447 CSTOP/CSTART + T0448 constants); check 0 warnings x3, 257 binaries 3397/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 51+13+18+8=90, mq 13+8=21; total 287 s; main 70ef8562f pushed; w/merge-20261225c, local worktree and branch removed, merge-warm kept; box left up.
- 2026-12-25 10:32 merge agent batch 253 (merge-20261225b: T0476 94265f990 incl. T0450, T0454 651218542, T0456 a65d83ae5) used ~18 min: green; conflicts only docs/todo.md (items of T0454 and T0456 deleted, rest kept); check 0 warnings x3, 257 binaries 3382/0, manual_pages 3/3, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 51+13+17+7=88, mq 13+8=21; total 286 s; registry 234 = docs en/zh/ja = Unspecified.java (UCA017); main 723de19b3 pushed; w/merge-20261225b, local worktree and branch removed, merge-warm kept; box left up.
- 2026-12-25 10:08 merge agent batch 252 rerun (merge-20261225 c5c3ee058 = first run fe26f2a51 + T0380 fix 03024efda) used ~6 min: green; check 0 warnings x3, 256 binaries 3370/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 50+13+17+7=87, mq 13+8=21; total 274 s; registry 233 = docs en/zh/ja = Unspecified.java; main c5c3ee058 pushed; w/merge-20261225, local worktree and branch removed, merge-warm kept; box left up.
- 2026-12-25 09:54 T0454 java-engineer used ~10 min (workspace check 0 warnings; description lib sql 31/31; cli oracle_sjis 7/7 with the JA16SJIS DB, slot task; manual_pages 3/3; target/tmp removed; box left up: others in use)
- 2026-12-25 10:05 merge agent batch 252 (merge-20261225 at fe26f2a51: T0431 c3510de70, T0446 2984702b9, T0380 9eb08439c, T0448 175888e3b, T0449 1760adfe1, T0451 bb4e89d89) used ~10 min: NOT green, 1 failure: cobaltite-rules --test unspecified every_point_is_asked_for_and_every_code_asked_is_registered (USQ006-008 asked nowhere; T0380 bed9e4ab3 asks them via measured_lob(code), not decide("...")). Otherwise check 0 warnings x3, 256 binaries 3369/1, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 50+13+17+7=87, mq 13+8=21; total 296 s. Main untouched; w/merge-20261225 and local worktree removed, branch merge-20261225 kept; merge-warm kept; box left up.
- 2026-12-25 08:18 T0440 grammar-engineer used ~40 min (PDF rendering in /tmp/t0440 with a temporary venv, removed; no cargo; box left up: others in use)
- 2026-12-25 08:16 T0403 runtime-engineer used ~10 min (regenerated Unspecified.java; check 0 warnings; java unspecified 2/2, rules unspecified 19/19, micro_focus_dbcs 51/51; target/tmp removed; box left up)
- 2026-12-25 08:10 T0403 runtime-engineer used ~25 min (check 0 warnings; java unspecified 2/2 after regeneration, rules unspecified 19/19, micro_focus_dbcs 51/51; target/tmp removed; box left up)
- 2026-12-25 08:08 merge-250 (batch 250: T0422 295bf99d2, T0426 380c0b5cb, T0443 11920f214) used ~7 min (green; evidence README en/zh/ja append conflict resolved keeping both; unspecified 231 = docs = Unspecified.java; full-merge4 279 s warm: check 0 warnings incl. oracle and mq, 256 binaries 3354/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 50+13+16+7=86, mq 13+8=21; main ea21fdb64 pushed; w/merge-250, w/t0422-*, w/t0426-* and merge-warm tmp removed, merge-warm kept; box left up)
- 2026-12-25 07:53 T0403 runtime-engineer used ~10 min (check 0 warnings; micro_focus_dbcs 51/51, programs nested 1/1, manual_pages 3/3, cli compile 1/1; target/tmp removed; box left up)
- 2026-12-25 07:44 T0403 runtime-engineer used ~5 min (check 0 warnings; micro_focus_dbcs 49/49; target/tmp removed; box left up)
- 2026-12-25 07:42 T0403 runtime-engineer used ~20 min (check 0 warnings; interp micro_focus_dbcs 48/48, rules lib 79/79 + manual_pages 3/3, semantics all green, cli compile 1/1; target/tmp removed; box left up)
- 2026-12-25 07:30 T0438 grammar-engineer used ~7 min (pymupdf venv in /tmp/t0438 for the PDF census, removed; no cargo; box left up)
- 2026-12-25 08:12 T0438 grammar-engineer used ~38 min (PDF reading in /tmp/t0438, removed; manual_pages + docs_contents; box left up)
- 2026-12-25 06:54 T0436 runtime-engineer used ~6 min (graph 46/46, manual_pages 3/3; target/tmp removed; box left up)
- 2026-12-25 06:46 T0436 runtime-engineer used ~12 min (check 0 warnings; graph/backend/cli graph+analyze tests green; manual_pages ok; target/tmp removed; box left up)
- 2026-12-25 06:30 T0430 runtime-engineer used ~13 min (check 0 warnings; cli compile 1/1, ir+rules all ok, interp micro_focus/gnucobol/mf_run_time_directives ok; 363cf7ad1; target/tmp removed; box left up)
- 2026-12-25 06:27 T0425 runtime-engineer used ~8 min (workspace check 0 warnings; backend+api all binaries green, lsp server 23/23, tsc ok; c61865725; target/tmp removed; box left up for the PM)
- 2026-12-25 04:51 merge-247 (batch 247: T0411 0e8eb9934, T0416 88b76f0f7, T0421 9bbc60734, T0427 b8795e628, T0428 afab3076f) used ~10 min on the box (green; evidence README en/zh/ja all sections kept (T0418 Tests line from T0421 is the superset), unspecified-behaviour status line recounted from unspecified/*.toml to 229 (UDT 4, UAR 1, USR 2; 226+USR001+USR002+UDT045, the brief said 228), Unspecified.java auto-merged and its sync test passed; reference README/SHA256SUMS merged cleanly; split.mjs --check 4 broken anchors, same as main before; check 0 warnings x3, 255 binaries 3317/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 84 (merge slot, wait 0), mq 21, total_secs 266; main a5d096140 pushed; worktree, branch and w/merge-247, w/t0411*,t0416*,t0421*,t0427*,t0428* removed; merge-warm kept)
- 2026-12-25 03:48 T0416 runtime-engineer used ~30 min (check 0 warnings; rules all, runtime handler, interp mf_run_time_directives + micro_focus, cli compile; target/tmp removed; box left up)
- 2026-12-25 04:16 T0416 runtime-engineer used ~8 min (review rework: check 0 warnings; rules all, runtime handler 3/3, interp mf 9/9 + 171/171, cli compile 1/1; target/tmp removed; box left up)
- 2026-12-25 03:21 T0415 runtime-engineer used ~2 min (round 3: check 0 warnings, cli rules 5/5 + json 20/20, manual_pages 3/3; 957783c1f; target/tmp removed; box left up for the PM)
- 2026-12-25 03:10 T0408 grammar-engineer used ~5 min (red fix f00d9c708: check 0 warnings, rules all, cli input; target/tmp removed; box left up)
- 2026-12-25 02:49 T0410 runtime-engineer used ~5 min (review fixes ad796c346: check 0 warnings, interp 3 binaries, rules unspecified+manual_pages, cli 2, java 2 green; target/tmp removed; box left up)
- 2026-12-25 02:38 T0410 runtime-engineer used ~16 min (check 0 warnings; ir, interp programs 71 + micro_focus 167 + micro_focus_dbcs 44, rules unspecified 19 + manual_pages 3, cli copy_positions 3 + json 20 + unspecified 4, java unspecified 2 + programs 34; Unspecified.java regenerated; 181de7a7b; target/tmp removed; box left up)
- 2026-12-25 02:15 T0409 runtime-engineer used ~10 min (audit probes: cobaltite debug build of main 6fc7a3406 in own w/t0409-audit, probe runs only, no cargo test; w/t0409-audit removed; box left up for the PM)
- 2026-12-25 02:15 T0400 runtime-engineer used ~4 min (review fix: rules, interp micro_focus_values+micro_focus, manual_pages, check 0 warnings; target/tmp removed; box left up)
- 2026-12-25 02:08 T0400 runtime-engineer used ~10 min (rules, interp micro_focus*, java micro_focus, backend, manual_pages, workspace check 0 warnings; target/tmp removed; box left up for the PM)
- 2026-12-25 01:49 T0404 grammar-engineer used ~20 min (parser all, manual_pages, semantics+interp 58 binaries, golden full 3/3, check 0 warnings, overview regenerated; target/tmp and release removed; box left up for the PM)
- 2026-12-25 01:31 T0404 grammar-engineer used ~5 min (kg smoke, grammars, parser dialects 150/151 then fixed, diagrams 10/10; the full run was cut at cobaltite-parser when the box went to stopping; target/tmp not removed, box down)
- 2026-12-25 01:26 T0387 procobol-engineer used ~6 min (re-review fixes 79347538a: workspace check 0 warnings, java sql 181/181, cli oracle with_the_database 4/4 under flock /tmp/cobaltite-oracle.lock; target/tmp removed; box left up for the PM). Registration under "In use" missed (script error), no line to remove.
- 2026-12-25 02:02 merge-1225c (batch 242: T0387 79347538a, T0399 c21f16f83, T0404 87e75d120) used ~8 min (green: conflict compatibility README en/zh/ja MF 2.1-2.3U2 rows, kept T0399 "directive defaults" on 2.1-2.3 and T0404 "and syntax diagrams" on 2.3U1/U2; Unspecified.java auto-merged, COBALTITE_WRITE_UNSPECIFIED=1 output identical; full-merge4 with WRITE_OVERVIEW 272 s: check 0 warnings incl. oracle and mq features, 251 binaries 3234/0, golden full 3/3, NIST Java IBM 384 GC 387 ISO 386, compiled 392/403/403, oracle merge slot (wait 0) 50+13+0+15+6, mq 13+8; overview unchanged apart from CR, no commit; main 6fc7a3406 pushed; worktree, branch and w/merge-1225c removed; merge-warm kept; box left up for the PM)
- 2026-12-25 01:12 merge-1225b (batch 241: T0402 cf37f598c, T0398 99b9b4def, T0388 df034ac99, T0392 0c5cab3e8) used ~7 min (green, no conflicts (dialect-versions and evidence/micro-focus auto-merged, T0398 DBSPACE/CHECKREFMOD lines kept once); split.mjs --check 0 broken; docs en/zh/ja in step; full-merge4 with WRITE_OVERVIEW 259 s: check 0 warnings incl. oracle and mq features, 250 binaries 3221/0, golden full 3/3, NIST Java IBM 384 GC 387 ISO 386, compiled 392/403/403, oracle on the merge slot (/tmp/cobaltite-oracle-merge.lock, wait 0) 47+13+10+6, mq 13+8; overview unchanged apart from CR, no commit; main 4d3bfd827 pushed; worktrees, branches and w/merge-1225b, w/t0388-*, w/t0392-*, w/t0398-*, w/t0402-* removed; merge-warm kept; box left up for the PM)
- 2026-12-25 00:32 merge-1225 (batch 240: T0389 a9898beee, T0390 c856d2468, T0395 ec79fd178) used ~7 min (green: conflict crates/cobaltite-interp/tests/micro_focus_dbcs.rs helper signatures, kept T0389 lowered_with(..., syntax: Option) + lowered_with_policy, 3 T0390 calls adapted, fn union 52/52; national-dbcs en/zh/ja and SHA256SUMS/README auto-merged; split.mjs --check 0 broken; full-merge4 with WRITE_OVERVIEW 254 s: check 0 warnings incl. oracle and mq features, 250 binaries 3219/0, golden full 3/3, NIST Java IBM 384 GC 387 ISO 386, compiled 392/403/403, oracle 47+13+10+6 (lock wait 0), mq 13+8; overview unchanged apart from CR, no commit; main 42477dc69 pushed; worktrees, branches and w/merge-1225, w/t0389-*, w/t0390-* removed (t0395 had none); merge-warm kept; box left up for the PM)
- 2026-12-25 00:25 T0389 runtime-engineer used ~4 min (review fixes: rules 15 binaries green incl. manual_pages, lint 8/8; a9898beee; target/tmp removed; box left up)
- 2026-12-25 00:14 T0389 runtime-engineer used ~6 min (after merging main: check 0 warnings; rules, grammars, parser, ir, interp subsets, semantics options, java unspecified all green; 3ab52f2ea; target/tmp removed; box left up)
- 2026-12-25 00:11 T0390 runtime-engineer used ~3 min (docs + merge main: check 0 warnings, micro_focus_dbcs 41/41, micro_focus 167, national 28/28, manual_pages 3/3; c856d2468; target/tmp removed; box left up)
- 2026-12-25 00:06 merge-239 (batch 239: T0343 2076c731b, T0383 af1d92829, T0384 a9ab80704, T0385 9005e1ca7, T0386 f7cdffc7c) used ~17 min (green: conflicts reference/SHA256SUMS twice, kept both tails (T0386 replaced 22 sources.tsv hashes on purpose), README union auto-merged; split.mjs --check 0 broken; full-merge4 with WRITE_OVERVIEW 757 s (oracle lock wait 478 s behind T0387): check 0 warnings incl. oracle and mq features, 250 binaries 3215/0, golden full 3/3, NIST Java IBM 384 GC 387 ISO 386, compiled 392/403/403, oracle 47+13+10+6, mq 13+8; overview CRLF-only, no commit; main 6fed997bb pushed; worktrees and w/merge-239, w/t0343-*, w/t0383-* removed; merge-warm kept (tmp removed); box left up for the PM)
- 2026-12-24 23:58 T0390 runtime-engineer used ~2 min (micro_focus_dbcs 41/41, manual_pages 3/3; e222d197b; target/tmp removed; box left up)
- 2026-12-24 23:56 T0390 runtime-engineer used ~4 min (review fix: check 0 warnings; micro_focus_dbcs 41/41, micro_focus 167/0, national 28/28, -p cobaltite-ir green; 6c5576c8c; target/tmp removed; box left up)
- 2026-12-24 23:55 T0389 runtime-engineer used ~12 min (check 0 warnings; rules+grammars+parser+ir, interp subsets, semantics options, java unspecified green but docs_list_the_points_of_the_registry, which needs the docs row after T0343; target/tmp removed; box left up)
- 2026-12-24 23:48 T0390 runtime-engineer used ~6 min (check --workspace --tests 0 warnings; interp micro_focus_dbcs 41/41, micro_focus 167/0 (4 ignored), national 28/28; -p cobaltite-ir green; manual_pages 3/3; 4cfffd65b; target/tmp removed; box left up)
- 2026-12-24 23:16 T0383 procobol-engineer used ~4 min (review fix af1d92829; check 0 warnings; oracle_sjis 6/6 twice, 45 s and 43 s; target/tmp removed; box left up for the PM)
- 2026-12-24 23:15 T0343 docs-writer used ~13 min (overview regen identical; docs tests green; check 0 warnings; full workspace 251 binaries 3217/0; a2b47c659; target/tmp and release removed; box left up: T0383 in use)
- 2026-12-24 23:08 T0383 procobol-engineer used ~6 min (check with oracle feature 0 warnings; oracle_sjis 6/6, the parallel test 72 s, down from 410-560 s; 9d8551080; target/tmp removed; box left up for the PM)
- 2026-12-24 13:54 merge-238 (batch 238: T0029 44d617db8, T0358 5e6d724aa) used ~12 min (green, no conflicts; full-merge4 592 s warm: check 0 warnings incl. oracle and mq features, 249 binaries 3212/0, golden full 3/3, NIST Java IBM 384 GC 387 ISO 386 (up from 382/385/384), compiled 392/403/403, oracle 47+13+10+6, mq 13+8; main e97aa4423 pushed; w/merge-238, w/t0029-*, w/t0358-* removed, merge-warm tmp removed, merge-warm kept; box left up for the PM)
- 2026-12-24 13:41 T0358 java-engineer used ~14 min (check workspace + oracle features 0 new warnings, cobaltite-java sql 176/176, oracle_sjis 6/6 with 68 programs; green, 5e6d724aa; target/tmp removed; box left up for the PM)
- 2026-12-24 13:29 T0382 general-purpose used ~54 min on m6a (old merge flow cold 951 s; full-merge4 cold 748 s, warm with core touched 1050 s incl. ~440 s Oracle lock wait (T0358); all green same counts; w/t0382-merge-speed removed; w/merge-warm kept (8.7 GB) for the next batch; box left up: T0358 in use)
- 2026-12-24 11:10 T0382 general-purpose used ~9 min (cold baseline in w/t0382-merge-speed: fm3 169 s green 3208/0, golden 3/3, NIST same, compiled 392/403/403; oracle+mq checks 0 warnings; box stopped mid oracle-test.sh; my In-use line had not been written (local python missing), sorry; w/t0382-merge-speed and its target dirs left on the disk for the rerun)
- 2026-12-24 10:35 T0029 java-engineer used ~15 min (review fixes: check, cobaltite-java, NIST Java OBNC1M; green, 36b0186ba; tmp and release removed; box left up: others in use)
- 2026-12-24 10:15 T0029 java-engineer used ~25 min (check, cobaltite-java, manual_pages, NIST Java OBNC1M; green, cb3849072; target/tmp and target/release removed; box left up: others in use)
- 2026-12-24 05:51 merge-236 (batch 236: T0359 defd5ed47) used ~8 min (green: no conflicts; check 0 warnings incl. cli --features oracle and mq --tests, 244 binaries 3155/0, golden full 3/3, NIST Java GC 385 IBM 382 ISO 384 same, compiled 392/403/403, oracle 46+13+10+6, mq 13+8; GUI tsc not run: no TS mirror of ParserSettings; main fast-forwarded and pushed; merge-236 dirs removed; box left up: T0357 in use)
- 2026-12-25 03:53 merge-1225g (batch 245: T0419 e62329db4, T0424 1372eb298) used ~6 min (green; SHA256SUMS conflict, both sides kept; check 0 warnings x3, 254 binaries 3279/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 84, mq 21, total_secs 270; main 2293a7260 pushed; merge-1225g removed)
- 2026-12-25 04:01 merge-1225h (batch 246: T0413 72c8be296, T0423 93bfbe3d1) used ~6 min (green; evidence/micro-focus.md both sections kept, unspecified-behaviour status line recounted to 226 (UAR 1, UDT 3), Unspecified.java merged cleanly and its sync test passed; check 0 warnings x3, 254 binaries 3292/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 84, mq 21, total_secs 268; main 9f3b6692f pushed; merge-1225h removed)
- 2026-12-24 05:40 merge-235 rerun (batch 235: T0040 2630474fb, T0029 5475b23ba+82687bd82, T0356 2f65b93b1, T0353 6d4a6680f) used ~15 min (green: conflicts sql.rs union (T0352/T0029/T0353 tests), compatibility.md en/zh/ja took T0353 text; check 0 warnings incl. cli --features oracle and mq --tests, 241 binaries 3131/0, golden full 3/3, NIST Java GC 385 IBM 382 ISO 384 same, compiled 392/403/403, oracle 46+13+10+6, mq 13+8; main fast-forwarded and pushed; merge-235 dirs removed; box left up: T0359 in use)
- 2026-12-24 05:26 merge-235 (batch 235: T0040 2630474fb, T0029 5475b23ba, T0356 2f65b93b1; T0353 left out, state review) used ~12 min (RED: unit_test::test_suites_do_the_same_compiled_and_in_java fails, Java errored suite now runs like the interpreter (exit 1) but the test expects refusal 42, from T0029 8cc6c350b/5475b23ba; rest green: check 0 warnings incl. oracle+mq features, 241 binaries 3129/1, golden full 3/3, NIST Java 384/382/385 same, compiled 392/403/403, oracle 46+13+10+6, mq 13+8; main untouched; worktree koopa-rs-merge-235 + EC2 dir kept for the rerun, tmp removed; box left up)
- 2026-12-24 05:12 merge-234 (batch 234: T0341 d4b93582c, T0345 aa4d47d35, T0029 bf6293188, T0352 deeace040) used ~30 min (green: conflicts docs/{,zh/,ja/}{compatibility,input}.md took T0352 text; check 0 warnings incl. cli --features oracle and mq --tests, 241 binaries 3119/0, golden full 3/3, NIST Java 380/383/382, compiled 392/403/403, oracle 46+13+10+6 incl. oracle_sjis on 1522, mq 13+8; main b151c0c06 pushed; merge-234 dirs removed; box left up: T0353 cargo running)
- 2026-12-24 04:35 T0341 used (review fixes; green: check 0 warnings, related 490/0, golden full 3/3 + nist 5/5, semantics+interp 1251/0 after the types.rs fix, manual_pages 3/3; target/tmp and target/release removed; box left up: others in use)
- 2026-12-24 04:32 merge-233 (batch 233: T0344 T0342 T0350) used 40 (green: conflicts input.md en/zh/ja, invalid-8220.java.out deleted as T0350; check 0 warnings incl. cli --features oracle and mq --tests, 241 binaries 3102/0, golden full 3/3, NIST Java 380/383/382, compiled 392/403/403, oracle 45+13+10+6 incl. oracle_sjis against JA16SJIS 1522, mq 13+8; main 87e647021 pushed; merge-233 dirs removed; box left up: others in use)
- 2026-12-24 04:18 T0341 used 22 min (green: check 0 warnings, related 488/0, golden full 3/3 + nist 5/5, semantics+interp 1250/0; target/tmp and target/release removed; box left up: others in use)
- 2026-12-24 00:11 box-setup: i-08cb10bd2fa2f18ce shut itself down ~00:03 during the JA16SJIS image build (idle cron counts only cargo/rustc/java or an open SSH session; docker build not counted); JA16SJIS never ready; In use line removed
- 2026-12-23 23:56 box-setup: AL32UTF8 container cobaltite-oracle ready on 1521 (COBALTITE login, NLS_CHARACTERSET AL32UTF8), ~/oracle/instantclient present; JA16SJIS image build started (~/ora-sjis.log)
- 2026-12-23 23:54 box-setup: i-08cb10bd2fa2f18ce setup done (/var/lib/tools), host key recorded, main checkout synced
- 2026-12-23 17:15 merge-232 (batch 232: T0049 T0151 T0347 T0351+T0349+T0346 T0348 T0337) used 14 (green: conflicts compatibility.md en/zh/ja, evidence.md en/zh/ja, oracle_sjis.rs PROGRAM_COUNT 39; check 0 warnings incl. cli --features oracle and mq --tests, 241 binaries 3099/0, golden full 3/3, NIST Java 380/383/382, compiled 392/403/403, oracle 45+13+10+6, mq 13+8; main 46873e273 pushed; merge-232 dirs removed; box left up: the PM manages it)
- 2026-12-23 16:14 T0351 used 2 (programs + national + manual_pages, workspace check; box left up: T0348 in use)
- 2026-12-23 16:09 T0349 used 2 (national + manual_pages, workspace check; box left up: T0348 in use)
- 2026-12-23 16:08 T0347 used 2 (review follow-ups; box left up: others in use)
- 2026-12-23 16:02 merge-231 (batch 231: T0340 T0339 T0338+T0002) used 10 (green: conflicts todo.md, evidence.md and json.md en/zh/ja resolved keeping both sides, no .rs conflicts; check 0 warnings incl. cli --features oracle and mq --tests, 240 binaries 3080/0, golden full 3/3, NIST Java 380/383/382, compiled 392/403/403, oracle 45+13+10+6, mq 10+8; main 445a59191 pushed; merge-231 dirs removed; box left up: others in use)
- 2026-12-23 15:59 T0347 used 7 (box left up: others in use)
- 2026-12-23 15:47 batch 230 used 20 (full merge test green, main pushed 56b187d37; merge-230 dirs removed; box left up: others in use)
- 2026-12-23 15:02 T0047 used 15 (review fixes; box left up)
- 2026-12-23 14:54 T0330 used 3 (box left up: the PM manages it)
- 2026-12-23 14:46 T0047 used 30 (box left up: others in use)
- 2026-12-23 14:41 T0330 used 9 (box left up: the PM manages it)
- 2026-12-23 14:38 T0334 used 12 (box left up: the PM manages it; oracle containers kept)
- 2026-12-23 13:51 T0324 used 28 min (box left up: the PM manages it; oracle containers kept)

- 2026-12-23 14:21 T0324 used 17 (box left up: others in use; oracle containers kept)
- 2026-12-23 14:59 T0321 used 11 (box left up: the PM manages it)
- 2026-12-23 15:26 T0321 used 9 (box left up: the PM manages it)
(append: `- 2026-12-21 23:02 T0007 up|down|used <minutes>`)
- 2026-12-23 15:30 merge-229 (batch 229: T0024 T0333 T0047 T0334 T0335 merged; T0049 dropped, red: its tip 325cca8a1 alone fails cobaltite-java random `nested` (javac cannot find symbol mNText(), mG.tText(1): zoned_move_guard calls Text accessors of items not in areas.tested) and NIST Java GC (SM205A, ST101A, ST119A javac errors; SQ108A, SQ122A, SQ136A-138A refused); second run without T0049 green: check 0 warnings incl. cli --features oracle, 237 binaries 3025/0, stages 10+2, manual_pages 3/3, cli compile 14/14 no Skipped, golden full 3/3, NIST Java 380/383/382, compiled 392/403/403, oracle 45+10+6; main f1aab82c1 pushed; merge-229 dirs removed; box left up for PM) used 24
- 2026-12-23 14:59 merge-228 (batch 228: T0013 T0042 T0160 T0035 T0324 T0328; T0034 dropped, red: its tip b87975b2e fails parser diagrams_of_micro_focus, 473 failures 'window syntax is supported only in fixed format') used 29 (second run green: check 0 warnings incl. cli --features oracle, 237 result lines 3015/0, stages 10+2, manual_pages 3/3, cli compile 14/14 no Skipped, golden full 3/3, NIST Java 380/383/382, compiled 392/403/403, oracle 44+10+4; main 1f379949a pushed; merge-228 dirs removed; box left up for PM)
- 2026-12-21 pcw-directives used 10
- 2026-12-21 pcw-guibase used 40
- 2026-12-21 22:20 merge-m86b (batch 186) used 30
- 2026-12-21 22:49 T0006 up
- 2026-12-21 22:49 java-sample up (i-089187139cfac84b2)
- 2026-12-21 22:54 java-sample used 5 (cold release build of cobaltite-cli 42 s; box left up: T0006 in use)
- 2026-12-21 22:56 T0032 used 10
- 2026-12-21 23:29 T0058 used 6
- 2026-12-21 23:44 merge-187 (batch 187) used 5 (green, main 4887141e7 pushed; box left up: T0006/T0037 in use)
- 2026-12-21 23:46 T0058 used 4
- 2026-12-21 23:47 T0037 used 50 (box left up: T0006 in use)
- 2026-12-21 23:50 T0058 used 2
- 2026-12-21 23:54 T0006 used 60
- 2026-12-21 23:55 T0006 down (In use empty, no cargo)
- 2026-12-22 00:00 merge-188 up (i-0901019dfcf7ce0cd)
- 2026-12-22 00:04 T0059 used 10 (box left up: merge-188 in use, cargo running)
- 2026-12-22 00:06 merge-188 (batch 188) used 10 (red: dialects micro_focus_managed_by_level, from T0037; main untouched; box left up: T0006 in use)
- 2026-12-22 00:15 T0059 used 6 (box left up for others)
- 2026-12-22 00:18 T0006 used 14 (box left up: T0037 in use)
- 2026-12-22 00:19 T0037 used 12 (batch 188 fix); down (In use empty, no cargo)
- 2026-12-22 00:25 T0109 up (i-0ae969dda972b4c2e)
- 2026-12-22 00:47 T0109 used 23 (registration line was lost: sed anchor on a removed line); down (In use empty, no cargo)
- 2026-12-22 00:54 merge-188 up (i-0a5d884185765021c)
- 2026-12-22 01:00 merge-188 (batch 188 rerun) used 12 (green, main 947c9d18e pushed); down (In use empty, no cargo)
- 2026-12-22 01:39 T0112 used 4 (box left up: merge-189, T0128, T0110 in use)
- 2026-12-22 01:42 merge-189 up (i-0a35c9376a99122b5); (batch 189) used 14 (first run red: NIST Java GC 49 'Could not find or load main class', 1 not compiled by javac; NIST Java rerun and full rerun green; main pushed); box left up: T0128/T0110/T0123 in use
- 2026-12-22 01:48 T0112 used 2 (box left up: others in use)
- 2026-12-22 01:51 T0110 used 11 (box left up: T0128, T0123, T0060, T0114, T0113 in use)
- 2026-12-22 01:55 T0114 used 15 (box left up: others in use)
- 2026-12-22 01:56 T0132 used 6 (box left up: others in use)
- 2026-12-22 01:58 T0060 used 25 (box left up: others in use)
- 2026-12-22 01:59 T0123 used 45 (box left up: others in use)
- 2026-12-22 02:04 T0132 used 4 (box left up: others in use)
- 2026-12-22 02:06 T0128 used 45 (box left up: merge-189 in use)
- 2026-12-22 02:19 merge-190 (batch 190: T0106, T0110, T0112+T0111, T0114, T0132) used 12 (green first run; NIST Java no flake; overview unchanged; main pushed); box left up: T0113, T0101 in use
- 2026-12-22 02:31 T0101 used 30 (box left up: T0113, T0124, T0027 and others in use)
- 2026-12-22 02:31 T0123 used 25 (review round; box left up: others in use)
- 2026-12-22 02:34 T0027 used 12 (box left up: others in use)
- 2026-12-22 02:34 T0138 used 20 (box left up: others in use)
- 2026-12-22 02:38 T0124 used 20 (box left up: others in use)
- 2026-12-22 02:42 T0061 used 15 (box left up: others in use)
- 2026-12-22 02:45 T0128 used 25 (box left up: others in use)
- 2026-12-22 02:47 T0134 used 30 (box left up: others in use)
- 2026-12-22 02:53 T0101 used 4 (review fixes; box left up for others)
- 2026-12-22 02:56 T0113 used 66 (release builds, measure.py full run incl. 30k corpus, perf; box left up: T0027/T0123/T0142 in use)
- 2026-12-22 02:58 T0142 used 6 (box left up: others in use)
- 2026-12-22 02:59 T0027 used 15 (box left up: others in use)
- 2026-12-22 03:00 T0124 used 8 (review fixes; registration line forgotten, logged here; box left up: others in use)
- 2026-12-22 03:01 T0061 used 5 (box left up: others in use)
- 2026-12-22 03:02 T0128 used 12 (box left up: others in use)
- 2026-12-22 03:06 T0140 used 25 (docker image of IBM MQ pulled, container cobaltite-mq removed; ~/mq on the box holds the C client, jars and password; box left up: others in use)
- 2026-12-22 03:08 T0143 used 8 (box left up: others in use)
- 2026-12-22 03:11 T0142 used 5 (review nits; box left up: others in use)
- 2026-12-22 03:14 T0134 used 20 (review fixes; box left up: others in use)
- 2026-12-22 03:15 T0147 used 12 (box left up: others in use)
- 2026-12-22 03:16 T0140 used 5 (review fixes; container cobaltite-mq removed; box left up: others in use)
- 2026-12-22 03:17 T0143 used 6 (merge test; box left up: others in use)
- 2026-12-22 03:19 T0147 used 4 (box left up: others in use)
- 2026-12-22 03:20 T0113 used 12 (review fixes: rebuild, --redo-copybook rerun, perf; box left up for others)
- 2026-12-22 03:22 merge-191 (batch 191: T0027, T0061+T0060, T0101, T0104, T0124, T0142, T0128, T0129, T0130, T0131, T0138+T0137, T0139, T0141) used 10 (green first run: 201 binaries, 2326 passed, 0 failed; check 0 warnings; golden/NIST Java/NIST compile exit 0; overview only line endings; main pushed); box left up: others in use
- 2026-12-22 03:21 T0123 used 27 (round 3; box left up: T0144, T0145, T0148 in use)
- 2026-12-22 03:28 T0134 used 5 (round 3; box left up: others in use)
- 2026-12-22 03:32 T0145 used 17 (box left up: T0143, T0144, T0148, T0123 in use)
- 2026-12-22 03:31 T0123 used 4 (review fixes; box left up: others in use)
- 2026-12-22 03:32 T0143 used 7 (merge test ed8c6c403; box left up: others in use)
- 2026-12-22 03:39 T0145 used 3 (review round; box left up: others in use)
- 2026-12-22 03:39 T0144 used 34 (installed unixodbc, unixodbc-dev, postgresql 16, odbc-postgresql; role/db cobaltite; box left up: T0148, T0156 in use)
- 2026-12-22 03:42 T0123 used 3 (review fixes 2; box left up: others in use)
- 2026-12-22 03:46 T0134 used 4 (round 4; box left up: others in use)
- 2026-12-22 03:49 T0148 used 36 (release builds, lsp_latency.py full run 3k/10k/30k, perf, program_of experiment; box left up: others in use)
- 2026-12-22 03:49 T0119 used 12 (box left up: others in use)
- 2026-12-22 03:50 T0143 used 6 (merge test 6b133bd3c; box left up: others in use)
- 2026-12-22 03:50 T0156 used 30 (release build, analyze modes on NIST NC/3k/10k; target/release, tmp and corpora removed; box left up: T0144/T0148 in use)
- 2026-12-22 03:52 T0036 used 6 (box left up: others in use)
- 2026-12-22 03:53 merge-192 (batch 192: T0113, T0145, T0140, T0147, T0149) used 15 (green first run: 202 binaries, 2334 passed, 0 failed; check 0 warnings; golden/NIST Java/NIST compile exit 0; no diagram change; main bd91316e7 pushed); box left up: others in use
- 2026-12-22 03:57 T0144 used 9 (review fixes: odbc-test.sh, interp/java sql, workspace check; target removed; box left up if others in use)
- 2026-12-22 03:58 T0144: In use empty, no cargo: box.sh down
- 2026-12-22 PM: user approved a restart of the Spot box for T0164 only; terminate right after T0164.
- 2026-12-22 04:11 T0164 used 7 (check, cli --test graph, release measure 3k/10k before/after; target/release, tmp, corpora removed; box left up for PM to terminate)
- 2026-12-22 PM: box terminated after T0164 (no cargo, In use empty).
- 2026-12-22 04:26 T0134 used 15 (round 5; target/tmp and target/release removed; box left up for others)
- 2026-12-22 04:29 T0036 used 10 (diagrams, manual_pages, workspace check; target/tmp and release removed; box left up for others)
- 2026-12-22 04:34 T0157 used 15
- 2026-12-22 04:37 T0158 used 13 (backend+lsp tests, workspace check, release builds old/new, lsp_latency.py 3k/10k/30k twice, owners comparison; target/tmp, target/release, corpora removed; box left up)
- 2026-12-22 04:45 T0119 used 20 (fix round: rules, interp cics/cics_options/dli/options, semantics, cli compile, workspace check; target/tmp and release removed; box left up for others)
- 2026-12-22 04:46 T0165 used 15 (diagrams x3, manual_pages, workspace check; target/tmp and release removed; box left up for others)
- 2026-12-22 04:47 T0166 used 50 (check, cli --test graph, graph/backend tests, ArcadeDB tests and demo rerun, release measure NIST NC/3k/10k/30k before/after; target/release, tmp, m/ corpora removed; box left up)
- 2026-12-22 05:01 T0165 used 3 (review fixes: diagrams, manual_pages, check; target/tmp and release removed; box left up for others)
- 2026-12-22 05:02 merge-193 (batch 193: T0157+T0123+T0154, T0154 docs, T0068, T0153, T0134, T0143, T0036, T0158+T0148, T0166+T0164) used 25 (green first run: 202 binaries, 2356 passed, 0 failed; check 0 warnings; golden full/NIST Java/NIST compile exit 0; overview only line endings; main 5e2c3fcc1 pushed); box left up for PM
- 2026-12-22 05:08 T0119 used 15 (re-review fixes: interp cics/cics_options/dli/options, rules, semantics, cli compile 206 programs, workspace check; target/tmp and release removed; box left up for others)
- 2026-12-22 05:12 T0119 used 20 (verification run on 30e318a00: golden full, NIST full, interp+ir; all green; target/tmp removed, target/release kept; box left up: T0167 in use)
- 2026-12-22 05:17 T0167 used 20 (registration line had a wrong time, 05:40; parser dialects/diagrams, rules, check workspace 0 warnings, parser+semantics+interp+backend, golden full + NIST release, overview, manual_pages; target/tmp and release removed; box left up)
- 2026-12-22 05:19 T0119 used 8 (round 4: interp cics/cics_options/dli/options, rules, cli compile, workspace check; target/tmp and release removed; box left up for others)
- 2026-12-22 05:21 T0168 used 7 (cli format, format_corpus, lsp, manual_pages, workspace check; target/tmp and release removed; box left up for others)
- 2026-12-22 05:29 T0170 used 14 (graph/backend tests, cli --test graph, workspace check, drill.py py_compile; target/tmp and release removed; box left up)
- 2026-12-22 05:31 T0146 used 35 (cli check, cli tests 13 binaries, release builds before/after, bench 3k/10k/30k x2 rounds; target/release, tmp, /tmp corpora removed; box left up for others)
- 2026-12-22 05:35 T0168 used 9 (fix round: cli format/format_encoding, core, workspace check, lsp/semantics/interp, golden full release; target/tmp and release removed; box left up for others)
- 2026-12-22 05:36 T0146 used 6 (round 2: workspace check, cli tests 15 binaries; target/tmp removed; box left up for others)
- 2026-12-22 05:38 T0169 used 15 (check, cobol, cli input, semantics/interp/parser/backend/grammars, golden full release, cli/lsp/backend, manual_pages; target/tmp and release removed; box left up for others)
- 2026-12-22 05:40 T0170 used 8 (fix round: cli --test graph, graph, backend, workspace check; target/tmp and release removed; box left up)
- 2026-12-22 05:44 T0170 used 4 (spaced literal test: cli --test graph, workspace check; target/tmp and release removed; box left up)
- 2026-12-22 05:52 merge-194 (batch 194: T0165, T0119, T0168, T0146, T0170) used 7 (green first run: 205 binaries, 2385 passed, 0 failed; check 0 warnings; golden full/NIST Java/NIST compile exit 0; overview unchanged; main 321810759 pushed; merge-194 dirs removed); box left up: T0169 in use
- 2026-12-22 05:53 T0167 used 28 (fix round: parser dialects/diagrams, rules, cli copybooks, check workspace 0 warnings, parser+semantics+interp+backend+rules, golden full + NIST release, manual_pages, overview unchanged; target/tmp and release removed; box left up)
- 2026-12-22 06:04 T0171 used 5 (registration line had a wrong time, 06:10; workspace check 0 warnings, interp cics/cics_options/dli, cli compile no Skipped, rules manual_pages; target/tmp removed; box left up for others)
- 2026-12-22 06:16 T0171 used 4 (fix round: check 0 warnings, interp cics/cics_options/dli, cli compile no Skipped, golden full + NIST release; target/tmp and release removed; box left up for others)
- 2026-12-22 06:22 T0169 used 20 (fix round: check, cobol, cli input x3, semantics/interp/parser/backend/grammars, golden full release, manual_pages x2; target/tmp and release removed; box left up for others)
- 2026-12-22 06:30 T0169 used 6 (last fix: check, cobol, cli input, parser, backend; target/tmp and release removed; box left up for others)
- 2026-12-22 06:33 T0102 used 40 (parser diagrams x7, dialects, rules manual_pages, cli copybooks, workspace and parser check 0 warnings, overview regenerated; target/tmp and release removed; box left up for others)
- 2026-12-22 07:12 T0102 fix round used 26 (parser diagrams x4, dialects, rules manual_pages, workspace and forced parser check 0 warnings, overview regenerated; target/tmp removed; box left up for others)
- 2026-12-22 06:41 merge-195 (batch 195: T0167, T0171, T0169) used 9 (green first run: 205 binaries, 2396 passed, 0 failed; check 0 warnings; golden full/NIST Java/NIST compile exit 0; columns_for merge fix in T0167 merge commit; overview only line endings; main c6207c2c0 pushed; merge-195 dirs removed); box left up per brief
- 2026-12-22 07:04 T0174 used 10 (check 0 warnings x2, interp cics/cics_options/dli, cli compile no Skipped x2, manual_pages; target/tmp removed; box left up for others)
- 2026-12-22 07:09 T0122 used 30 (rules/interp/semantics/parser/grammars tests, check 0 warnings, cli input, golden full + nist release, manual_pages; target/tmp and release removed; box left up for others)
- 2026-12-22 07:15 T0174 used 0 (fix round: box was shutting down at 07:13, 'System is going down', ssh refused; nothing ran; not restarted, needs approval)
- 2026-12-22 07:13 box stopped answering SSH (status still 'running'; likely 3 h limit). User decided not to start a new one now (07:25). T0174/T0175/T0103/T0122 wait with uncommitted, untested work.
- 2026-12-22 07:19 T0175 used 25 (check, cobol/grammars, cli input/format/format_encoding, lsp, semantics/interp/parser/backend, golden full + NIST release; box died about 07:13 during the last run)
- 2026-12-22 PM: new box i-01d8cb329526417eb (c7a.32xlarge Spot) up, approved by user for: T0174/T0175/T0122 tests + batch 196, then down.
- 2026-12-22 08:24 T0174 used 12 (fix round: check 0 warnings x2, interp cics 59/cics_options 13/dli 14, cli compile 7 no Skipped, run output of 5 new programs; target/tmp and release removed; box left up for batch 196)
- 2026-12-22 08:25 T0175 used 15 (check 0 warnings, manual_pages 2/2, cli 25 binaries 190/0; target/tmp and release removed; box left up for batch 196)
- 2026-12-22 08:28 T0122 used 10 (fix round: rules/interp cobsql, parser, grammars, semantics, cli input, golden full release, check 0 warnings; target/tmp and release removed; box left up for batch 196)
- 2026-12-22 08:30 T0175 used 3 (rules manual_pages 2/2; target/tmp and release removed)
- 2026-12-22 08:36 merge-196 (batch 196: T0102, T0122, T0174, T0175) used 20 (green first run: 207 binaries, 2419 passed, 0 failed; check 0 warnings; golden full/NIST Java IBM 380/392 GC 383/403 ISO 382/403 0 different/NIST compile 392/403/403; no conflicts; overview only line endings; main a8fa11029 pushed; merge-196 dirs removed)
- 2026-12-22 08:38 merge-196: In use empty, no cargo: box.sh down (i-01d8cb329526417eb terminated)
- 2026-12-22 09:15 PM: user approved a box for one round (T0103 T0162 T0120 T0176 T0173 + batch 197), then down. Deadline: tips committed green by 11:20, batch 197 at 11:30, box down before the 3 h limit.
- 2026-12-22 09:31 T0173 used 10 (rules 9 binaries, parser dialects, cli copybooks, workspace check 0 warnings; target/tmp and release removed; box left up for the round)
- 2026-12-22 09:36 T0176 used 6 (check workspace 0 warnings; rules/cobol/grammars lib, cobol+parser tests 20 binaries, cli input 31/31, interp sql 116/116, golden sampled 3/3, manual_pages 2/2; target/tmp removed; box left up for others)
- 2026-12-22 09:40 T0162 used 9 (workspace check 0 warnings, rules cobsql 12, project 27, interp cobsql 5, cli input 31 + project 2, backend project 15, manual_pages 2; target/tmp removed; box left up for others)
- 2026-12-22 09:41 T0120 used 15 (interp cics_options/cics/dli/ebcdic/options, rules manual_pages, cli compile 7/7 no Skipped, workspace check 0 warnings; target/tmp removed; box left up for others)
- 2026-12-22 09:42 T0173 used 5 (fix round: parser dialects, semantics options, manual_pages, cli copybooks, workspace check 0 warnings; target/tmp and release removed; box left up)
- 2026-12-22 09:43 T0103 used 35 (box left up: batch 197 round)
- 2026-12-22 09:47 T0176 used 3 (review tests: check 0 warnings, rules lib 35/35, cli input 31/31; target/tmp removed; box left up)
- 2026-12-22 09:55 T0179 used 6 (workspace check 0 warnings, description lib 21, interp cics 59/cics_options 15/described/ebcdic, cli compile all no Skipped; target/tmp removed; box left up for the round)
- 2026-12-22 09:56 T0120 used 8 (review fixes: interp cics 59/cics_options 17/dli 14/ebcdic 12, manual_pages 2/2, cli compile 7/7 no Skipped, check 0 warnings; target/tmp removed; box left up for others)
- 2026-12-22 10:00 T0179 used 4 (after merging t0120: workspace check 0 warnings, description lib 21, interp cics 59/cics_options 17/described 10/dli 14/ebcdic 15, rules manual_pages 2, cli compile 1/1 no Skipped; target/tmp removed; box left up for the round)
- 2026-12-22 09:59 T0103 used 20 (second round; box left up for batch 197)
- 2026-12-22 10:01 T0178 used 7 (workspace check 0 warnings x2, rules lib 36 + manual_pages 2, cobol lib 12, grammars pro_cobol 1, cli input 32/32, interp sql 116/116; target/tmp removed; box left up for the round)
- 2026-12-22 10:00 T0162 used 6 (fix round: workspace check 0 warnings, rules cobsql 14 + manual_pages 2, project 28, interp cobsql 5, backend all, lsp, cli input 31/project 2/format 35; target/tmp removed; box left up for others)
- 2026-12-22 10:04 T0177 used 15 (workspace check 0 warnings x2; cobol/parser/semantics/interp/rules 1433 passed 0 failed; cli input 32/32, format 35/35; golden full release 3/3; manual_pages 2/2; target/tmp and release removed; box left up for the round)
- 2026-12-22 10:06 T0163 used 18 (workspace check 0 warnings x3; interp cobsql 8, rules cobsql 14 + manual_pages 2, lint 8 + all lint/semantics, cli input 31 + project 2, project lib 28, backend project 15, after merging t0162 6a15bd497; target/tmp removed; box left up for others)
- 2026-12-22 10:07 T0162 used 3 (re-review fixes: workspace check 0 warnings, rules cobsql 14 + manual_pages 2, project 28, cli input 32; target/tmp removed; box left up for others)
- 2026-12-22 10:08 T0155 used 10 (check 0 warnings, runtime/interp/java files_and_calls+keyed_and_sorted/cli compile/manual_pages, NIST 79 programs (16 named + IC + ST) plain/Java/compiled unchanged; target/tmp and release removed; box left up for the round)
- 2026-12-22 10:11 T0179 used 4 (review fixes: workspace check 0 warnings, description lib 21, interp cics 59/cics_options 17/described 10/ebcdic 18/micro_focus 126, rules manual_pages 2, cli compile 1/1 no Skipped; target/tmp removed; box left up for the round)
- 2026-12-22 10:14 T0178 used 9 (host variables round: workspace check 0 warnings x2, core+parser+semantics+interp 64 binaries 1300/0, cli input 33/33, copybooks 5/5, manual_pages 2/2, golden full release 3/3; target/tmp and release removed; box left up for the round)
- 2026-12-22 10:20 T0177 used 12 (fix rounds: check 0 warnings x2; rules+cobol 101/0; cobol/parser/semantics/interp/rules 1366/0; cli input 33/33, format 35/35; golden full release 3/3; manual_pages 2/2; target/tmp and release removed; box left up for the round)
- 2026-12-22 10:20 T0180 used 6 (workspace check 0 warnings, description lib 21, interp cics 59/cics_options 18/described 10/ebcdic 18, cli compile 1/1, manual_pages 2; target/tmp removed; box left up for the round)
- 2026-12-22 10:25 T0155 used 12 (round 2: check 0 warnings, runtime/native/interp/ir, java files_and_calls+keyed_and_sorted, cli compile, manual_pages, NIST 79 plain/Java/compiled unchanged; target/tmp and release removed; box left up for the round)
- 2026-12-22 10:25 T0178 used 6 (review fixes: workspace check 0 warnings, cli input 33/33 x3, rules lib 36, manual_pages 2, cobol lib 12; target/tmp removed; box left up for the round)
- 2026-12-22 10:27 T0103 used 27 (third round: e463a520b check 0 warnings, diagrams 10/10, dialects 122/122, manual_pages 2/2, semantics+interp 43 ok, golden full release 510/510 + 459/459; ad88dae96 and 9bee27518 check/diagrams/dialects/manual_pages green; diagnostic diagrams runs x3; target/tmp removed; box left up)
- 2026-12-22 10:29 T0163 used 20 (second round, registration line forgotten, logged here: check workspace 0 warnings x3, interp cobsql 13 + sql 116, rules cobsql 14 + manual_pages 2, lint, semantics, project lib 28, cli input 32 + project 2, backend project 15, after merging t0162 101381c48; target/tmp removed; box left up for others)
- 2026-12-22 10:38 T0163 used 8 (re-review round: check workspace 0 warnings x2, interp cobsql 13 + sql 116, rules cobsql 14 + manual_pages 2, cli input 33, semantics + lint ok; target/tmp removed; box left up for others)
- 2026-12-22 10:41 T0181 used 10 (check 0 warnings, interp all, java files_and_calls+keyed_and_sorted, cli compile, manual_pages, NIST 79 plain/Java/compiled unchanged; target/tmp and release removed; box left up for the round)
- 2026-12-22 10:42 T0103 used 15 (READ order MF<19 and MF<18 variants, INVOKE: check 0 warnings x4, diagrams/dialects, manual_pages, semantics+interp 43 ok x3, golden full release 510/510 + 459/459 x3; RM pair specs-only set; diagnostic runs x3; target/tmp removed; box left up)
- 2026-12-22 10:48 T0103 used 5 (constructor rule: check 0 warnings, diagrams 10/10, dialects 122/122, manual_pages 2/2, semantics+interp 43 ok, golden full release 510/510 + 459/459; target/tmp removed; box left up)
- 2026-12-22 10:53 T0181 used 8 (round 2: check 0 warnings, interp all, java files_and_calls/keyed_and_sorted/gnucobol, cli compile, NIST 79 plain/Java/compiled unchanged, none newly refused; target/tmp and release removed; box left up for the round)
- 2026-12-22 11:06 merge-197 (batch 197: T0173, T0176, T0120+T0179+T0180, T0162+T0163, T0177, T0155, T0103) used 13 (first run with t0178 efa8d6cbf red: cli scan check_of_a_repository_is_the_same_with_any_number_of_threads, snapshot tests/scan/check.txt +1073 host-variable refusals from T0178 8659c5227; T0178 dropped, T0176 merged at eb6356e71; rerun green: 207 binaries, 2464 passed, 0 failed; check 0 warnings; golden full 510/510 + 459/459; NIST Java IBM 380/392 GC 383/403 ISO 382/403 0 different; compile 392/403/403; overview only line endings; main 6b9ae43a3 pushed; merge-197 dirs removed)
- 2026-12-22 11:40 PM: user approved a box for one round (T0178 T0181 T0182 T0183 T0184 + batch 198), then down.
- 2026-12-22 11:41 PM: box i-0765dd4a5919c5a06 READY (3 h limit ≈ 14:40). Round deadline: tips green by 13:15, batch 198 at 13:20, then down.
- 2026-12-22 11:51 T0178 used 15 (scan snapshot round: merge main, workspace check 0 warnings, cli scan 3/3 input 39/39 copybooks 5/5 format_corpus 1/1, interp sql 116, rules all, semantics 198, parser 298, core 35; target/tmp removed; box left up)
- 2026-12-22 12:02 T0186 used 7 (check workspace 0 warnings x2; interp cobsql 17 + sql 116; rules cobsql 14 + manual_pages 2; lint 8 + sql 4; cli input 38; semantics + lint ok; target/tmp removed; box left up for others)
- 2026-12-22 12:13 T0186 used 8 (review round: check workspace 0 warnings x2; interp cobsql 17 + sql 117; java sql 118; cli input 38; rules cobsql 14 + manual_pages 2; lint 8; semantics + lint ok; target/tmp removed; box left up for others)
- 2026-12-22 12:16 T0181/T0183/T0184 used 35
- 2026-12-22 12:17 T0182 used 25 (release cli probes x2, parser/cobol/grammars/semantics/interp/rules/backend 87 binaries 1455 passed, cli input 37 + copybooks 5, golden full release 510/510 + 459/459, check workspace 0 warnings x2, manual_pages; target/tmp and release removed; box left up for the round)
- 2026-12-22 12:18 T0187 used 6 (registration line had a wrong time, 12:35; project lib 30/30, cli project 3/3, workspace check 0 warnings; target/tmp removed; box left up for the round)
- 2026-12-22 12:28 T0182 used 6 (fix round: check workspace 0 warnings, cobol/parser/rules/interp 61 binaries 1203 passed, cli input 37/37; target/tmp removed; box left up for the round)
- 2026-12-22 12:37 merge-198 (batch 198: T0178, T0184+T0183+T0181, T0186+T0185, T0187, T0182) used 8 (green first run: 207 binaries, 2486 passed, 0 failed; check 0 warnings; golden full exit 0; NIST Java IBM 380/392 GC 383/403 ISO 382/403 0 different; compile 392/403/403; conflicts only docs (evidence en/zh/ja union, todo.md); scan check.txt +16 only from T0178 3360f6c20; no diagram change; main b114e3db3 pushed; merge-198 dirs removed); box left up: T0188 in use (no cargo at 12:36, task running, full related run pending)
- 2026-12-22 12:42 T0188 used 18 (check workspace 0 warnings x3; interp all binaries green, cics 61, dli 15, sql 118; java sql 119 + files_and_calls 19; cli compile 8/8; rules manual_pages 2/2; target/tmp removed); In use empty, no cargo: box.sh down
- 2026-12-22 12:44 PM: box i-0765dd4a5919c5a06 verified terminated (aws). Round 11:41–~12:42 ≈ 1.0 h × $1.92 ≈ $1.9 (≈ $2.1 with tax). T0188 (1e037a742) waits for the next box round.
- 2026-12-22 14:35 user approved a box for one round (T0192 T0193 T0196 T0197, plus T0188 T0194 when fixed, + batch 199), then down.
- 2026-12-22 14:42 box i-0cab28ba985ef241e c7a.32xlarge READY. Round: tips green by 15:40, batch 199 right after, then down.
- 2026-12-22 14:46 T0192 used 6 (interp micro_focus 131 + micro_focus_dbcs 19 + programs 68, manual_pages 2/2, workspace check 0 warnings; target/tmp removed; box left up for the round)
- 2026-12-22 14:47 T0197 used 4 (check clean; tests green; box left up per PM)
- 2026-12-22 14:48 T0193 used 6
- 2026-12-22 14:54 T0196 used 11 (box left up per PM)
- 2026-12-22 14:56 T0202 used 11
- 2026-12-22 14:57 T0204 used 11
- 2026-12-22 14:58 T0188 used 22 (green; box left up, others in use)
- 2026-12-22 14:59 T0210 used 12 (rules lib 37 + mf_directives 2 + manual_pages 2, interp micro_focus_dbcs 22/micro_focus 126/programs 68, workspace check 0 warnings; target/tmp removed; box left up for the round)
- 2026-12-22 15:09 T0202 used 7 (review fixes)
- 2026-12-22 15:13 T0210 used 3 (rules lib 37, manual_pages 2, mf_directives 2, interp micro_focus_dbcs 25/micro_focus 126/programs 68, workspace check 0 warnings; target/tmp removed; box left up: merge-199 in use)
- 2026-12-22 15:27 merge-199 (batch 199: T0192 T0193 T0196 T0197 T0194 T0210 T0188 T0202; T0204 dropped, red: cobaltite-java programs::options expects the old SSRANGE(ZLEN) text changed in 1516a3fa2) used 27 (second run green, main 16a7154cb pushed; target dirs removed); In use empty, no cargo: box.sh down
- 2026-12-22 15:32 pm: box i-0cab28ba985ef241e verified terminated (aws: launched 05:36Z, user-initiated stop 06:27Z). Round ≈0.85 h ≈ $1.6 (≈$1.8 with tax). Batch 199 pushed (main 16a7154cb).
- 2026-12-22 16:46 pm: user approved a box for batch 200 (one round, then down).
- 2026-12-22 16:49 pm: box i-02da7b8f8c95dd370 READY (batch 200 round).
- 2026-12-22 16:57 T0213 used 7 (workspace check 0 warnings, interp cics 61/61, manual_pages 2/2, cli compile 1/1 no Skipped; target/tmp removed; box left up for the round)
- 2026-12-22 16:58 T0214 used 8 (green, 34b7b2fe1; target/tmp deleted; box left up as asked)
- 2026-12-22 16:59 T0215 used 9 (green, committed ff7065dc4; box left up, others in use)
- 2026-12-22 17:00 T0208 used 10 (green, committed 5e1814974; box left up)
- 2026-12-22 17:01 T0205 used 11
- 2026-12-22 17:13 T0212 used 23 (box left up, others in use)
- 2026-12-22 17:27 merge-200 (batch 200) used 10 (green, main 6b0d4db83 pushed; T0211 dropped by PM; box left up: T0211 in use until about 18:10)
- 2026-12-22 17:42 merge-200 down (In use empty, no cargo; i-02da7b8f8c95dd370 terminated)
- 2026-12-22 17:50 pm: box i-02da7b8f8c95dd370 verified terminated (aws: launched 07:47Z, stopped 08:42Z). Round ≈0.92 h ≈ $1.8 (≈$2.0 with tax). Batch 200 pushed (main 6b0d4db83).
- 2026-12-22 19:12 pm: user approved a box when work is blocked on tests (batch 201 round: T0211 T0216 T0218 T0219 T0221 T0133 T0152, then down).
- 2026-12-22 19:16 pm: box i-09fb15c306ff2bd1b READY (batch 201 round).
- 2026-12-22 19:21 T0219 used 5 (box left up, per PM)
- 2026-12-22 19:21 T0133 used 5 (check 0 warnings, NIST Java full green; target/tmp+release deleted; box left up per PM)
- 2026-12-22 19:23 T0221 used 6 (green; target/tmp deleted; box left up per PM)

- 2026-12-22 19:25 T0211 used 9 (check, runtime/rules/ir/interp/java 64 ok, compile 9/9, NIST ISO1985 full 403/403, GC/IBM samples ok; target/tmp deleted; box left up)
- 2026-12-22 19:28 T0223 used 4 (workspace check 0 warnings; -p cobaltite-java 18 binaries green, sql 123/123; target/tmp removed; box left up per PM)
- 2026-12-22 19:28 T0221 used 3 (delta fix green; target/tmp deleted; box left up per PM)
- 2026-12-22 19:30 T0218 used 14 (green, committed 274ea0d10; box left up: round in progress)
- 2026-12-22 19:30 T0152 used 10 (box left up: T0216/T0218 in use)
- 2026-12-22 19:35 T0152 used 3 (box left up for T0216)
- 2026-12-22 19:36 T0216 used 11 (check 0 warnings; tests green after 3 test fixes; target/tmp deleted; box left up)
- 2026-12-22 19:40 T0218 used 12 (delta review fixes green, committed 6065c6abc; box left up)
- 2026-12-22 19:49 merge-201 (batch 201) used 10 (RED: NIST by_the_rules_of_ibm 35 new failures, from T0211 2ea5f5b5e, confirmed alone; main untouched; targets deleted)
- 2026-12-22 19:49 merge-201 down (In use empty, no cargo)
- 2026-12-22 19:51 pm: box i-09fb15c306ff2bd1b verified terminated (launched 10:13Z, down about 10:50Z). Round about 0.62 h, about $1.25 (about $1.4 with tax). Batch 201 red (IBM NIST, T0211); main untouched.
- 2026-12-22 20:14 pm: box started under the user rule "blocked on tests → start EC2" (batch 201 retry: T0211 IBM keep fix, T0216 re-merge, merge-201 full run, then down).
- 2026-12-22 20:18 pm: box i-00f5a44e3b284f0e5 READY (batch 201 retry).
- 2026-12-22 20:25 T0211 used 7 (check 0 warnings; crates 64 ok after one flaky Java keyed_and_sorted rerun 16/16; compile 9/9; NIST full IBM 392/382 ended as table, ISO1985 403, GC 403 with 35 known; target/tmp + release deleted; box left up)
- 2026-12-22 20:31 merge-201 (batch 201 retry) used 5 (green: check 0 warnings, 212 binaries 2629/0, golden full ok, NIST Java/compiled GC/IBM/ISO1985 ok; main ba4843f4d pushed; targets deleted)
- 2026-12-22 20:31 merge-201 down (In use empty, no cargo)
- 2026-12-22 20:33 pm: box i-00f5a44e3b284f0e5 verified terminated (launched 11:15Z, down about 11:32Z). Round about 0.3 h, about $0.65 with tax. Batch 201 pushed (main ba4843f4d).
- 2026-12-22 21:37 pm: box started under the user rule "blocked on tests → start EC2" (batch 202: T0217, T0224, then merge and down).
- 2026-12-22 21:40 pm: box i-0a3c2c5017b2cad6c READY (batch 202).
- 2026-12-22 21:46 T0224 used 15 (box left up: batch 202, T0217 in use)
- 2026-12-22 21:47 T0217 used 7 (box left up for batch 202)
- 2026-12-22 21:53 merge-202 (batch 202: T0217, T0224) used 20 (green, main 9b151333f pushed); target dirs deleted; down (In use empty, no cargo)
- 2026-12-22 21:56 pm: box of batch 202 (i-0a3c2c5017b2cad6c, launched 12:37Z) verified terminated by 12:54Z. Round about 0.3 h, about $0.65 with tax.
- 2026-12-22 22:44 pm: box started under the user rule "blocked on tests → start EC2" (batch 203: T0206 T0226 T0230 T0232).
- 2026-12-22 22:47 pm: box READY (batch 203).
- 2026-12-22 22:53 T0206 used 6 (box left up: batch 203)
- 2026-12-22 22:55 T0232 used 18 (box left up for batch 203)
- 2026-12-22 22:56 T0226 used 9 (check, related tests, golden full, NIST samples; target/tmp and target/release removed)
- 2026-12-22 23:05 merge-203 (batch 203: T0230 T0226 T0206 T0232) used 13 (green, main 227b88e88 pushed; target dirs of merge-203 and the four task worktrees removed); down (In use empty, no cargo). Box up 22:44 to 2026-12-22 23:05.
- 2026-12-22 23:06 pm: box i-0e15933fa3151b1f7 verified terminated (launched 13:45Z, down about 14:05Z). Round about 0.35 h, about $0.75 with tax. Batch 203 pushed (main 227b88e88).
- 2026-12-23 00:04 pm: box up for T0228+T0229 tests and batch 204 (user rule: start when blocked only on tests)
- 2026-12-23 00:10 T0229 used 6 (check --tests 0 warnings; rules cics_translator 9/9, options 38/38, manual_pages 2/2; interp cics 61/61, cics_options 21/21; target/tmp removed; box left up for batch 204)
- 2026-12-23 00:11 T0228 used 7 (check 0 warnings, related tests green; target/tmp removed; box left up for batch 204)
- 2026-12-23 00:15 merge-204 (batch 204: T0228 T0229) used 12 (green, main ba9b42ad1 pushed; target dirs of merge-204, t0228, t0229 removed); down (In use empty, no cargo)
- 2026-12-23 pm: box i-0d19ca9016209f8b3 verified terminated (launched 15:02Z). Round about 0.6 h, about $1.3 with tax. Batch 204 pushed (main ba9b42ad1).
- 2026-12-23 00:55 pm: box up for T0231, T0159, T0161 tests and batch 205 (user rule: start when blocked only on tests)
- 2026-12-23 00:59 T0161 used 4 (lsp tests 20/20, workspace check clean, manual_pages ok; box left up: T0159/T0231 in use)
- 2026-12-23 01:01 T0231 used 6 (check 0 warnings, rules/cobol/semantics/interp green, golden full 3/3; target/tmp+release deleted; box left up per PM)
- 2026-12-23 01:06 merge-205 (batch 205) used 8 (green, main a4439ab93 pushed; targets of merge-205, t0231, t0161 removed; box left up: T0159 in use)
- 2026-12-23 01:14 T0235 used 4 (box left up: T0159 in use)
- 2026-12-23 01:19 T0159 used 24 (profile, fix, tests; target-fp and perf data removed; box left up)
- 2026-12-23 01:26 merge-206 (batch 206) used 5 (green, main f4044dd38 pushed); down (In use empty, no cargo)
- 2026-12-23 01:28 pm: box i-09f92088c3722ed0d verified terminated (launched 15:53Z). Round about 0.75 h, about $1.7 with tax: T0231, T0161, T0235 tests, T0159 profiling, batches 205 and 206 pushed (main f4044dd38).
- 2026-12-23 01:47 pm: box up for T0234, T0236 tests and batch 207 (user rule: start when blocked only on tests)
- 2026-12-23 01:53 T0234 used 5 (check 0 warnings; interp sql 125/125, java sql 127/127, manual_pages 2/2; target/tmp removed; box left up)
- 2026-12-23 02:01 T0236 used 20 (tests, before/after release builds, lsp_phases x14 x3, perf at 30k; target/tmp, target/release, before/target-before/target-fp/lat removed; box left up)
- 2026-12-23 02:05 merge-207 (batch 207) used 10 (green, main b99fbe563 pushed; target dirs of merge-207, t0234, t0236 removed); down (In use empty, no cargo)
- 2026-12-23 02:06 pm: box i-0e87c99253e71dd1a verified terminated (launched 16:46Z, down about 17:07Z). Round about 0.35 h, about $0.8 with tax. Batch 207 pushed (main b99fbe563).
- 2026-12-23 02:29 pm: box up for T0239, T0240, T0241 tests and batch 208 (user rule: start when blocked only on tests)
- 2026-12-23 02:33 T0240 used 8 (check 0 warnings, parser/grammars/rules/lsp green, golden full 3/3; target/tmp and release removed; box left up per PM)
- 2026-12-23 02:35 T0239 used 20 (box left up, not down per PM)
- 2026-12-23 02:36 T0241 used 7
- 2026-12-23 02:43 merge-208 (batch 208) used 6 (red: 2 tests, from T0239 and T0241; main untouched; box left up for the fix per PM)
- 2026-12-23 02:44 T0241 used 3
- 2026-12-23 02:45 T0239 used 7 (batch-208 fix; box left up per PM)
- 2026-12-23 02:49 merge-208 (batch 208 rerun) used 5 (green, main d007f8ec3 pushed); targets of merge-208, t0238-t0241 removed; down (In use empty, no cargo)
- 2026-12-23 02:50 pm: box i-0a5aa7cb2dae2f655 verified terminated (launched 17:27Z). Round about 0.45 h incl. the batch 208 rerun, about $1.0 with tax. Batch 208 pushed (main d007f8ec3).
- 2026-12-23 03:29 box up i-0b0d118c53dc717dc (Spot c7a.32xlarge ~$2.03/h) for T0242, T0248, T0249 and batch 209 (user rule: start when blocked on tests).
- 2026-12-23 03:38 i-0b0d118c53dc717dc stopped itself during setup (idle check counted setup time; fixed in setup.sh: not idle before /var/lib/tools, 30-min setup cap). ~$0.35 lost.
- 2026-12-23 03:41 box up i-09240bbef0001a41b (Spot c7a.32xlarge) for T0242, T0248, T0249 and batch 209.
- 2026-12-23 03:51 T0242 used 8 (box left up: T0248/T0249 in use per PM)
- 2026-12-23 03:57 T0249 used 25
- 2026-12-23 04:06 merge-209 (batch 209) used 20 (green after test-race fix c10451df3; main c10451df3 pushed); down (In use empty, no cargo)
- 2026-12-23 04:31 box up i-0baa484a0b50b4ea6 (Spot c7a.32xlarge) for T0246, T0247, T0251 and batch 210.
- 2026-12-23 04:36 T0247 used 4 (green, de2b08b74; box left up: others in use)
- 2026-12-23 04:40 T0251 used 8 (vendor/oracle tests 7/7 with Oracle Free, oracle-test.sh green; box left up: T0247/T0246)
- 2026-12-23 04:46 T0258 used 4 (box left up: T0246 in use)
- 2026-12-23 04:51 T0246 used 20 (box left up as asked)
- 2026-12-23 04:57 merge-210 (batch 210) used 5 (red: 11 cobaltite-java tests, javac -Werror redundant cast `System.exit((int) program.returnCode)` from T0246 9d141f38e; main untouched; box left up: T0259/T0261)
- 2026-12-23 04:57 T0261 used 5
- 2026-12-23 05:00 T0246 used 3 (box left up as asked)
- 2026-12-23 05:06 merge-210 (batch 210 rerun with T0246 fix 98072b8bd) used 12 (green: 2721/0 in 214 result lines, golden/NIST Java/NIST compile 0, oracle-test 30/30, vendor/oracle char_bytes 3+4 ignored and 7/7; main 08dd8b250 pushed; box left up: T0259/T0264/T0265/T0266)
- 2026-12-23 05:10 T0261 used 6
- 2026-12-23 05:13 T0259 used 12 (box left up: others in use)
- 2026-12-23 05:16 T0264 used 9 (box left up: T0265/T0266 in use)
- 2026-12-23 05:21 T0259 used 8 (box left up)
- 2026-12-23 05:23 T0255 used 10
- 2026-12-23 05:23 T0264 used 6 (box left up)
- 2026-12-23 05:25 T0255 used 2
- 2026-12-23 05:27 T0266 used 12 (box left up as asked)
- 2026-12-23 05:30 T0265 used 28 (check clean, llvm/native/runtime, compile 12/12; target/tmp removed; box left up per brief)
- 2026-12-23 05:32 T0266 used 3 (box left up as asked)
- 2026-12-23 05:32 T0252 used 12 (box left up)
- 2026-12-23 05:39 merge-211 (batch 211) used 10 (green, main e9025b7b1 pushed; box left up: T0252/T0264 testing)
- 2026-12-23 05:41 T0264 used 12 (box left up)
- 2026-12-23 05:46 T0252 used 6 (review fixes; box left up)
- 2026-12-23 05:55 T0264 used 10 (box left up)
- 2026-12-23 06:00 T0263 used 6 (workspace check 0 warnings; lsp 21/21, semantics green, interp currency_signs 7/7, manual_pages 2/2; target/tmp removed; box left up: T0252 in use)
- 2026-12-23 06:05 T0252 used 9 (merge T0264 + native message_start_in; all green; target/tmp removed; box left up)
- 2026-12-23 06:12 merge-212 (batch 212) used 12 (green, main 626fdc19d pushed; box left up: T0253 in use)
- 2026-12-23 06:14 T0260 used 10 (box left up: T0253/T0274 in use)
- 2026-12-23 06:27 T0267 used 12 (check 0 warnings; mcs+interp+native+llvm 46 binaries 954/0; cli compile 12/12 no Skipped; manual_pages 2/2; target/tmp+release removed; registration line was missing: my edit script failed (no python); box left up: others in use)
- 2026-12-23 06:33 T0275 used 25 (box left up: T0253/T0274 in use)
- 2026-12-23 06:34 T0274 used 9 (check 0 warnings; interp sql 128 + currency_signs 8, description lib 26, java all binaries (sql 130), oracle-test.sh with the kept cobaltite-oracle green (description 31, cli oracle 5), manual_pages 2; target/tmp and release removed; box left up: others in use)
- 2026-12-23 06:37 T0268 used 12 (box left up: others in use)
- 2026-12-23 06:40 T0278 used 5
- 2026-12-23 06:47 T0262 used 19
- 2026-12-23 06:49 T0276: disk was 100% full (396M free; 71G worktrees, 14G docker); deleted target/ of merge-210 and merge-211 (batches pushed) to continue
- 2026-12-23 06:49 merge-213 freed disk (was 100% full, 396 MB left; check failed 'No space left on device'): removed w/merge-210, merge-211, merge-212 and all target/tmp, 19 GB free; docker holds 14 GB (cobaltite-oracle-ja16sjis)
- 2026-12-23 06:53 T0272 used 4 (box left up: others in use)
- 2026-12-23 06:54 T0276 used 12 (box left up: others in use)
- 2026-12-23 06:55 merge-213 (batch 213) used 20 (green, main 4bef3684a pushed; box left up: T0253 T0256 T0285 in use)
- 2026-12-23 07:02 T0256 used 9
- 2026-12-23 07:03 T0284 used 5 (box left up: others in use)
- 2026-12-23 07:04 T0285 used 20
- 2026-12-23 07:07 T0250 used 10 (box left up: others in use)
- 2026-12-23 07:07 T0281 used 25
- 2026-12-23 07:10 T0253 used 69 (JA16SJIS image built in ~55 min incl. DB creation; container cobaltite-oracle-ja16sjis left up on 1522 for the batch; box left up: others in use)
- 2026-12-23 07:11 T0280 used 12 (check workspace 0 warnings; core 1, graph+backend green, cli graph 34 + bad_bytes 4, manual_pages 2; target/tmp removed; box left up: others in use)
- 2026-12-23 07:14 T0277 used 15 (box left up: others in use)
- 2026-12-23 07:16 merge-214 (batch 214) used 10 (red: cli oracle with_the_database_and_with_the_answers, varsend RAW X'0102ABFF' refused by T0262 bf1938246; main untouched; box left up: others in use)
- 2026-12-23 07:16 T0283 used 10
- 2026-12-23 07:16 T0286 used 12 (box left up: T0283, T0287, merge-214 in use)
- 2026-12-23 07:23 T0287 used 11 (box left up: T0286, T0023, merge-214b in use)
- 2026-12-23 07:25 merge-214b (batch 214 without T0262) used 15 (green: 2819/0 in 226 result lines, check 0 warnings, golden/NIST Java/NIST compile 0, cli compile 12, manual_pages 2, oracle-test 31+5; main d8963a744 pushed; target dirs not deleted: box was going down (3 h limit) when cleanup ran)
- 2026-12-23 07:26 i-0baa484a0b50b4ea6 ended at its 3 h limit (04:30-07:27, ~$6.1); terminated. New box started 07:28 for T0283, T0286, T0023, T0288 and batch 215 (user rule: blocked on tests → start).
- 2026-12-23 07:29 i-0315b2e2071a64f3d up (Spot c7a.32xlarge, $2.03/h, ap-northeast-1d); setup running.
- 2026-12-23 07:35 T0023 used 25 (old box ended at its limit mid-run; new box: compile + oracle-test.sh; box left up: others in use)
- 2026-12-23 07:40 T0283 used 15
- 2026-12-23 07:42 T0286 used 14 (new box; check, interp/description/native/java/cli compile, oracle-test.sh; target/tmp removed); box left up (others in use)
- 2026-12-23 07:45 T0283 used 3
- 2026-12-23 07:48 T0288 used 13
- 2026-12-23 07:49 T0288 down (In use empty, no cargo)
- 2026-12-23 07:49 T0288 agent terminated i-0315b2e2071a64f3d (07:29-07:49, ~$0.7) while T0283/T0023 still needed it. Rule added to README: only the PM runs box.sh down. New box started 07:51.
- 2026-12-23 08:06 T0023 used 14 (box left up: T0289, T0290 in use)
- 2026-12-23 08:07 merge-tester batch 215 started (T0250 T0253 T0262/T0286 T0277 T0280 T0281).
- 2026-12-23 08:21 merge-215 (batch 215: T0250 T0253 T0277 T0280 T0281 T0286+T0262) used 12 (green: 2855/0 in 231 result lines, check 0 warnings, golden/NIST Java/NIST compile 0, cli compile 12 no Skipped, manual_pages 2, oracle-test 33+5, oracle_sjis skipped without JA16SJIS db; main 2871605c0 pushed; target dirs of the 6 worktrees and merge-215 deleted; box left up: T0289 T0290 in use)
- 2026-12-23 08:27 T0290 used 22 (check 0 warnings, description, interp sql, java sql, cli compile, oracle on port 1531 in an own container, removed; target/tmp deleted; box left up for others)
- 2026-12-23 08:35 T0283 used 4
- 2026-12-23 08:39 T0283 used 3 (box left up)
- 2026-12-23 08:40 T0289 used 35 (box left up for the PM)
- 2026-12-23 08:48 T0295 used 14 (box left up: others in use)
- 2026-12-23 08:55 T0279 used 15 (box left up: others in use)
- 2026-12-23 08:56 T0295 used 6 (box left up: others in use)
- 2026-12-23 08:56 merge-216 (batch 216: T0023 T0283) used 12 (red: cobaltite-java files_and_calls values_and_returning expects "CALL with OMITTED", T0023 fc20009de changed the message; else 2869 passed, check 0 warnings, golden/NIST Java/NIST compile 0, cli compile 12 no Skipped, manual_pages 2, oracle-test 33+5; main untouched; merge-216 target dirs removed; box left up: others in use)
- 2026-12-23 08:57 batch 216 red (T0023 java test string); rerun after the fix.
- 2026-12-23 08:59 T0023 used 8
- 2026-12-23 09:03 T0289 used 13 (review fixes: check x2, description, interp sql, manual_pages, oracle-test.sh, Oracle measurement; target/tmp removed; box left up for the PM)
- 2026-12-23 09:06 merge-216 (batch 216 rerun: T0023 T0283 + 4efc911c0) used 10 (green: 2870/0 in 232 result lines, check 0 warnings, golden/NIST Java/NIST compile 0, cli compile 12 no Skipped, manual_pages 2, oracle-test 33+5; main be2c74869 pushed; target dirs of t0023, t0283, merge-216 removed; box left up: T0289 in use)
- 2026-12-23 09:07 batch 216 green, pushed be2c74869.
- 2026-12-23 09:12 T0289 used 6 (LOB READ fix: check, oracle-test.sh x3; target/tmp removed; box left up for the PM)
- 2026-12-23 09:12 T0295 used 8 (box left up: others in use)
- 2026-12-23 09:13 T0279 used 10 (review round; box left up: others in use)
- 2026-12-23 09:21 T0108 used 6
- 2026-12-23 09:23 T0294 used 12
- 2026-12-23 09:25 T0298 used 12 (box left up: others in use)
- 2026-12-23 09:30 merge-217 (batch 217: T0287 T0288 T0289 T0290 T0279 T0295) used 25 (green: 2902/0 in 233 result lines, check 0 warnings, golden/NIST Java/NIST compile 0 (Java IBM 380 GC 383 ISO 382, compiled 392/403/403), cli compile 12 no Skipped, manual_pages 2, oracle-test 41+8, oracle_sjis skipped; main a7be17005 pushed; merge-217 dirs removed on the box; box left up)
- 2026-12-23 09:34 T0302 used 15
- 2026-12-23 09:40 T0017 used 22
- 2026-12-23 09:42 T0304 used 10
- 2026-12-23 09:44 T0108 used 20
- 2026-12-23 09:45 T0305 used 15
- 2026-12-23 09:47 T0017 used 2
- 2026-12-23 09:49 T0302 used 10
- 2026-12-23 09:50 T0108 used 2
- 2026-12-23 09:50 T0291 used 15 (java sql 138/138, interp sql 136/136, cli oracle 5 related tests with the AL32UTF8 container, workspace check 0 warnings, manual_pages 2/2; target/tmp and release removed; box left up)
- 2026-12-23 09:53 T0304 used 5
- 2026-12-23 09:53 T0305 used 5
- 2026-12-23 09:58 merge-218 (batch 218) used 11 (red: cobaltite-grammars stages cobol_stages from T0017; main untouched; box left up: others in use)
- 2026-12-23 10:01 T0306 used 20 (box left up for others)
- 2026-12-23 10:02 T0017 used 2
- 2026-12-23 10:05 T0301 used 20
- 2026-12-23 10:07 merge-218b (batch 218b: T0118 T0294 T0298 T0305 T0304 T0302 T0108; T0017 dropped, red cobol_stages) used 12 (green: check 0 warnings, 235 result lines 2927/0, golden full, NIST Java 380/383/382 and compiled 392/403/403, cli compile 12 no Skipped, BOM Java test ran, manual_pages 3/3, oracle-test 41+8+1; main 789470cce pushed; merge-218 target dirs deleted; box left up: others in use)
- 2026-12-23 10:08 T0308 used 7 (workspace check 0 warnings; core/project/cobol/rules/description/semantics 41 binaries 486/0; parser all + lsp environment/server + cli project_encoding/format/input/format_encoding 130/0 and 569/0 with interp encoding tests; target/tmp and release removed; box left up)
- 2026-12-23 10:10 T0292 used 12
- 2026-12-23 10:15 T0301 used 4
- 2026-12-23 10:18 merge-219 (batch 219: T0017 T0306) used 5 (green: check 0 warnings, 235 result lines 2931/0 incl. grammars stages 10/0, golden full, NIST Java 380/383/382 and compiled 392/403/403, cli compile 12, manual_pages 3/3, overview pages unchanged, oracle-test 41+8+1 first run; main 2e8dcc4ae pushed; merge-219 target dirs deleted; box left up: others in use)
- 2026-12-23 10:18 T0308 used 5 (review fixes: workspace check 0 warnings; project+parser+backend+lsp 38 binaries 440/1 then lsp 5 binaries green after fix; target/tmp and release removed; box left up)
- 2026-12-23 10:27 T0311 used 14
- 2026-12-23 10:30 T0303 used 5
- 2026-12-23 10:31 T0292 used 20
- 2026-12-23 10:32 T0300 used 12
- 2026-12-23 10:33 T0307 used 10
- 2026-12-23 10:34 T0303 used 3
- 2026-12-23 10:38 T0299 used 12
- 2026-12-23 10:39 merge-220 (batch 220: T0291 T0301 T0308) used 15 (green: check 0 warnings, 236 result lines 2938/0 incl. grammars stages 10/0+2/0, cli compile 12 no Skipped, manual_pages 3/3, golden full, NIST Java 380/383/382 and compiled 392/403/403, overview pages unchanged, oracle-test 41+8+1 (oracle_sjis without JA16SJIS db: image not built on this box); main 6026578b3 pushed; merge-220 target deleted; box left up)
- 2026-12-23 10:39 T0307 used 3
- 2026-12-23 10:42 T0292 used 6
- 2026-12-23 10:43 T0300 used 8
- 2026-12-23 10:45 T0311 used 10 (review fixes; target/tmp removed)
- 2026-12-23 10:45 T0299 used 4 (box went down during the run)
- 2026-12-23 10:52 pm: i-06c772ea46b186691 ended at its 3 h limit (07:51-10:51, ~$6.1); stale id cleared with box.sh down; new box i-023002e567de6b718 (Spot c7a.32xlarge, $2.03/h, 1d) up under the user rule "blocked on tests" for batch 221, T0299 T0310 T0312 T0313.
- 2026-12-23 11:08 T0313 used 12 (check 0 warnings; core/runtime/description/semantics/interp/graph 64 binaries 1403/0; java names 18/18; cli format+input; golden full 3/3; manual_pages 2/2; target/tmp and release removed; box left up for others)
- 2026-12-23 11:14 T0313 used 2 (review fix: core tests, workspace check; target/tmp removed)
- 2026-12-23 11:20 merge-221 (batch 221: T0292 T0300 T0303 T0310 T0311) used 10 (green: check 0 warnings, 236 result lines 2947/0 incl. grammars stages 10/0+2/0, cli compile 12 no Skipped, manual_pages 3/3, golden full, NIST Java 380/383/382 and compiled 392/403/403, overview pages unchanged, oracle-test 41+10+1; main 281986121 pushed; merge-221 dirs deleted; box left up: T0299 in use)
- 2026-12-23 11:25 T0299 used 12 (target/tmp removed)
- 2026-12-23 11:34 T0315 used 12
- 2026-12-23 11:37 T0299 used 12 (rustc probe, java tests; target/tmp removed)
- 2026-12-23 11:43 T0316 used 12 (target/tmp removed; box left up, not mine to stop)
- 2026-12-23 11:47 merge-222 (batch 222) used 20 (green, main 17fa24f09 pushed; box left up: T0237/T0314/T0315 in use)
- 2026-12-23 11:48 T0315 used 15 (review fixes)
- 2026-12-23 11:48 T0237 used 4
- 2026-12-23 11:58 T0320 used 10 (box left up: others in use)
- 2026-12-23 12:00 T0237 used 4
- 2026-12-23 12:01 T0314 used 30 (check, cobaltite-java, cli oracle 1521 x3, manual_pages; target/release and tmp removed; box left up)
- 2026-12-23 12:05 T0319 used 6
- 2026-12-23 12:11 T0320 used 10 (review fixes; box left up: others in use)
- 2026-12-23 12:16 merge-223 (batch 223: T0309 T0315 T0316) used 20 (green: check 0 warnings, 237 result lines 2976/0 incl. grammars stages 10/0+2/0, cli compile 13 no Skipped, manual_pages 3/3, golden full 3/3, NIST Java 380/383/382 and compiled 392/403/403, overview pages unchanged, oracle-test 41+10+1; main 9bf5f0934 pushed; merge-223 dirs deleted; box left up for PM)
- 2026-12-23 12:20 T0317 used 25 (cobaltite-java tests, check, cli unit_test; target/tmp removed; box left up: others in use)
- 2026-12-23 12:26 T0325 used 20
- 2026-12-23 12:28 T0314 used 19 (review round 1: check 0 warnings, cobaltite-java 21 binaries, cli oracle 1521 10/10, manual_pages; target/tmp removed; box left up)
- 2026-12-23 12:31 merge-224 (batch 224: T0319 T0320 T0322+T0237) used 14 (green: check 0 warnings, 237 result lines 2990/0 incl. grammars stages 10/0+2/0, cli compile 14 no Skipped, manual_pages 3/3, golden full 3/3, NIST Java 380/383/382 and compiled 392/403/403, overview pages unchanged, oracle-test 41+10+1; main c981ab820 pushed; merge-224 dirs deleted; box left up for PM)
- 2026-12-23 12:34 T0293 used 30 (JA16SJIS image built, container cobaltite-oracle-ja16sjis on 1522 left up)
- 2026-12-23 12:38 T0325 used 15 (review fixes)
- 2026-12-23 12:41 T0317 used 15 (review fixes: cobaltite-java tests, check, cli unit_test; target/tmp removed; box left up: others in use)
- 2026-12-23 12:50 T0327 used 13 (box left up: others in use)
- 2026-12-23 12:57 merge-225 (batch 225: T0293+T0314 T0282) used 17 (green: check 0 warnings incl. cli --features oracle --tests, 237 result lines 2993/0 incl. grammars stages 10/0+2/0, cli compile 14 no Skipped, manual_pages 3/3, golden full 3/3, NIST Java 380/383/382 and compiled 392/403/403, no diagram specs touched, oracle-test with JA16SJIS 1522: 43+10+3; main 4a2d4fcd5 pushed; merge-225 dirs deleted; box left up for PM)
- 2026-12-23 13:02 T0323 used 17 (box left up: others in use)
- 2026-12-23 13:07 merge-226 (batch 226: T0317 T0325 T0327) used 9 (green: no conflicts, check 0 warnings incl. cli --features oracle --tests, 237 result lines 3011/0 incl. grammars stages 10/0+2/0, cli compile 14 no Skipped, manual_pages 3/3, golden full 3/3, NIST Java 380/383/382 and compiled 392/403/403, no diagram specs touched, oracle-test with JA16SJIS 1522: 43+10+3; main a9d624e4b pushed; merge-226 dirs deleted; box left up for PM)
- 2026-12-23 13:08 pm: batch 226 done; merge-225 dir removed (disk 70%); no cargo running; box kept until it idles out (10 min) or 13:52 limit, for T0323/T0324 tests if they come first.
- 2026-12-23 13:16 pm: i-023002e567de6b718 ended itself idle (10:52 to about 13:15, ~$4.9); id cleared with box.sh down. Next box when T0323/T0324 need tests (JA16SJIS image to rebuild).
- 2026-12-23 13:21 pm: box up under the user rule "blocked on tests" for T0323 (review fixes, JA16SJIS 1522 + AL32UTF8 1521) and T0324.
- 2026-12-23 13:23 pm: new box i-063ad19e74da6462c ready (setup done).
- 2026-12-23 13:50 T0323 used 45 (built AL32UTF8 container on 1521; JA16SJIS 1522 was built by a parallel oracle-db.sh run, mine failed with 'image already exists'; box left up for T0324)
- 2026-12-23 13:52 T0326 used 2 (cargo check -p cobaltite-java --tests; box left up: T0323 T0324 in use)
- 2026-12-23 14:08 T0034 used 15 (box left up: others in use)
- 2026-12-23 14:15 T0160 used 25
- 2026-12-23 14:20 T0034 used 6 (review fixes; box left up: others in use)
- 2026-12-23 14:22 T0328 used 50 (oracle_sjis runs x5, check workspace; box left up)
- 2026-12-23 14:29 T0049 used 15 (box left up for others)
- 2026-12-23 14:58 T0049 used 8 (review fixes; box left up for others)
- 2026-12-23 15:36 T0049 used 6 (red fix + main merge; NIST Java GC full; box left up)
- 2026-12-23 14:30 merge-227 (batch 227: T0323 T0326) used 15 (green: conflicts oracle.rs REFUSED_IN_JAVA both kept, compatibility.md en/zh/ja combined; check 0 warnings incl. cli --features oracle --tests, 237 result lines 3011/0 incl. stages 10/0+2/0, manual_pages 3/3, cli compile 14/14 no Skipped, golden full 3/3, NIST Java 380/383/382 and compiled 392/403/403, no diagram specs touched, oracle-test JA16SJIS 1522: 43+10+3; main 5472747af pushed; merge-227 dirs deleted; box left up for PM)
- 2026-12-23 15:00 T0332 used 26 (check workspace + cli oracle 0 warnings; cli oracle 10/10, oracle_sjis 3/3, java sql 148/148, manual_pages 3/3; target/tmp removed; box left up for the PM)
- 2026-12-23 15:04 T0335 used 20 (box left up: the PM manages it; oracle containers kept)
- 2026-12-23 15:05 T0034 used 5 (diagrams fix; box left up: others in use)
- 2026-12-23 15:12 T0332 used 5 (review fixes: check 0 warnings x2, java sql 148/148, cli oracle 10/10 under flock; target/tmp removed; box left up)
- 2026-12-23 15:59 pm: user rule from now: start the box only when 3+ tasks wait on tests or a batch is due; down right after. Today ~04:30-16:18 nearly continuous, ~$23.5.
- 2026-12-23 16:25 pm: i-063ad19e74da6462c ended at its 3 h limit (13:20-16:20, ~$6.1). New box i-0a8a92acdd62c27b7 (Spot c7a.32xlarge, $2.08/h) up for batch 232 (5 ready + T0337, T0348) under the batching rule.
- 2026-12-23 17:16 pm: batch 232 green (3099/0); box i-0a8a92acdd62c27b7 down (16:25-17:16, ~$1.8). Day total ~$25.9.
- 2026-12-23 17:43 pm: box i-061208c15a30941da (Spot c7a.32xlarge) up for batch 233 (T0342, T0344 waiting; T0352 nearly done): setup ~20 min + JA16SJIS image ~35 min overlap the coding.
- 2026-12-23 19:34 pm: i-061208c15a30941da terminated ~19:33 by the T0350 agent (box.sh down; rule: PM only) while batch 233 had just started. 17:42-19:33, ~$3.8. Batch 233 stopped; no new box without user approval.

- 2026-12-23 19:35 batch 233 (merge agent): blocked, box terminated 19:33 before the test; merge-233 at a044e955a (T0344 ff 2a9c50ce5 + T0342 8eb4d5bd4, compatibility.md en/zh/ja one-line conflict resolved: T0342 line + T0344 line), worktree ../koopa-rs-merge-233 kept, not tested, main untouched.
- 2026-12-23 23:52 pm: user approved; new box i-08cb10bd2fa2f18ce (Spot c7a.32xlarge, $2.08/h, 1d) for T0352 tests and batch 233 (T0344 T0342 T0350). Oracle containers to set up.
- 2026-12-24 00:09 pm: i-08cb10bd2fa2f18ce terminated itself (InstanceInitiatedShutdown) before setup was used; 23:52-~00:05, ~$0.5. Cause being checked. New box needs user approval.
- 2026-12-24 00:10 pm: cause: idle cron counted only cargo/rustc/java/open ssh, not the JA16SJIS docker build. setup.sh now also counts oracle-db.sh, oracle-test.sh and docker build as busy (takes effect on the next box).
- 2026-12-24 03:52 pm: user approved again (03:50); stale id of i-08cb10bd2fa2f18ce archived; new box i-039ce285bac492085 (Spot c7a.32xlarge, $2.09/h, 1d) with the fixed idle check. For: Oracle setup, T0352, T0341, batch 233 (T0344 T0342 T0350). Ends itself by 06:52.
- 2026-12-24 04:03 box-setup: i-039ce285bac492085 setup done (/var/lib/tools ~04:00); main 84d7f25b8 synced to ~/src
- 2026-12-24 04:05 box-setup: cobaltite-oracle (AL32UTF8) up on 1521 04:05, login COBALTITE ok, NLS_CHARACTERSET=AL32UTF8; ~/oracle/instantclient present; JA16SJIS build on 1522 starting
- 2026-12-24 04:18 box-setup: cobaltite-oracle-ja16sjis up on 1522 (image built 04:05-~04:14, healthy ~04:18), login COBALTITE ok, NLS_CHARACTERSET=JA16SJIS; both containers kept; box left up for T0352/T0341/batch 233 (box-setup used 25)
- 2026-12-24 04:34 pm: PM keepalive SSH sessions stopped (user: an unused box must not be kept up); the 7-minute idle check stays in force.
- 2026-12-24 06:10 pm: note: T0357 oracle_sjis and merge-236 Oracle suites ran on the same databases at once (both passed, but table names can collide). From now on every Oracle run, also in task worktrees, goes through `flock /tmp/cobaltite-oracle.lock` (as tools/oracle-test.sh does); briefs say so.
- 2026-12-24 06:15 pm: box i-039ce285bac492085 stopped itself when idle (~06:13); cleaned up with box.sh down. Up 03:52-06:13, ~2.35 h, ~$4.9. Today total ~$5.4 (incl. 00:03 box ~$0.5).
- 2026-12-24 09:25 pm: box up i-02654fcefdec8f109 (user approved 09:24) for 10-task test + batch + T0354 live test.
- 2026-12-24 11:08 pm: box i-02654fcefdec8f109 reclaimed by AWS (Server.SpotInstanceShutdown at 11:05); state stopped, disk kept (persistent Spot, T0354). Restart needs user approval.
- 2026-12-24 11:15 pm: restart failed (InsufficientInstanceCapacity; Spot cannot change type). User approved retrying the same box every 5 min for 1 h.
- 2026-12-24 11:28 pm: user chose AMI + Spot in another AZ; create-image ami-04b006adf088a90b1 from i-02654fcefdec8f109 (stopped).
- 2026-12-24 12:35 pm: AMI ami-04b006adf088a90b1 ready 12:28; launched i-07551972fe8713faa m6a.32xlarge Spot (persistent, stop) in ap-northeast-1c from it, no user-data; tools, Oracle containers, worktrees present; 3-hour limit at 15:29. box.sh id now new instance; old i-02654fcefdec8f109 parked (id.parked-*), its persistent request still open (may start itself; idle check stops it). Note: /var/lib/tools is a file.
- 2026-12-24 13:55 pm: batch 238 pushed (e97aa4423); box stopped (box.sh down). Up 12:29-13:55 (~1.4 h, ~$2.1). Day total ~$10.7.
- 2026-12-24 23:02 pm: box i-07551972fe8713faa up (user approved 23:00) for T0383, T0343 (+ research measurements). Oracle ready.
- 2026-12-24 23:31 pm: box idle-stopped at 23:27 (idle check); restart needs approval.
- 2026-12-24 23:35 pm: user: restart box once T0389/T0390 code is ready (batch the tests).
- 2026-12-24 23:42 pm: box up (user: restart once T0389/T0390 ready) for T0343, T0387, T0389, T0390, batch 239.
- 2026-12-25 01:31 pm: box down (idle, T0387 tested; T0399/T0404 still coding). Round 23:41-01:31 ~1.8 h, ~$2.7.
- 2026-12-25 01:32 pm: MISTAKE: the 01:31 down cut T0404 full test run (it started between my rustc check and down). Lesson: before down, also ask running agents / check their last log lines, not only pgrep.
- 2026-12-25 01:42 pm: box up (user approved) for T0404 + T0399 tests, then batch 242.
- 2026-12-25 04:36 pm: user approved restart after the 04:41 auto-stop for batch 247 (T0411 T0416 T0421 T0427 T0428), about 1 h.
- 2026-12-25 04:41 pm: box restarted (same instance, new IP 54.250.164.252) for batch 247. Previous round 01:41-04:41 about $3.5.
- 2026-12-25 04:49 pm: batch 247 green (3317 unit, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, Oracle 84, MQ 21, 0 warnings), pushed a5d096140. Box down 04:49. Round 04:41-04:49 about $0.3; today about $6.5. Old merged dirs deleted, disk 46%.
- 2026-12-25 06:19 pm: box up (user approved) for T0433 T0425 T0429 T0372 T0430 T0391 T0426 T0420 tests, then batch 248.
- 2026-12-25 06:42 pm: T0420 used box 06:3x-06:41 (session, no line of its own).
- 2026-12-25 06:40 merge-248 (batch 248: T0425 T0430 T0433 T0435 T0432) used about 20 (green: conflicts only docs/{,zh/,ja/}evidence/README.md, both sections kept; check 0 warnings incl. oracle and mq, 255 result lines 3319/0, golden full 3/3, NIST Java 384/387/386, compiled 392/403/403, Oracle 84 (50+13+15+6) merge slot, MQ 21, overview test passed in unit run; main f863807b4 pushed; merge-248 and t0425/t0430/t0433 dirs deleted, disk 38G free; box left up for PM)
- 2026-12-25 08:41 pm: box down 08:38 (round 06:18-08:38, about 3.5 USD; today about 9.7 USD). Batch 251 green, pushed 95fe27ee2 after C: disk full repair.
- 2026-12-25 09:38 pm: box up (user approved 09:36) for batch 252 + T0476 + code-first tasks.
- 2026-12-25 10:46 pm: box down; round 09:38-10:46 (~1.2 h, ~1.7 USD): batches 253 and 254. Today ~11.2 USD.
- 2026-12-25 11:10 pm: box up (user 11:00: when all four written) for T0471 T0477 T0479 T0480 tests, then batch 255.
- 2026-12-25 11:33 T0471 procobol-engineer used ~23 min (check 0 warnings incl. cli --features oracle; interp sql 158/158, java sql 186/186, rules manual_pages 3/3; oracle-test task slot: description 51, oracle 18/18, oracle_sjis 8/8 after fix; target/tmp removed; box left up for the PM)
- 2026-12-25 13:08 T0484 grammar-engineer used ~20 min (check 0 warnings; parser basis 12/12 + dialects 157/157, rules lib/unspecified/manual_pages, java unspecified, backend basis, diagrams with WRITE_OVERVIEW (unchanged), golden full 510+459 0 differ, semantics+interp green, NIST sample 5/5; 948d34d19; target/tmp and release removed; box left up for others)
- 2026-12-25 13:21 T0484 grammar-engineer used ~4 min (review fixes 58f49c003: check 0 warnings, parser basis 13/13 + lib basis 3/3 + dialects 157/157, rules manual_pages 3 + unspecified 20; target/tmp removed; box left up)
- 2026-12-25 14:10 pm: round 11:09-14:06 (3h cap), est ~4 USD; batches 259+260 merged. TODO next start: rm -rf ~/standard-85/w/merge-20261225i, t0455-plsql-char-bytes, t0501-raw-fetch-varraw, t0500-ansi-dynamic-length-order.
- 2026-12-25 14:46 pm: user approved a box round (1.5-2 h); start 14:47.
- 2026-12-25 15:24 T0520 procobol-engineer used ~30 min (guard test old/new, check cli --features oracle 0 warnings, race loop 160 runs on the task slot, oracle-test.sh: description 66, mq 13, cli oracle 20/20; target/tmp removed; box left up for others)
- 2026-12-25 17:18 T0536/T0505 grammar-engineer used ~20 min (afe469a4f and d78273309: check 0 warnings, parser dialects/diagrams/issues, rules manual_pages, semantics+interp 64 binaries, NIST samples 5/5, golden full 3/3; target/tmp removed; box left up)
- 2026-12-25 17:18 pm: batch 267 deferred to next round (needs ~45 min window).
- 2026-12-25 17:32 T0505 grammar-engineer used ~10 min (review fix b744c8766: check 0 warnings, semantics+interp 64, dialects 165, issues 70, manual_pages 3, NIST 5/5, golden full 3/3; target/tmp removed; box left up)
- 2026-12-25 17:42 pm: box went down 17:41; t0533-bind-sizing target/tmp not cleaned (do at next up).
- 2026-12-25 17:45 pm: round 14:47-17:44 ended (auto-stop at the 3 h cap); about 3.4 USD. Batch 266 merged.
- 2026-12-25 18:05 pm: box up (user: start when enough is batched). Batch 267 (8 groups) + tests of T0530 T0532 T0533/5/4 T0550.
- 2026-12-25 18:56 pm: batch 268 merge test started (T0530 T0550 T0011 T0015), merge slot.
- 2026-12-25 19:42 pm: batch 269 merged (88b4df16d). Batch 270 merge test started (T0552 T0540 T0546 T0555 T0557).
- 2026-12-25 20:48 pm: box stop+start to reset the 3 h cap (nothing running, In use empty); batch 271 next (standing approval).
- 2026-12-25 21:15 pm: batch 271 red (T0548, T0551); batch 271b started without them, plus T0461 and T0559.
- 2026-12-25 23:13 pm: box down (In use empty, no cargo). Round 20:51-23:13, about 3.6 USD; batch 272 merged (ea4d11447). Today about 16.2 USD.
- 2026-12-25 23:19 pm: box up (standing approval) for batch 273 (T0512 T0566 T0568 T0461 T0567) and T0551 tests.
- 2026-12-26 00:40 pm: batch 275 green (main 38dfd64b1; T0581 T0582 T0576). TODO pm: full-merge4.sh does not yet call listeners_before/after of oracle-test.sh; ask the next merge-tester to add it.
- 2026-12-26 00:47 pm: batch 276 started (T0551 108c0a712, T0588 09cfa48eb, T0594 2acf328fa incl. T0592).
- 2026-12-26 00:51 pm: box had idle-stopped at about 00:47 (no cargo for 8 min); restarted 00:51 (standing approval) for batch 276 (+T0597) and T0580/T0589/T0564 tests. Cap about 03:51.
- 2026-12-26 01:15 T0589 runtime-engineer used ~20 min (check workspace --tests 0 warnings; cli opentp1 9/9, java descriptions 4/4, rules manual_pages 3/3, description green; target/tmp removed; box left up: others in use)
- 2026-12-26 01:19 T0589 runtime-engineer used ~5 min more (cli opentp1 9/9 after two added refusal cases; target/tmp removed; box left up: others in use)
- 2026-12-26 01:41 pm: box found stopped (idle check, sessions ended about 01:33); stale In use lines of T0603, T0605, T0564 removed.
- 2026-12-26 01:43 pm: box up 01:43 (user approved this round) for tests of T0564 T0605 T0589 T0603, then batch 277 with T0580 (and T0602 if review passes). Cap about 04:43.
- 2026-12-26 01:54 T0589 runtime-engineer used ~5 min (check 0 warnings, related tests green; target/tmp removed; box left up: others in use)
- 2026-12-26 02:06 T0589 runtime-engineer used ~8 min (re-review fix; check 0 warnings, related tests green; target/tmp removed; box left up)
- 2026-12-26 02:19 pm: batch 277 merge started: T0580 79211537a, T0602 e67628377, T0589 22668ec80, T0618 1fa8c7f6b, T0603 81994242a; T0605 84f6bae86 and T0564 may join before the test run.
- 2026-12-26 02:23 pm: batch 277 final list: + T0564 5dc05ce37; T0605 to batch 278.
- 2026-12-26 02:40 pm: batch 277 closed; EC2 dirs of its tasks removed; box stays up for T0605 (batch 278).

- 2026-12-26 03:06 pm: batch 278 merge started: T0605 e6e325617, T0577 b76b67f6b; T0621 joins if ready by 03:20.
- 2026-12-26 03:19 runtime-engineer T0596: done with the box (used 02:48 to 03:18); target/tmp removed, w/t0596-mf-rm-binary kept for the review.
- 2026-12-26 03:24 pm: batch 278 closed; box still used by T0622, T0623+T0571, T0619; down when they are done, about 03:40.
- 2026-12-26 03:27 pm: box down 03:27 (user: too little load to pay for). Round 01:43-03:27, 1.75 h, about 3.6-5 USD (estimate at 1.9-2.6 USD/h + 10% tax). T0622 T0623 T0596 finish their edits without the box; tests in the next round.
- 2026-12-26 04:17 pm: box up 04:17 (user approved this round, estimate 2-2.5 h, 4-7 USD) for the tests of batch 279: T0621 T0619 T0607 T0596 T0622 T0631 T0623 T0571 T0545 T0624 T0575 T0561 T0606 T0620 T0636 T0604 T0638. Cap about 07:17.
- 2026-12-26 04:27 pm: /dev/shm of user ubuntu is wiped by logind (RemoveIPC) when the last SSH session ends; linger enabled at 2026-12-26 04:27 so that build folders there survive.
- 2026-12-26 04:27 pm: merge of batch 279 prepared by the merge-tester (local conflict work first).
- 2026-12-26 04:31 runtime-engineer T0596: done with the box (04:19 to 04:31); target/tmp removed.
- 2026-12-26 04:58 pm: list of batch 279 complete (17 tasks), full merge test started by the merge-tester; no other run on the box.
- 2026-12-26 05:13 pm: first full run of batch 279: 3843 passed, 1 failed (lsp words list of T0619, one line); fixed on batch279, second full run started.
- 2026-12-26 05:30 pm: batch 279 pushed (d6a30128a). Box down 05:29 after 1.2 h, about 2.5-3.5 USD. EC2 dirs of the merged tasks removed, disk 56 % used.
- 2026-12-26 09:31 pm: box up 09:31 (user approved this round, estimate 1.2-2 h, 2.5-6 USD) for the tests of batch 280 (15 tasks, 4 worktrees). Cap about 12:31. Note: pm log lines of today between 08:45 and 09:54 were written with estimated times, up to about 25 min ahead of the clock.
- 2026-12-26 09:44 pm: T0637+T0601 committed 0c9587cdf, green; merge of batch 280 prepared by the merge-tester (local work first).
- 2026-12-26 09:57 grammar-engineer T0633 T0635 T0646: done with the box (09:32 to 09:57); 4995404c0, all green; target/tmp and /dev/shm/t0633 removed; box left up for the others.
- 2026-12-26 09:57 pm: T0633+T0635+T0646 committed 4995404c0, green; two late fixes (SQL.kg WITH in parentheses, INTERVAL) in re-review while the merge goes on.
- 2026-12-26 10:00 merge-tester: batch280 at e3b537a86 (t0637 + t0633) checked in merge-warm: 0 warnings, 20 s; waiting for t0632 and t0640.
- 2026-12-26 10:02 runtime-engineer T0640+T0641: done with the box (09:32 to 10:02); /dev/shm/t0640 and target/tmp removed; box left up.
- 2026-12-26 10:02 pm: T0640+T0641 committed 6b4ba0156, green; to the merge.
- 2026-12-26 10:10 procobol-engineer T0632 T0634 T0643 T0644 T0645 T0647 T0648 T0649: done with the box (09:32 to 10:10); a44ec663d 0eb39a925, all green; target/tmp removed; box left up.
- 2026-12-26 10:11 pm: the 8 Pro*COBOL tasks committed (a44ec663d, 0eb39a925), green, Oracle 150/150; list of batch 280 complete (15 tasks); full merge test follows, re-review of the late fixes in parallel, push only after both.
- 2026-12-26 10:30 merge agent batch 280: GREEN on the 1st full run, main df52d6b2f pushed (T0637+T0601 0c9587cdf, T0633+T0635+T0646 4995404c0, T0640+T0641 6b4ba0156, T0632+T0634+T0643+T0644+T0645+T0647+T0648+T0649 a44ec663d 0eb39a925). Conflicts: cases.rs, unspecified_sql.rs, sql.toml, inventory, Unspecified.java (equal to the generated one), unspecified-behaviour en/zh/ja, SHA256SUMS. Registry 383 (USQ 76, UFI 10), inventory 637 rows, 311 line numbers corrected, 121 with no certain match left. fm4 900 s: checks 0 warnings x3, 270 binaries 3978/0, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 89+13+0+45+8=155 merge slot (0 refusals), mq 13+8=21; overview no difference. merge-warm kept; box left up for the PM.
- 2026-12-26 10:33 pm: batch 280 pushed (df52d6b2f). Box down 10:32 after 1.0 h, about 2-3 USD. EC2 dirs of the merged tasks removed, disk 56 % used.
- 2026-12-26 14:32 pm: box up 14:32 (user approved this round, estimate 1.2-2.5 h, 2.5-7 USD) for the tests of batch 281 (16 tasks, 5 worktrees). Cap 17:32.
- 2026-12-26 15:00 runtime-engineer T0595 T0661: done with the box (14:33 to 15:00); 6cc78a7ec 89665d51c, all green; target/tmp removed; box left up.
- 2026-12-26 14:47 runtime-engineer T0611 T0609 T0628: done with the box (14:33 to 14:47); 0496d56f1, all green; target/tmp removed; box left up.
- 2026-12-26 14:47 pm: T0609+T0611+T0628 committed 0496d56f1, green; merge of batch 281 prepared by the merge-tester (local work first).
- 2026-12-26 14:58 pm: T0616+T0513 committed d8aa00e6c, green; PostgreSQL call changes in re-review.
- 2026-12-26 14:59 java-engineer T0650 T0655 T0660: done with the box (14:33 to 14:59); 760489900, all green, 0 warnings; target/tmp removed; box left up for the others.
- 2026-12-26 14:59 pm: T0650+T0655+T0660 committed 760489900, green; two late changes in re-review.
- 2026-12-26 15:01 pm: T0595+T0661 committed 89665d51c, green; two late changes in re-review.
- 2026-12-26 16:12 pm: the 6 Pro*COBOL tasks committed e91c17a99, green (Oracle at both character sets); list of batch 281 complete (16 tasks); full test follows, re-review in parallel, push only after both.
- 2026-12-26 16:37 pm: full test of batch 281 green without the last fix (4140 tests, Oracle 173, MQ 21, ODBC 88; 1170 s); waits for the T0656 fix.
- 2026-12-26 16:41 pm: e28405ca3 (T0656 fix) to the merge; second full test follows.
- 2026-12-26 17:03 pm: 887102646 (last T0656 fix) to the merge; reduced run (java, NIST Java, Oracle) since about 17:02; go given to push when green, else 1cc7e01fa (full test green twice).
- 2026-12-26 17:18 merge-tester batch 281: GREEN, main 100506891 (16 tasks: T0609+T0611+T0628 0496d56f1, T0616+T0513 d8aa00e6c dce3e6631 8d444b2e6, T0650+T0655+T0660 760489900, T0595+T0661 89665d51c, T0526+T0569+T0626+T0653+T0656+T0662 e91c17a99 e28405ca3 887102646). Conflicts: java calls.rs (take_back with returning_storage, else take_returned; new test returned_in_the_same_storage_hrlhlhdpf602), option-effects zh/ja, inventory, counts of unspecified-behaviour. Registry 401 (UCA 8, UDI 48, USQ 80, UTP 21), inventory 655 rows, 118 line numbers corrected, about 115 with no certain match left. fm4 on 1cc7e01fa 1097 s: checks 0 warnings x3, 274 binaries 4140/0, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 99+13+0+53+8=173 merge slot (0 refusals), mq 13+8=21; ODBC 28+60 (on e91c17a99). Reduced run on the final tree 942 s: check 0 warnings, java 27 binaries 745/0, NIST Java and oracle 173 the same. Overview no difference. merge-warm kept, w/batch281 removed; box left up for the PM.
- 2026-12-26 17:20 pm: batch 281 pushed (100506891). Box down 17:19 after 2.8 h, about 5.5-8 USD. EC2 dirs of the merged tasks removed, disk 60 % used.
- 2026-12-26 18:36 pm: box up 18:36 (user approved this round, estimate 2.5-3 h, 5-9 USD) for the tests of batch 282 (9 tasks, 6 worktrees). Cap 21:36. Note: pm entries of today between 18:36 and 19:00 in the ledger were written with estimated times, up to 25 min ahead of the clock.
- 2026-12-26 19:51 pm: ec2.sh uploaded a plain HEAD at 19:20 when git add failed (drive C full). It now stops with a message; the runs of the other tasks of this round are to be checked for their new tests by name.
- 2026-12-26 20:03 runtime-engineer T0744 T0668: done with the box (19:31 to 20:03); 3a48bace3, related tests green; target/tmp removed; box left up.
- 2026-12-26 20:10 pm: CPU use of this round (CloudWatch, 5-minute averages): 18:35 to 19:35 about 21 %, 19:15 to 19:35 about 10 % (returns fixed, one run lost to the wrong upload of ec2.sh, next batch not written yet), from 19:35 about 60 %. Rules for it added to the skill ec2-round.
- 2026-12-26 20:19 pm: T0752 measures its assumptions about Oracle on the box (user: settle the risk first); box down after the push of batch 282 and these measurements, at the latest 21:36.
- 2026-12-26 20:21 procobol-engineer T0752: probe of its assumptions at the Oracle slot task (JDBC program, then run and the related Oracle tests); folder t0686-given-tables.
- 2026-12-26 20:25 procobol-engineer T0752: probe done; ~/p0752 and the folder t0686-given-tables stay for the rework; no process running.
- 2026-12-26 20:26 pm: T0752 measurements done; the box waits only for batch 282 again.
- 2026-12-26 20:27 procobol-engineer T0752: done with the box; ~/p0752 and the folder t0686-given-tables removed.
- 2026-12-26 20:35 merge-tester batch 282: GREEN on the 2nd full run, main bb79e92c7 pushed (T0689 f6184b768 9ca07e7c5, T0677+T0678+T0679 27fbc5d67, T0676 529e74716, T0685 ded91e266 4a49ea722, T0663+T0684 aa6c85f30, T0686 0a4b9362e). No conflicts. Registry 411 (UCA 17, USQ 81), inventory 665 rows. 1st run: only docs_contents failed, as COBALTITE_WRITE_OVERVIEW=1 rewrites syntax-diagrams.md while all test binaries run (overview no difference); 2nd run without it. fm4 1032 s (1st 1229 s): checks 0 warnings x3, 280 binaries 4264/0, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 103+14+0+54+8=179 merge slot (0 refusals), mq 14+8=22, ODBC 30+64=94. Worktree, branch, w/batch282 removed; merge-warm kept; box left up for the PM.
- 2026-12-26 20:39 pm: batch 282 pushed 20:35 (bb79e92c7). Box down 20:37 after 2.0 h, about 4-6 USD. Folders of the merged tasks removed, disk 73 % used.
- 2026-12-27 02:51 Spot reclaimed the box (no capacity) after 2.1 h, about 3.2 USD, CPU 56 %. Batch 283 pushed as d97682a06; 44211597d waits for its full test. To remove at the next start: the links ~/standard-85/w/* except merge-warm and gui.
- 2026-12-27 00:45 pm: box up 00:45 (user approved: at most 3 h, 4-9 USD) for batch 283, 7 lines and the merge at once. Cap 03:45.
- 2026-12-27 00:46 runtime-engineer T0755 T0639 T0762: in use, folder t0721-printer-unix.
- 2026-12-27 01:16 runtime-engineer T0755 T0639 T0762: done with the box (00:45 to 01:16); a312588a9 cbabbc7de, related tests and golden full green; target/tmp and target/release removed; box left up.
- 2026-12-27 01:25 runtime-engineer T0703 T0760 T0761: done with the box (00:47 to 01:24); 5d46b222a 5c9107a1c, related tests green; target/tmp, target191 and target-win removed; box left up.
- 2026-12-27 01:35 runtime-engineer T0768: done with the box (01:26 to 01:35); 881b7fba0, related tests green; target/tmp and target-win removed; box left up.
- 2026-12-27 02:36 runtime-engineer T0667 T0666 T0764: done with the box (00:45 to 02:36); 043b96487; target/tmp removed; box left up.
- 2026-12-27 02:44 procobol-engineer T0752 T0757 T0765 T0766 T0767 T0769 T0776: done with the box (00:46 to 02:43); 51d8efcdb, related tests, golden full and Oracle at both sets green; target/tmp, target/release and p0767 removed; box left up.
- 2026-12-27 02:52 merge-tester T0777: Spot reclaimed the box at 02:51 (no capacity), 4 min into the final full test of 44211597d; no result. d97682a06 is fully tested (tag batch283-green).
- 2026-12-27 09:30 pm: box up 09:30 (user approved: at most 3 h, 3-6 USD) for batch 284 (22 tasks) and the new tasks in spare time. Cap 12:30. Logs in ~/logs.
- 2026-12-27 10:06 T0788 runtime-engineer used ~35 min (check 0 warnings, related tests green, be9bd0dba; target/tmp removed; box left up)
- 2026-12-27 10:21 runtime-engineer T0793 T0673 T0803 T0814: done with the box (09:32 to 10:21); 5f4c437ad 3dc581cfc f47e259ea, c1a461412; targets removed; box left up.
- 2026-12-27 10:27 grammar-engineer T0800 T0488 T0806 T0811 T0489: done with the box (09:32 to 10:27); 14488511d 1f3813486 cf12cc3a6 cc315d44c 60f7b9816, related tests and golden full green; t0487-steps, target/tmp and target/release removed; box left up.
- 2026-12-27 11:08 grammar-engineer T0490: done with the box (10:38 to 11:07); 6aac6f36c 55e0d872c, related tests and golden full green; target/tmp and target/release removed; box left up.
- 2026-12-27 11:36 grammar-engineer T0490 (return): done with the box (11:09 to 11:36); 3ba52b6b3, related tests green; T0821 interrupted; box left up.
- 2026-12-27 11:38 procobol-engineer T0812 T0818: done with the box (10:50 to 11:36); 9ea9b2154 53c050ca5, related tests, golden full and two Oracle tests green; target/tmp and target/release removed; box left up.
- 2026-12-27 13:02 pm: the box stopped itself between 12:01 and 13:00 (idle, all agents cut off by the usage limit at about 12:01); found stopped at 13:00. Approval of 09:29 used up. Full test of d093b7ca9 green but one test, 91fe02e7a corrects it. To remove at the next start: the links ~/standard-85/w/* except merge-warm and gui.  Round: 09:30 to about 12:12, 2.7 h, about 4 USD, CPU 63 %.
- 2026-12-27 13:14 pm: the user approved one start (at most 3 h, 3-6 USD) for batch 287, 17 tasks. The box starts when T0828, T0829/T0830, T0783 and T0823-T0825/T0819 are written.
- 2026-12-27 13:19 pm: box up 13:19 (approved 13:14: at most 3 h, 3-6 USD) for batch 287. Cap 16:19.
- 2026-12-27 13:34 T0821 grammar-engineer used from 13:19 (five runs green; target/tmp and target/release removed; box left up)
- 2026-12-27 13:48 procobol-engineer T0812 T0818 T0820 T0826: done with the box (13:20 to 13:48); 7bd8efb6d, related tests, golden full and the Oracle tests at both sets green; target/tmp and target/release removed; box left up.
- 2026-12-27 14:08 runtime-engineer T0822 T0827 T0828: done with the box (13:19 to 14:08); f69f57e76 e1dfc5323 584a6344f cf6d1123d, related tests green; target/tmp and target/release removed; box left up.
- 2026-12-27 14:35 procobol-engineer T0783 T0819 T0823 T0824 T0825: done with the box (13:20 to 14:35); 495eb5a46, 0104b7374; target/tmp removed; the Oracle containers of the task slot left up.
- 2026-12-27 14:47 procobol-engineer T0840: done with the box (SQL scripts only, 14:46); output in patches/T0840-probe-1-*.txt.
- 2026-12-27 14:56 merge-tester T0832: done with the box (13:20 to 14:56); batch 287 pushed (2e8aa757f), two full tests (1844 s, 1354 s); my folders removed, merge-warm kept; box left up.
- 2026-12-27 14:59 runtime-engineer T0839: done with the box (14:15 to 14:59); related tests green, output compared and speed measured; not committed (second review); target/tmp and /dev/shm/t0839 removed; box left up.
- 2026-12-27 15:01 pm: box down. Round of batch 287: 13:19 to 15:01, 1.7 h, about 2.6 USD, CPU 55 %. The approval of 13:14 is used up. Links in ~/standard-85/w removed, merge-warm kept.
- 2026-12-27 16:11 pm: box up 16:11 (approved 16:10: at most 3 h, 3-5 USD) for batch 288, 22 tasks. Cap 19:11.
- 2026-12-27 17:04 runtime-engineer T0835 T0834 T0836 T0837 T0843 T0674: done with the box (16:11 to 17:04); 6a3ff9018 684034918 81512296d 13cdbc26f, related tests green; target/tmp, target-win and my stages removed; box left up.
- 2026-12-27 16:23 procobol-engineer T0833: done with the box (16:11 to 16:23); d3b0a15e2, related tests and golden full green; target/tmp and target/release removed; box left up.
- 2026-12-27 16:22 runtime-engineer T0839: done with the box (16:11 to 16:22); 47da77bfb, related tests green, output compared with main; target/tmp and /dev/shm/t0839 removed; box left up.
- 2026-12-27 16:11 T0824 T0841 T0846 T0840 procobol-engineer used ~60 min (47489b2c6, b6b7f1cdd, c6e28c474: check 0 warnings, Oracle suite both sets, ODBC green); target/tmp deleted, box left up
- 2026-12-27 17:37 merge-tester T0848: done with the box (16:12 to 17:37); batch 288 pushed (279f4e789, 22 tasks), one full test (Oracle lane last, 1227 s) and java sql once more; batch288 removed, merge-warm kept; box left up.
- 2026-12-27 17:38 pm: box down. Round of batch 288: 16:10 to 17:38, 1.5 h, about 2.3 USD, CPU 39 %. The approval of 16:10 is used up. The security group admits 60.120.196.153/32 (new address of the workstation, added 17:32) and still 60.87.146.228/32. Links in ~/standard-85/w removed; merge-warm kept; / 85 % full: clean at the next start.
- 2026-12-27 20:00 pm: box up 19:59 (approved 19:58: at most 3 h, 3-5 USD) for batch 289, 10 tasks. Cap 22:59.
- 2026-12-27 20:57 procobol-engineer T0851 T0852 T0842: done with the box (20:00 to 20:57); 1c8ff1bdf f266ee833 e31e013c5, related tests and Oracle suite green; target/tmp and target/release removed, /dev/shm/w/t0851-to-date left; box left up.
- 2026-12-27 21:05 procobol-engineer T0842: done with the box (21:01 to 21:05); 935e75899; target/tmp removed; box left up.
- 2026-12-27 21:45 pm: box stopped by itself (idle) about 21:36. Round of batch 289: 19:59 to 21:36, 1.6 h, about 2.5 USD, CPU 40 %. The approval of 19:58 is used up. For the next start: remove ~/win-batch289, ~/win-batch289.json and the link ~/standard-85/w/batch289; merge-warm stays; / is 86 % full.
- 2026-12-28 02:39 pm: old SSH rule 60.87.146.228/32 removed from cobaltite-build at the user's word; only 60.120.196.153/32 remains (port 22).
- 2026-12-28 05:34 pm: box up 05:34 (approved 05:33 "准备好了就启动ec2": at most 3 h, 3-5 USD) for batch 290, 9 tasks. Cap 08:34. / is ext4 (no reflink), /dev/shm tmpfs; disk 14 GB free (86 %); old links removed, worktree links made in /dev/shm/w. Style this round: authors compile on the box before and beside the review.
