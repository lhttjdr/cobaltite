---
id: T0878
title: Data flow - files (READ, keys, FILE STATUS, records of one FD) and what a PERFORM evaluates later
short: 数据流：文件、PERFORM
state: ready-to-merge
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0878-graph-files
branch: t0878-graph-files
depends: [T0871]
claims: [cobaltite-semantics uses.rs dataflow.rs, cobaltite-graph data.rs, docs/ai/graph-export]
size: L
estimate_h: 4
actual_min: 135
progress: 100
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
- 2026-12-29 02:53 → 03:02 runtime-engineer
- 2026-12-29 03:14 → 03:50 runtime-engineer

## Log

- 2026-12-29 01:20 runtime-engineer: read uses.rs, data.rs, control.rs; order 1, 2, 3, 6, 7, 9.

- 2026-12-29 01:35 runtime-engineer: table commit 4b238052f, for T0879 to T0881 (review 1 A to E but Pro*COBOL): pool, graph_cases 3 passed, graph and manual_pages without a failure. Base has 2a690a77c merged; FORMAT stays 21 (units.md: corrected results do not raise it).

- 2026-12-29 02:47 runtime-engineer: six commits, one for each defect; the pool machine went down at 02:48. "Back from the end of what is performed" in control.rs is left to T0923; 1363682b9 only moved it into `edges_of`.
- 2026-12-29 03:22 runtime-engineer: d2d4ded2c: review 1 committed on main b091d87ef, related tests green.
- 2026-12-29 03:02 runtime-engineer: review 1, points 1 to 9 written in the worktree, not compiled, not committed; waits for a machine.
  - 1: SORT and MERGE perform their USE procedures as `Perform` steps in a copy of the flow (`with_uses_of_sort`, control.rs); `edges_of` is not touched, so it goes with `Frames` of T0923 as it is. DFL-293, 294, 327 to 329.
  - 2: modes of USING and GIVING only for the SORT or MERGE itself. DFL-295, 296.
  - 3: `unknown: file`, also for OPEN, CLOSE, START, UNLOCK, DELETE FILE and GENERATE. DFL-297, 298, 330.
  - 4: DFL-299. 6: DFL-325 (new folder `gc`; ISO FCD 2010, pp. 576 and 577). 7: neither, DFL-326. 8, 9: README.
  - 5: FROM ends the earlier writes for the loop body when one item varies; the first test still gets them: DFL-300 `defect`. AFTER is pinned by DFL-331.
  - Merge with T0923: its `control()` keeps `let flow = &with_uses_of_sort(p, index)`; `declaratives` has no SORT and MERGE any more, but RETURN of a MERGE.

- 2026-12-29 03:50 runtime-engineer: d2d4ded2c (review 1) and eb0aabb4c (merge of 247fa695b, dataflow.tsv in the new form). precheck of eb0aabb4c ok (187 s). On d2d4ded2c: workspace check without warnings; ir, java, cli json, analyze_sources, with_data: one failure, `close_puts_changes_beside_a_file_into_it_…` (cobaltite-java, micro_focus), which passed in two full repeats and is known in T0875.
  - DFL-293, 294, 295, 327: the way into a USE section leads to its USE statement (DS.1), not to the first paragraph; the expectation written before the run had DP.1.
  - `git stash` is one list for all worktrees: my `stash pop` took the entry of T0888 (ab0136d97) at 03:14. Git kept the entry, T0888 took it itself, and its worktree has all of it (compared). My copies are removed.
  - For T0923: rows of dataflow.tsv need 12 columns, `file.rs::test` and an edition behind the page IDs; the script is scratchpad t0878/form.py.

## Result

Branch t0878-graph-files, tip eb0aabb4c. Review 1: points 1 to 4 and 6 to 9 done, 5 partly (DFL-300 `defect`): d2d4ded2c.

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

## Review 1 (RETURN)

T0878 review 1, e9539bc5c: **RETURN**. By reading only; the branch was not run. "Main" = checked with the existing main binary.

**Before the merge**
1. `crates/cobaltite-graph/src/control.rs:137-141`: USE for SORT/MERGE is entered only from the SORT node and returns only to what follows the SORT. Relations are lost, and nothing says so (HRLHLHPDFC04: GIVING is opened after the input procedure; USING is read before the output procedure).
   - `SORT S1 .. INPUT PROCEDURE P1 GIVING F3. P1. MOVE 2 TO A. RELEASE SR.` with USE ON F3, `DP. DISPLAY A.`: P1.1 does not reach DP.1.
   - `SORT S1 .. USING F1 OUTPUT PROCEDURE P2. P2. DISPLAY A.` with USE ON F1, `DP. MOVE 9 TO A.`: DP.1 does not reach P2.1.
   - No row has a SORT procedure together with a USE. The test at graph_cases.rs only counts `declarative` edges.
