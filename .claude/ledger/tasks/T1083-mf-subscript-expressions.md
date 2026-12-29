---
id: T1083
title: Micro Focus subscripts that are arithmetic expressions such as E(J * 2) are refused
short: MF：下标为算术表达式被拒绝
state: dropped
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree:
branch:
depends: [[T1046]]
claims: [[crates/cobaltite-semantics, crates/cobaltite-ir]]
progress: 0
batch: 295
---

## Brief

HRLHLHCLANU045F002 allows an arithmetic expression as subscript; run refuses it (NUM-362 with B-OR even with a misleading message). Page and versions first, rows, run, compiled, Java, strict mode, graph (reads of the operands).

## Log

- 2026-12-29 10:40 runtime-engineer: covered by T0980, commit af483a839 (tables tree, koopa-rs-join-tables-294, not in batch294 yet). No worktree made, no code written.

## Time

- 2026-12-29 10:39 → 10:40 runtime-engineer

## Result

Dropped as a duplicate of T0980 (af483a839). By reading only, nothing was run here. What the brief asks and where it is there:

| Point | Where |
| --- | --- |
| page | HRLHLHCLANU045F002 of 2.1 to 11.0; the final result is truncated, the steps are not |
| editions | strict mode says that E(J * 2) came with Server Express 4.0 SP1 (cobaltite-parser tests/dialects.rs, on af483a839); without strict every version runs it |
| forms: E(I * J), E OF T(...), items plus and minus items, receiving item, index-name | TABLE-013, 185 to 187, 389, 411 |
| truncation, items with decimals, exponent | TABLE-014, 385, 386 |
| BOUND: result 0 and above the last | TABLE-409, 410 |
| refused: floating point, exponent which is no literal, IBM | TABLE-383, 384, 388 |
| GnuCOBOL | TABLE-387, 412 |
| run, compiled, Java | "yes" in each of these rows |

## Notes for others

- Merge of the tables tree into batch294: NUM-362 (T0963, "refused") has `e(n2 b-or 1)`. By reading, computed_subscript takes it then and gives "c", so the row, its title and its line in the design table have to become "right" in the three ways. Not run.
- No test holds that the graph shows the read of J in E(J * 2). By reading it does, as table_elements makes the element before names are resolved. One test in cobaltite-graph on the merged tree would hold it.
