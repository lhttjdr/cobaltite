# Who builds where (PM)

At most 3 building tasks on a machine. A task gets its place from the PM; the next one moves up when a place is free. Finished code before new code. Kept by the PM at every report; times are those of the devbox.

## Now (03:14)

| Machine | Tasks | Next there |
| --- | --- | --- |
| i-066288a22ad88002b (until 04:03) | T0911, T0859, T0906 (return), T0878, T0915 (since 03:15) | T0907, T0794 on A |
| i-0a94cfdbb3aaaaa7b (until 05:50) | T0931 measures | B |
| i-0df59ad9d056aa3b5 (C, until 06:05) | T0882, T0885, T0710, T0888 with T0923, T0938 with T0932, T0889 (short) | T0883, T0708, T0709, T0886 |
| i-0cd464944c086fd77 (A, until 06:05) | T0920, T0875, T0884 with T0868; T0897 (short), then T0864 | T0854/T0865, T0926, T0927 |

The watcher `~/.cobaltite/pool-watch.sh` runs as a Monitor of the PM (30 minutes, then again).

## Then

i-0a94cfdbb3aaaaa7b after the measuring: T0889 (short), T0926, T0927, T0909, T0887.

T0698 (second commit) and T0877: as soon as a place is free. T0889 is short: before the others of B's "Next".

No new task starts until the list "Next" is empty.

## Batches (plan of 2026-12-29 02:55)

Hours: estimate of the whole, and what is left by the progress of the tasks (agent time; reviews returned and defects which the audits find come on top).

| Batch | Contents | Whole | Left |
| --- | --- | --- | --- |
| 291 | Pushed 2026-12-29 03:13, 34af1c436 | 13 | 0 |
| 292 | Pushed 2026-12-29 05:57, 3f53c385f | 77 | 0 |
| 294 | T0913, T0987, T0986, T0984, T0983, T0982, T0981, T0979, T0980, T0974, T0975, T0976, T0957, T0958, T0960, T0961, T0962, T0963, T0964, T0965, T0988, T0989, T0990, T0991, T0992, T0993, T0994, T0996, T0997, T0998, T0999, T1000, T1001, T1002, T1003, T1004, T1006, T1007, T1009, T1010, T1011, T1012, T1013, T1014, T1015, T1016, T1017, T1018, T1019, T1020, T1021, T1022, T1023, T1024, T1025, T1026, T1027, T1028, T1029, T1030, T1031, T1032, T1033, T1034, T1035, T1036, T1037, T1038, T1039, T1040, T1041, T1042, T1043, T1044, T1045, T1046, T1047, T1048, T1049, T1050, T1051, T1052, T1053, T1054, T1055, T1056, T1057, T1058, T1059, T1060, T1061, T1062, T1063, T1064, T1065, T1066, T1067, T1068, T1069, T1072, T0966, T0970, T0971, T0972, T0955, T0916, T0880, T0881, T0924, T0919, T0921, T0922, T0928, T0929, T0876, T0886, T0910, T0941, T0942, T0947; audits T0892, T0893, T0895, T0898, T0900 to T0904, T0917, T0918 | 199 | 199 |
| 295 | What the audits find, first; T0504, T1128, T1122, T1121, T1120, T1119, T1118, T1117, T1116, T1115, T1114, T1113, T1112, T1111, T1110, T0587, T0627, T0651, T0665, T0669, T0683, T0739, T0758, T0789, T0816, T1104, T1108, T1109, T1107, T1106, T1105, T0849, T1070, T1071, T1073, T1074, T1075, T1076, T1077; T0598, T0614, T0694 | 23 + ? | 23 + ?  T1078 T1080 T1081 T1082 T1084 T1085 T1086 T1087 T1088 T1089 T1090 T1091 T1092 T1093 T1094 T1095 T1096 T1097 T1098, T1099 |
| alone, after a push | T0691; T0717, T0718, T0874 | 12 | 12 |
| 296 | Micro Focus in Java and compiled, graph: T0925, T1130, T1129, T1124, T1123, T0654, T0664, T0680, T0714, T0747, T0790, T0804, T0642, T0625, T0502, T0726, T0727, T0729, T0748, T0563, T0671, T0740, T0778, T0742, T0750, T0751, T0791 | 30 | 30 |
| 297 | Unspecified points: T0366, T1157, T1153, T1148, T1138, T1136, T1133, T1132, T1131, T1127, T1126, T1125, T0367, T0369, T0370, T0375, T0376, T0377, T0379, T0444, T0492, T0493, T0494, T0537, T0560, T0591, T0699, T0700 | 36 | 36 |
| 298 | Java and systems: T0371, T1170, T1169, T1168, T1167, T1166, T1165, T1164, T1163, T1162, T1161, T1160, T1159, T1158, T1156, T1155, T1154, T1152, T1151, T1150, T1149, T1147, T1146, T1145, T1144, T1143, T1142, T1141, T1140, T1139, T1137, T1135, T1134, T0514, T0573, T0612, T0728, T0738, T0296, T0572, T0590, T0593, T0117, T0617, T0062, T0064, T0067, T0943, T0995, T1008 | 46 | 46 |
| 299 | Other dialects, release, CI: T0018, T1174, T1173, T1172, T1171, T0031, T0051, T0565, T0600, T0630, T0702, T0733, T0734, T0771, T0772, T0787, T0809, T0815, T0857, T0860, T0583, T0935, T1005 | 19 + 3 without estimate | 19 + ? |
| 300 to 302 | All of low priority, 63 tasks | 95 + 28 without estimate | 95 + ? |

