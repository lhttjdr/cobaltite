---
id: T1187
title: "Data flow graph: slices 4, 5, 6 and 9 of T1123, actual length of IBM groups"
short: "数据流图：表移动、RETURNING、SORT 等漏读写"
state: review
priority: high
size: M
estimate_h: 1.5
depends: []
claims: []
batch: 304
branch: t1187-graph
actual_min: 69
progress: 70
updated: 2026-12-30 20:31
---

## Brief

studies/found-2026-12-30.md section 2, No. 1; slices in studies/T1123.md. Lines 116 (part), 127 of found.md.
- From T1203 (2026-12-30): for RM/COBOL, GnuCOBOL and IBM the graph has no PASSES for RETURNING or GIVING of a CALL, even for an item of the called program itself, and says nothing about it (silent: high).

## Time

- 2026-12-30 18:12 → 2026-12-30 18:25 task-investigator (T1187 and T1191 in one session, 13 min in all)
- 2026-12-30 18:26 → 2026-12-30 18:48 feasibility-checker and design (T1187 and T1191 in one session)
- 2026-12-30 18:54 → 2026-12-30 19:08 design, return 1 (T1187 and T1191 in one session)
- 2026-12-30 19:11 → 2026-12-30 19:19 design, return 2 (with T1268)
- 2026-12-30 19:21 → 2026-12-30 19:26 semantics-engineer (code, stopped: the design is wrong; 5 min)
- 2026-12-30 19:27 → 2026-12-30 20:31 semantics-engineer (code of slice 1, 64 min, about 35 of them waiting for a place of local-run.sh)
- 2026-12-30 21:00 → (open) semantics-engineer (return 1 of the code: waits for the design of RIF-079 ff.; type check of T1271 meanwhile)

## Log

- 2026-12-30 18:25: study in studies/T1187.md, 311 forms tried (selfcheck/T1187-matrix.tsv); 7 silent causes, 38 forms with `any`; one root for the forms (`decided` in uses.rs), none for RETURNING, counts and debugging; 6 slices, 9 h against 6; draft of the points. Found: header GIVING alone (not MF) gives a false PASSES and a false problem of check.
- 2026-12-30 18:48: study checked (section 12 of the study: 1 assumption refuted, 2 open) and passed; design of slices 1, 4 and 3 in 9ba84f44b (t1187-graph): returning-item-flow.md, dataflow.md, reads.md; 68 rows; points corrected (P1 to P20). Hours for the code: 2 + 4 + 3. Known: 740 places of names in the grammar, so forms.tsv needs a list of open places.
- 2026-12-30 19:08: return answered in f74d80be7: P21 to P27; new reason `form`, DFL-1027 to 1041, RDS-020 to 024, matrix 1059 cells. The places are 547, of which about 260 stay open and are told. Submitted again.
- 2026-12-30 19:15: return 2 answered in d630cc8a7: cut to slices 1 and 3; P29 (DFL-1042 to 1049); reads.md is as in the batch. Submitted again.
- 2026-12-30 19:21 semantics-engineer: code of slices 1 and 3 started; no pool machine is up.
- 2026-12-30 19:26 semantics-engineer: stopped before the first line of code: `between` of slice 3 gives a wrong result for DFL-997 (selfcheck/T1187-logs/code-stop.log). No product code, no commit; the worktree is at d630cc8a7, clean. Back to the design.
- 2026-12-30 19:27 semantics-engineer: slice 1 goes on alone (PM): E6 as a test over DIALECTS, slice 3 is T1271, FORMAT 28 for the batch.
- 2026-12-30 20:01 semantics-engineer: slice 3 is out of the branch (8c6076c5e): design/dataflow.md, flow-trace.md and cases/dataflow.tsv are those of the batch (5c24400ea). A merge with t1268-places (0adbc7ae0, built on d630cc8a7) conflicts in these three files: take those of t1268-places whole. Tried with git merge-tree.
- 2026-12-30 20:01 semantics-engineer: code, 12 new tests, rows, guide in en, zh, ja written, not committed; the type check waits for a place of local-run.sh since 19:42.
- 2026-12-30 20:31 semantics-engineer: slice 1 handed to the code review: refs/review/T1187-code (4d74773f4), to be read as `git diff 6fe2a84c4 refs/review/T1187-code`. Type check: rules, semantics, graph and lint passed as libraries; it then stopped at the Java runtime of the base (6fa19ec44, taken as 6fe2a84c4). The tests of all crates and the CLI wait for a place. No test has run, precheck neither. progress 70: code, rows and guide of 100 %, no run.

## Result

**Slice 1 (RIF-053 to 078)**: `ResultOfCall` in cobaltite-rules says how the item after RETURNING comes back; `Header::gives` and `Entry::gives` have the name in every dialect; `joins` in cobaltite-graph makes PASSES or tells `parameter`; FORMAT 28. GIVING alone in a header is no parameter in any dialect (RIF-066, for RM, IBM, GC, Fujitsu, Hitachi and Micro Focus each). 12 new tests, 2 adapted. Changed against the design: E6 as a test over DIALECTS (RIF-055); the convention of an entry without RETURNING is in the summary (`first`); an item of WORKING-STORAGE after RETURNING of a header is `parameter`, as it is no record of the linkage section.

