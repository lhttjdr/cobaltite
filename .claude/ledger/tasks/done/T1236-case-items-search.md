---
id: T1236
title: "Micro Focus CASE: names in items (slice 3); find, export, language server, SCP003, SCP004 (slice 4)"
short: "Micro Focus CASE：变量里的程序名与查找命令"
state: merged
priority: high
size: L
estimate_h: 7.5
parent: T1223
depends: [T1149, T1223]
branch: t1236-names
claims: []
batch: 305
progress: 95
updated: 2026-12-31 13:05
commits: [43329fd9d]
actual_min: 195
---

## Brief

Slices 3 and 4 of studies/T1149.md; the note at the end of tasks T1149.

## Time

- 2026-12-30 18:12 → 2026-12-30 18:32 task-investigator (20 min, both studies T1223 and T1236 together)
- 2026-12-30 19:17 → 2026-12-30 20:43 semantics-engineer (code, 86 min, of which most of the last hour beside a waiting check)
- 2026-12-30 20:49 → 2026-12-30 21:02 semantics-engineer (return of round 1, 13 min)
- 2026-12-30 22:49 → 2026-12-31 00:05 semantics-engineer (76 min)

## Log

- 2026-12-30 18:32 task-investigator: study handed over: studies/T1236.md, selfcheck/T1236-matrix.tsv, selfcheck/T1236-points.md. matrix 120 lines. New: MOVE to a part of an item gives a wrong certain name in every dialect (check status 1 for a valid program). Estimate 6 h, not 3.

- 2026-12-30 18:53 feasibility-checker: study passed (section 9); slices 0 and 1 designed, commit 7d0a89ef3 in t1236-names; docs tests green; handed to the design review.

- 2026-12-30 feasibility-checker: round 2 after P15 to P18: one function `held`, checked by a model against all orders; T1264 taken in.

- 2026-12-30 19:17 semantics-engineer: code of slice 0 started; no pool machine is up, code is checked with local-run.sh check only.

- 2026-12-30 19:28 semantics-engineer: slice 0 written in calls.rs (`Held`, `names_from`, `entries_of`; item_values, leaf_values, table_values gone), first cargo check runs; no test of it has run.
- 2026-12-30 19:48 semantics-engineer: slice 0: code, tests (60 forms in semantics, 53 in run/check/lint, graph, index), guide en/zh/ja, page and rows written; the pure rule checked in scratch, 0 false, 0 lost; the run column of 53 programs checked with the binary of main. Not compiled yet: the queue of local-run.sh is long.
- 2026-12-30 20:43 semantics-engineer: slices 0 and 1 submitted for reading: refs/review/T1236-slice0, refs/review/T1236-slice1; nothing committed on the branch. Not compiled: the one check that ran (before the last corrections of slice 0) ended with a lifetime error, which is corrected; the next waits for a place since 19:29, with about 25 others.
- 2026-12-30 20:44 semantics-engineer: the waiting check ended with a failure of sccache (dep-info empty), which tells nothing of the code; queued again. T1193 takes CALLS-1760 to 1763, so 1650 to 1653 stay here.
- 2026-12-30 21:00 semantics-engineer: return of round 1 (P19 to P24) corrected: refs/review/T1236-round2 on refs/review/T1236-slice1. The overflow was in two places, the second one crashes `run` of main (sqlca.rs:189). T1223 is set aside as refs/review/T1223-wip.

