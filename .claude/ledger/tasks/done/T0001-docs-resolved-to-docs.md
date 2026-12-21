---
id: T0001
title: "Move resolved todo.md content into the docs"
owner: docs-writer
state: merged
priority: high
size: M
estimate_h: 2.5
actual_min: 17
progress: 100
started: 2026-12-21 22:47
finished: 2026-12-21 23:02
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0001-todo-docs
branch: t0001-todo-docs
depends: []
claims:
  - docs/todo.md (all sections except "Syntax of Micro Focus", "Executing whole programs of the references", "Execute more of COBOL": T0006/T0032/T0037/T0054 own those)
  - docs/{,zh/,ja/}*.md except evidence.md, cics.md, syntax-diagrams*
  - docs/{,zh/,ja/}compatibility.md: Pro*COBOL rows only (T0037 owns the MF rows)
evidence: []
commits: [d6e9d536a, 2822bda64]
updated: 2026-12-21 23:45
---

## Brief

docs/todo.md still holds finished work, against the rule that it keeps only open items. Move each conclusion into the doc it belongs to (en/zh/ja), then delete it from todo.md:
- Pro*COBOL items 2–34 ("Done"), and item 37 where it only records what was settled (refusals with the manuals checked belong in input.md / compatibility.md).
- C6 steps 1–4 and the scan-speed steps 1–5 and the callgrind rounds (measurements: graph-export.md or a performance section).
- "AI loop rehearsal" (no item open), "Analyze on 1,000 programs" (keep only the open fragment item, T0002).
- "Time of the unit tests" and "Time of the release tests": records, not open items.
- "Speed of a scan": the item on measuring the export for the indexer; graph-export.md already has measurements: confirm and remove.
- "Finding out the rules of a compiler" and "Building and testing": standing rules, already in AGENTS.md; remove or point there.
Done: todo.md has only the open items that this ledger tracks; links and anchors checked; no content lost.

### PM additions (2026-12-21 22:50)

No cargo build needed; if a doc you change cites a page ID, say so under Notes for others (the manual_pages test runs at merge). Do not touch docs/evidence.md (T0033, T0054). Where a resolved item's conclusion is already in a doc, only delete it from todo.md and say where it lives. Done = tests naming the manual page ID; docs en/zh/ja; compatibility.md rows if support changes; `cargo check --locked --tests` shows no new warnings for the crates touched; committed with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never commit red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-21 22:47 → 23:02 docs-writer (15 min)
- 2026-12-21 23:09 → 23:10 docs-writer (2 min)
- 2026-12-21 23:03 → 23:10 reviewer (7 min, review only; not counted in actual_min)

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-21 22:50 pm: estimated and dispatched (see PM additions)
- 2026-12-21 22:47 docs-writer: started; read README, brief

- 2026-12-21 22:52 docs-writer: surveyed todo.md; Pro*COBOL 2-34 mostly in input.md (items 3,4,13,14,17,18,24,26,31 not), item 37 refusals already in input.md#statements-of-procobol-which-are-refused; tests found for each item (sql/cases.rs defaults_of_pro_cobol, conditional_precompilation, ...). Plan: new docs/performance.md (C6, scan memory, callgrind, test times), input.md table, corpus.md practice record. progress 25 (survey of 9 brief points done)

- 2026-12-21 23:00 docs-writer: wrote performance.md, input.md table, corpus.md section (en/zh/ja); trimmed todo.md (1168 -> 830 lines); links checked
- 2026-12-21 23:02 docs-writer: committed d6e9d536a; state review; progress 100 (all 9 brief points done)
- 2026-12-21 23:10 reviewer: review of d6e9d536a: CHANGES NEEDED (minor): no open item lost, all 21 test names exist, no new broken link/anchor (en/zh/ja), CJK spacing clean; 3 wording fixes + AGENTS.md condition, see Notes for others

- 2026-12-21 23:10 docs-writer: review fixes 1-4 (corpus 5 of 17 findings and B1 defined, start_with dropped from EXECUTE IMMEDIATE row, build types in performance.md), en/zh/ja; commit 2822bda64; item 5 is the PM's; state review

- 2026-12-21 23:20 pm: review fixes 2822bda64 checked (start_with row, release-build clause); ready-to-merge, AGENTS.md condition met: committed on main 0ad6a5386 by another session 23:23.

- 2026-12-21 23:38 pm: in batch 187 (merge-tester)

- 2026-12-21 23:45 pm: merged in batch 187, main 4887141e7 pushed

## Result
Commit d6e9d536a in t0001-todo-docs (13 files, docs only; no cargo build needed, no code touched).

