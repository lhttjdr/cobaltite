---
id: T0948
title: IBM - READ INTO of a record without VARYING follows the MOVE rules of the record's type
short: IBM READ INTO 的类型转换
state: merged
priority: high
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0948-into
branch: t0948-into
depends: [T0920]
claims: [crates/cobaltite-ir/src/files.rs, crates/cobaltite-java/src, design/files.md, design/cases/files.tsv, docs]
size: S
estimate_h: 3
progress: 97
actual_min: 424
updated: 2026-12-31 02:47
batch: 302
---

## Brief

Found by the review of T0920 (its points 2, a and d).

1. Without `RECORD VARYING`, IBM `READ INTO` takes the record as characters (`length_read` branch, crates/cobaltite-ir/src/files.rs about line 1291): 9(3)V9 with 12.3 gives 123.00 in an edited item, S9(3)V9 COMP-3 stops with "not a valid number". READ in Enterprise COBOL 4.2 and 6.5 asks for the rules of MOVE. The `defect` row is written by T0920.
2. Several record descriptions which are not all alphanumeric, variable length, no VARYING: the pages ask for a group move, today the result is 00001234. Check the pages of each release first.
3. `contains("VARYING")` (files.rs about 1313 and 389) would also match a constant of such a name: try it, and take the clause from the tree.

Done: rows and programs for run, compiled and Java, old and new result told in docs/using (en, zh, ja).

## Log
- 2026-12-30 13:10 task-investigator: study: true in main, and Micro Focus with HOSTFD has it too (new): 123.00 for 12.3. Rule and table in studies/T0948.md; slice 1 (1.5 h) is ready, points written. Slice 2, several descriptions, 1.5 h. Priority: high because of Micro Focus.
- 2026-12-30 13:37 runtime-engineer: feasibility of my own (732 runs, Java, compiled: selfcheck/T0948-logs/design-*.log) and the four binding corrections. New: a GROUP record has the fault too (IBM, HOSTFD: 00012300, page and MOVE 0123 with spaces), so P2 does not hold for groups; IBM cuts a longer record to the description (p. 439); a number with decimals into X runs today and is refused by Table 51.
- 2026-12-30 13:48 runtime-engineer: design handed in, 633505258; docs tests 11 of 11. Code waits for the pass.
- 2026-12-30 14:02 runtime-engineer: design after return 1, 670ead4d7: all eight points; RETURN INTO is a defect row (SORT fills the records, no length left). New: a group record in GC goes wrong against cobc 3.2, row 1096. Docs tests 11 of 11.
- 2026-12-30 14:07 runtime-engineer: design after return 2, bf7b9c7ea: P15, rows 1119 to 1125, 1096 with RETURN INTO. Docs tests 11 of 11.
- 2026-12-30 16:03 runtime-engineer: code, rows, guide written; 18 controls in one build (17 red, one replaced by the old code). Last whole run of file_cases 34 of 34, but before the last change (shared.rs: the area of URR061 has its item; row 1153). NOT RUN with it: everything. Before it CALLS-569 and 573 were red in Java. My commit c989eefa8 was red (design_cases, FILES-248, CALLS-569, 573) and is off the branch: the tip was a8bfba998 then, and the work lies staged in the worktree, with a copy in ~/.cobaltite/scratch-moved/T0948/kept (message.txt; the patch of now is t0948-code-4.patch, on 40389c849).
- 2026-12-30 16:34 runtime-engineer: code review 1 corrected: the whole record goes through check_moved and move_to_all as a written MOVE, in Java through `operation`; into_moves.rs holds INTO against MOVE (record x receiver x 13 settings); rows 1153 to 1168; guide. main (batch 301) merged, 40389c849. Nothing of it has run.
- 2026-12-30 17:12 runtime-engineer: code review 2 corrected: characters and groups into a DBCS item never stop for their length; a part of a national item in Java; into_moves.rs crosses short records, one Java runtime, folders deleted at once; rows 1169 to 1172. FILES-1048, 1154, 1157, 1169 to 1171 (Java `no`): T1255. Checked: cobaltite-ir, cobaltite-java, cobaltite-cli with their tests, docs tests 11 of 11. No program has run.
- 2026-12-30 22:58 runtime-engineer: resumed after the pause. Trial run of batch 302 (6fa19ec44) reds in the area: (1) Java compile codeMarks for RETURN-CODE in IBM; (2) HOSTFD java INTO RETURN-CODE told UFI040 on R0 before the READ; (3) START: FILES-1160/1161 order of the record and the subscript, FILES-1161 MF header 39 (w1 had X(6)), FILES-1165 setup MOVE part of number refused in Java, FILES-1242 national record into part of national item `other`; (4) into_moves.rs javac without -J-XX:-UsePerfData. Fixed: skip the MOVE of READ/RETURN INTO in undefined_before (slow and fast paths), into_checks checks every use of the item of INTO, javac flag, FILES-1161 w1 records X(2) and X(4), FILES-1165 writes R1 through a redefine. cobaltite-java check green (runtime compiles). Queued targeted tests on the pool; FILES-1242 cause not yet found.
- 2026-12-31 01:50 runtime-engineer: finished the reds and the never-run into_moves test; commit 9a5b89196 on t0948-into (43 files, no stray). Fixed: Java declares RETURN-CODE marks with the RETURN-CODE size whenever uses_return_code; Java INTO checks uses after the read and continues into after a record put error; MOVE ALL of a national literal repeats; MOVE of national characters to a number narrows in Java; IR INTO takes the MOVE statement's handling of bit data items, pointers and indexes, and for a short record goes through move_into; OCOB/ODO description keeps its length; RM treats JUSTIFIED RIGHT characters as characters; into_moves rm setting adds SEQUENTIAL"RECORD", DISPLAY UPON SYSOUT, javac -J-XX:-UsePerfData, compiled chunks omit bit items (docs say compiled does not execute them). Fixed FILES-1160, 1161, 1165, 1242 test programs. Verified on pool i-0bdd70cc7698a390e (log target11.out): into_moves.rs 2/2 passed (all 14 settings, run/compiled/Java), 4 file_cases cases passed, unit_test every_jvm passed; target9: 12/14 settings had only the 2 Java diffs since fixed. NOT RUN after the last changes: full file_cases (1253), call_cases, cobaltite-java/interp/semantics suites, precheck.
- 2026-12-31 02:47 runtime-engineer: 302 re-test reds fixed in 9a51a4d5f on t0948-into: a record description with OCCURS DEPENDING ON now sends the shorter of its description and the length read (FILES-1059 IBM, FILES-1127 ISO:1985; expected `12      .` is right by X3.23-1985 VII-45 and VI-105, and p. 418/438, the description is kept and cut to the length read; Java asks the same length in its branch). WHN-006 now ok in Java (marker and design/cases/evaluate-when.tsv updated), differences.tsv entry for national MOVE to number removed, Changed-results line for crates/cobaltite-java/tests/files_and_calls.rs::files (ODO READ INTO). Verified on pool i-0bdd70cc7698a390e (target13.out): FILES-1059/1127/1160/1161/1165/1242 passed, evaluate_when WHN-006 passed, into_moves 2/2 passed (14 settings, 390 s), files_and_calls files 6/6 passed. NOT RUN: full file_cases, evaluate_when full, three_ways, cobaltite-java/interp/semantics, precheck; batch merge test covers them.