- 2026-12-30 22:49 semantics-engineer: resumed after the pause; machine i-0092a60435f5f4496 is up. First: reproduce the reds (check text vs check --json, graph and export of a call by item) with the binary in the pool.
- 2026-12-30 23:10 semantics-engineer: cause of the reds found: (1) names_in_items graph() and index test wrote `sources = ["p.cbl"]`, and the project walks sources as folders -> empty project; corrected to `"."`. (2) the guide example MOVE "S" TO OTHER (1:1) changes nothing in the start SUBA, so by design a part which changes nothing goes and OTHER is known SUBA/SUBB, no remark; the example now uses the overlapping parts MOVE "X" TO OTHER (1:1). MOVE "SUBB" TO OTHER (1:4) (the message stays: OTHER is given values in parts; it can name SUBA), en/zh/ja. (3) GRF-111 case-item already corrected in the unit tests to MAIN>SUBP (as run). (4) graph_cases rows_and_lines_agree (DFL-970, 971), lint own_part_checks and parameters_which_are_items_of_another_program, name_letters qualified_argument_with_case are red on HEAD 28234d40b too (run in the pool, pool/6-base.log), not from T1236.
- 2026-12-30 23:16 semantics-engineer: unit tests green in the pool (pool/5.log): semantics calls 43, given_away 31, graph 44, names_in_items 3 (CALLS-1621 with the two largest numbers included, B3), lint 22 (+2 base red skipped), name_letters 19 (+1 base red skipped), graph_cases 58 (+1 base red skipped), library_routines 20, check_for 38, project 14, guide_program_names 10, graph old_base_format_is_refused 1. Docs tests green locally (design_cases, docs_contents, manual_pages).
- 2026-12-30 23:17 semantics-engineer: committed 43329fd9d on t1236-names (round 2, B1 rows CALLS-1764/1765, B2 VALUE texts worked out once, the test and guide corrections). Precheck with default base main compares against 944 files of the trial base (pool/7-precheck.log: 331 results, clippy of cobaltite-core, UDT078 line): not ours. Started `tools/dev/precheck.sh 5c24400ea` (the trial commit the branch was cut from), pool/8-precheck.log.
- 2026-12-31 00:00 semantics-engineer: precheck of 43329fd9d against 5c24400ea: commit/text/check/clippy/rules ok, results FAILED (331 programs, same list on base 28234d40b in base-results.log), tests FAILED only by base reds on 28234d40b (own_part_checks, parameters_which_are_items_of_another_program, qualified_argument_with_case, rows_and_lines_agree, names::tests::the_runtime_uses_these_of_java_lang, passwords_of_statements_of_sql_server_and_db2_are_not_in_the_graph; base-28234d40b.log and base-28234d40b-2.log). Proof in selfcheck/T1236-code.tsv whole; unit submitted at the gate (`T1236 unit`, 00:00). Logs in selfcheck/T1236-logs (unit.log, precheck-43329fd9d-base-reds.log, base-*.log).

### Paused 2026-12-30 21:20 (the user's wish), semantics-engineer

- Worktree koopa-rs-t1236-names, all uncommitted: round 2, B1, B2 (1764, 1765), and the corrections of the unit test (MOVE I TO I (4:1) is a gift; words of a circle; ODO case for IBM; GRF-111 now joins as run). The last three are newer than refs/review/T1236-round2.
- Pool, logs in ~/.cobaltite/scratch-moved/T1236/pool: 2.log: semantics calls 43 of 43, check_knows_what_run_calls (57 forms, 3 dialects) green, B3 with it; no run after GRF-111 was corrected. No run goes on.
- Red and open: names_in_items graph and index, lint the_guide_on_names_of_programs_in_items, parameters_which_are_items_of_another_program, own_part_checks, name_letters qualified_argument_with_case. By hand (3.log) `check` shows nothing in text form and `export` of a project has no calls, status 0, while check --json is right. Cause NOT found; not known whether the older ones are red on the base too.
- Not from T1236: graph_cases rows_and_lines_agree: DFL-970, 971 are rows of the base without a program.
- Next: find that cause (first the same two commands with the binary of the base), then the red tests and graph_cases again, precheck, commit, submit unit.

## Result

Branch t1236-names, commit 43329fd9d (T1236 slices 0 and 1: Held/names_from for names in items of every dialect, letters of names and Asked pairs, graph summaries FORMAT 28, B1 rows CALLS-1764 and 1765, B2 VALUE texts worked out once). Not included: slices 2 to 4 (not designed).

Tests (pool, pool/5.log = selfcheck/T1236-logs/unit.log; all green): semantics calls 43, given_away 31, cobaltite-graph 44, names_in_items 3 (CALLS-1621 with 18446744073709551615 as length and as start, B3: no panic), lint 22, name_letters 19, graph_cases 58, library_routines 20, check_for 38, project 14, guide_program_names 10, graph old_base_format_is_refused 1. Docs tests green (design_cases, docs_contents, manual_pages).

