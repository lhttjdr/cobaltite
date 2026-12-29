---
id: T1116
title: Java: with NOBOUND NOBOUNDOPT a subscript beyond the table stops, run reaches the rest of the record
short: Java：NOBOUND 时下标越界处理与 run 不同
state: running
priority: high
size: S
estimate_h: 1.5
owner: java-engineer
worktree: /home/demo/Workspaces/koopa-rs-join-java-294
branch: join-java-294
depends: [T0994]
claims: []
progress: 95
batch: 295
commits: [a96bbfacc]
---

## Brief

Found by three_ways of batch 294 (graph_cases.rs::subscripts_outside_their_table#f5b9ca17, a line in differences.tsv). Java must do what run does, with rows.

## Cases

`design/cases/tables-sort.tsv` with `apps/cobaltite-cli/tests/table_cases.txt`, three ways: TABLE-055, 421, 423, 424, 425 (were `java wrong`); new TABLE-540 to 545 (an item of another group, two dimensions, an occurrence which is a group, before the table, an argument of CALL also BY CONTENT, a subscript of more digits than an int). The guide's program in `file_cases.rs`; the program of the brief with `COBALTITE_THREE_WAYS=subscripts_outside_their_table`.

## Log

- 2026-12-29 12:50 java-engineer: compiled and right at the first run in table_cases and graph_cases; three failures elsewhere were wrong expectations of T0994's rows.
- 2026-12-29 13:20 java-engineer: committed a96bbfacc on dc3210928 (T0994), main ee25a9b97.

## Time

- 2026-12-29 12:10 → 13:29 java-engineer (with T0994 and T0789)
- 2026-12-29 13:30 → … java-engineer (part 2: BOUND, tables in tables)

## Result

a96bbfacc. A record with a subscript under NOBOUND and NOBOUNDOPT is a `Cobol.Area`; `Area.reach` looks at all subscripts of a place together, and a parameter with such a table is the storage of its argument. The line of f5b9ca17 is gone from differences.tsv.

- Tests: table_cases 1 (all cases), call_cases 2, graph_cases 8, file_cases 1 (the guide), design_cases 4, manual_pages 3, files_and_calls 30, gnucobol 40, three_ways 11 (1 ignored) with the 3 programs of the brief; check without warnings.
- Not run, as told: golden, whole three_ways, whole crates.
- precheck of a96bbfacc against ee25a9b97: ok, all six steps (it ran its default part of three_ways too).
- Affected: a Micro Focus program with NOBOUND and NOBOUNDOPT whose Java ended at a subscript beyond its table goes on now, and a receiver there changes what is behind: docs/using/table-bounds.md, "In translated Java", with its tested example.

## Notes for others
