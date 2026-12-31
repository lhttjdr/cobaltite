---
id: T1187
title: "Data flow graph: slices 4, 5, 6 and 9 of T1123, actual length of IBM groups"
short: "数据流图：表移动、RETURNING、SORT 等漏读写"
state: merged
priority: high
size: M
estimate_h: 1.5
depends: []
claims: []
batch: 305
branch: t1187-graph
actual_min: 168
progress: 85
updated: 2026-12-31 13:05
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
- 2026-12-30 21:00 → 2026-12-30 21:19 semantics-engineer (return 1 of T1187 and T1271, 19 min for both; paused)
- 2026-12-30 22:45 → 2026-12-31 00:05 internal-designer and semantics-engineer (design correction, then code of T1187 and T1271, 80 min)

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
- 2026-12-30 21:20 internal-designer: PAUSED (user) in the design correction for P30 to P35, B1 to B3. Not committed, not submitted at the gate.
  - Written, uncommitted in koopa-rs-t1187-graph: design/returning-item-flow.md (missing header, RETURN-CODE at the end of a program, "Older and now", limits) and design/cases/returning-item-flow.tsv (RIF-066 corrected, RIF-079 to 099 new, without tests). Both files also hold the coder's uncommitted edits of refs/review/T1187-code; the other changed files there are not mine.
  - The same correction on top of HEAD alone, meant for the commit: /tmp/claude-1000/s/880630107846/scratchpad/T1187-design/head-returning-item-flow.md and .tsv (/tmp, lost at a reboot; ed.py there makes most of it).
  - Written in the ledger: selfcheck/T1187-design.tsv, T1187-matrix.tsv, T1187-logs/ (rule-against-rows.log, older-trials.log, gnucobol-return-code.log). `gate.py proof` said whole before the last small edit (RIF-099). "Now" is a Python model; no product code has run.
  - Found, against the points: STOP RUN reads RETURN-CODE before and after, so it does not change (P31). GIVING alone in GC keeps its read, as P35 makes GC hand on the register; ACU, TANDEM and ISO:1985 go with GC in the design. LINK and XCTL get `parameter` too (P30, RIF-084). The last two go beyond what was decided.
  - Left: the docs tests (local-run.sh docs was queued, result in /tmp/claude-1000/s/880630107846/scratchpad/T1187-design/docs.log, last line "exit N"), the commit of the two files, the submit.
  - Left for the coder: tests of RIF-079 to 099, the guide in en, zh, ja by the table "Older and now".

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

### Round 2: design correction and code

The design correction (0ce5357b6) answered P30 to P35 and B1 to B3: rows RIF-066 and RIF-079 to 099, "A missing header comes first", RETURN-CODE at the end of a program by dialect, and "Older and now"; docs tests 11 passed; submitted at the gate as internal-designer.

The code (4d12cbcc0, refs/review/T1187-code) applies P30 to P35 and B1 to B3: `Header::is_missing` / `Entry::is_missing` and `header_missing` in the summary, `links` tells `parameter` first for a missing header (for CALL, LINK and XCTL; not for none or a literal only), an applied header copybook gives its using and returning (only a left copy is missing), `returns_elsewhere` for no level 01 or 77 record of the LINKAGE SECTION, `gives_item` only for `storage` and `back` (RETURN-CODE is read at GOBACK and EXIT PROGRAM for argument and unknown ways; STOP RUN always reads it), and `flow_trace` records the area of a based parameter which is a parameter as that of the parameter (giving-rm green). Tests: 24 graph.rs tests in the pool (the new RIF-079 to 099 tests and the older RETURNING ones) 24 passed; semantics calls/uses/dataflow/prototypes 40+25+53+11 passed; flow_trace 48 passed; graph_cases 60 passed with only the base red rows_and_lines_agree. `result_of_call_of_each_dialect` passes; `result_in_working_storage_is_elsewhere_sc27_8713_03_p_263` added. Controls in one MUT build (selfcheck/T1187-logs/controls.log): MUT=11 (no item guard on header_missing) red, MUT=12 (old is_elsewhere) red on the new semantics test, MUT=13 (old gives_item) red, MUT=14 (old area) red on flow_trace giving-rm, MUT=15 (no is_missing) red. The guide in en, zh, ja (docs/ai/graph-export/README.md, docs/using/other-results.md) and design/flow-trace.md are updated. Code submission waits for the design pass.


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

