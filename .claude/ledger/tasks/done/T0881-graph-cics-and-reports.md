---
id: T0881
title: Data flow - CICS options and HANDLE CONDITION, Report Writer GENERATE
short: 数据流：CICS、报表
after: [T0880]
batch: 296
state: merged
priority: high
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0924-graph-registers
branch: t0881-on-t0924
depends: [T0878]
claims: []
size: M
estimate_h: 3
actual_min: 0
progress: 100
updated: 2026-12-29 18:13
---

## Brief

Defects 14, 15, 16 of T0871 (`tasks/T0871-audit-dataflow.md`, "## Defects": program, expected edges and page of each). The indexer of the user reads these edges.

- Correct the cause in the uses and the flow, not in the export; `check` and `lint` read the same uses: look at what changes there and test it.
- Done for a defect: its `defect` lines in apps/cobaltite-cli/tests/graph/cases/expected.tsv and design/cases/dataflow.tsv are `ok`, with the neighbour cases added; docs/ai/graph-export in three languages say what holds. An expectation which turns out wrong by its page is corrected with the page named.
- What stays unknown is told in `unknown` of the output, never silent.
- A change of the output raises the version of the format if docs/ai/graph-export asks for it, so that the incremental index is built again.
- High ones first, one commit for each defect.

## Cases

design/cases/dataflow.tsv.

## Log

- 2026-12-29 14:55 Code, rows, design and docs written on top of T0924 (`9e3c53c2c`): commit `102c5b5a8`, never compiled: not for a batch. CICS: `cobaltite-semantics/src/cics_options.tsv` (216 commands) and `cics_access`; also check and lint see it. Reports: `report_groups.rs`, graph only. New rows DFL-710 to 714, 747 to 751, 753, 754, 757, 758; 058 and 651 corrected by the page; states are set to ok ahead of the run. Not followed: USE BEFORE REPORTING (told as `use-reporting`), sum counters (no items). At the first run look at: known.tsv (both lines `exec-cics` removed), warnings of check for programs with EXEC CICS.
- 2026-12-29 16:06 main 71a5ff7b3 taken in, uncommitted, **not compiled, not run**. Tree ../koopa-rs-t0924-graph-registers holds main + ~/.cobaltite/patches/batch296/t0880-t0987-on-main.patch + T0924 and T0881 (the branch had an older T0880). Four files conflicted, all docs: both sides. Patch, only on top of that of T0880: ~/.cobaltite/patches/batch296/t0924-t0881-on-t0880.patch, tests: ~/.cobaltite/patches/batch296/t0924-t0881-on-t0880-tests.txt. With t1123-reads.patch one hunk of crates/cobaltite-semantics/src/uses.rs is open: the options of EXEC DLI, `return None` there, KEYFEEDBACK, FEEDBACKLEN and SEGLENGTH here.
- 2026-12-29 18:13 Batch 296, first full test: DFL-654 and 711 corrected in `~/.cobaltite/patches/batch296/t0924-t0988-fixes-on-29.patch` (against refs/join296/29): `again.rs::is_called` took the header which the translator of CICS completes for one with parameters. Source of DFL-656 worded so that the check reads it. `cases_of_the_table` green.

## Result

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).
