---
id: T0127
title: Docs phase 2 — split big docs, chapter folders, path rewrite (to be split)
owner: docs-writer
priority: 1
size: M
estimate_h: 1.5
actual_min: 27
progress: 40
state: merged
worktree: ../koopa-rs-t0127-docs-split
branch: t0127-docs-split
depends: [T0125, T0126, T0069, T0060, T0061, T0106, T0107]
claims: []
evidence: []
commits: [76f712da7]
started: 2026-12-23 14:38
updated: 2026-12-23 15:05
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
- 2026-12-23 14:38 → 15:05 docs-writer (27 min)

## Log

- 2026-12-22 00:51 pm: created as placeholder
- 2026-12-23 14:38 docs-writer: step 1 started (design + tools/docs-split script, no moves committed)
- 2026-12-23 14:45 docs-writer: surveyed headings/sizes of the 5 big docs (en/zh/ja heading counts equal) and the Rust readers of docs paths (manual_pages non-recursive read_dir, lint.rs, json.rs, files.rs include_str, diagrams.rs generator with relative links and up())
- 2026-12-23 14:55 docs-writer: zh/ja evidence.md have records in another order than en, so pairing by order alone is wrong; the tool pairs by <a id> first, then by order between pairs, and refuses on mismatch
- 2026-12-23 15:00 docs-writer: scratch run (git archive of b8b919888): 83 steps, 424 files written/changed, 109 deleted, 11811 link URLs + 713 mentions rewritten, 6 code edits; link check 14 broken before / 14 after / 0 new; second run 0 changes; content check: no line lost
- 2026-12-23 15:04 docs-writer: commit 76f712da7 (tools/docs-split/{split.mjs,map.json,README.md}); no cargo, no EC2
- 2026-12-23 15:05 docs-writer: progress 40 = step 1 of the brief done (4/4 items); remaining T0127 steps: run the split + EC2 tests, retire todo.md, TOC/Related test, syntax-diagrams opener

## Result

Step 1 (commit 76f712da7, branch t0127-docs-split): re-runnable split tool, not run on the repo.
- Design and file map: tools/docs-split/README.md (target layout per chapter folder, same tree under docs/zh and docs/ja; split table with the sections each index keeps and each part takes; claim rules; what is rewritten; code edits). Plan: tools/docs-split/map.json.
- Tool: tools/docs-split/split.mjs (Node, no packages). Dry run by default, --write, --check; idempotent; writes map.lock.json so runs after later merges rewrite old paths/anchors; refuses (nothing written) when a translation does not follow the English headings, a claim no longer matches, or a code edit no longer applies.
- README translations move to README.zh.md / README.ja.md; docs/{zh,ja}/README.md keep only the table of contents (T0125 note).
- syntax-diagrams moves into dialects/; diagrams.rs paths, up() and the Markdown inside the overview strings are rewritten so the generator and the moved pages agree (checked by syntax_diagram_overview_is_current on EC2).
- docs/todo.md stays in place in this step (to be retired later), so its ~1950 citations in diagram specs are untouched.
- Scratch run: largest file 1158 lines (compatibility/execution.md); link check 14 before / 14 after / 0 new; second run 0 changes; no content line lost. The 14 broken links already on main are listed in the tool README.
- Rust tests that read docs paths (run after the split on EC2): cobaltite-rules --test manual_pages; cobaltite-rules --test files example_in_the_documentation; cobaltite-lint --test lint the_docs_have_the_rules; cobaltite-cli --test json ids_in_the_docs; cobaltite-parser --test diagrams syntax_diagram_overview_is_current; cobaltite-cli --test input dynamic_sql. Messages change in 20 crates and 3 apps (with the tests asserting them), so the split step needs the full workspace test + cargo check --tests; golden full is not needed.
- Not tested yet: the tool has no automated test of its own (checked by scratch runs only); the code edits are untested until cargo runs after the split.

## Notes for others

- From T0145 (tasks/T0145-graph-reaches-cubic.md Notes): docs/ai-loop.md still names REACHES as the first thing to fix; after T0145 merges, update it (graph unit 30k: 509 s -> 21 s; remaining cost is REACHES edge count, quadratic).
- 2026-12-23 14:38 pm: deps all merged; step 1 dispatched: design + re-runnable split script (no moves committed), because nearly every running task edits compatibility.md/input.md/evidence.md; the split itself runs in a quiet window after a batch.
- 2026-12-23 15:05 pm: 76f712da7 verified (tool only); tool goes into the next batch; the split run -> T0343 in a quiet window (no open branch editing docs), then EC2 tests listed in the Result.
- 2026-12-23 15:47 pm: merged in batch 230 (main 56b187d37, pushed).