A batch does not wait for one late task: it moves to the next.

## First when a machine is back (written, not tested)

| Order | Task | Agent | Needs |
| --- | --- | --- | --- |
| 1 | batch293 is complete at 6392beb6e, docs check done: golden full, docs_contents, manual_pages, json, check_for, then the full test and the push; then T0960 (20 min) | merge-tester a0189c6a992de3b58; T0960: a4fa61e1dd340653e | up to 3 machines, about 22 min |
| 1b | koopa-rs-join-sql-294 (patches join-sql/01-07: T0933, T0934, T0909, T0939, T1028, T0911, T1016), then join-sql2-294 (08-10: T1024, T1036, T1040), then T0912, T0907 | a47fa1f6f4d8f93d9, aeb6b6bad1430491a | the kept machine with Oracle; join-sql/commands.txt |
| 1c | koopa-rs-join-files-294 (join-files/01-07: T0794, T0695, T1015, T1044, T0708/9, T0957, T0958) | a6e28e92842e92fe5 | join-files/commands.txt |
| 1d | koopa-rs-join-calls-294 (join-calls/01-07, 08 T1030 later) | a2070999b06986733 | join-calls/tests.txt |
| 1a | T1010, T0981, T1019, T1026, T1032, T1038, then T0914 (t0914.patch), T0999 (being put on batch293 as one tree, koopa-rs-join-graph-294; patches/batch294: t1019/t1010-staged, t1019/t0981, t1019/t1019, t1019/t1026, t1032/t1032, t1032/review-fixes, t1032/review-2, t1038/t1038, in this order on ccad0fab3; each new test once against the old code); T1019 corrects a silent wrong result of WITH DATA in run and compile | aee1f359a2476d442 | commands in the task files; before row 13 (T0959), whose rows from DFL-401 move up; both edit uses.rs |
| 2 | T0907 PL/SQL with connect | ab7f3299d1a48192a | Oracle; five red tests alone first |
| 3 | T0903, T0975, T0976 formatter and lint | a116c33b83e7541e0 | lint, format, precheck |
| 4 | T0974 names with # in JSON, then T0965 | a7be1d6f5ce35482e | markup, compile; T0965 golden full |
| 5 | T0983, then T0963 | ab8e2c0d6076819d7 | T0963 golden full |
| 6 | T0968 directives refused | a41397d589ed4ec25 | golden full |
| 7 | T0896 (table, own checkout; ~/.cobaltite/patches/batch294/t0896-review2.patch), then T0967 | a5d142a75b40892d7 | directive_cases, design_cases, precheck; then interp, java, llvm, compile, call_cases |
| 8 | T0957, T0958 READY TRACE, RECORD SEQUENTIAL | a05fd136b4c0a43de | 30 min: one compile test, two commits, precheck, S3 copy of the new pages |
| 9 | T0916 edited items | a33100ee61c3acb74 | build, table written, semantics, rules, runtime, ir, interp, java, llvm, native, cli; about 25 min |
| 10 | T0885, then T0886 (code to write) | a40a19afe035e10eb | check, call_cases, check_for, java, ir, interp, cli compile and graph, precheck |
| 11 | T0996 reader panics | a116c33b83e7541e0 | core, cobol, parser, cli line_endings, golden full, semantics, interp |
| 12 | T0965 literals | a7be1d6f5ce35482e | after T0974; golden full |
| 13 | T0959, T0977, T0978 graph | afcc75c61f63a67ac | semantics, graph, lint, graph_cases, flow_trace |
| 14 | T0708, T0709 INDD, OUTDD | a05fd136b4c0a43de | with row 8: one rule by release, then precheck |
| 15 | T0914 argument way into a program | afcc75c61f63a67ac | after T0959: semantics, lint |
| 16 | T0999 warnings in the graph | a116c33b83e7541e0 | after T0996: cli graph_warnings, graph |
| 17 | T0921 USE procedures, SORT files | a2669d37411dab32b | generate Unspecified.java and hashes, file_cases, interp, java, compile, precheck |
| 18 | T0794 relative key | a6e28e92842e92fe5 | 30 min, list in the task file |
| 19 | T0984 VALUE OF FILE-ID | a44a00c6955ab606b | related tests, golden full, precheck a632f396f |
| 21 | T0884, T0936, T1025 (patches t0884-review1, t0936-on-t0884, t1025-on-t0936, t1025-review1-on-t1025; also native, semantics, cli json, unit_test, check_for; 6b97c66f2 must not be merged without them) | a2070999b06986733 | check, ir, interp, llvm, java, rules, parser dialects, cli compile, call_cases, flow_trace, precheck |
| 22 | T0883, then T1011 (patches/batch294/t0883-on-batch293.patch on ec3a4f9c3, then t1011-on-t0883-on-batch293.patch; after the push of 293) | a8859a99a48c79b8e | call_cases, all of cobaltite-java, design_cases, manual_pages, three_ways in full, precheck |
| 24 | T0979, T0893 with T1014 | a44a00c6955ab606b | generate hashes.tsv and Unspecified.java first; rules, interp, java whole, file_cases, table_cases, precheck against bbe682b59; before row 19 (T0984), which is rebased on it |
| 25 | T0933, T0954 (patch t0933/review2.patch; 8e8f41761 alone is red, do not batch it) | a47fa1f6f4d8f93d9 | Oracle: procobol_statements, interp SQL, java, rules, whole suite oracle, description with oracle, oracle-pdb-test.sh task and merge, samples with the guide, precheck |
| 26 | T0909 (patches/batch294/t0909/t0909-review3.patch on 99ca27a8b), then T0939 (t0939.patch there, on 99ca27a8b) and T1028 (t1028.patch there, on t0909-review3) | aeb6b6bad1430491a | generate Unspecified.java; plsql sessions, interp and java sql, guide_sqlerrd, compile, rules, whole Oracle suite, precheck |
| 27 | T0989, then the part of T0988 that is written (patches T0989.patch, T0988.patch on 2c4b76e1e) | a7be1d6f5ce35482e | after rows 4 and 12; generate Unspecified.java first; commands in the logs |
| 28 | T0695 (patches/batch294/t0695.patch on 3c50d95ab) | a6e28e92842e92fe5 | options_dump regenerated first; indexed_cases, check, runtime, java, precheck; commands in the task file |
| 29 | T0911 (patch in patches/batch294/t0911/ on 369fc56a9, being written) | a2dcfee5e01b87042 | after row 26 (T0909); Oracle: new tests and the OCI measurements after COMMIT and ROLLBACK; precheck |
| 30 | T0934 (patches/t0934/review2.patch on T0933's review2.patch) | a47fa1f6f4d8f93d9 | right after row 25, Oracle: statements_of_pro_cobol, samples_of_the_guide, tests without a database, precheck |
| 31 | T1037 Windows failures (patches/batch294/t1037.patch on 6392beb6e) | a5d142a75b40892d7 | written_files, json, call_cases, copybooks, flow_trace, micro_focus_conventions, design_cases, manual_pages, docs_contents, precheck |
| 32 | T1020 library routines told (patches/T1020/main.patch and java-calls.patch on 6297cc619, one commit) | a8fb373d7f383db37 | after row 22 (calls.rs); list in the Result |
| 33 | T0940 (patches/batch294/t0940-on-batch293.patch on ec3a4f9c3; conflicts with row 21 in emit.rs, meta.rs VERSION, calls.tsv) | a2070999b06986733 | after row 21; three_ways in full |
| 34 | T0991 ACCEPT TIME-OUT (patches/T0991.patch on 13ddc242c) | a7be1d6f5ce35482e | golden full (Cobol.kg); list in the log |
| 35 | T0961 (patches/batch294/t0961.patch on 6392beb6e); being joined with rows 21 and 33 into one tree on batch293 | a2070999b06986733 | with row 21 |
| 36 | T1015 (patches/batch294/t1015-on-t0695.patch); being joined with rows 18 and 28 on batch293, koopa-rs-join-files-294; at the merge 35 pages from patches/batch294/reference/micro-focus go into reference/ and to S3 | a6e28e92842e92fe5 | with row 28; closes T0919 |
| 37 | T1016 (patches/batch294/t1016-after-t0934.patch); rows 25, 26, 29, 30 and this one are being joined on batch293, koopa-rs-join-sql-294 | a47fa1f6f4d8f93d9 | Oracle; one compile for all |
| 38 | T1024 (patches/batch294/t1024/t1024.patch on T0933's tree; goes on top of koopa-rs-join-sql-294) | aeb6b6bad1430491a | Oracle, with row 37 |
| 39 | T0980 (patches/batch294/t0980-2-on-3cafe4cd1.patch); rows 24, 19 and this one are being joined on batch293, koopa-rs-join-tables-294 | a44a00c6955ab606b | golden full (Cobol.kg) |

Delete a row when its task is committed.

Batch 293 at the push: tell the user that the graph export is now format 22 and a base layer of format 21 is refused (write a new one with `analyze -o`). Golden full is needed (T0879 changes `SQL.kg`). Still to merge: docs check 2 (branch batch293-docs2), evidence 66ad22976.
