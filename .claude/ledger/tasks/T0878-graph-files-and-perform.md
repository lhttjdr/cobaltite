---
id: T0878
title: Data flow - files (READ, keys, FILE STATUS, records of one FD) and what a PERFORM evaluates later
short: 数据流：文件、PERFORM
state: review
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0878-graph-files
branch: t0878-graph-files
depends: [T0871]
claims: [cobaltite-semantics uses.rs dataflow.rs, cobaltite-graph data.rs, docs/ai/graph-export]
size: L
estimate_h: 4
actual_min: 90
progress: 95
updated: 2026-12-29
---

## Brief

Defects 1, 2, 3, 6, 7, 9 of T0871 (`tasks/T0871-audit-dataflow.md`, "## Defects": program, expected edges and page of each). The indexer of the user reads these edges.

- Correct the cause in the uses and the flow, not in the export; `check` and `lint` read the same uses: look at what changes there and test it.
- Done for a defect: its `defect` lines in apps/cobaltite-cli/tests/graph/cases/expected.tsv and design/cases/dataflow.tsv are `ok`, with the neighbour cases added; docs/ai/graph-export in three languages say what holds. An expectation which turns out wrong by its page is corrected with the page named.
- What stays unknown is told in `unknown` of the output, never silent.
- A change of the output raises the version of the format if docs/ai/graph-export asks for it, so that the incremental index is built again.
- High ones first, one commit for each defect.

## Cases

design/cases/dataflow.tsv.

## Time

- 2026-12-29 01:17 → 02:47 runtime-engineer

## Log

- 2026-12-29 01:20 runtime-engineer: read uses.rs, data.rs, control.rs; order 1, 2, 3, 6, 7, 9.

- 2026-12-29 01:35 runtime-engineer: table commit 4b238052f, for T0879 to T0881 (review 1 A to E but Pro*COBOL): pool, graph_cases 3 passed, graph and manual_pages without a failure. Base has 2a690a77c merged; FORMAT stays 21 (units.md: corrected results do not raise it).

- 2026-12-29 02:47 runtime-engineer: six commits, one for each defect; the pool machine went down at 02:48. "Back from the end of what is performed" in control.rs is left to T0923; 1363682b9 only moved it into `edges_of`.

## Result

Branch t0878-graph-files, tip e9539bc5c.

| Defect | Commit | What holds |
| --- | --- | --- |
| 1 | d92f95b22 | READ and RETURN write every 01 record; an earlier write stays possible |
| 2 | ce6fdd882 | READS and WRITES to the FileDescription, by the rules of `dataflow` (`files_by_step`) |
| 3 | 1363682b9 | BY, the condition WITH TEST AFTER and the varied item happen in the round (`Node::Round`) |
| 6 | 5bb6d37a4 | records of one file and of SAME RECORD AREA are one storage, with OVERLAPS |
| 7 | 46eb52e7b | keys, DEPENDING ON and LINAGE read or set by statement and access mode (`Finder::role`) |
| 9 | e9539bc5c | USE sets no FILE STATUS; SORT and MERGE lead to the USE procedures |

`check` and `lint`: a record which only READ fills is still unreferenced; a record beside a used one of the same file is not reported any more, as with REDEFINES; counting by PERFORM is still no use of the value.

Lines of these defects which stay `defect`: DFL-011 `reach 1:A<` (FROM taken as read again, defect 22), DFL-012 `reach 4:RB2<3` and DFL-013 (ends by bytes, T0881), 288 and 289 (T0880).

Tested on the tip: semantics (lib, uses, calls, flow), lint, cli graph, graph_cases, lint, lint_file, check_for, calls; rules manual_pages. All tests of semantics, graph and lint on 46eb52e7b.
Not run: precheck.sh on the committed branch, `cargo check --workspace --tests`, cobaltite-ir and cobaltite-java, cli json, analyze_sources and with_data on the tip.

After the merge of T0888 the causes to try to take out of tests/flow/known.tsv: perform-evaluates, read-record, return-record, file-records, same-record-area, file-keys, declarative-status. Not tried.
