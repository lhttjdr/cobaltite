---
id: T1106
title: MF: length written of a RECORD VARYING record with an item behind an OCCURS DEPENDING ON table under NOODOSLIDE
short: 变长记录写出的长度
state: blocked
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1106-odo-record-length
branch: t1106-odo-record-length
depends: []
claims: []
progress: 80
batch: 295
---

## Brief

HRLHLHPDF40I: length by the number of occurrences at the output statement; HRLHLHPDF40F (NOODOSLIDE): always the maximum. Since af483a839 the maximum is written without a word (RECORD VARYING without DEPENDING ON, item behind the table). Decide by pages and examples: 40F goes first, or a registered point. Row beside FILES-115, tests in the three ways, guide.

## Cases

| Case | Row |
| --- | --- |
| NOODOSLIDE, item behind the table, counts 2 and 5: length written | FILES-873, run, compiled, Java |
| the same with ODOSLIDE | FILES-874, run, compiled; Java does not have it yet |
| the record ends with the table | FILES-115 (there already) |
| RECORD VARYING DEPENDING ON gives the length | the reading side of the same cases, and rows there already |

## Log

- 2026-12-29 12:03 pages read: HRLHLHPDF40I, HRLHLHPDF40F; the search goes on.
- 2026-12-29 12:11 settled, no point: 40F tells which number of occurrences counts for 40I. No product code changes. Rows, cases, evidence, design/tables-sort.md, guide occurs-count.md in three languages written; not compiled, not run.

## Time

- 2026-12-29 12:03 → 2026-12-29 12:11 runtime-engineer

## Result

Settled by HRLHLHPDF40F with HRLHLHPDF40I: the whole record is written under NOODOSLIDE where an item follows the table; docs/evidence/micro-focus.md#mf-noodoslide-initialize, question 3. Patch: /home/demo/.cobaltite/patches/batch295/T1106.patch (on 569d9b11d, uncommitted). Waits for a machine: file_cases, three_ways, rules manual_pages and docs_contents, precheck.

## Notes for others
