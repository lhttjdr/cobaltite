---
id: T0126
title: Docs phase 1b — four design diagrams as SVG
owner: docs-writer
priority: 1
size: L
estimate_h: 4
actual_min: 14
progress: 100
state: merged
worktree: ../koopa-rs-t0126-docs-diagrams
branch: t0126-docs-diagrams
depends: []
claims: [docs/pipeline.svg, docs/ai-loop.svg, docs/input-model.svg, docs/cics-tasks.svg (names may vary), one diagram paragraph inserted in docs/{,zh/,ja/}architecture.md, ai-loop.md, input.md, cics.md]
evidence: []
commits: [1a3418eb2, 43f690037, 0ce54e942, bdcd59444, 9a13156df]
finished: 2026-12-22 01:01
updated: 2026-12-22 01:43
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
- 2026-12-22 01:04 → 2026-12-22 01:05 docs-writer (1 min)
- 2026-12-22 01:10 → 2026-12-22 01:12 docs-writer (2 min)
- 2026-12-22 01:14 → 2026-12-22 01:14 docs-writer (1 min)
- 2026-12-22 01:05 → 2026-12-22 01:10 reviewer (5 min)
- 2026-12-22 01:13 → 2026-12-22 01:17 reviewer (4 min)

## Log

- 2026-12-22 00:51 pm: created and dispatched

- 2026-12-22 00:51 docs-writer: started; read brief, ledger README, docs and crates

- 2026-12-22 00:56 docs-writer: pipeline.svg drawn from tokens.rs (token pipeline), crate deps, README crates; rendered with headless Chrome to PNG and checked: every arrow ends on a box. No docs/architecture.md exists: will create a short docs/{,zh/,ja/}architecture.md (claimed path) for it. progress 25% (1 of 4 diagrams)

- 2026-12-22 00:59 docs-writer: ai-loop.svg (from ai-loop.md, graph-export.md 'Units, keys and the manifest'), input-model.svg (input.md key table, SQL/database, calls, messages), cics-tasks.svg (cics.md 'How it works') drawn and rendered; progress 70% (4 of 4 diagrams; docs inserts left)

- 2026-12-22 01:01 docs-writer: inserted the 4 diagrams with en/zh/ja captions below the first paragraph of ai-loop, input, cics; created docs/{,zh/,ja/}architecture.md (layers + pipeline); new links and anchors checked with a node script (all resolve); committed 1a3418eb2. progress 100%

- 2026-12-22 01:04 pm: 1a3418eb2 verified. Sent back: merge t0125-docs-toc, opener for architecture.md, TOC entry → architecture.md; then review

- 2026-12-22 01:05 docs-writer: follow-up from PM: merged t0125-docs-toc (228d069a7) without conflicts (figures already below T0125 opener + Related) as 43f690037; architecture.md en/zh/ja got the Related line, the 3 TOC entries point to architecture.md, zh/ja README diagram path fixed to ../architecture.svg: 0ce54e942. Link check over architecture, ai-loop, input, cics, README in 3 languages: 500 links, 0 new failures; 3 pre-existing: evidence.md#plsql-number-arithmetic has no anchor (input.md en/zh/ja, also on main)