Open: a header which is a COPY of a missing copybook: for Micro Focus and RM/COBOL nothing is told of the item of the CALL, as it is not known that the phrase is there. Told only as the missing copybook. No row.

### Before slice 3 was cut out

No code. What the design (design/dataflow.md, "An item which the count moves") has to settle; E1 stops slice 3, the others were found while its rules were compared with the code:

- **E1 `between` with one `before` and one `after` for each count is wrong.** x can be before one change and y behind another one, with none between them. DFL-997: `MOVE 2 TO N` (1), TAIL written (2, 3), `MOVE 4 TO N` (5): 2 is in `before` by 5 and 3 is in `after` by 1, so the write of 3 does not end that of 2, and 4 and 6 read 2 and 3; the row wants 3 alone. In the model pairs by the single change (some change c with x before c and y behind c) give the rows DFL-996, 997, 998 and 1010, and lose no edge in 4000 random flows with branches and loops; they still have one too much in 319 of them (the design's rule: 487). It costs two sets of nodes for each CHANGE, not for each count: "What it costs" and DFL-1031 (30 changes) have to be looked at again.
- **E2 "`moved` and `layout.moves` have to agree" does not hold** for a table in the elements of a table (DFL-1006): `placing` names M for C and for E, the layout has no `~` for them (code-stop.log; layout.rs:141 has `moves` of what is before the item only). So `part` gives C(2 1) bytes, counted with the longest element, and "an item which moves has no known bytes" is wrong for it. Level 66 is the other way to look at: `RENAMES A THRU T` begins at A and does not move, but `placing` counts all tables of the record for it (by reading, counts.rs:142). To settle: which of the two decides, whether such literal bytes count, and what the test compares.
- **E3 `addresses.renewed` leaves out an address which is not known** (address.rs:228: `!r.value.unknown`), as `SET ADDRESS OF L TO P` with P from the caller. The count in L is another one then, too: an edge is lost (DFL-1003). By reading.
- **E4 The next call of an INITIAL program** gives a count in WORKING-STORAGE its VALUE again (`Again::is_kept`, again.rs:91), but the table of the nodes leaves WORKING-STORAGE out. It counts where the table is in a linkage record which keeps its address. By reading.
- **E5 SET of RM/COBOL has several groups in one statement** (Cobol.kg:7669, Language Reference pp. 405, 406): `SET N TO IX IY TO TAIL` reads TAIL after N has changed, but the table has "what they send is read once, before" for SET. By reading.
- **E6 "Matched without `_`" cannot be done as written for `result_of_call`** (slice 1): the dialect of a source is a text in cobaltite-rules (`syntax`, `read_as`, `stands_in_for`). A test over `DIALECTS` of cobaltite-grammars (dialects.rs:714) would do it.

Slice 1 holds in what was compared: `check` says CAL002 for a header with RETURNING alone and the false "uses 4 bytes of Q" for GIVING alone, in RM, IBM, GC, FUJITSU and HITACHI, as RIF-066 has it (tried with the build of main). But for E6 it can be coded without waiting for slice 3.

## Notes for others

- FORMAT: 25 on main, 27 in all the worktrees of the batch. T1187 (slice 1) and T1236 (design/names-in-items.md) both raise it: once, to 28, for both. The guide pages which name it: docs/ai/graph-export/README.md, arcadedb.md, speed.md, units.md, in en, zh, ja.
- Common files: crates/cobaltite-graph/src/calls.rs and lib.rs (FORMAT) with T1236 by its design; crates/cobaltite-semantics/src/calls.rs with T1191, which has uncommitted changes there, and T1236 (`held`); docs/dialects/compatibility/README.md with T1191. design/dataflow.md, its rows and known.tsv with T1268, which is built on this branch.
- 2026-12-30 19:27 PM: slice 3 is T1271 now, its design goes back; T1187 is slice 1 alone, E6 by a test over DIALECTS. FORMAT of the graph: 28, one number for all of batch 304 (T1187, T1236, T1191, T1268, T1271).

## Commands for the pool (after midnight UTC+9, one machine; the code is reviewed by reading first)

W=/home/demo/Workspaces/koopa-rs-t1187-graph; R="/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any $W"

1. The new tests (12, of which one is in cobaltite-grammars and one in cobaltite-semantics) and those which were adapted:
   `$R 'cargo test --locked --no-fail-fast -p cobaltite-grammars --lib result_of_call_of_each_dialect'`
   `$R 'cargo test --locked --no-fail-fast -p cobaltite-cli --test graph -- result_ giving_alone_in_a_header items_which_get_a_result layer_with_another_item program_with_only_a_result item_after_returning passes_of_the_item_after a_parameter_which_is_no_item incremental_unknown_parameter old_base_format'`
2. What the change touches: `$R 'cargo test --locked --no-fail-fast -p cobaltite-semantics --test calls --test uses --test dataflow --test prototypes'` and `$R 'cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test graph_cases --test flow_trace --test reads --test analyze_output'`
3. Controls, one throwaway build with MUT (selfcheck/T1187-code.tsv, lines control).
4. `$R tools/dev/precheck.sh 5c24400ea`

DFL-1031 is not in this branch: it is measured with T1271.