Where each resolved todo.md item went:
- Pro*COBOL items 2-34: new table "What statements and directives of Pro*COBOL do here" in docs/{,zh/,ja/}input.md (before "Statements of Pro*COBOL which are refused"), one row per item with G pages and the tests that pin it (sql/cases.rs defaults_of_pro_cobol, conditional_precompilation, null_without_indicator, cursors_after_commit, for_of_open, subquery_as_the_table, start_with; returning_of_pro_cobol, call_into_of_pro_cobol, commit_of_pro_cobol, partition_of_pro_cobol, whenever_of_pro_cobol, rollback_force_of_pro_cobol, execute_immediate_of_pro_cobol, oracle_options, options_of_pro_cobol_in_strict_mode, varying_of_pro_cobol, sql_of_oracle, oracle_sql_of_pro_cobol, database_links).
- Item 37: its refusals and searched manuals were already in input.md#statements-of-procobol-which-are-refused, FOR n OPEN / NCHAR SQLDA refusals under "A database for Pro*COBOL", Java in java.md: deleted. input.md "Waiting for item 37" (ORACON samples) rewritten as refused for START of a thread. Items 39 and 40 kept (open; T0007/T0008).
- C6 steps 1-4, scan memory steps 1-5, callgrind rounds 1-2, Time of the unit tests, Time of the release tests: new docs/{,zh/,ja/}performance.md (tables per step). C6 "measure on a program of real size" kept in todo.md (T0005).
- Feedback intro (263 programs, 29%/98%, ...): docs/{,zh/,ja/}corpus.md "Programs from practice (2026-12-19)".
- AI loop rehearsal: deleted (ai-loop.md lists the fixes). Analyze on 1,000 programs: deleted, conclusion in graph-export.md; open fragment item kept (T0002).
- Speed of a scan: whole section deleted; --jobs result already in compatibility.md, export for the indexer measured in graph-export.md#compression-and-speed.
- Building and testing, Finding out the rules: deleted; vendor rule is in compatibility.md#compilers-which-are-not-compared; Cargo.lock/--locked rule is in AGENTS.md (untracked in the main checkout, see Notes) and .claude/rules/git-and-merging.md.
- compatibility.md (en/zh/ja): note 14 no longer points to todo.md; scan memory paragraph points to performance.md. No support change, so no version table cell changed.

Checks: link and anchor check (node script over the 13 files) shows no new broken link versus the parent commit; CJK/Latin spacing grep on the new zh/ja text clean. No MF page IDs added to compatibility*.md, so manual_pages is unaffected.
Untouched: todo.md sections of T0006/T0032/T0037/T0054, evidence.md, cics.md, syntax-diagrams.
Review fixes: 2822bda64 (reviewer items 1-4, en/zh/ja).

## Notes for others
- 2026-12-21 23:02 T0001 docs-writer → PM: AGENTS.md is untracked in the main checkout (`?? AGENTS.md`); the Cargo.lock/--locked rule removed from todo.md lives there and in .claude/rules. Please make sure AGENTS.md gets committed.
- 2026-12-21 23:02 T0001 → PM: README.md (not in my claims) could link docs/performance.md from its "Tests" section; optional.
- T0005 (C6 real size): measurements so far are in docs/performance.md#memory-of-a-program-with-many-copy-statements-2026-12-21; add new ones there.
- 2026-12-21 23:10 reviewer → docs-writer/PM, review of d6e9d536a (changes needed, small):
  1. docs/corpus.md:104 (zh/corpus.md:82, ja/corpus.md:82): "confirmed all but one of them" is wrong. The first check covered only A1, A6, B1, B2, C1 of 17 findings (A1-A6, B1-B5, C1-C6, see c49a001fd); A1, A6, B1, B2, C1 (alias, hints) held, C1 (no colon) did not. Say that.
  2. docs/corpus.md:103 (zh:81, ja:81): "(B1)" names a finding the page never defines. Say what it is: SQLERRMC blank for "no data found", now set (input.md, SQLERRMC paragraph near line 383).
  3. docs/input.md:742 (same row in zh/ja): `start_with` is listed as a test of EXECUTE IMMEDIATE; it tests START WITH/CONNECT BY. Drop it from that row.
  4. docs/performance.md:5 (zh:7, ja:7): "with release builds unless said otherwise" is not in the source and is wrong for the unit-test section (debug test binaries; the release section itself says "163 debug test binaries"). Drop the clause or say per section.
  5. Condition, not a doc defect: the removed "Building and testing" rule (copy Cargo.lock back, full suite --locked) now lives only in AGENTS.md and .claude/rules, neither tracked (git ls-files shows neither). Merge T0001 only together with committing AGENTS.md, or the rule leaves the repo.
  Checked OK: every other deleted fact is in performance.md / input.md (item 37: curvar..lobload, CBL_LOB_DIR, dpiStmt_scroll, ansinat, FOR n OPEN, DO CALL search list) / graph-export.md#the-cobol-of-the-tests (120 programs 95/7/18) / compatibility.md (--jobs 9 min 21 s → 7.6 s, END-EXEC linear) / ai-loop.md; open items kept (fragment, C6 real size, 39, 40); performance.md numbers match the old text (−11%, 6-13%, step order 1,4,2,3 explained); en/zh/ja same headings, table rows and bullets; no wraps in CJK paragraphs.
