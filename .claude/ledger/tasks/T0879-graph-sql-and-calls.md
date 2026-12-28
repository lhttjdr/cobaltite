---
id: T0879
title: Data flow - Pro*COBOL blocks and CALL, GLOBAL and EXTERNAL across calls, INVOKE, SET ADDRESS OF, Db2 FINAL TABLE
short: 数据流：Pro*COBOL、跨程序
state: running
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0879-graph-sql-calls
branch: t0879-graph-sql-calls
depends: [T0867, T0878]
claims: []
size: L
estimate_h: 4
actual_min: 133
progress: 100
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
- 2026-12-29 06:03 → (open) runtime-engineer

## Log

- 2026-12-29 runtime-engineer: commits, on ca9279d5d: 4770e3c49 (defect 4), e81b6bc4d (10), 022e3dba4 (20 and the note's INVOKE RETURNING, RM GIVING), 6d3779ce9 (21), 51a92f7c0 (18), 000fe8ba4 (19 and DFL-300, DFL-011), then the test of FINAL TABLE executed and the rule calls.giving-by-reference.
- New parts: `cobaltite-graph/src/shared.rs` (GLOBAL and EXTERNAL over CALL), `address.rs` (SET ADDRESS OF), `again.rs` (what one call leaves for the next), `Node::Test` in control.rs (conditions of PERFORM VARYING after FROM).
- New reasons in `unknown`: `external`, `address`. FORMAT stays 21.
- cobc 3.2: PERFORM VARYING without BY adds 1 (DFL-382).

## Result

- Defects 4, 10, 18, 19, 20, 21, RIF-027 and DFL-300, DFL-011: their rows are `ok`; rows DFL-332 to 382 are new. DFL-288 (T0880) holds as well. Docs in en, zh, ja and design/dataflow.md say what holds.
- Tip 3e15d679d. Passed: semantics, interp, ir, lint, parser, grammars, graph, java, rules (all); cli graph, graph_cases, calls, check_for, lint, lint_file, json, analyze_sources, with_data; golden full. interp, ir, lint, parser, java and golden ran before the last commit (rule calls.giving-by-reference).
- precheck on the tip: commit, text, check, clippy, rules ok; its tests step failed for want of disk on the machine (two groups not built: rules, semantics). Both had passed whole on the same source just before.
- Not run: NIST, native.
- Not covered, told in the README: a program that calls itself while it runs, a program whose source does not tell that it is called again (DFL-379), storage shared between files (`external`). In design/dataflow.md only: a program that is passed a GLOBAL item and writes it by its own name.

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
