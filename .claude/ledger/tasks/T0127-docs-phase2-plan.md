---
id: T0127
title: Docs phase 2 — split big docs, chapter folders, path rewrite (to be split)
owner: docs-writer
priority: 1
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0127-docs-split
branch: t0127-docs-split
depends: [T0125, T0126, T0069, T0060, T0061, T0106, T0107]
claims: []
evidence: []
commits: []
updated: 2026-12-22 00:53
---

## Brief

User request 2026-12-22, relayed by the session 根目录Agents文件. This is a placeholder; split it into testable tasks (one per moved group) once phase 1 and the tasks claiming compatibility.md, input.md, cics.md and evidence.md are merged.

Scope:
- Split the big files: compatibility.md 4922 lines, input.md 2244, compatibility-notes.md 1430, evidence.md 1160, graph-export.md 1133.
- Move the docs into chapter folders (chapters in T0125).

Doc paths cited elsewhere:
- docs/todo.md about 1900 times; evidence.md 71; lint.md 50; compatibility-notes.md 30; json.md 25; graph-export.md 19.
- The manual_pages test reads compatibility.md.

Each task therefore needs:
- a path-rewriting step over code, tests, .claude/rules, AGENTS.md and the three languages, keeping anchors;
- the syntax-diagram overview regenerated;
- a stub at an old path only if a test needs it.

Then a full merge test on EC2; ask the user before starting the box.

Added 2026-12-22 00:53 (user decision, relayed by 根目录Agents文件): retire docs/todo.md in phase 2.
- Move each item into its topic doc (en/zh/ja): conclusions, known gaps (◐/✘ with reasons, refused/not-yet sections). Check each open item has a ledger task.
- Rewrite the references: the `known: … ; docs/todo.md` lines of ~67 syntax specs in crates/cobaltite-parser/tests/diagrams (65 acucobol, 2 mf); comments in crates/cobaltite-ir/src/lib.rs:1062 and crates/cobaltite-plsql/src/parser.rs:1663; tests coverage.rs, starting_values.rs and the parser test; .claude/rules/docs.md and AGENTS.md (the ledger holds work, the docs hold conclusions and gaps).
- Delete docs/todo.md and run the diagrams and manual_pages tests. The other session updates the memory and rules afterwards.

Added 2026-12-22 00:56 from T0125 (tasks/T0125-docs-toc-openers.md, Result):
- docs/zh/README.md and docs/ja/README.md hold the root README translations; the zh/ja tables of contents are a section at their end. Give the tables and the translations consistent paths (e.g. the README translations next to the root README, the tables at docs/{zh,ja}/README.md), and rewrite the links.
- syntax-diagrams.md has no opener: its text comes from crates/cobaltite-parser/tests/diagrams.rs (~2210); change it there and regenerate (EC2).
- Add a test that every docs/*.md (en/zh/ja) is listed in the table of contents and opens with a Related line.

## Time

## Log

- 2026-12-22 00:51 pm: created as placeholder

## Result

## Notes for others

- From T0145 (tasks/T0145-graph-reaches-cubic.md Notes): docs/ai-loop.md still names REACHES as the first thing to fix; after T0145 merges, update it (graph unit 30k: 509 s -> 21 s; remaining cost is REACHES edge count, quadratic).
- 2026-12-23 14:38 pm: deps all merged; step 1 dispatched: design + re-runnable split script (no moves committed), because nearly every running task edits compatibility.md/input.md/evidence.md; the split itself runs in a quiet window after a batch.
