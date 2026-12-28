---
id: T0893
title: Audit of finished work - Tables, OCCURS DEPENDING ON, SEARCH, SORT and MERGE
short: 补查：表和排序
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0893-audit-tables-sort
branch: t0893-audit-tables-sort
depends: []
claims: [design/cases/tables-sort.tsv]
size: M
estimate_h: 2
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: subscripts and indexes, ODO in groups and records, SEARCH and SEARCH ALL, SORT and MERGE of files and tables, with collating sequences and procedures.

## Time

- 2026-12-29 04:38 → 04:41 runtime-engineer (pages read)
- 2026-12-29 04:50 → runtime-engineer (cases, while T0877 is tested)

## Cases

## Log

- Cases in work: ~/.cobaltite/logs/t0893/g (g1 subscripts/ODO, g2 SEARCH/table SORT, g3 file SORT/MERGE), `run` of main's build only.
- **Silent wrong result** (told early): INITIALIZE of a group with ODO whose count is outside it sets only the occurrences of the count; HRLHLHPDF90B from version 7.0 on (VC/ED 7.0 to 11.0 ja) sets the maximum number, up to 6.0 the rule of a receiving item. n=2 of 9: `003456789`, expected `000000000`. ODOSLIDE with INITIALIZE of such a group runs; the page (from 7.0) forbids it.
- Refused though valid: NOODOSLIDE (the default) with an item after the table (HRCDRHCDIR4N); subscript `e(i * j)`; SORT of an inner table; COMP-2 as a table SORT key; an SD with RECORD VARYING ... DEPENDING (the message points at SELECT); ALPHABET EBCDIC in a table SORT.
- Stops though valid: `b(1 4)` in 2 x 3 (HRCDRHCDIR1H: only the composite subscript is checked); NOBOUND still checks; a missing USING file does not perform its USE procedure (HRLHLHPDFC04).

## Result