Red on the base 28234d40b too (run without the commit, selfcheck/T1236-logs/base-28234d40b.log and base-28234d40b-2.log), not from T1236: own_part_checks, parameters_which_are_items_of_another_program, qualified_argument_with_case_hrcdrhcdir1r, rows_and_lines_agree, names::tests::the_runtime_uses_these_of_java_lang, passwords_of_statements_of_sql_server_and_db2_are_not_in_the_graph. The precheck results step (331 programs) is also on the base tree (selfcheck/T1236-logs/base-results.log).

Precheck (`precheck.sh 5c24400ea`, the trial commit the branch was cut from; selfcheck/T1236-logs/precheck-43329fd9d-base-reds.log): commit ok, text ok, check ok, clippy ok, rules ok (46 passed), results FAILED (331, on base), tests FAILED (the 6 base reds above; 216 passed + 5 failed in cli, 44 graph, 9+1 java, 90 semantics). With the default base main it compared against 944 files of the trial base and failed the same way plus UDT078 and a clippy of cobaltite-core, all on base.

Corrections of the design's words, no rule changed: CALLS-1620 (`partly`, not `no`), the condition of the letters in "it can name", two pairs for a file of another dialect; CALLS-1764 and 1765 for the two defect rows; the guide example of lint.md en/zh/ja uses overlapping parts (MOVE "X" TO OTHER (1:1); MOVE "SUBB" TO OTHER (1:4)) because MOVE "S" TO OTHER (1:1) changes nothing in SUBA and goes by the rule; names_in_items graph/index tests use sources = ["."] (a source is a folder).

## Design (2026-12-30; worktree koopa-rs-t1236-names)

Page `design/names-in-items.md`, rows CALLS-1600 to 1645, GRF-137 to 141. Product code: none yet.

| Commit | What | Rows |
| --- | --- | --- |
| slice 0, alone (T1264 is in it) | `held` in `semantics/src/calls.rs` in place of `item_values`, `leaf_values`, `leaves_of`; `part` and `is_within` of `texts.rs` become `pub(crate)`; two expectations in `semantics/tests/calls.rs` (1648, 1650). About 2 h, not 0.5 | 1600 to 1629, 1646 to 1653, GRF-137 (1623 stays a defect) |
| slice 1 | names keep their letters, `Asked::of`, pairs; capitals for names in tables; graph summary, FORMAT + 1; with it CALLS-1422 and GRF-118 become ok | 1630 to 1645, 1654, 1655, GRF-138 to 141 (1643 stays a defect) |
| slice 2, not designed | SCP003, SCP004 ask the linker | |
| slice 3, not designed; D1, D2 decided | index, `find` (any letters), `export` (letters in call-graph.csv only where names collide) | |
| slice 4, not designed | language server | |

**Affected.** No program runs differently.
- Slice 0, every dialect: `check` and `lint` lose a false `check.calls.size` (status 1 becomes 0); a true one can come (`MOVE SPACE TO I (4:1)`); the remark CAL001 comes for a part whose place or order is not known (status stays 0); `CALLS` edges and `known` follow. Guide: `docs/using/lint.md` at CAL001, a sentence and an example: "A MOVE to a part of the item, `MOVE "B" TO I (4:1)`, changes these bytes of the name. With a VALUE and parts of one place check knows the names; with parts of two places, a whole MOVE beside a part, or a prefix and a suffix which both change, it tells CAL001." A name built from two items which both change is no longer known: `check` compares nothing there, and the graph has no `CALLS`; before, all combinations were taken, also those which never come.
- Slice 1, only Micro Focus with CASE, and a name in small letters in a table in every dialect: program-names.md table, two rows: "`CASE`, and a `CALL` of an item with the name in other letters | check and lint | arguments compared, which could make the command fail | nothing is told | Nothing"; "`CASE`, an item with `"sub"` and `"SUB"`, or a name in small letters in a table | nothing was told | compared with each program, which can be an error | Correct the arguments". The line "Not yet: a name in an item" goes; GnuCOBOL and LONGMIXED stay in it. An older base layer is refused.

## Binding for the code (design review, round 2, 2026-12-30: pass)

