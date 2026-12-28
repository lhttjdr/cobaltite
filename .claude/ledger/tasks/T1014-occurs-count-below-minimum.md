---
id: T1014
title: OCCURS DEPENDING ON: a count below the minimum runs without a word
short: 变长表：计数低于下限未提示
state: running
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0893-audit-tables-sort
branch: t0893-audit-tables-sort
depends: [T0979]
claims: [crates/cobaltite-interp, crates/cobaltite-llvm, crates/cobaltite-java]
progress: 75
batch: 294
---

## Brief

OCCURS 2 TO 9 DEPENDING ON N with N = 1 or 0: MOVE of the group and the JSON statements run with exit 0, and our message for a count above the maximum names 0 as the lower limit. HRLHLHPDF40F general rule 4b wants integer-1 to integer-2. Exception with an example: the tutorial of the JSON statements sets 0 for 1 TO 5. Decide per dialect and version with the pages (also what a switched off check, NOBOUND or NOODOSLIDE, changes), then stop with the right limits in run, compiled and Java, with rows below, at and above both limits. Agree with JOD-008 of T0989. This can stop programs which run today: Affected and the guide say so.

## Cases

TABLE-266 to 311 of design/cases/tables-sort.tsv (programs in apps/cobaltite-cli/tests/table_cases.txt), written before the code. JSON and XML: JOD-008, 036, 064 of T0989.

| Situation | Expected |
| --- | --- |
| MF, `2 TO 5`: 2 and 5 / -1, 0, 1 and 6 | goes on / stops, "from 2 to 5" (268 to 272) |
| MF, `1 TO 5`: 0 / -1 and 6 | goes on / stops, "from 0 to 5" (281 to 284, 288) |
| MOVE both ways, comparison, LENGTH, reference modification, STRING, INSPECT, INITIALIZE, SEARCH, SEARCH ALL, SORT, ALL, WRITE, use after READ, count below | stops (273 to 280, 285 to 290, 293 to 296) |
| one occurrence; receiver with its count inside | not checked (291, 292) |
| NOBOUND, BOUNDOPT, NOSSRANGE, ODOSLIDE, NOODOSLIDE | stops all the same (297 to 301) |
| NE-3.1, VC 6.0, VC 12.0 | as without a version (302 to 305) |
| IBM, ISO 1985, RM: below integer-1, 0 for `1 TO` / `0 TO` | stops / goes on (306 to 310) |
| GC | not looked at below, measured (311) |

### The registered point URR060

Rows of the second patch, default level in the rows above.

| Situation | default | `unguaranteed` |
| --- | --- | --- |
| below integer-1: MF, IBM, ISO | stops, with URR060 | goes on with the count, warning |
| the same in MOVE, LENGTH, INITIALIZE, SEARCH, SORT, ALL, WRITE | stops, with URR060 | goes on, warning |
| 0 for `1 TO`, IBM and ISO | stops, with URR060 | goes on with none, warning |
| below 0, above integer-2 | stops, without a code | stops the same |
| ALL with no occurrence | stops, without a code | stops the same |
| RM, below integer-1 (error 102) | stops, without a code | stops the same |

## Log

- 2026-12-29 Pages in docs/evidence/README.md#occurs-count. Every Micro Focus edition has the same rule, so nothing by release; no directive changes it.
- 2026-12-29 Rule `run.occurs-count`: `in-range` (IBM, ISO1985, RM), `zero-for-one` (MF), `up-to-maximum` (GC, PROBE66 measured with eight -std).
- 2026-12-29 `Cut.least`, `Operation::CheckOccurrences` (INITIALIZE of all, SEARCH); Java has the check in Cobol.java for every length, which also lifts its refusal of a count with a sign.

## Time

- 2026-12-29 07:35 → 07:54 runtime-engineer (pages, measurement, rows, code, tests, docs; nothing compiled)
- 2026-12-29 07:54 → (open) runtime-engineer (the registered point, no machine)

## Result

Written, **nothing compiled or tested**. Uncommitted in the worktree together with the corrections of T0979; both as one patch on a632f396f: ~/.cobaltite/logs/t0893/t0979-t1014-on-a632f396f.patch. Text part of the precheck: clean. With the older program only the rows which do not change could be confirmed.

**On the machine:** as T0979 (hashes.tsv and Unspecified.java first), and the whole of cobaltite-rules (probe, releases, options_dump), cobaltite-interp, cobaltite-java, file_cases, table_cases, the compile tests of cobaltite-cli, design_cases, docs_contents, manual_pages, precheck.

**Affected** (docs/using/occurs-count.md, en, zh, ja)
- A count below the first number of OCCURS ran and now ends the run: MF (not 0 for `1 TO`), IBM, ISO:1985, RM, also 0 for `1 TO` in the last three.
- SEARCH with a count above the second number ends at once; it could find something before.
- Java: a count outside the range was not checked at all in the length of a group; now as run. Translate again.
- To do: `0 TO` or the least number really used in OCCURS, a condition, or a rule file with `occurs-count = "up-to-maximum"`.

## Notes for others

- T0989: its `min` in cobaltite-ir/src/markup.rs has the same limits for MF, by its own code. At the merge it should come from `rules.occurs_count.least(..)`; for the others it has 0 so far. Where the table is the last item of the group, the check of the group comes first: "in G is 1, and has to be from 2 to 4" in place of "of T is 1 …". Its test has an item behind the table and is not touched. Both change CobolMarkup.java and markup.rs of cobaltite-java.
- IBM calls the behaviour outside the range undefined. It is a plain stop with a rule file as the way out, not a registered point.

### Decisions (PM, 2026-12-29)

- IBM calls a count outside the limits undefined, so it is a registered point: refused by default, at `unguaranteed` it runs with a warning as today. The same wherever the page does not say that the run stops. Programs with `1 TO n` and a count of 0 are common, and one setting has to be enough for them.
- The limits come from one place: T0989 uses `rules.occurs_count.least(..)`; whoever is merged second does it.
