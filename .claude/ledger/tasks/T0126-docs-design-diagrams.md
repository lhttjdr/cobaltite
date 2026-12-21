---
id: T0126
title: Docs phase 1b — four design diagrams as SVG
owner: docs-writer
priority: 1
size: L
estimate_h: 4
actual_min: 10
progress: 100
state: review
worktree: ../koopa-rs-t0126-docs-diagrams
branch: t0126-docs-diagrams
depends: []
claims: [docs/pipeline.svg, docs/ai-loop.svg, docs/input-model.svg, docs/cics-tasks.svg (names may vary), one diagram paragraph inserted in docs/{,zh/,ja/}architecture.md, ai-loop.md, input.md, cics.md]
evidence: []
commits: [1a3418eb2]
finished: 2026-12-22 01:01
updated: 2026-12-22 01:04
---

## Brief

User request 2026-12-22, relayed by the session 根目录Agents文件. Draw four design diagrams as SVG, in the style of docs/architecture.svg and docs/precompilers.svg:
- straight arrows, every arrow ending on a box;
- rendered and checked; see how those two were made: git log of a2b88e7af, dbe79c292, 3a1f16ec3.

The diagrams:
1. Processing pipeline: source → preprocessing and copybooks → parser → semantic model → IR → interpreter, native, Java. Goes into architecture.md.
2. AI loop: edit → check/run/test JSON → incremental index keyed by hashes (source, copybooks, options, version) with changed/removed lists. Goes into ai-loop.md.
3. Input-description model: program → subsystem call → description file, interpreter or real system. Goes into input.md.
4. CICS task model. Goes into cics.md.

Facts first: the content must match the code and the current docs. Read the docs and the crates they name; do not invent stages. Labels stay in English, and one SVG serves all three languages, as the existing ones do. Insert each diagram with a short caption in en/zh/ja, below the doc's first paragraph. T0125 edits the opening lines of those same docs in parallel, so do not touch the first paragraph.

Rules: .claude/rules/docs.md. No cargo or EC2 needed.

Done means: committed on t0126-docs-diagrams with the trailer Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>, every SVG rendered and checked (say how), and this file's Log/Result filled in.

## Time
- 2026-12-22 00:51 → 2026-12-22 01:01 docs-writer (10 min)

## Log

- 2026-12-22 00:51 pm: created and dispatched

- 2026-12-22 00:51 docs-writer: started; read brief, ledger README, docs and crates

- 2026-12-22 00:56 docs-writer: pipeline.svg drawn from tokens.rs (token pipeline), crate deps, README crates; rendered with headless Chrome to PNG and checked: every arrow ends on a box. No docs/architecture.md exists: will create a short docs/{,zh/,ja/}architecture.md (claimed path) for it. progress 25% (1 of 4 diagrams)

- 2026-12-22 00:59 docs-writer: ai-loop.svg (from ai-loop.md, graph-export.md 'Units, keys and the manifest'), input-model.svg (input.md key table, SQL/database, calls, messages), cics-tasks.svg (cics.md 'How it works') drawn and rendered; progress 70% (4 of 4 diagrams; docs inserts left)

- 2026-12-22 01:01 docs-writer: inserted the 4 diagrams with en/zh/ja captions below the first paragraph of ai-loop, input, cics; created docs/{,zh/,ja/}architecture.md (layers + pipeline); new links and anchors checked with a node script (all resolve); committed 1a3418eb2. progress 100%

- 2026-12-22 01:04 pm: 1a3418eb2 verified. Sent back: merge t0125-docs-toc, opener for architecture.md, TOC entry → architecture.md; then review

## Result

- Commit 1a3418eb2 on t0126-docs-diagrams: docs/pipeline.svg, ai-loop.svg, input-model.svg, cics-tasks.svg; captions en/zh/ja in ai-loop.md, input.md, cics.md (below the first paragraph); new docs/{,zh/,ja/}architecture.md, since no architecture.md existed (pipeline + the existing architecture.svg, links to README#architecture).
- Facts from: crates/cobaltite-parser/src/tokens.rs (cobol_tokens order), crate Cargo.toml deps, README Crates, docs/graph-export.md Units/keys/manifest, docs/ai-loop.md, docs/input.md (keys, SQL, database, calls, messages), docs/cics.md How it works.
- Rendering: each SVG rendered to PNG with headless Chrome (--screenshot), viewed; all arrows straight/orthogonal and ending on a box. Labels English; one SVG for all three languages.
- Tests: no cargo (docs only); no page IDs cited, so manual_pages not needed. New links/anchors checked with a node script. Untested claims: the diagrams restate existing docs; no new behaviour claimed.
- Open: merge with T0125 will conflict where both insert below the first paragraph (resolve: T0125 opener + Related line first, then the figure). T0125 TOC can map "architecture" to docs/architecture.md.

## Notes for others

- T0125/PM: docs/architecture.md (en/zh/ja) is new in 1a3418eb2; its opener is a plain sentence, add the Related line as for the others. In ai-loop/input/cics the figure sits right after the first paragraph: on merge keep the T0125 opener above it.