- **Which writes are gifts.** Only a MOVE whose receiver is named in the statement. All storage of the bytes asked for is searched with `uses::of_storage`; each other write there is a reason, as today: `u.implicit` (MOVE CORRESPONDING), an item with REDEFINES or RENAMES over the bytes, also one inside the group asked for, a subscript in the receiver, a CALL or address (`Access::Any`), any other statement. The page says "a MOVE to one in it is a gift" and "a REDEFINES through which it is set is a reason": the second goes first. Rows: MOVE to an item which REDEFINES a part of the called group, and to a level 66 over it.
- **An item with OCCURS DEPENDING ON, LINKAGE, EXTERNAL, GLOBAL, JUSTIFIED, edited or signed** keeps its reason of today, also where only a part of it is asked for: the test names one of each.
- CALLS-1654 for GnuCOBOL: a name "subb" in a table beside PROGRAM-ID "SUBB" is joined in any letters from now on, as CALLS-1643 tells for an item: name it in that row and in "Affected".

## Pool commands (for the run after midnight UTC+9; nothing of this has run)

Slice 0, in this order:

```
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1236-names 'cargo test --locked --no-fail-fast -p cobaltite-semantics --test calls'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1236-names 'cargo test --locked --no-fail-fast -p cobaltite-cli --test names_in_items -- --nocapture'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1236-names 'cargo test --locked --no-fail-fast -p cobaltite-cli --test lint --test name_letters --test library_routines --test check_for --test project'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1236-names 'cargo test --locked --no-fail-fast -p cobaltite-cli --test graph_cases'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1236-names 'cargo test --locked --no-fail-fast -p cobaltite-rules --test docs_contents --test manual_pages --test design_cases'
```

Slice 1, after these (the worktree has both slices):

```
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1236-names 'cargo test --locked --no-fail-fast -p cobaltite-cli --test guide_program_names'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1236-names 'cargo test --locked --no-fail-fast -p cobaltite-cli --test graph old_base_format_is_refused -- --exact'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1236-names 'cargo test --locked --no-fail-fast -p cobaltite-semantics --test given_away'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1236-names tools/dev/precheck.sh
```

The precheck needs the commit, which is made after the review; it is the one run of the hand-over of unit.

## Rows which wait for an id (P22, P23)

T1236 has none left (CALLS-1600 to 1655). Tab-separated, `CALLS-A` and `CALLS-B` stand for the ids:

```
CALLS-A	GC: a table which redefines its values has "subb", PROGRAM-ID "SUBB" uses 5 bytes; CALL E (1) USING A of 2 bytes ON EXCEPTION	run: none. check: nothing. Not yet: check.calls.size, status 1, as in CALLS-1643	cobc 3.2	yes	n/a	n/a	apps/cobaltite-cli/tests/graph_cases.rs::letters_of_a_name_in_an_item_hrlhlhpdf804_hrcdrhcdir1r	defect
CALLS-B	MF, IBM, GC: an item REDEFINES a table whose items have VALUE "SUBA"; MOVE "SUBB" TO it; CALL of it	known: SUBA and SUBB. Not yet: SUBB alone	HRLHLHPDF804 (ED 2.1 en); ours: as cobaltite run, which calls the content	n/a	n/a	n/a	crates/cobaltite-semantics/tests/calls.rs::what_an_item_can_hold_hrlhlhpdf804	defect
```

## Notes for others

- 2026-12-30 19:28 FORMAT of the graph (crates/cobaltite-graph/src/lib.rs:36) goes from 27 to 28 with slice 1, the one number of batch 304 (T1187, T1191, T1268 write the same).
- 2026-12-30 19:28 T1191 (koopa-rs-t1191-index) and slice 1 both change `Local` and `within` in crates/cobaltite-semantics/src/calls.rs. T1191 adds `Local::found`, one entry for each name; with "sub" and "SUB" in one item a name (key) can have two targets (CALLS-1635). Who merges: `found` must not lose the second one. Slice 0 touches none of T1191's lines.
- 2026-12-30 19:32 Row ids twice in batch 304: CALLS-1650 to 1653 are given to T1236 (row-ids.md:199, in the passed design) and to T1193 (row-ids.md:207, commit 8ad963b91 of t1193-forms). design_cases will refuse the merged table. The PM decides who gets new ids; until then T1236 keeps them.
- 2026-12-31 13:05 pm: merged in main b5e9126f3; batch 305 pushed (full test pm-20261231-105428 green; ODBC 37+99; release cost test ok; precheck rc=0 on afc8804a5).
