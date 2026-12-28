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
actual_min: 20
progress: 50
depends: []
started: 2026-12-29 00:54
updated: 2026-12-29 01:14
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
- 2026-12-29 00:54 → 2026-12-29 01:14 docs-writer: 20 min (pages a to d)
- 2026-12-29 01:15 → (open) docs-writer

## Log
- 2026-12-29 00:54 docs-writer: started; the test of the tables first, then pages a to h
- 2026-12-29 (after 00:54) docs-writer: test df34620f3 (design_cases, 3 passed); page a files-between-runs committed, 74 rows. Two defects seen by a run of the main build: a foreign `<name>.cobaltite-records` is deleted by keyed I-O; an unreadable one is taken as none
- 2026-12-29 01:14 docs-writer: pages b 660cdb751, c f4eb3b245, d 25840fb4a; main merged 3e280e975. Pages e to h wait for the PM.

## Result

Pages a to d with their tables:

| Table | Rows | defect | no-test |
| --- | --- | --- | --- |
| files-between-runs (FBR) | 74 | 3 | 1: more than 128 runs with one doubt |
| unknown-contents (UKC) | 46 | 0 | 1: HOSTFD, two programs with files of one name, one cancelled |
| rules-as-data (RAD) | 43 | 0 | 0 |
| unspecified-behaviour (UNS) | 28 | 1 | 0 |

Possible defects:

1. Tried with run: a foreign file `<name>.cobaltite-records` beside a keyed file is deleted by OPEN I-O (`setup_ledger` in crates/cobaltite-runtime/src/keyed.rs; `setupLedger` in KeyedFile.java, read only). The sequential path leaves it and warns. No page, ours.
2. Tried with run: a side file that cannot be read (chmod 000) is taken as none, OPEN I-O gives 00, so old records can be read (keyed.rs `side_state`, `is_of_later_version`, `setup_ledger`; KeyedFile.java read only). No page, ours.
3. Known, T0859: a second SELECT joined to a store without a ledger reads old records.
4. Tried with run: a point reached while running takes the policy of the first program, not of the file of the statement, against docs/unspecified-behaviour.md, "Configuration". Project with UCA001 = refuse for sub/** and measured else: the CALL in sub/B.cbl is accepted; the other way round it is refused. `programs[0].unspecified` in crates/cobaltite-interp/src/lib.rs, objects.rs, opentp1.rs; the same in cobaltite-llvm emit.rs and cobaltite-native (read only).

Docs that differ from the code or the rules, not changed here:

- docs/unspecified-behaviour.md: says that the translated Java program carries `Policy::resolved`; no product code calls it, each SQL statement carries its levels. It also has task ids, "Done", "Open questions" and "Still open" lists.
- docs/execution/semantic-rules.md, "When rules are missing": `run` refuses unless all run rules are known (code: only a program that needs one, `for_programs`); `java` needs the rules of IBM (Micro Focus is translated too). "Before, ..." sentences are history.
- UCA001 accepted is refused by compile "as they cannot give its warning", but compiled programs tell notices at their end (cobaltite-native described.rs).


## Notes for others
