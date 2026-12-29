---
id: T1132
title: Graph - data flow causes which tests/flow/known.tsv still lists
short: 数据流图：清单里剩下的缺失
state: running
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1132-uses
branch: t1132-uses
depends: [T0880]
claims: []
progress: 30
batch: 298
---

## Brief

apps/cobaltite-cli/tests/flow/known.tsv lists defects of the graph as known: sqlda, lob-locators, cics-below, address-of, returning at GOBACK, initialize (FASTINIT), depending-on, reports, debugging. Correct each in the graph (uses/reach as run does), remove its line, add a row DFL-... to design/cases; what the graph cannot know is told as unknown (page and test). Also: docs/using does not tell graph users of the new edges of batch 296 (GEN-SQLCA fields, SORT-RETURN, DECLARE, LENGTH IN, EXEC DLI LENGTH/KEYS, CD). Start: tasks/T0880-*.md, last section.

## Log
- 2026-12-30 PM: section 10 of the study holds over 2, 6, 7. Line 2 (HANDLE ABEND RESET) is corrected here with `abend-program`; SELECT ROWID INTO an SQL-ROWID belongs to the slice. 4 h. Design next.
- 2026-12-29 PM: decisions on studies/T1132.md: this task is slice 1 (lines 18, 19, 23, 28, 29) and the comparison (the 15 entries that are no graph defects); the slices "count behind a table", "debugging, RETURNING, CICS", "SORT status, screens, ACCEPT, FASTINIT, signs" and the guide are T1123. USE FOR DEBUGGING is told in unknown, without edges; RETURNING of IBM is PASSES with back; ACCEPT without UPDATE after a search.

- 2026-12-29 23:59 task-investigator: study written, studies/T1132.md; no code, no design, no commit. All 38 entries still so; 15 are limits of the comparison.

- 2026-12-30 00:09 feasibility-checker: PASS with corrections, studies/T1132.md section 10. PREPARE INTO and an SQLDA without colon are missing in the study; line 2 is a silent gap; lines 23 and 28 need the comparison too; estimate 4 h.

- 2026-12-30 00:49 internal-designer: design committed, 7276a630f. Programs tried with the existing binary, the comparison rules with a prototype over tests/compile, flow/programs, tests/graph/cases and NIST. Not cargo-tested: no code yet.

## Time

- 2026-12-29 23:43 → 2026-12-29 23:59 task-investigator (study)
- 2026-12-30 00:00 → 2026-12-30 00:09 feasibility-checker
- 2026-12-30 00:09 → 2026-12-30 00:49 internal-designer (design; with a pause by the usage limit)

## Design

Commit 7276a630f: design/dataflow.md "What a statement does with a place that has a value before", design/flow-trace.md "What is right although the edge is missing", design/reads.md; rows DFL-836 to 879, FLT-022 to 035, RDS-009 to 011.

### known.tsv (file lines, header = 1)

- Go: 2, 5-10, 18-23, 26, 28, 29, 32, 33, 39 (19 lines). Lines 2, 18, 19, 23, 28, 29 need the change of the product, the others only the rules of the comparison.
- Line 34 is narrowed to (tabs) `reports read no-statement - - working-storage mf/dfl749 mf/dfl749 reads`.
- New (tabs) `search-all read write SEARCH - index mf/dfl005|mf/dfl624 mf/dfl005 reads`.
- Stay for T1123: 3, 4, 11-17, 24, 25, 27, 30, 31, 35-38. 20 entries in all.
- `a_known_defect_which_is_gone_is_found` takes the program `debugging` (lines 3 and 27) instead of `index-names`.

### Where the study (section 10) is corrected

- Line 33 (address-passed) and two findings of line 21 are not "told at the CALL": two sources with one basename were mixed up in the comparison. A key of program and place removes them.
- No DAT003 for a locator without ALLOCATE: `is_own` leaves out items of a pseudotype (DFL-879).
- Line 34 does not go as a whole: dfl749 stays.

### Guide (en, zh, ja, same commit as the code)

- docs/ai/graph-export/README.md: `abend-program` at RESET (en 973, zh/ja 600); `address` for OPEN, FETCH, EXECUTE of Db2 and OpenESQL (en 990, zh/ja 610); SQLDA with PREPARE INTO and without a colon (en 596, zh/ja 390); INVOKE ... AS (near en 457); locators; rows in the table "format 24 to 25", which T1017 creates.
- docs/using/unused-values.md: INVOKE ... AS, SQLDA without a colon, CAL001 and DAT002 instead of the old remarks, with a tested example (apps/cobaltite-cli/tests/check_for.rs:533).

### Shared places

- FORMAT: nothing new in value or shape here, so no raise of its own; 25 of T1017 and T0886 holds.
- T1017: given.rs takes every `in_out` use with a step as given to a method (line 93) and has an arm for `INVOKE A AS` (`sent_to`, about line 303). Joined, the item would come twice: one `Given` per place, the arm leaves out a place which is there. `invoke_phrase` stays `None` for AS (given.rs, about 323). The item then also gets `linkage-memory`.
- T0886: `measures` becomes pub in uses.rs; no contradiction.
- expected.tsv and dataflow.tsv: rows are appended; a join takes the union.

### Unit test

flow_trace, reads, graph cases, check_for, and `nist` (report and CD programs, whose lines go).

## Result

## Notes for others

- FREE of a locator or SQL-ROWID stays `any`; DESCRIBE TABLE, DESCRIBE PROCEDURE and CALL ... USING DESCRIPTOR are not in the grammar (known limits of design/dataflow.md). No task yet.