## Paused 2026-12-30 21:19 (user), T1187 and T1271, both in koopa-rs-t1187-graph

- Uncommitted: all code of both tasks (HEAD 6fe2a84c4). The refs refs/review/T1187-code and T1271-code are the state BEFORE the corrections; no new ref yet, neither is submitted again.
- Done in the tree: T1271 P18 (covers, Moved::counted), P19 (changing_counts), P20 (guide in three languages), B2, B1 as code (relations as bits, all_placing; the cost test has 3,000 items). model.py: 57 programs, 0 wrong. T1187: two faults of its own tests corrected.
- Pool: no run of mine is under way. Last one: ~/.cobaltite/scratch-moved/T1187/pool2.log, with P18 to P20 in it: everything compiles, the row tests of T1187 and T1271 are green.
- Red there and on the base too (pool-base.log, pool-base2.log), not mine: passwords_of_statements_of_sql_server_and_db2, rows_and_lines_agree (DFL-970, 971 without a program), reads (undefined-call-returning-*-ibm at GOBACK).
- Red by T1187: flow_trace, giving-rm: Y of GIVING in RM, ADD to ADD of a later call. Seen so far: Y counts as passed now (calls::parameters), so its storage is new in each call; open is why the rule later-call of tests/flow/mod.rs does not take it. Trace: scratch-moved/T1187/rm/t.json.
- Next: settle giving-rm; T1187 P30 to P35 and B1 to B3 when the design commit (RIF-079 ff.) is named here, none yet at 21:20; measure DFL-1031 (time and memory); correct both self-checks; new refs, submit both.
- Clean up at the end: worktree koopa-rs-t1187-base (detached, only for comparing, nothing in it).
- 2026-12-30 22:49 internal-designer: design correction committed on t1187-graph (0ce5357b6): design/returning-item-flow.md and cases RIF-066, RIF-079 to 099 (the head copy of the pause, on top of 6fe2a84c4); docs tests 11 passed (selfcheck/T1187-logs/design-docs.log); self-check T1187-design.tsv whole; submitted again.
- 2026-12-30 23:55 internal-designer and semantics-engineer: T1187 design correction submitted at the gate (0ce5357b6); T1187 code corrections in 4d12cbcc0 (refs/review/T1187-code), tests and MUT controls green; code submission waits for the design pass; limits RIF-096, 097 still open; RIF-098, 099 tested.
- 2026-12-31 03:42 internal-designer: design round 4 committed (e21dccf88) and resubmitted: Older and now by source dialect x rules standing in (table + guide en/zh/ja), ISO:2002/2014/2023 in RIF-066/067/079-095, matrix and Older and now; main format 25 and trial sentence fixed; XCTL/link look-alikes and ENTRY GIVING RM rows RIF-100..106; RIF-088 cites RM p.21, IBM p.24, GC measurement; logs selfcheck/T1187-logs/older-round4.log and newer-round4.log; docs tests 11 passed. T1187 code 4d12cbcc0 waits for design pass.
- 2026-12-31 03:21 internal-designer: design round 5 committed (baf2ee72c) and resubmitted: Older table fixed section 3 trials for all source/rules (logs older-round4/newer-round4 replaced), MF source with non-MF rules RIF-107 and PASSES caveat/guide tables, guide hands_on rows en/zh/ja, RIF-103 ENTRY E/CALL E, ILE rules IBM CALL GIVING R and matrix rows, CALL GIVING R wording; docs 11 passed.
- 2026-12-31 03:41 internal-designer: design round 6 committed (846fd2607) and resubmitted: RIF-103/108 split ENTRY E forms from trial, matrix 736 split, RIF-105 CALL GIVING R parameter, RIF-093 older ILE IBM vs ISO MF split, design line51 and guide MF row qualified by returning, guide ACU/IBM CALL GIVING R parameter and GC/ISO:1985 GOBACK read split; docs 11 passed.
- 2026-12-31 03:48 internal-designer: design round 7 committed (006591a9a) and resubmitted: RIF-108 expected fixed from branch/main trial with both source files: check silent status 0, recorded as defect against rule CAL002; entry-round6.log; docs 11 passed.
- 2026-12-31 03:53 internal-designer: design round 8 committed (ca82c5af2) and resubmitted: RIF-108 ENTRY after GOBACK trial main+branch with both source files gives CAL002 status 0 for all three calls; branch gives parameter for result calls, main missing; entry-round6.log with both logs; RIF-103 same shape; matrix 737 CAL002; docs 11 passed.
- 2026-12-31 04:21 semantics-engineer: T1187 design PASSED (ca82c5af2); code loop committed e5815863e (refs/review/T1187-code): tests RIF-101/102 missing header CICS LINK/XCTL without COMMAREA and CALL BY CONTENT/OMITTED; RIF-103/108 RM ENTRY with GOBACK before ENTRY (source ours for ENTRY part); RIF-104..107 rules standing in; rows RIF-101..108 state ok with test names; pool graph tests 3 passed; docs 11 passed; log code-tests.log; submitted T1187 code at gate (returns of code: 1).
- 2026-12-31 05:30 semantics-engineer: code round 2 committed a2be76fc9 (with e7da451c0, 68215bfb9; refs/review/T1187-code): guide en/zh/ja fixed (parameter copy one-way, RETURN-CODE writes RM only/by_value giving reference, other-results graph parameter, zh/ja rules paragraph moved to Older graph); RIF-103/108 Q in WORKING-STORAGE; matrix 736/737; tests extended RIF-104/105/107 plus rules_standing_iso_and_rm_gc_iso1985_rif_079_to_095_086_088_089_090; FLT-070 flow-trace row; DFL-1073/1074/1076 source pages; graph 4 passed, flow_trace 1 passed, docs 11 passed; precheck vs e5815863e fails only base reds (passwords, DFL-970/971); submitted at gate (returns of code: 2).
- 2026-12-31 06:23 semantics-engineer: code round 3 committed 6d83bfa84 (refs/review/T1187-code): guide en/zh/ja level 01/77 copy rule and own-rules RETURN-CODE caveat, zh/ja blank lines; FLT-070 names the_graph_has_what_the_runs_show (giving-rm Y area Parameter vs Based(0), MUT=14 controls.log); RIF-105 header RETURNING read/next and RIF-106 dialect ibm rules MF sub-combo tests; graph 4 passed, flow_trace 1 passed, docs 11 passed; precheck vs a2be76fc9 commit/text/check/clippy/rules ok, tests only base-red passwords_of_statements_of_sql_server_and_db2; submitted at gate (returns of code: 3).
- 2026-12-31 06:42 semantics-engineer: T1187 code PASSED (6d83bfa84); docs nit committed 6170c5fe4 (zh/ja blank line before cypher matches en); unit loop logs: grammars 1 passed; semantics calls 41/uses 25/dataflow 11/prototypes 53; graph 130 passed/1 base-red password; graph_cases 60/1 base-red DFL-970/971/1 ignored; flow_trace 48; reads 8/1 base-red; analyze_output 22; docs 11; precheck vs a2be76fc9 text/commit/check/clippy/rules ok, tests base-red password only; logs unit-tests.log, unit-tests-rest.log, unit-docs.log, precheck-unit.log; submitted T1187 unit at gate (returns of unit: 0).
- 2026-12-31 13:05 pm: merged in main b5e9126f3; batch 305 pushed (full test pm-20261231-105428 green; ODBC 37+99; release cost test ok; precheck rc=0 on afc8804a5).