## To run when a machine is up

```
cd /home/demo/Workspaces/koopa-rs/.claude/ledger
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t0948-into 'cargo test --locked --no-fail-fast -p cobaltite-cli --test into_moves --test call_cases --test file_cases -- --nocapture 2>&1; cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-interp -p cobaltite-java 2>&1' > selfcheck/T0948-logs/tests.log 2>&1
grep -aE "test result: F|FAILED|panicked|^error|overflow|signal|kipped" selfcheck/T0948-logs/tests.log      # nothing: go on
cd /home/demo/Workspaces/koopa-rs-t0948-into && git add -A && git commit -F ~/.cobaltite/scratch-moved/T0948/kept/message.txt
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t0948-into tools/dev/precheck.sh > /home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T0948-logs/precheck.log 2>&1
```

Then in selfcheck/T0948-code.tsv: the names of the logs and the line NOT RUN, and `gate.py submit T0948 code runtime-engineer "small: ..."`.

## Cases
design/cases/files.tsv FILES-1042 to 1172 in branch t0948-into; design: design/files.md, "INTO of a file with one record description".

## Time
- 2026-12-30 13:11 → 2026-12-30 13:48 (37 min) runtime-engineer, slice 1: feasibility and design
- 2026-12-30 13:56 → 2026-12-30 14:02 (6 min) runtime-engineer, design after return 1
- 2026-12-30 14:04 → 2026-12-30 14:07 (3 min) runtime-engineer, design after return 2
- 2026-12-30 14:11 → 2026-12-30 15:21 (70 min) runtime-engineer, code of slice 1
- 2026-12-30 15:59 → 2026-12-30 16:07 (8 min) runtime-engineer, code of slice 1, without a machine
- 2026-12-30 16:15 → 2026-12-30 17:03 (48 min, about 30 of them waiting for a place of local-run) runtime-engineer, correction after code review 1
- 2026-12-30 17:06 → 2026-12-30 17:12 (6 min) runtime-engineer, correction after code review 2
- 2026-12-30 22:58 → 2026-12-31 01:50 (172 min) runtime-engineer, reds of the batch 302 trial run and into_moves
- 2026-12-31 01:31 → 2026-12-31 02:47 (76 min) runtime-engineer, reds of the 302 re-test

## Result

- Commits: 9a5b89196 (43 files) and 9a51a4d5f (5 files) on t0948-into (on 40389c849).
- Verified on pool i-0bdd70cc7698a390e: into_moves.rs 2/2 (14 settings, run/compiled/Java), FILES-1059/1127/1160/1161/1165/1242 file_cases, evaluate_when WHN-006, unit_test every_jvm_is_started_without_a_performance_file, files_and_calls files 6/6.
- NOT RUN after final changes: full file_cases, evaluate_when full, three_ways, cobaltite-java/interp/semantics suites, precheck; the batch merge test covers them.

## Notes for others
