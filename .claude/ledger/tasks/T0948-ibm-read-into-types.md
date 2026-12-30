---
id: T0948
title: IBM - READ INTO of a record without VARYING follows the MOVE rules of the record's type
short: IBM READ INTO 的类型转换
state: blocked
priority: high
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0948-into
branch: t0948-into
depends: [T0920]
claims: [crates/cobaltite-ir/src/files.rs, crates/cobaltite-java/src, design/files.md, design/cases/files.tsv, docs]
size: S
estimate_h: 3
progress: 85
actual_min: 178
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

## Result

## Notes for others