- 2026-12-22 01:05 pm: 0ce54e942 (contains T0125) verified; sent to review
- 2026-12-22 01:10 reviewer: verdict on git diff 228d069a7 0ce54e942: changes requested (2 content defects, minor nits). (1) docs/ai-loop.svg:120-122: arrow Upper layer → Base layer labelled "its manifest: the next base" is not in the docs and contradicts graph-export.md:81-83 ("each upper layer is measured from the base it names ... a new one made from the same base"); tools/ai-loop/drill.py:1246 also uses the fixed base. Remove the arrow and its label. (2) docs/pipeline.svg:152 and docs/{,zh/,ja/}architecture.md Back ends bullet: the input description feeds only the interpreter, but native.md:34,41 (COBALTITE_INPUT, cobaltite-description) and java.md:63 say compiled and Java programs read it too; draw it to all three back ends (or one arrow to the IR/back-end row) and fix the bullet in 3 languages. Nits: ai-loop.svg:68 "the version of cobaltite and of its executable" → graph-export.md:407 says the hash of its executable; pipeline.svg Formatter is fed from the Parser box, which sits after COPY/REPLACE, though the formatter parses without preprocessing (its own text says so; consider an arrow from Lines and directives or a note); cics-tasks.svg key list of the table cics omits ccsid, tctua, templates, screen, page, paging, date-format without an ellipsis; input-model.svg Program box says "executed by the interpreter" (same point as 2). Checked OK: pipeline stage order = cobol_tokens (tokens.rs:37-113) and crate deps; key components of ai-loop.svg = graph-export.md:398-408; changes.json/delete.jsonl/upsert.jsonl.gz/apply.sql/units/*.cgu.gz = graph-export.md:511-529; 24/1/7/2 = ai-loop.md:23-24; input keys and now="computer", accept="standard-input", plsql values, --mcs host:port = input.md:52-66, communication.md:78-83; CICS task model (EIB, LINK/XCTL/CALL storage, HANDLE ABEND, START order, CANCEL, SYNCPOINT ROLLBACK, CWA/LOAD HOLD, TWA/GETMAIN at end of task, RETURN TRANSID only written, ASCII not EBCDIC) = cics.md:137-245; every arrow straight/orthogonal and ending within 2px of a box (coordinates checked); labels English; captions en/zh/ja agree; CJK spacing clean (node scan of added lines); all new links and anchors resolve (zh/ja README#架构/#アーキテクチャ, #文档目录/#文書の目次, graph-export #单元键与清单/#単位キーマニフェスト, cics #时间与任务/#時刻とタスク); zh/ja README ../architecture.svg fix correct (old path docs/zh/architecture.svg did not exist). Nit ja: caption uses 表 `cics` where ja/cics.md uses テーブル `cics`.

- 2026-12-22 01:12 docs-writer: review fixes (01:10 entry): ai-loop.svg upper→base arrow removed, 'hash of its executable'; input description to all 3 back ends in pipeline.svg, input-model.svg and architecture.md en/zh/ja; formatter drawn from Lines and directives; cics key list ends in …; ja caption テーブル. All 4 SVGs re-rendered with headless Chrome and viewed. Link check 500 links, only the 3 pre-existing plsql-number-arithmetic anchors. Commit bdcd59444

- 2026-12-22 01:13 pm: bdcd59444 verified; sent to re-review (also: does ai-loop.md's 'previous phase' contradict graph-export.md:81-83?)

- 2026-12-22 01:17 reviewer: re-review of bdcd59444: approved. Defect 1: ai-loop.svg upper→base arrow and label gone; desc and Base box say each upper layer names its base. Defect 2: pipeline.svg draws the input description to all 3 back ends (line y=852, arrows end at 828 on boxes ending at 826); input-model.svg Program box, desc and header (--input, COBALTITE_INPUT); architecture.md en/zh/ja bullet = native.md:34, java.md:63; CJK spacing fine. Nits all fixed: hash of the executable; Formatter fed from Lines and directives (890,232 → 980); cics key list ends in …; ja caption テーブル. Side question (not against T0126): ai-loop.md is right and my 01:10 note was half wrong. drill.py:1458 sets base_dir = analyze-<previous phase> (the previous phase's full analyze, neither the first base nor its upper layer) and passes it to --base at 1246; ai-loop.md:369-373 matches. No contradiction with graph-export.md:81-83: an upper layer differs from the base whose manifest it names; the drill names a fresh full analysis each phase. The removed arrow was still wrong (the next base is the full analyze, not the upper layer's manifest). Wording doubt only: ai-loop.md:219 "the upper layer from the previous phase" can read as if the previous upper layer were the base; "measured from the previous phase's full analysis" would be clearer (zh/ja too).

- 2026-12-22 01:14 docs-writer: ai-loop.md times row en/zh/ja: analyze --base measured from the previous phase's full analysis; commit 9a13156df

- 2026-12-22 01:15 pm: re-review approved; wording fix 9a13156df checked; ready-to-merge (batch 189; tip contains T0125)

- 2026-12-22 01:43 pm: merged in batch 189, main 32e6d1643 pushed

## Result

- Commit 1a3418eb2 on t0126-docs-diagrams: docs/pipeline.svg, ai-loop.svg, input-model.svg, cics-tasks.svg; captions en/zh/ja in ai-loop.md, input.md, cics.md (below the first paragraph); new docs/{,zh/,ja/}architecture.md, since no architecture.md existed (pipeline + the existing architecture.svg, links to README#architecture).
- Facts from: crates/cobaltite-parser/src/tokens.rs (cobol_tokens order), crate Cargo.toml deps, README Crates, docs/graph-export.md Units/keys/manifest, docs/ai-loop.md, docs/input.md (keys, SQL, database, calls, messages), docs/cics.md How it works.
- Rendering: each SVG rendered to PNG with headless Chrome (--screenshot), viewed; all arrows straight/orthogonal and ending on a box. Labels English; one SVG for all three languages.
- Tests: no cargo (docs only); no page IDs cited, so manual_pages not needed. New links/anchors checked with a node script. Untested claims: the diagrams restate existing docs; no new behaviour claimed.
- Open: merge with T0125 will conflict where both insert below the first paragraph (resolve: T0125 opener + Related line first, then the figure). T0125 TOC can map "architecture" to docs/architecture.md.

## Notes for others

- T0125/PM: docs/architecture.md (en/zh/ja) is new in 1a3418eb2; its opener is a plain sentence, add the Related line as for the others. In ai-loop/input/cics the figure sits right after the first paragraph: on merge keep the T0125 opener above it.
