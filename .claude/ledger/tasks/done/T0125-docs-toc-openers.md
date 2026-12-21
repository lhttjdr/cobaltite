---
id: T0125
title: Docs phase 1a/c/d — docs/README.md table of contents, root README link, uniform openers
owner: docs-writer
priority: 1
size: M
estimate_h: 2
actual_min: 6
progress: 100
finished: 2026-12-22 00:59
state: merged
worktree: ../koopa-rs-t0125-docs-toc
branch: t0125-docs-toc
depends: []
claims: [docs/README.md, docs/zh/README.md, docs/ja/README.md, README.md (docs section), opening lines (first paragraph only) of every docs/{,zh/,ja/}*.md]
evidence: []
commits: [ef998432d, 228d069a7]
updated: 2026-12-22 01:43
---

## Brief

User request 2026-12-22, relayed by the session 根目录Agents文件. Phase 1 of the docs reorganization; file paths stay unchanged.

1. Create docs/README.md (en) plus docs/zh/README.md and docs/ja/README.md as the table of contents, with these chapters and one line per doc:
   1. Start: README, architecture
   2. Using: command line, projects, input, formatter, lint, json
   3. For AI and the indexer: ai-loop, graph-export, corpus
   4. Execution: semantic-rules, cics, dli, communication, precompilers, mfunit, coverage, performance
   5. Translation and compilation: java, native
   6. Dialects and compatibility: compatibility, compatibility-notes, dialect-versions, dialect-history, syntax-diagrams, gnucobol-layout, typedef
   7. Evidence and progress: evidence, todo

   Map each item to the real file name (ls docs/). List any doc that fits no chapter and add it where it fits best.
2. Point the docs part of the root README.md to docs/README.md.
3. Make every doc open the same way: one sentence on what it covers, then a "Related:" line with links to related docs. Same in zh/ja.
   - Touch only the opening. Do not reflow the rest.
   - T0126 adds diagrams to some docs in parallel. Keep the opener above any diagram.
   - Generated pages (syntax-diagrams) are written by the diagrams test. If the opener comes from the generator, note it and do not edit the generated output by hand.

Rules: .claude/rules/docs.md (three languages, CJK spacing, no wraps in CJK paragraphs). Links must resolve; check them with a small script (node is available, python is not). No cargo or EC2 needed.

Done means: committed on t0125-docs-toc with the trailer Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>, links checked, and this file's Log/Result filled in.

## Time
- 2026-12-22 00:51 → 00:55 docs-writer (4 min)
- 2026-12-22 00:56 → 00:58 reviewer (2 min, review of ef998432d)
- 2026-12-22 00:58 → 00:59 docs-writer (2 min, review fix)

## Log

- 2026-12-22 00:51 pm: created and dispatched
- 2026-12-22 00:51 docs-writer: started; read brief, board, ledger README
- 2026-12-22 00:55 docs-writer: found docs/zh/README.md and docs/ja/README.md are already the README translations (linked from the root README); not overwritten. The zh/ja tables of contents became a section "文档目录" / "文書の目次" at the end of those files, with a pointer section "文档" / "文書" before 功能/機能
- 2026-12-22 00:55 docs-writer: no architecture/command-line/projects docs exist: mapped to README#architecture (+ architecture.svg), README#command-line, gui-features.md (projects, cobaltite.toml); gui-features was the only doc outside the brief list, put under Using
- 2026-12-22 00:55 docs-writer: openers inserted by script in 76 files (26 en, 25 zh, 25 ja; zh/ja have no todo.md) after title, language line and translation notice, above the first paragraph and any diagram; syntax-diagrams.md skipped: its opening comes from crates/cobaltite-parser/tests/diagrams.rs:2210 and syntax_diagram_overview_is_current checks it
- 2026-12-22 00:55 docs-writer: link check (node script, files + GitHub anchors, on all added lines and docs/README.md): 402 links, 0 broken; commit ef998432d; progress 100 (3/3 brief steps)

- 2026-12-22 00:56 pm: ef998432d verified; sent to review. zh/ja table placement, syntax-diagrams opener and the docs-index test → T0127
- 2026-12-22 00:58 reviewer: verdict on ef998432d: PASS with one fix wanted. Checked: insert-only diff (484+/0-), all 27 docs/*.md in docs/README.md under the brief chapters (gui-features under Using; mf-item7.tsv and *.svg are not docs), openers sit right after title/language/notice lines, zh/ja agree with en, CJK spacing right, no wrapped CJK lines, independent node link check of added lines (with duplicate-heading anchors) 402 links / 0 broken. Fix wanted: input.md opener (en/zh/ja) and its line in the three tables describe only ACCEPT/files/parameters/date/missing programs/SQL results, but ~1900 of its 2248 lines are the Pro*COBOL rules, a database for Pro*COBOL, the PL/SQL interpreter, OpenESQL, finding dynamic SQL and MF directives (headings from input.md:200 to 2216); a reader looking for Pro*COBOL finds no pointer in the table. Minor: compatibility-notes opener repeats the next sentence almost word for word (en/zh/ja); gui-features Related link README#desktop-application (and zh #桌面应用程序, ja #デスクトップアプリケーション) lands on the Features subsection (README.md:84), not the "## Desktop application" section (README.md:266, anchor -1) - acceptable if intended.

- 2026-12-22 00:59 docs-writer: review fix (reviewer 00:58): input.md opener + its line in the 3 tables now name Pro*COBOL, Oracle database, PL/SQL interpreter, OpenESQL, dynamic SQL, MF directives (en/zh/ja); compatibility-notes opener rewritten (reasoning and sources per cell, by note); gui-features Related -> README#desktop-application-1 (## Desktop application; zh/ja -1 too). Link check vs a2b88e7af: 438 links, 0 broken. Commit 228d069a7
- 2026-12-22 00:59 pm: docs-only fix 228d069a7 checked (input.md opener names the SQL parts, link check 438/0); ready-to-merge (batch 189)

- 2026-12-22 01:43 pm: merged in batch 189, main 32e6d1643 pushed

## Result

- Commits ef998432d, 228d069a7 (review fix) on t0125-docs-toc: docs/README.md (new, 7 chapters); root README "## Documentation" section; docs/zh/README.md and docs/ja/README.md: pointer section + chaptered table at the end; uniform opener (one sentence + Related line ending with the table link) in 26 en, 25 zh, 25 ja docs.
- Links checked: 438, 0 broken (after review fix). No cargo/EC2 (no page IDs cited, manual_pages not needed).
- Not done: syntax-diagrams.md (en/zh/ja) opener, because the page is generated; needs the generator text in crates/cobaltite-parser/tests/diagrams.rs (~line 2210) plus COBALTITE_WRITE_OVERVIEW=1 on EC2.
- No test pins the openers or the table (docs structure only); a test that every docs/*.md is listed in docs/README.md would be the missing one.

## Notes for others

- PM: brief said create docs/zh/README.md and docs/ja/README.md as the TOC, but they are the README translations; I kept them and added the table as a section. Decide whether to move the translations or the tables to new paths in a later phase.
- PM / T0126: openers sit right after the title/notice lines, above the first paragraph; T0126 diagrams below the first paragraph should merge cleanly.
