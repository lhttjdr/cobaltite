---
id: T0879
title: Data flow - Pro*COBOL blocks and CALL, GLOBAL and EXTERNAL across calls, INVOKE, SET ADDRESS OF, Db2 FINAL TABLE
short: 数据流：Pro*COBOL、跨程序
state: review
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0879-graph-sql-calls
branch: t0879-graph-sql-calls
depends: [T0867, T0878]
claims: []
size: L
estimate_h: 4
actual_min: 198
progress: 95
updated: 2026-12-29
---

## Brief

Defects 4, 10, 18, 19, 20, 21 of T0871 (`tasks/T0871-audit-dataflow.md`, "## Defects": program, expected edges and page of each). The indexer of the user reads these edges.

- Correct the cause in the uses and the flow, not in the export; `check` and `lint` read the same uses: look at what changes there and test it.
- Done for a defect: its `defect` lines in apps/cobaltite-cli/tests/graph/cases/expected.tsv and design/cases/dataflow.tsv are `ok`, with the neighbour cases added; docs/ai/graph-export in three languages say what holds. An expectation which turns out wrong by its page is corrected with the page named.
- What stays unknown is told in `unknown` of the output, never silent.
- A change of the output raises the version of the format if docs/ai/graph-export asks for it, so that the incremental index is built again.
- High ones first, one commit for each defect.

## Cases

design/cases/dataflow.tsv.

## Time

- 2026-12-29 03:50 → 06:03 runtime-engineer (133 min)
- 2026-12-29 06:03 → 07:08 runtime-engineer (65 min)

## Log

- 2026-12-29 runtime-engineer: commits, on ca9279d5d: 4770e3c49 (defect 4), e81b6bc4d (10), 022e3dba4 (20 and the note's INVOKE RETURNING, RM GIVING), 6d3779ce9 (21), 51a92f7c0 (18), 000fe8ba4 (19 and DFL-300, DFL-011), then the test of FINAL TABLE executed and the rule calls.giving-by-reference.
- New parts: `cobaltite-graph/src/shared.rs` (GLOBAL and EXTERNAL over CALL), `address.rs` (SET ADDRESS OF), `again.rs` (what one call leaves for the next), `Node::Test` in control.rs (conditions of PERFORM VARYING after FROM).
- New reasons in `unknown`: `address` and `alias` (Statement), `external` (DataItem), `next-call` (Program). FORMAT 22.
- cobc 3.2: PERFORM VARYING without BY adds 1 (DFL-382).

## Result

- Defects 4, 10, 18, 19, 20, 21, RIF-027, DFL-300, DFL-011: `ok`; rows DFL-332 to 403 are new. DFL-288 (T0880) holds as well.
- Merge of main 3f53c385f: f02d54f33. known.tsv: `returning` gone, `later-call` only for parameters (linkage), `invoke` only for WORKING-STORAGE.
- Review 1, all points:
  1. `external` on the DataItem (357, 386 program without a CALL, 387 file, 403 method); so nothing on calls of run-time routines.
  2. EXEC CICS, READ INTO: the pointer is not known, `address`, no write ended (388, 389, 390). 3. REDEFINES (391).
  4. STICKY-LINKAGE by entry (393 to 396). "1" follows HRCDRHCDIR6S: only the parameters of the entry called are unlinked; `run` unlinks more (T0967, item 5).
  5. INITIAL keeps EXTERNAL; CICS subprogram with USING is called again (397, 398, 399).
  6. `next-call` (379, 385, 399, 401), a program which calls itself is followed (400), `alias` (402).
  7. FORMAT 22. 8. the rule calls.giving-by-reference is gone, `run.by-value` tells it.
  9. docs/using/unused-values.md (en, zh, ja), test `unused_values_as_the_guide_tells`; graph: section "A graph written by an older version" of docs/ai/graph-export.

- Tip ccad0fab3. Precheck on it: commit, text, check, clippy, rules ok; tests failed only for want of disk (semantics and parser sql_syntax not built), and these two passed right after in a run of their own.
- Passed: on ccad0fab3 graph, semantics, interp sql, cli graph, graph_cases, flow_trace, check_for, with_data; on 16c9e433b also cli calls, lint_file, file_cases, analyze_sources, unspecified, all of lint and interp. java was stopped part way (no failure until then).
- Not run on the merged tree: golden full, NIST (its lines of known.tsv too), native, all of java.

## Note of the PM

Defect 20: also INVOKE ... RETURNING in Micro Focus, `defect` row RIF-027 of design/cases/returning-item-flow.tsv; RM/COBOL GIVING is by reference too.

Also DFL-300 and DFL-011 (known limit of design/dataflow.md): FROM of PERFORM VARYING and the first test are one node, so the test gets the writes before FROM, an edge too many and a common one (two loops over the same item). Take them apart; then the sentence in docs/ai/graph-export (en, zh, ja) goes.

## Review 1 (RETURN)

T0879 review
Done: defects 4, 10, 18, 19, 20 and 21, RIF-027, and your extra point (DFL-300, DFL-011) are corrected at the cause; their rows are now `ok`. Rows DFL-332 to 382 are new. DFL-288 (T0880) now holds too. FORMAT stays 21; `unknown` has two new reasons, `external` and `address`.
Commits in t0879-graph-sql-calls, tip 3e15d679d: 4770e3c49 (4), e81b6bc4d (10), 022e3dba4 (20), 6d3779ce9 (21), 51a92f7c0 (18), 000fe8ba4 (19 with DFL-300/011 in one commit), then a test that executes FINAL TABLE, and 3e15d679d, the new rule `calls.giving-by-reference` for RM/COBOL.
Tests, no failure left:
- After the last code change: all of rules and semantics; graph unit tests; cli graph and graph_cases; interp sql.
- Before the last commit (the RM rule) and not repeated: the rest of interp; ir, java, golden full; cli calls, check_for, lint, lint_file, json, analyze_sources, with_data.
Precheck on 3e15d679d: FAILED, tests step only. commit, text, check, clippy and rules are ok. Two test groups (rules, semantics) were not built: "only 7 GB free" on i-08c0835d41f384824. Both crates passed whole just before, on the same source.
Not run: NIST, native. `git merge-tree` with main at about 05:05 showed no conflict; not checked since.
Docs: docs/ai/graph-export in en, zh and ja; design/dataflow.md; design/cases/dataflow.tsv.
Time: 133 min, progress 100%
Open: three limits are in the README: a program that calls itself while running; one whose source does not show it is called again (DFL-379, no edge and nothing in `unknown`); storage shared between files (`external`). Only in design/dataflow.md: a program that is passed a GLOBAL item and writes it by its own name.
Needs: the review; NIST in the batch run. i-08c0835d41f384824 is 91% full after I removed my folder.
Details: /home/demo/Workspaces/koopa-rs/.claude/ledger/tasks/T0879-graph-sql-and-calls.md (edited, not committed)
