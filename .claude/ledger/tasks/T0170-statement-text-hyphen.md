---
id: T0170
title: "Graph follow-ups: statement text G- 1, Definitions id collisions across programs, stability wording, test gaps"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.2
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0170-graph-followups
branch: t0170-graph-followups
depends: [T0166]
claims: [statement text rendering in cobaltite-graph/backend]
evidence: [tasks/T0166-graph-format-10-definitions.md Needs]
commits: []
started: 2026-12-22 05:07
updated: 2026-12-22 05:07
---

## Brief

A statement's `text` in the graph renders `DISPLAY G-1` as `DISPLAY G- 1` (token join inserts a space inside a hyphenated name followed by a digit). The indexer reads this text. Fix at the source (join by original source spans), test with names like G-1, A-1B, numeric literals with signs; regenerate expected files.

## Time

- 2026-12-22 05:07 → (open) runtime-engineer

## Log

- 2026-12-22 pm: created from T0166 Needs
- 2026-12-22 05:07 runtime-engineer: started; worktree on 0f708df39 (main 5e2c3fcc1 + ledger); reading graph/backend code
- 2026-12-22 05:25 runtime-engineer: code: cobaltite-graph lib.rs source_words (tokens adjacent by position_in_file and same resource stay one word; each gap one space) for Statement text and FileDescription assign; verb/ends keep token words. data.rs: Sets shared across the programs of a unit (id -> item+writes), claim() salts a different set, reuses the same set without writing its vertex twice; unit test set_ids_unique_across_programs. graph.rs: reaches_expanded fails on duplicate Definitions ids; new tests definitions_ids_with_any_jobs_and_after_an_edit, statement_text_as_written (new fixture tests/graph/text, fixed format, cobc -fsyntax-only ok), definitions_of_a_global_item_in_two_programs. Docs graph-export en/zh/ja (text as written; stability reworded); stale REACHES wording in backend lib.rs, analyze.rs, ai-loop README, drill.py. progress 60 (all 5 items coded + docs; EC2 tests pending)

## Result

## Notes for others

- From the T0166 review (tasks/T0166-graph-format-10-definitions.md Log): (1) collision check of Definitions ids only per program (data.rs:633); GLOBAL items get sets from several programs: check across all programs of a unit or carry a full key; (2) graph-export.md:330 (en/zh/ja) overstates stability: apply.sql rewrites the whole unit and PARA#n numbering renumbers later writes; reword; (3) reaches_expanded (graph.rs:153) silently overwrites duplicate Definitions lines: fail on duplicates; (4) pin same ids with a different -j and an upper layer after a one-statement edit; (5) stale "REACHES edges" wording in backend lib.rs:261, tools/ai-loop/README.md:19, drill.py:1535.