2. `control.rs:414` and `:431`: the modes of SORT go into the map shared by the whole program. This gives new false edges, against the README ("a mode that an OPEN of the program opens").
   - `OPEN OUTPUT F1. WRITE R1. CLOSE F1. SORT S1 .. USING F1 GIVING F2.` with USE ON INPUT: OPEN, WRITE and CLOSE now lead to the INPUT procedure, and their FILE STATUS reaches it.
   - Reverse: F1 is opened I-O elsewhere and USE is ON I-O, so the SORT leads there too.
   - SORT should be matched by its own modes only, and those kept from the other statements. Add a row for each direction.
3. `crates/cobaltite-semantics/src/dataflow.rs:387` (and `:308`): a file or record name that does not resolve is dropped. `READ NOFILE.` (its SELECT is in a copybook that is missing) gets no READS and no `unknown`. The same holds for WRITE of an ambiguous record name. `design/dataflow.md:40` says such things are told. Needs a reason in `unknown`, README in three languages, and a test.
4. `crates/cobaltite-semantics/src/uses.rs:525-527`: the README (en, zh, ja) says a split key named in KEY is read, but no test reaches this. DFL-274 has READ without KEY. Add `MOVE "K" TO K2. READ F1 KEY IS SK. START F1 KEY = SK.` with `reach` lines.

**May follow**
5. An earlier write of the varied item still reaches the PERFORM, because its initial FROM ends nothing (`always_stores` lacks PERFORM). `MOVE 9 TO I. PERFORM VARYING I FROM 1 BY 1 UNTIL I > 5 ..`: 1 reaches 2 (seen on main; the branch leaves this code as it was). By reading, two loops over the same I in a row mix too. Not in the table or in "Known limits"; add a `defect` row.
6. `uses.rs:532`: `START F1 FIRST` (ISO 2002 on, GnuCOBOL; the grammar refuses it for MF) counts as START without KEY, so it reads the prime or relative key. False edge, no row.
7. `DELETE FILE F1` has neither READS nor WRITES, and the README does not list it among the statements that have none. Decide, then add a row.
8. README:445 (also zh, ja) still says the joined edges equal those of format 11 "triple for triple". `reaches.tsv` now has corrected triples, and the comment in graph.rs was already changed.
9. README, "A write ends the earlier ones": the list lacks the item a PERFORM varies, which now does end them after a round (data.rs:511).

**No finding**: READ/RETURN records, SAME RECORD AREA, key roles by access mode (READ, START and SORT pages read), rounds with TEST AFTER, AFTER and EXIT PERFORM CYCLE, lint. FORMAT staying 21 agrees with units.md. The changed paragraphs of en, zh and ja say the same. No vendor comparison.

**Proposed line for cases.md**: "A statement that performs procedures and does I/O itself (SORT, MERGE): in which order do its own I/O, the USE procedure and the INPUT/OUTPUT PROCEDURE run, and does a write in each reach the next?"

## Review 2 (RETURN)

T0878 review 2, d2d4ded2c + eb0aabb4c: **RETURN**, for one README sentence in three languages; the code passes. By reading only, nothing run. No further code review is needed if only the README changes.

**Before the merge**
- Point 5, `docs/ai/graph-export/README.md:474` (zh and ja too): it says PERFORM VARYING ends the earlier writes of its item "with FROM". The output still has 1 -> 2 and 2 -> 4 in DFL-300, because the first UNTIL test gets what the item had before FROM. So it is a wrong edge without a word: there is no `unknown`, only `design/dataflow.md:54` tells it, and the README says the opposite. It is common (two loops over the same I). Say there that the PERFORM itself still gets those earlier writes, and that the loop body and what follows do not (without AFTER). The edge itself may stay as `defect`.

**DS.1 instead of DP.1 (DFL-293, 294, 295, 327): right, not fitted to the output**
- The USE statement is a vertex and the first one of the section. DFL-196 already had `DS.1[declarative]` in 6fd45567f, before this code. `design/dataflow.md:41` states the rule.
- HRLHLHPDFC0C says USE is never executed. That is kept: it has no uses, so no REACHES changes. The `reach` lines, which carry the meaning, still name DP.1, and their order agrees with HRLHLHPDFC04 and HRLHLHPDFA01 (USING opened before the output procedure, closed after it; GIVING opened after the input procedure).

**Review 1**: points 1 to 4 and 6 to 9 are done, each behaviour with a row. **Merge**: no row lost. dataflow.tsv has the same 307 ids, situations, expectations and states; in four other tables only the form of the ids changed (GIV001 -> GIV-001).

**May follow (T0925, SORT and FILE STATUS)**: SORT sets FILE STATUS only at its own node. If the input procedure sets the same status item for another file, that write hides the one of GIVING from the USE procedure and from what follows the SORT. No row.
