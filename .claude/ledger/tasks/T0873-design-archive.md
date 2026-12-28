---
id: T0873
title: Detailed design of finished work archived in design/, and a test that keeps the case tables true
state: running
worktree: ../koopa-rs-t0873-design-archive
branch: t0873-design-archive
priority: high
owner: docs-writer
size: L
estimate_h: 4.0
actual_min: 0
progress: 20
depends: []
started: 2026-12-29 00:54
updated: 2026-12-29 00:54
claims: [design/ but for the tables of T0869 to T0871, one test of the tables]
---

## Brief

Asked by the user on 2026-12-29 ("detailed design has to be archived"). Structure and format: design/README.md on main.

1. A test (crate cobaltite-rules, beside manual_pages): each design/cases/*.tsv has the header, unique ids, known states, a source for each row, and the named test exists in the named file.
2. Pages, in this order; one commit each, the code read and not only the task files:
   a. files-between-runs: locks, side files, ledgers, joins (T0844, T0668, T0859 in work: leave its part open).
   b. unknown-contents: HOSTFD, areas of files that are not open, marks (T0707, T0846).
   c. rules-as-data: directives, releases, sets of DIALECT (T0688, T0690, T0853).
   d. unspecified-behaviour: registry and resolver (T0356).
   e. opentp1: DAM, TAM, MCF, transactions (T0607 to T0611, T0608).
   f. plsql-interpreter: types, LOBs, conversions (T0842, T0840).
   g. procobol-runtime: connection, cursors, binds, SQLCA.
   h. graph-and-dataflow: uses, flow, keys of the incremental export.
3. Case tables of the finished tasks: the rows that their tests hold, as far as they can be taken from the tests and task files. Rows without a test are marked `no-test`, not left out.

Sources: tasks/done/T####-*.md (Result, Review), the code, the tests. The code is the truth where a task file differs; a difference between code and manual is reported as a possible defect, not written down as the design.

## Time
- 2026-12-29 00:54 → (open) docs-writer

## Log
- 2026-12-29 00:54 docs-writer: started; the test of the tables first, then pages a to h
- 2026-12-29 (after 00:54) docs-writer: test df34620f3 (design_cases, 3 passed); page a files-between-runs committed, 74 rows. Two defects seen by a run of the main build: a foreign `<name>.cobaltite-records` is deleted by keyed I-O; an unreadable one is taken as none

## Result

## Notes for others
