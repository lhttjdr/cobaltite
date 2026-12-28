---
id: T0923
title: Graph - what follows a PERFORM is lost if the performed paragraph ends with a PERFORM
short: 图：嵌套 PERFORM 后的路径丢失
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0923-perform-return
branch: t0923-perform-return
depends: [T0888, T0878]
claims: [crates/cobaltite-graph/src/returns.rs (new), edges_of in crates/cobaltite-graph/src/control.rs, DFL-301 to 324 of design/cases/dataflow.tsv]
size: M
estimate_h: 3
progress: 85
updated: 2026-12-29
---

## Brief
Defects by number in tasks/T0888-*.md ("## Defects": programs and causes). Defect 1, for the indexer the most important one: FLOWS_TO and REACHES are lost in most programs. Fixpoint of the exits in control.rs; the same for declaratives, PERFORM THRU, sections, nested loops, recursion of paragraphs, GO TO out of a performed range, SORT procedures, EXIT PARAGRAPH / SECTION / PERFORM. No false ways added: a return only to callers that were entered. Speed and size of the export on large programs before and after. The incremental keys and FORMAT: everything has to be exported again.
Lines of the corrected defect leave tests/flow/known.tsv and design/flow-trace.md.

## Cases

Design: each performed range (first, last) is a frame: the steps that its execution can reach, going on after a PERFORM in it only if that comes back. What follows a PERFORM is reached from the exits of its range; the exits are the nodes at the end of the range and the exits of what is performed at its very end (a fixpoint over the frames, so recursion ends). The I/O statement with a USE procedure is such a PERFORM too.

Rule: HRLHLHPDFB01 (control goes back when the last statement of the range has been executed; nested and recursive PERFORMs are allowed; the innermost exit is recognised, PERFORM-TYPE changes that; the range contains what CALL, GO TO, PERFORM and declaratives in it execute). Rows DFL-301 on, each a program of tests/graph/cases/mf with `flow` and `reach` lines.

| Case | Expected |
| --- | --- |
| Performed paragraph ends with a PERFORM | the end of the inner one returns to what follows both |
| Three levels | the same through all |
| PERFORM A THRU B, B ends with a PERFORM | return to what follows; not from the PERFORM at the end of A |
| Section whose last paragraph ends with a PERFORM | return to what follows PERFORM of the section |
| PERFORM ... TIMES / UNTIL / VARYING, WITH TEST AFTER, of such a paragraph | the return goes to the test |
| Inner PERFORM is a loop at the end | out of the loop, then back |
| PERFORM at the end of a branch of IF, EVALUATE | from each branch |
| Recursion (A ends with PERFORM A in an IF) | ends, returns to the first caller |
| GO TO out of the range to the EXIT paragraph of the outer range | return to the outer caller (with PERFORM-TYPE other than MF; "may") |
| SORT with INPUT and OUTPUT PROCEDURE ending with PERFORM | input procedure -> output procedure -> after the SORT |
| USE procedure ending with PERFORM; I/O statement at the end of a performed paragraph | back to what follows the PERFORM |
| EXIT PARAGRAPH, EXIT SECTION, EXIT PERFORM after the inner PERFORM | through the end of the paragraph, section, loop |
| WHENEVER ... DO PERFORM, XML PARSE PROCESSING PROCEDURE at the end | as PERFORM |
| No false way: the inner range never comes back (GOBACK) | no return to the outer caller |
| No false way: the PERFORM at the end is never reached (after STOP RUN) | no return through it |
| No false way: the paragraph is performed only in the middle of the other one | return to the middle only |
| No false way: a paragraph which nothing performs ends with PERFORM B | the end of B goes to its fall-through only |
| check, lint, run, compiled, Java | do not apply: they do not read this graph (`Flow::reach` follows the frames already) |

## Time
- 2026-12-29 02:29 → 02:44 runtime-engineer (15 min)
- 2026-12-29 03:43 → (open) runtime-engineer

## Log
- 2026-12-29 02:29 runtime-engineer: started; the defect is still there on 774d3ec6e (`ends` after a return is dropped in `edges_of`)

- 2026-12-29 02:44 runtime-engineer: written, uncommitted: `returns.rs` (new), `edges_of` in control.rs (takes the frames; also the declaratives), DFL-301 to 324. On i-07ff7ea71a070f35c, uncommitted tree: graph_cases 4/4 (all new rows hold), cobaltite-graph 37/37, graph.rs 72 passed and 2 ignored (no pinned output changed). flow_trace 2/3: `nested-perform` is gone from `no-path` and `ended`; three findings which that line had hidden (depending-on, giving-rm) have lines now, not run again
- 2026-12-29 02:44 runtime-engineer: stopped my run when the PM said no more building. NOT measured: time and size before and after; NIST full; warnings, clippy, precheck. Measuring script: scratchpad t0923/m.sh, big.py
- 2026-12-29 02:53 runtime-engineer: the points of T0888 review 1 are merged into the worktree (same uncommitted text as in t0888-flow-trace, but for known.tsv and flow-trace.md, which lack the causes corrected here). Not built. Blocked: needs a machine

- 2026-12-29 04:45 runtime-engineer: measured on i-0df59ad9d056aa3b5, before -> after. NIST as one project 23.4 -> 23.5 s, 996 -> 1028 MB, graph 503 -> 521 MB, FLOWS_TO 154819 -> 169660, REACHES 43372 -> 48118. Generated program of 4000 paragraphs 12.4 -> 15.3 s, 36 -> 50 MB. The first form took 1100 s there: `reaches` in data.rs computed the end of a much performed paragraph again for each caller; it goes through the nodes in whole passes now, same output (byte for byte on 1000 paragraphs)
- 2026-12-29 04:45 runtime-engineer: changed too, for T0878: the worklist loop in `reaches` (data.rs), nothing else there
- 2026-12-29 04:45 runtime-engineer: running (B3, uncommitted tree with T0923 and T0888 review 2): cobaltite-graph, cobaltite-interp, graph_cases, flow_trace, graph, NIST full with the recorder. The next runs go to i-08c0835d41f384824
- 2026-12-29 04:53 runtime-engineer: written as 5efcff558 (T0923), 2492d44ca (T0888 review 2), a1a7fd2cd (247fa695b merged, both case tables in the new form) on a detached HEAD; the branch moves there only when green. Running: NIST full with the recorder on i-0df59ad9d056aa3b5; design_cases, docs, flow_trace, graph_cases and precheck on i-08c0835d41f384824
- 2026-12-29 04:53 runtime-engineer: if this is late for batch 292, T0888 alone (c1bf33102) can go in: its last point hides defects of the graph from the test, no wrong result for users. Its and T0878's dataflow.tsv and flow-trace.tsv need the new form first: scratchpad t0923/form.py <table> t0923/editions.tsv, and flow-trace.md a link to its table

Functions changed in control.rs, for T0878: `edges_of` (rewritten, takes the frames) and its two calls in `control`; nothing else.
Order of the commits: T0888 first in its branch, then stash here, merge t0888-flow-trace, take the stash back (the same text on both sides).
FORMAT is not raised: no shape or value is new, and the key has the hash of the executable.

## Result
